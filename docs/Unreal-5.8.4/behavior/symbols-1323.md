# Записи 1322001–1323000

[По модулям](README.md) · [Предыдущий том](symbols-1322.md) · [Следующий том](symbols-1324.md)

<a id="sym-1322001"></a>

## URuntimeVirtualTextureComponent::GetStreamingTextureStatus

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 450 · function

```
URuntimeVirtualTextureComponent::EStreamingTextureStatusFlags URuntimeVirtualTextureComponent::GetStreamingTextureStatus() const
```

AST · строки 450–453

```
452 Возвращает GetStreamingTextureStatus(EShadingPath::Deferred) | GetStreamingTextureStatus(EShadingPath::Mobile)
```

<a id="sym-1322002"></a>

## URuntimeVirtualTextureComponent::GetStreamingMipsFixedColor

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 455 · function

```
FLinearColor URuntimeVirtualTextureComponent::GetStreamingMipsFixedColor() const
```

AST · строки 455–465

```
457 Если (!bUseStreamingMipsFixedColor)
459   Возвращает FLinearColor::Transparent
462 Объявляет — FLinearColor Color(StreamingMipsFixedColor);
463 Записывает в Color.A значение 1.f
464 Возвращает Color
```

<a id="sym-1322003"></a>

## GetCompressionSettingFromLayerFormat

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 467 · function

```
TextureCompressionSettings GetCompressionSettingFromLayerFormat(EPixelFormat LayerFormat)
```

AST · строки 467–476

```
469 Выбор ветви — switch (LayerFormat)
471   Ветка PF_BC5
471     Возвращает TC_Normalmap
472   Ветка PF_BC4
472     Возвращает TC_Alpha
473   Ветка PF_G16
473     Возвращает TC_Grayscale
475 Возвращает TC_Default
```

<a id="sym-1322004"></a>

## GetLayerFormatSettings

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 478 · function

```
void GetLayerFormatSettings(FTextureFormatSettings & OutFormatSettings,EPixelFormat LayerFormat,bool IsLayerYCoCg,bool IsLayerSRGB,bool IsLayerLQCompression)
```

AST · строки 478–486

```
480 Записывает в OutFormatSettings.CompressionSettings значение IsLayerLQCompression ? TC_LQ : GetCompressionSettingFromLayerFormat(LayerFormat)
481 Записывает в OutFormatSettings.CompressionNone значение LayerFormat == PF_B8G8R8A8 || LayerFormat == PF_G16
482 Записывает в OutFormatSettings.CompressionNoAlpha значение LayerFormat == PF_DXT1 || LayerFormat == PF_BC5 || LayerFormat == PF_R5G6B5_UNORM
483 Записывает в OutFormatSettings.CompressionForceAlpha значение LayerFormat == PF_DXT5
484 Записывает в OutFormatSettings.CompressionYCoCg значение IsLayerYCoCg
485 Записывает в OutFormatSettings.SRGB значение IsLayerSRGB
```

<a id="sym-1322005"></a>

## URuntimeVirtualTextureComponent::InitializeStreamingTexture

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 488 · function

```
void URuntimeVirtualTextureComponent::InitializeStreamingTexture(EShadingPath ShadingPath,uint32 InSizeX,uint32 InSizeY,uint8 * InData)
```

AST · строки 488–526

```
491 Если (IsActiveInWorld() && VirtualTexture != nullptr && StreamingTexture != nullptr)
493   Объявляет — FVirtualTextureBuildDesc BuildDesc;
494   Записывает в BuildDesc.bSinglePhysicalSpace значение VirtualTexture->GetSinglePhysicalSpace()
496   Записывает в BuildDesc.TileSize значение VirtualTexture->GetTileSize()
497   Записывает в BuildDesc.TileBorderSize значение VirtualTexture->GetTileBorderSize()
498   Записывает в BuildDesc.LODGroup значение VirtualTexture->GetLODGroup()
499   Записывает в BuildDesc.LossyCompressionAmount значение GetLossyCompressionAmount()
501   Записывает в BuildDesc.LayerCount значение VirtualTexture->GetLayerCount()
502   Вызывает check(BuildDesc.LayerCount <= RuntimeVirtualTexture::MaxTextureLayers)
503   Вызывает BuildDesc.LayerFormats.AddDefaulted(BuildDesc.LayerCount)
504   Вызывает BuildDesc.LayerFormatSettings.AddDefaulted(BuildDesc.LayerCount)
506   Цикл — for (int32 Layer = 0; Layer < BuildDesc.LayerCount; Layer++)
508     Объявляет — const EPixelFormat LayerFormat = VirtualTexture->GetLayerFormat(Layer);
509     Записывает в BuildDesc.LayerFormats[Layer] значение LayerFormat == PF_G16 || LayerFormat == PF_BC4 ? TSF_G16 : TSF_BGRA8
510     Объявляет — bool IsLayerLQCompression = (VirtualTexture->GetMaterialType() == ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness && VirtualTexture->GetLQCompression() && LayerFormat != PF_B8G8R8A8);
511     Вызывает GetLayerFormatSettings(BuildDesc.LayerFormatSettings[Layer], LayerFormat, VirtualTexture->IsLayerYCoCg(Layer), VirtualTexture->IsLayerSRGB(Layer), IsLayerLQCompression)
514   Записывает в BuildDesc.BuildHash значение CalculateStreamingTextureSettingsHash()
516   Записывает в BuildDesc.InSizeX значение InSizeX
517   Записывает в BuildDesc.InSizeY значение InSizeY
518   Записывает в BuildDesc.InData значение InData
522   Объявляет — constexpr bool bWaitForCompilation = true;
523   Вызывает StreamingTexture->BuildTexture(ShadingPath, BuildDesc, bWaitForCompilation)
524   Вызывает StreamingTexture->Modify()
```

<a id="sym-1322006"></a>

## URuntimeVirtualTextureComponent::CanEditChange

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 528 · function

```
bool URuntimeVirtualTextureComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 528–537

```
530 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
531 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URuntimeVirtualTextureComponent, UseStreamingMipsInEditorMode) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URuntimeVirtualTextureComponent, bUseStreamingMipsOnly))
534   Обновляет bCanEdit операцией &= с GetVirtualTexture() != nullptr && GetStreamingTexture() != nullptr
536 Возвращает bCanEdit
```

<a id="sym-1322007"></a>

## URuntimeVirtualTextureComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/RuntimeVirtualTextureComponent.cpp, строка 539 · function

```
void URuntimeVirtualTextureComponent::CheckForErrors()
```

AST · строки 539–551

```
541 Вызывает Super::CheckForErrors()
544 Если (IsActiveInWorld() && IsStreamingTextureInvalid())
546   Вызывает FMessageLog("MapCheck").PerformanceWarning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("RuntimeVirtualTextureComponent_StreamingTextureNeedsUpdate", "The settings have changed since the streaming texture was last rebuilt. Streaming mips are disabled."))) ->AddToken(FMapErrorToken::Create(FName("RuntimeVirtualTextureComponent_StreamingTextureNeedsUpdate")))
```

<a id="sym-1322008"></a>

## ASceneCapture::ASceneCapture

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 81 · function

```
ASceneCapture::ASceneCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 81–86

```
82 Инициализирует — : Super(ObjectInitializer)
84 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"))
85 Записывает в RootComponent значение SceneComponent
```

<a id="sym-1322009"></a>

## ASceneCapture::PostLoad

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 88 · function

```
void ASceneCapture::PostLoad()
```

AST с фрагментами · строки 88–120

```
90 Вызывает Super::PostLoad()
92 Ветка препроцессора — #if WITH_EDITORONLY_DATA
93   Если (GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::ChangeSceneCaptureRootComponent)
95     Если (IsTemplate())
97       Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
99         Перебор — for (USCS_Node* RootNode : BPClass->SimpleConstructionScript->GetRootNodes())
101           Объявляет — static const FName OldMeshName("CamMesh0");
102           Объявляет — static const FName OldFrustumName("DrawFrust0");
103           Объявляет — static const FName NewRootName("SceneComponent");
104           Если (RootNode->ParentComponentOrVariableName == OldMeshName || RootNode->ParentComponentOrVariableName == OldFrustumName)
106             Записывает в RootNode->ParentComponentOrVariableName значение NewRootName
112     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
117     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322010"></a>

## ASceneCapture::Serialize

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 122 · function

```
void ASceneCapture::Serialize(FArchive & Ar)
```

AST · строки 122–127

```
124 Вызывает Super::Serialize(Ar)
126 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
```

<a id="sym-1322011"></a>

## ASceneCapture2D::ASceneCapture2D

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 130 · function

```
ASceneCapture2D::ASceneCapture2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 130–135

```
131 Инициализирует — : Super(ObjectInitializer)
133 Записывает в CaptureComponent2D значение CreateDefaultSubobject<USceneCaptureComponent2D>(TEXT("NewSceneCaptureComponent2D"))
134 Вызывает CaptureComponent2D->SetupAttachment(RootComponent)
```

<a id="sym-1322012"></a>

## ASceneCapture2D::OnInterpToggle

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 137 · function

```
void ASceneCapture2D::OnInterpToggle(bool bEnable)
```

Передаёт управление CaptureComponent2D->SetVisibility с аргументами bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает CaptureComponent2D->SetVisibility(bEnable)
```

<a id="sym-1322013"></a>

## ASceneCapture2D::CalcCamera

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 142 · function

```
void ASceneCapture2D::CalcCamera(float DeltaTime,FMinimalViewInfo & OutMinimalViewInfo)
```

AST · строки 142–152

```
144 Если (USceneCaptureComponent2D* SceneCaptureComponent = GetCaptureComponent2D())
146   Вызывает SceneCaptureComponent->GetCameraView(DeltaTime, OutMinimalViewInfo)
148 Иначе
150   Вызывает Super::CalcCamera(DeltaTime, OutMinimalViewInfo)
```

<a id="sym-1322014"></a>

## ASceneCaptureCube::ASceneCaptureCube

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 155 · function

```
ASceneCaptureCube::ASceneCaptureCube(const FObjectInitializer & ObjectInitializer)
```

AST · строки 155–160

```
156 Инициализирует — : Super(ObjectInitializer)
158 Записывает в CaptureComponentCube значение CreateDefaultSubobject<USceneCaptureComponentCube>(TEXT("NewSceneCaptureComponentCube"))
159 Вызывает CaptureComponentCube->SetupAttachment(RootComponent)
```

<a id="sym-1322015"></a>

## ASceneCaptureCube::OnInterpToggle

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 162 · function

```
void ASceneCaptureCube::OnInterpToggle(bool bEnable)
```

Передаёт управление CaptureComponentCube->SetVisibility с аргументами bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает CaptureComponentCube->SetVisibility(bEnable)
```

<a id="sym-1322016"></a>

## USceneCaptureComponent::USceneCaptureComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 168 · function

```
USceneCaptureComponent::USceneCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 168–202

```
169 Инициализирует — : Super(ObjectInitializer), ShowFlags(FEngineShowFlags(ESFIM_Game))
171 Записывает в CaptureSource значение SCS_SceneColorHDR
172 Записывает в bCaptureEveryFrame значение true
173 Записывает в bCaptureOnMovement значение true
174 Записывает в bOverrideVirtualTextureThrottle значение false
175 Записывает в bCaptureGpuNextRender значение false
176 Записывает в bDumpGpuNextRender значение false
177 Записывает в bSuppressGpuCaptureOrDump значение false
178 Записывает в bAlwaysPersistRenderingState значение false
179 Записывает в LODDistanceFactor значение 1.0f
180 Записывает в MaxViewDistanceOverride значение -1
181 Записывает в CaptureSortPriority значение 0
182 Записывает в bUseRayTracingIfEnabled значение 0
183 Записывает в SkylightScale значение FLinearColor::White
186 Вызывает ShowFlags.SetMotionBlur(0)
187 Вызывает ShowFlags.SetSeparateTranslucency(0)
188 Вызывает ShowFlags.SetHMDDistortion(0)
189 Вызывает ShowFlags.SetOnScreenDebug(0)
191 Если (!IsTemplate())
193   Если (HasAnyFlags(RF_NeedPostLoad) || GetOuter()->HasAnyFlags(RF_NeedPostLoad))
197   Иначе
199     Вызывает RegisterDelegates()
```

<a id="sym-1322017"></a>

## USceneCaptureComponent::RegisterDelegates

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 204 · function

```
void USceneCaptureComponent::RegisterDelegates()
```

AST · строки 204–208

```
206 Вызывает ensureMsgf(IsInGameThread(), TEXT("Potential race condition in USceneCaptureComponent registering to a delegate from non game-thread"))
207 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &USceneCaptureComponent::ReleaseGarbageReferences)
```

<a id="sym-1322018"></a>

## USceneCaptureComponent::UnregisterDelegates

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 210 · function

```
void USceneCaptureComponent::UnregisterDelegates()
```

AST · строки 210–214

```
212 Вызывает ensureMsgf(IsInGameThread(), TEXT("Potential race condition in USceneCaptureComponent unregistering to a delegate from non game-thread"))
213 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
```

<a id="sym-1322019"></a>

## USceneCaptureComponent::PostLoad

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 216 · function

```
void USceneCaptureComponent::PostLoad()
```

AST · строки 216–226

```
218 Вызывает Super::PostLoad()
220 Если (!IsTemplate())
222   Вызывает RegisterDelegates()
225 Вызывает UpdateShowFlags()
```

<a id="sym-1322020"></a>

## USceneCaptureComponent::GetShowFlagSettings

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 228 · function

```
const TArray<FEngineShowFlagsSetting> & USceneCaptureComponent::GetShowFlagSettings() const
```

Границы Ctags · строки 228–231

```
230 Возвращает ShowFlagSettings
```

<a id="sym-1322021"></a>

## USceneCaptureComponent::SetShowFlagSettings

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 233 · function

```
void USceneCaptureComponent::SetShowFlagSettings(const TArray<FEngineShowFlagsSetting> & InShowFlagSettings)
```

AST · строки 233–238

```
235 Записывает в ShowFlagSettings значение InShowFlagSettings
237 Вызывает UpdateShowFlags()
```

<a id="sym-1322022"></a>

## USceneCaptureComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 240 · function

```
void USceneCaptureComponent::BeginDestroy()
```

AST · строки 240–248

```
242 Вызывает Super::BeginDestroy()
244 Если (!IsTemplate())
246   Вызывает UnregisterDelegates()
```

<a id="sym-1322023"></a>

## USceneCaptureComponent::ReleaseGarbageReferences

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 252 · function

```
void USceneCaptureComponent::ReleaseGarbageReferences()
```

AST · строки 252–265

```
255 Объявляет — auto Predicate = [](TObjectPtr<AActor> Ptr) { if (AActor* Actor = Ptr.Get()) { return Actor->HasAnyInternalFlags(EInternalObjectFlags::Garbage); } return false; };
263 Вызывает HiddenActors.RemoveAll(Predicate)
264 Вызывает ShowOnlyActors.RemoveAll(Predicate)
```

<a id="sym-1322024"></a>

## USceneCaptureComponent::ReleaseGarbageReferences::__anon746303420102

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 256 · function

```
USceneCaptureComponent::ReleaseGarbageReferences::__anon746303420102(TObjectPtr<AActor> Ptr)
```

Лямбда AST · строки 256–262

```
255 Захват лямбды — []
257 Если (AActor* Actor = Ptr.Get())
259   Возвращает Actor->HasAnyInternalFlags(EInternalObjectFlags::Garbage)
261 Возвращает false
```

<a id="sym-1322025"></a>

## USceneCaptureComponent::OnRegister

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 267 · function

```
void USceneCaptureComponent::OnRegister()
```

AST · строки 267–293

```
269 Ветка препроцессора — #if WITH_EDITORONLY_DATA
271   Объявляет — AActor* MyOwner = GetOwner();
272   Если ((MyOwner != nullptr) && !IsRunningCommandlet() && MyOwner->IsListedInSceneOutliner())
274     Если (ProxyMeshComponent == nullptr)
276       Записывает в ProxyMeshComponent значение NewObject<UStaticMeshComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
277       Вызывает ProxyMeshComponent->SetupAttachment(this)
278       Вызывает ProxyMeshComponent->SetIsVisualizationComponent(true)
279       Вызывает ProxyMeshComponent->SetStaticMesh(Cast<UStaticMesh>(CaptureMeshPath.TryLoad()))
280       Вызывает ProxyMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
281       Записывает в ProxyMeshComponent->bHiddenInGame значение true
282       Записывает в ProxyMeshComponent->CastShadow значение false
283       Записывает в ProxyMeshComponent->CreationMethod значение CreationMethod
284       Вызывает ProxyMeshComponent->RegisterComponentWithWorld(GetWorld())
289 Вызывает Super::OnRegister()
292 Вызывает UpdateShowFlags()
```

<a id="sym-1322026"></a>

## USceneCaptureComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 295 · function

```
void USceneCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 295–305

```
297 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
299 Ветка препроцессора — #if WITH_EDITORONLY_DATA
300   Если (ProxyMeshComponent)
302     Вызывает ProxyMeshComponent->DestroyComponent()
```

<a id="sym-1322027"></a>

## USceneCaptureComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 307 · function

```
void USceneCaptureComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 307–324

```
309 Объявляет — USceneCaptureComponent* This = CastChecked<USceneCaptureComponent>(InThis);
311 Цикл — for (int32 ViewIndex = 0; ViewIndex < This->ViewStates.Num(); ViewIndex++)
313   Объявляет — FSceneViewStateInterface* Ref = This->ViewStates[ViewIndex].GetReference();
314   Если (Ref)
316     Вызывает Ref->AddReferencedObjects(Collector)
320 Ветка препроцессора — #if WITH_EDITORONLY_DATA
321   Вызывает Collector.AddReferencedObject(This->ProxyMeshComponent)
323 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1322028"></a>

## USceneCaptureComponent::HideComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 326 · function

```
void USceneCaptureComponent::HideComponent(UPrimitiveComponent * InComponent)
```

AST · строки 326–333

```
328 Если (InComponent)
330   Объявляет — TWeakObjectPtr<UPrimitiveComponent> WeakComponent(InComponent);
331   Вызывает HiddenComponents.AddUnique(WeakComponent)
```

<a id="sym-1322029"></a>

## USceneCaptureComponent::HideActorComponents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 335 · function

```
void USceneCaptureComponent::HideActorComponents(AActor * InActor,const bool bIncludeFromChildActors)
```

AST · строки 335–346

```
337 Если (InActor)
339   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents(InActor, bIncludeFromChildActors);
340   Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
342     Объявляет — TWeakObjectPtr<UPrimitiveComponent> WeakComponent(PrimComp);
343     Вызывает HiddenComponents.AddUnique(WeakComponent)
```

<a id="sym-1322030"></a>

## USceneCaptureComponent::ShowOnlyComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 348 · function

```
void USceneCaptureComponent::ShowOnlyComponent(UPrimitiveComponent * InComponent)
```

AST · строки 348–356

```
350 Если (InComponent)
353   Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
354   Вызывает ShowOnlyComponents.AddUnique(InComponent)
```

<a id="sym-1322031"></a>

## USceneCaptureComponent::ShowOnlyActorComponents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 358 · function

```
void USceneCaptureComponent::ShowOnlyActorComponents(AActor * InActor,const bool bIncludeFromChildActors)
```

AST · строки 358–371

```
360 Если (InActor)
363   Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
365   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents(InActor, bIncludeFromChildActors);
366   Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
368     Вызывает ShowOnlyComponents.AddUnique(PrimComp)
```

<a id="sym-1322032"></a>

## USceneCaptureComponent::RemoveShowOnlyComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 373 · function

```
void USceneCaptureComponent::RemoveShowOnlyComponent(UPrimitiveComponent * InComponent)
```

AST · строки 373–377

```
375 Объявляет — TWeakObjectPtr<UPrimitiveComponent> WeakComponent(InComponent);
376 Вызывает ShowOnlyComponents.Remove(WeakComponent)
```

<a id="sym-1322033"></a>

## USceneCaptureComponent::RemoveShowOnlyActorComponents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 379 · function

```
void USceneCaptureComponent::RemoveShowOnlyActorComponents(AActor * InActor,const bool bIncludeFromChildActors)
```

AST · строки 379–390

```
381 Если (InActor)
383   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents(InActor, bIncludeFromChildActors);
384   Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
386     Объявляет — TWeakObjectPtr<UPrimitiveComponent> WeakComponent(PrimComp);
387     Вызывает ShowOnlyComponents.Remove(WeakComponent)
```

<a id="sym-1322034"></a>

## USceneCaptureComponent::ClearShowOnlyComponents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 392 · function

```
void USceneCaptureComponent::ClearShowOnlyComponents()
```

Передаёт управление ShowOnlyComponents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает ShowOnlyComponents.Reset()
```

<a id="sym-1322035"></a>

## USceneCaptureComponent::ClearHiddenComponents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 397 · function

```
void USceneCaptureComponent::ClearHiddenComponents()
```

Передаёт управление HiddenComponents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает HiddenComponents.Reset()
```

<a id="sym-1322036"></a>

## USceneCaptureComponent::SetCaptureSortPriority

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 402 · function

```
void USceneCaptureComponent::SetCaptureSortPriority(int32 NewCaptureSortPriority)
```

Выполняет присваивание CaptureSortPriority из NewCaptureSortPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в CaptureSortPriority значение NewCaptureSortPriority
```

<a id="sym-1322037"></a>

## USceneCaptureComponent::GetViewState

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 407 · function

```
FSceneViewStateInterface * USceneCaptureComponent::GetViewState(int32 ViewIndex)
```

AST · строки 407–433

```
409 Цикл с условием — while (ViewIndex >= ViewStates.Num())
411   Вызывает ViewStates.Add(new FSceneViewStateReference())
414   Если ((ViewStates.Num() > 1) && IsCube())
416     Вызывает ViewStates.Last().ShareOrigin(&ViewStates[0])
420 Объявляет — FSceneViewStateInterface* ViewStateInterface = ViewStates[ViewIndex].GetReference();
421 Если ((bCaptureEveryFrame || bAlwaysPersistRenderingState) && ViewStateInterface == NULL)
423   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene() ? GetScene()->GetFeatureLevel() : GMaxRHIFeatureLevel;
424   Вызывает ViewStates[ViewIndex].Allocate(FeatureLevel)
425   Записывает в ViewStateInterface значение ViewStates[ViewIndex].GetReference()
427 Иначе
427   Если (!bCaptureEveryFrame && ViewStateInterface && !bAlwaysPersistRenderingState)
429     Вызывает ViewStates[ViewIndex].Destroy()
430     Записывает в ViewStateInterface значение NULL
432 Возвращает ViewStateInterface
```

<a id="sym-1322038"></a>

## USceneCaptureComponent::UpdateShowFlags

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 435 · function

```
void USceneCaptureComponent::UpdateShowFlags()
```

AST · строки 435–451

```
437 Объявляет — USceneCaptureComponent* Archetype = Cast<USceneCaptureComponent>(GetArchetype());
438 Если (Archetype)
440   Записывает в ShowFlags значение Archetype->ShowFlags
443 Перебор — for (FEngineShowFlagsSetting ShowFlagSetting : ShowFlagSettings)
445   Объявляет — int32 SettingIndex = ShowFlags.FindIndexByName(*(ShowFlagSetting.ShowFlagName));
446   Если (SettingIndex != INDEX_NONE)
448     Вызывает ShowFlags.SetSingleFlag(SettingIndex, ShowFlagSetting.Enabled)
```

<a id="sym-1322039"></a>

## USceneCaptureComponent::CanEditChange

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 455 · function

```
bool USceneCaptureComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 455–473

```
457 Если (InProperty)
459   Объявляет — FString PropertyName = InProperty->GetName();
461   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent, HiddenActors))
463     Возвращает PrimitiveRenderMode == ESceneCapturePrimitiveRenderMode::PRM_LegacySceneCapture || PrimitiveRenderMode == ESceneCapturePrimitiveRenderMode::PRM_RenderScenePrimitives
466   Иначе
466     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent, ShowOnlyActors))
468       Возвращает PrimitiveRenderMode == ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
472 Возвращает true
```

<a id="sym-1322040"></a>

## USceneCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 475 · function

```
void USceneCaptureComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 475–495

```
477 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
479 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
480 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
483 Если (MemberPropertyName.IsEqual("ShowFlagSettings") || MemberPropertyName.IsNone())
485   Вызывает UpdateShowFlags()
491 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->HasAnyPropertyFlags(CPF_NonTransactional))
493   Записывает в bSuppressGpuCaptureOrDump значение true
```

<a id="sym-1322041"></a>

## USceneCaptureComponent::Serialize

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 498 · function

```
void USceneCaptureComponent::Serialize(FArchive & Ar)
```

AST · строки 498–511

```
500 Вызывает Super::Serialize(Ar)
502 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
504 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::AddedbUseShowOnlyList)
506   Если (ShowOnlyActors.Num() > 0 || ShowOnlyComponents.Num() > 0)
508     Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
```

<a id="sym-1322042"></a>

## USceneCaptureComponent::UpdateDeferredCaptures

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 513 · function

```
void USceneCaptureComponent::UpdateDeferredCaptures(FSceneInterface * Scene)
```

AST · строки 513–518

```
515 Объявляет — TUniquePtr<ISceneRenderBuilder> SceneRenderBuilder = ISceneRenderBuilder::Create(Scene);
516 Вызывает SceneCaptureUpdateDeferredCapturesInternal(Scene, {}, *SceneRenderBuilder)
517 Вызывает SceneRenderBuilder->Execute()
```

<a id="sym-1322043"></a>

## SceneCaptureUpdateDeferredCapturesInternal

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 520 · function

```
void SceneCaptureUpdateDeferredCapturesInternal(FSceneInterface * Scene,TConstArrayView<const FSceneViewFamily * > ViewFamilies,ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 520–600

```
522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SceneCaptureUpdateDeferredCapturesInternal)
524 Объявляет — FScopeLock ScopeLock(&SceneCapturesToUpdateMapCS);
525 Объявляет — UWorld* World = Scene->GetWorld();
526 Если (!World || SceneCapturesToUpdateMap.Num() == 0)
528   Завершает вызов без значения
533 Объявляет — TArray< TWeakObjectPtr<USceneCaptureComponent> > SceneCapturesToUpdate;
534 Вызывает SceneCapturesToUpdateMap.MultiFind(World, SceneCapturesToUpdate)
536 Объявляет — const FSceneViewFamily* MainViewFamily = nullptr;
537 Перебор — for (const FSceneViewFamily* Family : ViewFamilies)
539   Если (Family->bIsMainViewFamily)
541     Записывает в MainViewFamily значение Family
542     Выходит из ближайшего цикла или switch — break;
546 Объявляет — int32 IncrementIfNotRemoved;
547 Цикл — for (int32 CaptureIndex = 0; CaptureIndex < SceneCapturesToUpdate.Num(); CaptureIndex += IncrementIfNotRemoved)
549   Записывает в IncrementIfNotRemoved значение 1
551   Если (SceneCapturesToUpdate[CaptureIndex].IsValid())
553     Если (USceneCaptureComponent2D* Component = Cast<USceneCaptureComponent2D>(SceneCapturesToUpdate[CaptureIndex].Get()))
557       Если (Component->ShouldRenderWithMainViewFamily() && !MainViewFamily)
559         Вызывает SceneCapturesToUpdate.RemoveAtSwap(CaptureIndex)
560         Записывает в IncrementIfNotRemoved значение 0
566 Вызывает SceneCapturesToUpdate.Sort([](const TWeakObjectPtr<USceneCaptureComponent>& A, const TWeakObjectPtr<USceneCaptureComponent>& B) { if (!A.IsValid()) { return false; } else if (!B.IsValid()) { return true; } return A->CaptureSortPriority > B->CaptureSortPriority; })
579 Перебор — for (TWeakObjectPtr<USceneCaptureComponent> Component : SceneCapturesToUpdate)
581   Если (Component.IsValid())
583     Объявляет — bool bIsCaptureComponent2D = Component->Is2D();
584     Если (bIsCaptureComponent2D)
586       Записывает в ((USceneCaptureComponent2D*)Component.Get())->MainViewFamily значение MainViewFamily
589     Вызывает Component->UpdateSceneCaptureContents(Scene, SceneRenderBuilder)
591     Если (bIsCaptureComponent2D)
593       Записывает в ((USceneCaptureComponent2D*)Component.Get())->MainViewFamily значение nullptr
599 Вызывает SceneCapturesToUpdateMap.Remove(World)
```

<a id="sym-1322044"></a>

## SceneCaptureUpdateDeferredCapturesInternal::__anon746303420202

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 567 · function

```
SceneCaptureUpdateDeferredCapturesInternal::__anon746303420202(const TWeakObjectPtr<USceneCaptureComponent>& A, const TWeakObjectPtr<USceneCaptureComponent>& B)
```

Лямбда AST · строки 567–577

```
566 Захват лямбды — []
568 Если (!A.IsValid())
570   Возвращает false
572 Иначе
572   Если (!B.IsValid())
574     Возвращает true
576 Возвращает A->CaptureSortPriority > B->CaptureSortPriority
```

<a id="sym-1322045"></a>

## USceneCaptureComponent::OnUnregister

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 602 · function

```
void USceneCaptureComponent::OnUnregister()
```

AST · строки 602–623

```
606 Объявляет — FScopeLock ScopeLock(&SceneCapturesToUpdateMapCS);
607 Вызывает SceneCapturesToUpdateMap.Remove(GetWorld(), this)
609 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewStates.Num(); ViewIndex++)
611   Вызывает ViewStates[ViewIndex].Destroy()
616 Если (ViewStates.Num() > 1)
618   Вызывает ViewStates.RemoveAt(1, ViewStates.Num() - 1)
620 Вызывает ViewStates.Empty()
622 Вызывает Super::OnUnregister()
```

<a id="sym-1322046"></a>

## USceneCaptureComponent::IsCulledByDetailMode

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 625 · function

```
bool USceneCaptureComponent::IsCulledByDetailMode() const
```

AST · строки 625–628

```
627 Возвращает CVarSCCullByDetailMode.GetValueOnAnyThread() && DetailMode > GetCachedScalabilityCVars().DetailMode
```

<a id="sym-1322047"></a>

## USceneCaptureComponent2D::USceneCaptureComponent2D

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 633 · function

```
USceneCaptureComponent2D::USceneCaptureComponent2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 633–693

```
634 Инициализирует — : Super(ObjectInitializer)
636 Записывает в FOVAngle значение 90.0f
638 Записывает в FirstPersonFieldOfView значение 90.0f
639 Записывает в FirstPersonScale значение 1.0f
641 Записывает в OrthoWidth значение DEFAULT_ORTHOWIDTH
642 Записывает в bAutoCalculateOrthoPlanes значение true
643 Записывает в AutoPlaneShift значение 0.0f
644 Записывает в bUpdateOrthoPlanes значение false
645 Записывает в bUseCameraHeightAsViewTarget значение false
646 Записывает в Overscan значение 0.0
648 Записывает в bUseCustomProjectionMatrix значение false
649 Записывает в bAutoActivate значение true
650 Записывает в PrimaryComponentTick.bCanEverTick значение true
651 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
652 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
655 Записывает в bTickInEditor значение true
658 Записывает в PostProcessBlendWeight значение 1.0f
659 Вызывает CustomProjectionMatrix.SetIdentity()
660 Записывает в ClipPlaneNormal значение FVector(0, 0, 1)
661 Записывает в bCameraCutThisFrame значение false
662 Записывает в bEnableFirstPersonFieldOfView значение false
663 Записывает в bEnableFirstPersonScale значение false
664 Записывает в bConsiderUnrenderedOpaquePixelAsFullyTranslucent значение false
666 Записывает в bMainViewFamily значение false
667 Записывает в bMainViewResolution значение false
668 Записывает в bMainViewCamera значение false
669 Записывает в bInheritMainViewCameraPostProcessSettings значение false
670 Записывает в bIgnoreScreenPercentage значение false
672 Записывает в TileID значение 0
675 Записывает в PostProcessSettings.DynamicGlobalIlluminationMethod значение EDynamicGlobalIlluminationMethod::None
676 Записывает в PostProcessSettings.ReflectionMethod значение EReflectionMethod::None
677 Записывает в PostProcessSettings.LumenSurfaceCacheResolution значение 0.5f
682 Записывает в CaptureSortPriority значение 1
685 Записывает в ShowFlags.TemporalAA значение false
686 Записывает в ShowFlags.MotionBlur значение false
688 Ветка препроцессора — #if WITH_EDITORONLY_DATA
690   Вызывает CaptureMeshPath.SetPath(TEXT("/Engine/EditorMeshes/MatineeCam_SM.MatineeCam_SM"))
```

<a id="sym-1322048"></a>

## USceneCaptureComponent2D::OnRegister

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 695 · function

```
void USceneCaptureComponent2D::OnRegister()
```

AST · строки 695–724

```
697 Вызывает Super::OnRegister()
699 Ветка препроцессора — #if WITH_EDITORONLY_DATA
700   Объявляет — AActor* MyOwner = GetOwner();
701   Если ((MyOwner != nullptr) && !IsRunningCommandlet())
703     Если (DrawFrustum == nullptr)
705       Записывает в DrawFrustum значение NewObject<UDrawFrustumComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
706       Вызывает DrawFrustum->SetupAttachment(this)
707       Вызывает DrawFrustum->SetIsVisualizationComponent(true)
708       Записывает в DrawFrustum->CreationMethod значение CreationMethod
709       Вызывает DrawFrustum->RegisterComponentWithWorld(GetWorld())
710       Вызывает UpdateDrawFrustum()
715 Ветка препроцессора — #if WITH_EDITOR
718   Если (bCaptureOnMovement)
720     Записывает в TileID значение 0
721     Вызывает CaptureSceneDeferred()
```

<a id="sym-1322049"></a>

## USceneCaptureComponent2D::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 726 · function

```
void USceneCaptureComponent2D::SendRenderTransform_Concurrent()
```

AST · строки 726–734

```
728 Если (bCaptureOnMovement && !bCaptureEveryFrame)
730   Вызывает CaptureSceneDeferred()
733 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1322050"></a>

## USceneCaptureComponent2D::TickComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 736 · function

```
void USceneCaptureComponent2D::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 736–762

```
738 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
740 Объявляет — const int32 NumTiles = GetNumXTiles() * GetNumYTiles();
741 Вызывает check(NumTiles >= 0)
743 Если (bCaptureEveryFrame || (GetEnableOrthographicTiling() && TileID < NumTiles))
745   Вызывает CaptureSceneDeferred()
748 Если (!GetEnableOrthographicTiling())
750   Завершает вызов без значения
753 Если (bCaptureEveryFrame && NumTiles > 0)
755   Операция — TileID++
756   Обновляет TileID операцией %= с NumTiles
758 Иначе
758   Если (TileID < NumTiles)
760     Операция — TileID++
```

<a id="sym-1322051"></a>

## USceneCaptureComponent2D::ResetOrthographicTilingCounter

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 764 · function

```
void USceneCaptureComponent2D::ResetOrthographicTilingCounter()
```

Выполняет присваивание TileID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 764–767

```
766 Записывает в TileID значение 0
```

<a id="sym-1322052"></a>

## USceneCaptureComponent2D::SetCameraView

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 769 · function

```
void USceneCaptureComponent2D::SetCameraView(const FMinimalViewInfo & DesiredView)
```

AST · строки 769–780

```
771 Вызывает SetWorldLocation(DesiredView.Location)
772 Вызывает SetWorldRotation(DesiredView.Rotation)
774 Записывает в FOVAngle значение DesiredView.FOV
775 Записывает в ProjectionType значение DesiredView.ProjectionMode
776 Записывает в OrthoWidth значение DesiredView.OrthoWidth
778 Записывает в FirstPersonFieldOfView значение DesiredView.FirstPersonFOV
779 Записывает в FirstPersonScale значение DesiredView.FirstPersonScale
```

<a id="sym-1322053"></a>

## USceneCaptureComponent2D::GetCameraView

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 782 · function

```
void USceneCaptureComponent2D::GetCameraView(float DeltaTime,FMinimalViewInfo & OutMinimalViewInfo)
```

AST · строки 782–809

```
784 Записывает в OutMinimalViewInfo.Location значение GetComponentLocation()
785 Записывает в OutMinimalViewInfo.Rotation значение GetComponentRotation()
787 Записывает в OutMinimalViewInfo.FOV значение FOVAngle
788 Записывает в OutMinimalViewInfo.AspectRatio значение TextureTarget ? (float(TextureTarget->SizeX) / TextureTarget->SizeY) : 1.f
789 Записывает в OutMinimalViewInfo.bConstrainAspectRatio значение false
790 Записывает в OutMinimalViewInfo.ProjectionMode значение ProjectionType
791 Записывает в OutMinimalViewInfo.OrthoWidth значение OrthoWidth
792 Записывает в OutMinimalViewInfo.bAutoCalculateOrthoPlanes значение bAutoCalculateOrthoPlanes
793 Записывает в OutMinimalViewInfo.AutoPlaneShift значение AutoPlaneShift
794 Записывает в OutMinimalViewInfo.bUpdateOrthoPlanes значение bUpdateOrthoPlanes
795 Записывает в OutMinimalViewInfo.bUseCameraHeightAsViewTarget значение bUseCameraHeightAsViewTarget
796 Записывает в OutMinimalViewInfo.FirstPersonFOV значение bEnableFirstPersonFieldOfView ? FirstPersonFieldOfView : OutMinimalViewInfo.FOV
797 Записывает в OutMinimalViewInfo.FirstPersonScale значение bEnableFirstPersonScale ? FirstPersonScale : 1.0f
798 Записывает в OutMinimalViewInfo.bUseFirstPersonParameters значение bEnableFirstPersonFieldOfView || bEnableFirstPersonScale
800 Вызывает OutMinimalViewInfo.ApplyOverscan(Overscan)
802 Если (bAutoCalculateOrthoPlanes)
804   Если (const AActor* ViewTarget = GetOwner())
806     Вызывает OutMinimalViewInfo.SetCameraToViewTarget(ViewTarget->GetActorLocation())
```

<a id="sym-1322054"></a>

## USceneCaptureComponent2D::CaptureSceneDeferred

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 811 · function

```
void USceneCaptureComponent2D::CaptureSceneDeferred()
```

AST · строки 811–821

```
813 Объявляет — UWorld* World = GetWorld();
814 Если (World && World->Scene && IsVisible() && !IsCulledByDetailMode())
818   Объявляет — FScopeLock ScopeLock(&SceneCapturesToUpdateMapCS);
819   Вызывает SceneCapturesToUpdateMap.AddUnique(World, this)
```

<a id="sym-1322055"></a>

## USceneCaptureComponent2D::CaptureScene

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 823 · function

```
void USceneCaptureComponent2D::CaptureScene()
```

AST · строки 823–843

```
825 Объявляет — UWorld* World = GetWorld();
826 Если (World && World->Scene && IsVisible() && !IsCulledByDetailMode())
829   Записывает в bSuppressGpuCaptureOrDump значение false
832   Вызывает World->SendAllEndOfFrameUpdates()
834   Объявляет — TUniquePtr<ISceneRenderBuilder> SceneRenderBuilder = ISceneRenderBuilder::Create(World->Scene);
835   Вызывает UpdateSceneCaptureContents(World->Scene, *SceneRenderBuilder)
836   Вызывает SceneRenderBuilder->Execute()
839 Если (bCaptureEveryFrame)
841   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("CaptureScene", "CaptureScene: Scene capture with bCaptureEveryFrame enabled was told to update - major inefficiency."))
```

<a id="sym-1322056"></a>

## USceneCaptureComponent2D::AddReferencedObjects

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 845 · function

```
void USceneCaptureComponent2D::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 845–853

```
847 Ветка препроцессора — #if WITH_EDITORONLY_DATA
848   Объявляет — USceneCaptureComponent2D* This = CastChecked<USceneCaptureComponent2D>(InThis);
849   Вызывает Collector.AddReferencedObject(This->DrawFrustum)
852 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1322057"></a>

## USceneCaptureComponent2D::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 855 · function

```
void USceneCaptureComponent2D::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 855–865

```
857 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
859 Ветка препроцессора — #if WITH_EDITORONLY_DATA
860   Если (DrawFrustum)
862     Вызывает DrawFrustum->DestroyComponent()
```

<a id="sym-1322058"></a>

## USceneCaptureComponent2D::UpdateDrawFrustum

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 868 · function

```
void USceneCaptureComponent2D::UpdateDrawFrustum()
```

AST · строки 868–887

```
870 Если (DrawFrustum != nullptr)
872   Объявляет — const float FrustumDrawDistance = 1000.0f;
873   Если (ProjectionType == ECameraProjectionMode::Perspective)
875     Записывает в DrawFrustum->FrustumAngle значение FOVAngle
877   Иначе
879     Записывает в DrawFrustum->FrustumAngle значение -OrthoWidth
882   Записывает в DrawFrustum->FrustumStartDist значение (bOverride_CustomNearClippingPlane) ? CustomNearClippingPlane : GNearClippingPlane
884   Записывает в DrawFrustum->FrustumEndDist значение (MaxViewDistanceOverride > DrawFrustum->FrustumStartDist) ? MaxViewDistanceOverride : 1000.0f
885   Вызывает DrawFrustum->MarkRenderStateDirty()
```

<a id="sym-1322059"></a>

## USceneCaptureComponent2D::CanEditChange

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 892 · function

```
bool USceneCaptureComponent2D::CanEditChange(const FProperty * InProperty) const
```

AST · строки 892–939

```
894 Если (InProperty)
896   Объявляет — FString PropertyName = InProperty->GetName();
898   Если (bUseCustomProjectionMatrix && (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, ProjectionType) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, FOVAngle) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, OrthoWidth)))
903     Возвращает false
906   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, FOVAngle))
908     Возвращает ProjectionType == ECameraProjectionMode::Perspective
910   Иначе
910     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, OrthoWidth))
912       Возвращает ProjectionType == ECameraProjectionMode::Orthographic
914     Иначе
914       Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, CompositeMode))
916         Возвращает CaptureSource == SCS_SceneColorHDR
919   Объявляет — static IConsoleVariable* ClipPlaneCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AllowGlobalClipPlane"));
921   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, bEnableClipPlane))
923     Возвращает ClipPlaneCVar->GetInt() != 0
926   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, ClipPlaneBase) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, ClipPlaneNormal))
929     Возвращает bEnableClipPlane && ClipPlaneCVar->GetInt() != 0
932   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USceneCaptureComponent2D, CustomProjectionMatrix))
934     Возвращает bUseCustomProjectionMatrix
938 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1322060"></a>

## USceneCaptureComponent2D::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 941 · function

```
void USceneCaptureComponent2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 941–950

```
944 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
946 Записывает в TileID значение 0
947 Вызывает CaptureSceneDeferred()
949 Вызывает UpdateDrawFrustum()
```

<a id="sym-1322061"></a>

## USceneCaptureComponent2D::Serialize

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 953 · function

```
void USceneCaptureComponent2D::Serialize(FArchive & Ar)
```

AST · строки 953–999

```
955 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
956 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
958 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::OrthographicCameraDefaultSettings)
960   Записывает в OrthoWidth значение 512.0f
963 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::OrthographicAutoNearFarPlane)
965   Записывает в bAutoCalculateOrthoPlanes значение false
968 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SceneCaptureDefaultSettings && !GetArchetype()->IsInBlueprint())
972   Записывает в PostProcessSettings значение FPostProcessSettings::GetDefault()
975 Вызывает Super::Serialize(Ar)
977 Если (Ar.IsLoading())
979   Ветка препроцессора — #if WITH_EDITORONLY_DATA
980     Вызывает PostProcessSettings.OnAfterLoad()
983   Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MotionBlurAndTAASupportInSceneCapture2d)
985     Записывает в ShowFlags.TemporalAA значение false
986     Записывает в ShowFlags.MotionBlur значение false
989   Ветка препроцессора — #if WITH_EDITOR
990     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::OrthographicCameraDefaultSettings && bUseFauxOrthoViewPos)
992       Вызывает FMessageLog("MapCheck").Info() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_UseFauxOrthoViewPosDeprecation", "bUseFauxOrthoViewPos is true but has been deprecated. The setting should be set to false unless any custom usage of this flag is not affected."))) ->AddToken(FMapErrorToken::Create(FMapErrors::UseFauxOrthoViewPosDeprecation_Warning))
```

<a id="sym-1322062"></a>

## USceneCaptureComponent2D::UpdateSceneCaptureContents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1001 · function

```
void USceneCaptureComponent2D::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

Передаёт управление Scene->UpdateSceneCaptureContents с аргументами this, SceneRenderBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 1001–1004

```
1003 Вызывает Scene->UpdateSceneCaptureContents(this, SceneRenderBuilder)
```

<a id="sym-1322063"></a>

## USceneCaptureComponent2D::GetEnableOrthographicTiling

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1006 · function

```
bool USceneCaptureComponent2D::GetEnableOrthographicTiling() const
```

AST · строки 1006–1014

```
1008 Если (!CVarSCOverrideOrthographicTilingValues->GetBool())
1010   Возвращает bEnableOrthographicTiling
1013 Возвращает CVarSCEnableOrthographicTiling->GetBool()
```

<a id="sym-1322064"></a>

## USceneCaptureComponent2D::GetNumXTiles

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1016 · function

```
int32 USceneCaptureComponent2D::GetNumXTiles() const
```

AST · строки 1016–1025

```
1018 Если (!CVarSCOverrideOrthographicTilingValues->GetBool())
1020   Возвращает NumXTiles
1023 Объявляет — int32 NumXTilesLocal = CVarSCOrthographicNumXTiles->GetInt();
1024 Возвращает FMath::Clamp(NumXTilesLocal, 1, 64)
```

<a id="sym-1322065"></a>

## USceneCaptureComponent2D::GetNumYTiles

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1027 · function

```
int32 USceneCaptureComponent2D::GetNumYTiles() const
```

AST · строки 1027–1036

```
1029 Если (!CVarSCOverrideOrthographicTilingValues->GetBool())
1031   Возвращает NumYTiles
1034 Объявляет — int32 NumYTilesLocal = CVarSCOrthographicNumYTiles->GetInt();
1035 Возвращает FMath::Clamp(NumYTilesLocal, 1, 64)
```

<a id="sym-1322066"></a>

## APlanarReflection::APlanarReflection

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1040 · function

```
APlanarReflection::APlanarReflection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1040–1080

```
1041 Инициализирует — : Super(ObjectInitializer)
1043 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bShowPreviewPlane_DEPRECATED = true;
1045 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PlanarReflectionComponent = CreateDefaultSubobject<UPlanarReflectionComponent>(TEXT("NewPlanarReflectionComponent"));
1047 Записывает в RootComponent значение PlanarReflectionComponent
1049 Объявляет — UBoxComponent* DrawInfluenceBox = CreateDefaultSubobject<UBoxComponent>(TEXT("DrawBox0"));
1050 Вызывает DrawInfluenceBox->SetupAttachment(PlanarReflectionComponent)
1051 Записывает в DrawInfluenceBox->bUseEditorCompositing значение true
1052 Вызывает DrawInfluenceBox->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1053 Записывает в PlanarReflectionComponent->PreviewBox значение DrawInfluenceBox
1055 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1056   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
1057   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
1060     Операция — struct FConstructorStatics { FName NAME_ReflectionCapture; ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon")) { } }
1070     Объявляет — static FConstructorStatics ConstructorStatics;
1072     Записывает в SpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
1073     Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
1074     Записывает в SpriteComponent->bHiddenInGame значение true
1075     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
1076     Вызывает SpriteComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1077     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
```

<a id="sym-1322067"></a>

## APlanarReflection::APlanarReflection::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1064 · function

```
APlanarReflection::APlanarReflection::FConstructorStatics::FConstructorStatics()
```

AST · строки 1064–1068

```
1065 Инициализирует — : NAME_ReflectionCapture(TEXT("ReflectionCapture")) , DecalTexture(TEXT("/Engine/EditorResources/S_ReflActorIcon"))
1067 Пустое тело функции.
```

<a id="sym-1322068"></a>

## APlanarReflection::PostLoad

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1082 · function

```
void APlanarReflection::PostLoad()
```

AST с фрагментами · строки 1082–1095

```
1084 Вызывает Super::PostLoad()
1086 Если (GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::ChangeSceneCaptureRootComponent)
1088   Если (PlanarReflectionComponent)
1090     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PlanarReflectionComponent->bShowPreviewPlane = bShowPreviewPlane_DEPRECATED;
1092     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322069"></a>

## APlanarReflection::OnInterpToggle

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1097 · function

```
void APlanarReflection::OnInterpToggle(bool bEnable)
```

Передаёт управление PlanarReflectionComponent->SetVisibility с аргументами bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 1097–1100

```
1099 Вызывает PlanarReflectionComponent->SetVisibility(bEnable)
```

<a id="sym-1322070"></a>

## APlanarReflection::EditorApplyScale

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1103 · function

```
void APlanarReflection::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 1103–1113

```
1105 Вызывает Super::EditorApplyScale(FVector(DeltaScale.X, DeltaScale.Y, 0), PivotLocation, bAltDown, bShiftDown, bCtrlDown)
1107 Объявляет — UPlanarReflectionComponent* ReflectionComponent = GetPlanarReflectionComponent();
1108 Вызывает check(ReflectionComponent)
1109 Объявляет — const FVector ModifiedScale = FVector(0, 0, DeltaScale.Z) * ( AActor::bUsePercentageBasedScaling ? 500.0f : 50.0f );
1110 Вызывает FMath::ApplyScaleToFloat(ReflectionComponent->DistanceFromPlaneFadeoutStart, ModifiedScale)
1111 Вызывает FMath::ApplyScaleToFloat(ReflectionComponent->DistanceFromPlaneFadeoutEnd, ModifiedScale)
1112 Вызывает PostEditChange()
```

<a id="sym-1322071"></a>

## UPlanarReflectionComponent::UPlanarReflectionComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1122 · function

```
UPlanarReflectionComponent::UPlanarReflectionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1122–1160

```
1123 Инициализирует — : Super(ObjectInitializer)
1126 Записывает в bShowPreviewPlane значение true
1127 Записывает в bCaptureEveryFrame значение true
1128 Записывает в PrimaryComponentTick.bCanEverTick значение true
1129 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
1130 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
1132 Записывает в bTickInEditor значение true
1133 Записывает в RenderTarget значение NULL
1134 Записывает в PrefilterRoughness значение .01f
1135 Записывает в PrefilterRoughnessDistance значение 10000
1136 Записывает в ScreenPercentage значение 50
1137 Записывает в NormalDistortionStrength значение 500
1138 Записывает в DistanceFromPlaneFadeStart_DEPRECATED значение 400
1139 Записывает в DistanceFromPlaneFadeEnd_DEPRECATED значение 600
1140 Записывает в DistanceFromPlaneFadeoutStart значение 60
1141 Записывает в DistanceFromPlaneFadeoutEnd значение 100
1142 Записывает в AngleFromPlaneFadeStart значение 20
1143 Записывает в AngleFromPlaneFadeEnd значение 30
1144 Записывает в ProjectionWithExtraFOV[0] значение FMatrix::Identity
1145 Записывает в ProjectionWithExtraFOV[1] значение FMatrix::Identity
1148 Вызывает ShowFlags.SetLightShafts(0)
1149 Вызывает ShowFlags.SetContactShadows(0)
1150 Вызывает ShowFlags.SetScreenSpaceReflections(0)
1152 Операция — NextPlanarReflectionId++
1153 Записывает в PlanarReflectionId значение NextPlanarReflectionId
1155 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1157   Вызывает CaptureMeshPath.SetPath(TEXT("/Engine/EditorMeshes/PlanarReflectionPlane.PlanarReflectionPlane"))
1158   Вызывает CaptureMaterialPath.SetPath(TEXT("/Engine/EditorMeshes/ColorCalibrator/M_ChromeBall.M_ChromeBall"))
```

<a id="sym-1322072"></a>

## UPlanarReflectionComponent::OnRegister

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1162 · function

```
void UPlanarReflectionComponent::OnRegister()
```

AST · строки 1162–1174

```
1164 Вызывает Super::OnRegister()
1166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1167   Если (ProxyMeshComponent)
1169     Вызывает ProxyMeshComponent->SetMaterial(0, Cast<UMaterial>(CaptureMaterialPath.TryLoad()))
1170     Вызывает ProxyMeshComponent->SetVisibleFlag(bShowPreviewPlane)
1171     Вызывает ProxyMeshComponent->SetRelativeScale3D(FVector(4, 4, 1))
```

<a id="sym-1322073"></a>

## UPlanarReflectionComponent::Serialize

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1176 · function

```
void UPlanarReflectionComponent::Serialize(FArchive & Ar)
```

AST · строки 1176–1187

```
1178 Вызывает Super::Serialize(Ar)
1180 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
1182 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::ChangedPlanarReflectionFadeDefaults)
1184   Записывает в DistanceFromPlaneFadeoutEnd значение DistanceFromPlaneFadeEnd_DEPRECATED
1185   Записывает в DistanceFromPlaneFadeoutStart значение DistanceFromPlaneFadeStart_DEPRECATED
```

<a id="sym-1322074"></a>

## UPlanarReflectionComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1189 · function

```
void UPlanarReflectionComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 1189–1200

```
1191 Вызывает UpdatePreviewShape()
1193 Вызывает Super::CreateRenderState_Concurrent(Context)
1195 Если (ShouldComponentAddToScene() && ShouldRender())
1197   Записывает в SceneProxy значение new FPlanarReflectionSceneProxy(this)
1198   Вызывает GetWorld()->Scene->AddPlanarReflection(this)
```

<a id="sym-1322075"></a>

## UPlanarReflectionComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1202 · function

```
void UPlanarReflectionComponent::SendRenderTransform_Concurrent()
```

AST · строки 1202–1212

```
1204 Вызывает UpdatePreviewShape()
1206 Если (SceneProxy)
1208   Вызывает GetWorld()->Scene->UpdatePlanarReflectionTransform(this)
1211 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1322076"></a>

## UPlanarReflectionComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1214 · function

```
void UPlanarReflectionComponent::DestroyRenderState_Concurrent()
```

AST · строки 1214–1231

```
1216 Вызывает Super::DestroyRenderState_Concurrent()
1218 Если (SceneProxy)
1220   Вызывает GetWorld()->Scene->RemovePlanarReflection(this)
1222   Объявляет — FPlanarReflectionSceneProxy* InSceneProxy = SceneProxy;
1223   Вызывает ENQUEUE_RENDER_COMMAND(FDestroyPlanarReflectionCommand)( [InSceneProxy](FRHICommandList& RHICmdList) { delete InSceneProxy; })
1229   Записывает в SceneProxy значение nullptr
```

<a id="sym-1322077"></a>

## UPlanarReflectionComponent::DestroyRenderState_Concurrent::__anon746303420302

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1225 · function

```
UPlanarReflectionComponent::DestroyRenderState_Concurrent::__anon746303420302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1225–1227

```
1224 Захват лямбды — [InSceneProxy]
1226 Операция — delete InSceneProxy
```

<a id="sym-1322078"></a>

## UPlanarReflectionComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1233 · function

```
bool UPlanarReflectionComponent::ShouldComponentAddToScene() const
```

AST · строки 1233–1238

```
1235 Объявляет — bool bSceneAdd = USceneComponent::ShouldComponentAddToScene();
1237 Возвращает bSceneAdd
```

<a id="sym-1322079"></a>

## UPlanarReflectionComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1242 · function

```
void UPlanarReflectionComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1242–1260

```
1244 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1246 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewStates.Num(); ViewIndex++)
1248   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene() ? GetScene()->GetFeatureLevel() : GMaxRHIFeatureLevel;
1251   Вызывает ViewStates[ViewIndex].Destroy()
1252   Вызывает ViewStates[ViewIndex].Allocate(FeatureLevel)
1255 Если (ProxyMeshComponent)
1257   Вызывает ProxyMeshComponent->SetVisibleFlag(bShowPreviewPlane)
1258   Вызывает ProxyMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1322080"></a>

## UPlanarReflectionComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1264 · function

```
void UPlanarReflectionComponent::BeginDestroy()
```

AST · строки 1264–1275

```
1266 Если (RenderTarget)
1268   Вызывает BeginReleaseResource(RenderTarget)
1272 Вызывает ReleaseResourcesFence.BeginFence()
1274 Вызывает Super::BeginDestroy()
```

<a id="sym-1322081"></a>

## UPlanarReflectionComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1277 · function

```
bool UPlanarReflectionComponent::IsReadyForFinishDestroy()
```

AST · строки 1277–1281

```
1280 Возвращает Super::IsReadyForFinishDestroy() && ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-1322082"></a>

## UPlanarReflectionComponent::FinishDestroy

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1283 · function

```
void UPlanarReflectionComponent::FinishDestroy()
```

AST · строки 1283–1289

```
1285 Вызывает Super::FinishDestroy()
1287 Операция — delete RenderTarget
1288 Записывает в RenderTarget значение NULL
```

<a id="sym-1322083"></a>

## UPlanarReflectionComponent::UpdatePreviewShape

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1291 · function

```
void UPlanarReflectionComponent::UpdatePreviewShape()
```

AST · строки 1291–1297

```
1293 Если (PreviewBox)
1295   Вызывает PreviewBox->InitBoxExtent(FVector(500 * 4, 500 * 4, DistanceFromPlaneFadeoutEnd))
```

<a id="sym-1322084"></a>

## USceneCaptureComponentCube::USceneCaptureComponentCube

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1302 · function

```
USceneCaptureComponentCube::USceneCaptureComponentCube(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1302–1331

```
1303 Инициализирует — : Super(ObjectInitializer)
1305 Записывает в bAutoActivate значение true
1306 Записывает в PrimaryComponentTick.bCanEverTick значение true
1307 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
1308 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
1309 Записывает в bTickInEditor значение true
1310 Записывает в bCaptureRotation значение false
1311 Записывает в ReflectionTimeSliceFirst значение 0
1312 Записывает в ReflectionTimeSliceCount значение 0
1313 Записывает в ReflectionComponent значение nullptr
1316 Записывает в PostProcessBlendWeight значение 1.0f
1319 Записывает в PostProcessSettings.DynamicGlobalIlluminationMethod значение EDynamicGlobalIlluminationMethod::None
1320 Записывает в PostProcessSettings.ReflectionMethod значение EReflectionMethod::None
1321 Записывает в PostProcessSettings.LumenSurfaceCacheResolution значение 0.5f
1322 Записывает в PostProcessSettings.VignetteIntensity значение 0.0f
1323 Записывает в PostProcessSettings.LumenReflectionsScreenTraces значение 0
1324 Записывает в PostProcessSettings.LumenFinalGatherScreenTraces значение 0
1326 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1327   Вызывает CaptureMeshPath.SetPath(TEXT("/Engine/EditorMeshes/MatineeCam_SM.MatineeCam_SM"))
1329   Записывает в DrawFrustum значение nullptr
```

<a id="sym-1322085"></a>

## USceneCaptureComponentCube::OnRegister

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1333 · function

```
void USceneCaptureComponentCube::OnRegister()
```

AST · строки 1333–1361

```
1335 Вызывает Super::OnRegister()
1337 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1338   Объявляет — AActor* MyOwner = GetOwner();
1339   Если ((MyOwner != nullptr) && !IsRunningCommandlet())
1341     Если (DrawFrustum == nullptr)
1343       Записывает в DrawFrustum значение NewObject<UDrawFrustumComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
1344       Вызывает DrawFrustum->SetupAttachment(this)
1345       Вызывает DrawFrustum->SetIsVisualizationComponent(true)
1346       Записывает в DrawFrustum->CreationMethod значение CreationMethod
1347       Вызывает DrawFrustum->RegisterComponentWithWorld(GetWorld())
1348       Вызывает UpdateDrawFrustum()
1353 Ветка препроцессора — #if WITH_EDITOR
1356   Если (bCaptureOnMovement)
1358     Вызывает CaptureSceneDeferred()
```

<a id="sym-1322086"></a>

## USceneCaptureComponentCube::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1363 · function

```
void USceneCaptureComponentCube::SendRenderTransform_Concurrent()
```

AST · строки 1363–1371

```
1365 Если (bCaptureOnMovement && !bCaptureEveryFrame)
1367   Вызывает CaptureSceneDeferred()
1370 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1322087"></a>

## USceneCaptureComponentCube::TickComponent

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1373 · function

```
void USceneCaptureComponentCube::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 1373–1381

```
1375 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
1377 Если (bCaptureEveryFrame)
1379   Вызывает CaptureSceneDeferred()
```

<a id="sym-1322088"></a>

## USceneCaptureComponentCube::AddReferencedObjects

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1383 · function

```
void USceneCaptureComponentCube::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1383–1392

```
1386 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1387   Объявляет — USceneCaptureComponentCube* This = CastChecked<USceneCaptureComponentCube>(InThis);
1388   Вызывает Collector.AddReferencedObject(This->DrawFrustum)
1391 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1322089"></a>

## USceneCaptureComponentCube::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1394 · function

```
void USceneCaptureComponentCube::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 1394–1404

```
1396 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
1398 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1399   Если (DrawFrustum)
1401     Вызывает DrawFrustum->DestroyComponent()
```

<a id="sym-1322090"></a>

## USceneCaptureComponentCube::UpdateDrawFrustum

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1407 · function

```
void USceneCaptureComponentCube::UpdateDrawFrustum()
```

AST · строки 1407–1425

```
1409 Если (DrawFrustum != nullptr)
1411   Записывает в DrawFrustum->FrustumStartDist значение GNearClippingPlane
1414   Объявляет — const float OldEndDist = DrawFrustum->FrustumEndDist;
1415   Записывает в DrawFrustum->FrustumEndDist значение (MaxViewDistanceOverride > DrawFrustum->FrustumStartDist) ? MaxViewDistanceOverride : 1000.0f
1418   Записывает в DrawFrustum->FrustumAngle значение 90
1420   Если (OldEndDist != DrawFrustum->FrustumEndDist)
1422     Вызывает DrawFrustum->MarkRenderStateDirty()
```

<a id="sym-1322091"></a>

## USceneCaptureComponentCube::CaptureSceneDeferred

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1428 · function

```
void USceneCaptureComponentCube::CaptureSceneDeferred()
```

AST · строки 1428–1438

```
1430 Объявляет — UWorld* World = GetWorld();
1431 Если (World && World->Scene && IsVisible() && !IsCulledByDetailMode())
1435   Объявляет — FScopeLock ScopeLock(&SceneCapturesToUpdateMapCS);
1436   Вызывает SceneCapturesToUpdateMap.AddUnique(World, this)
```

<a id="sym-1322092"></a>

## USceneCaptureComponentCube::CaptureScene

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1440 · function

```
void USceneCaptureComponentCube::CaptureScene()
```

AST · строки 1440–1460

```
1442 Объявляет — UWorld* World = GetWorld();
1443 Если (World && World->Scene && IsVisible() && !IsCulledByDetailMode())
1446   Записывает в bSuppressGpuCaptureOrDump значение false
1449   Вызывает World->SendAllEndOfFrameUpdates()
1451   Объявляет — TUniquePtr<ISceneRenderBuilder> SceneRenderBuilder = ISceneRenderBuilder::Create(World->Scene);
1452   Вызывает UpdateSceneCaptureContents(World->Scene, *SceneRenderBuilder)
1453   Вызывает SceneRenderBuilder->Execute()
1456 Если (bCaptureEveryFrame)
1458   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("CaptureScene", "CaptureScene: Scene capture with bCaptureEveryFrame enabled was told to update - major inefficiency."))
```

<a id="sym-1322093"></a>

## USceneCaptureComponentCube::UpdateSceneCaptureContents

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1462 · function

```
void USceneCaptureComponentCube::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

Передаёт управление Scene->UpdateSceneCaptureContents с аргументами this, SceneRenderBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 1462–1465

```
1464 Вызывает Scene->UpdateSceneCaptureContents(this, SceneRenderBuilder)
```

<a id="sym-1322094"></a>

## USceneCaptureComponentCube::Serialize

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1467 · function

```
void USceneCaptureComponentCube::Serialize(FArchive & Ar)
```

AST · строки 1467–1479

```
1469 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1471 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SceneCaptureDefaultSettings && !GetArchetype()->IsInBlueprint())
1475   Записывает в PostProcessSettings значение FPostProcessSettings::GetDefault()
1478 Вызывает Super::Serialize(Ar)
```

<a id="sym-1322095"></a>

## USceneCaptureComponentCube::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SceneCaptureComponent.cpp, строка 1482 · function

```
void USceneCaptureComponentCube::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1482–1490

```
1485 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1487 Вызывает CaptureSceneDeferred()
1489 Вызывает UpdateDrawFrustum()
```

<a id="sym-1322096"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 105 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSceneComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1322097"></a>

## USceneComponent::GetDefaultSceneRootVariableName

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 115 · function

```
FName USceneComponent::GetDefaultSceneRootVariableName()
```

AST · строки 115–118

```
117 Возвращает SceneComponentStatics::DefaultSceneRootVariableName
```

<a id="sym-1322098"></a>

## USceneComponent::USceneComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 120 · function

```
USceneComponent::USceneComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 120–134

```
121 Инициализирует — : Super(ObjectInitializer) , CachedLevelCollection(nullptr)
124 Записывает в Mobility значение EComponentMobility::Movable
125 Вызывает SetRelativeScale3D_Direct(FVector(1.0f, 1.0f, 1.0f))
127 Вызывает SetVisibleFlag(true)
128 Записывает в bAutoActivate значение false
129 Вызывает SetShouldBeAttached(AttachParent != nullptr)
131 Ветка препроцессора — #if WITH_EDITORONLY_DATA
132   Записывает в bHiddenEdTemporary значение false
```

<a id="sym-1322099"></a>

## USceneComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 137 · function

```
void USceneComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 137–153

```
139 Объявляет — USceneComponent* This = CastChecked<USceneComponent>(InThis);
140 Вызывает Collector.AddReferencedObject(This->SpriteComponent)
142 Если (GComponentsWithLegacyLightmaps.GetAnnotationMap().Num() > 0)
144   Объявляет — FMeshMapBuildLegacyData LegacyMeshData = GComponentsWithLegacyLightmaps.GetAnnotation(This);
146   Цикл — for (int32 EntryIndex = 0; EntryIndex < LegacyMeshData.Data.Num(); EntryIndex++)
148     Вызывает LegacyMeshData.Data[EntryIndex].Value->AddReferencedObjects(Collector)
152 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1322100"></a>

## AreMobilitiesDifferent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 167 · function

```
bool AreMobilitiesDifferent(EComponentMobility::Type CurrentMobility,EComponentMobility::Type NewMobility)
```

Результат определяет оператор != для левого операнда CurrentMobility и правого операнда NewMobility.

AST · строки 167–170

```
169 Возвращает CurrentMobility != NewMobility
```

<a id="sym-1322101"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 171 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FMobilityQueryDelegate,EComponentMobility::Type)
```

Явное объявление · строки 171–171

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMobilityQueryDelegate,EComponentMobility::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1322102"></a>

## SetDescendantMobility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 183 · function

```
int32 SetDescendantMobility(USceneComponent const * SceneComponentObject,EComponentMobility::Type NewMobilityType,FMobilityQueryDelegate ShouldOverrideMobility=FMobilityQueryDelegate ())
```

AST · строки 183–241

```
185 Если (!ensure(SceneComponentObject != nullptr))
187   Возвращает 0
190 Объявляет — TArray<USceneComponent*> AttachedChildren = SceneComponentObject->GetAttachChildren();
192 Объявляет — USCS_Node* SCSNode = ComponentUtils::FindCorrespondingSCSNode(SceneComponentObject);
193 Если (SCSNode != nullptr)
196   Перебор — for (USCS_Node* SCSChild : SCSNode->GetChildNodes())
198     Объявляет — USceneComponent* ChildSceneComponent = Cast<USceneComponent>(SCSChild->ComponentTemplate);
199     Если (ChildSceneComponent != nullptr)
201       Вызывает AttachedChildren.Add(ChildSceneComponent)
206 Если (!ShouldOverrideMobility.IsBound())
208   Записывает в ShouldOverrideMobility значение FMobilityQueryDelegate::CreateStatic(&AreMobilitiesDifferent, NewMobilityType)
211 Объявляет — int32 NumDescendantsChanged = 0;
213 Перебор — for (USceneComponent* ChildSceneComponent : AttachedChildren)
215   Если (ChildSceneComponent)
217     Если (ShouldOverrideMobility.Execute(ChildSceneComponent->Mobility))
219       Вызывает ChildSceneComponent->Modify()
222       Если ((NewMobilityType == EComponentMobility::Stationary) && ChildSceneComponent->IsA(UStaticMeshComponent::StaticClass()))
225         Записывает в ChildSceneComponent->Mobility значение EComponentMobility::Movable
227       Иначе
229         Записывает в ChildSceneComponent->Mobility значение NewMobilityType
232       Вызывает ChildSceneComponent->RecreatePhysicsState()
234       Операция — ++NumDescendantsChanged
236     Обновляет NumDescendantsChanged операцией += с SetDescendantMobility(ChildSceneComponent, NewMobilityType, ShouldOverrideMobility)
240 Возвращает NumDescendantsChanged
```

<a id="sym-1322103"></a>

## SetAncestorMobility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 253 · function

```
int32 SetAncestorMobility(USceneComponent const * SceneComponentObject,EComponentMobility::Type NewMobilityType,FMobilityQueryDelegate ShouldOverrideMobility=FMobilityQueryDelegate ())
```

AST · строки 253–307

```
255 Если (!ensure(SceneComponentObject != nullptr))
257   Возвращает 0
260 Если (!ShouldOverrideMobility.IsBound())
262   Записывает в ShouldOverrideMobility значение FMobilityQueryDelegate::CreateStatic(&AreMobilitiesDifferent, NewMobilityType)
265 Объявляет — int32 MobilityAlteredCount = 0;
266 Цикл с условием — while(USceneComponent* AttachedParent = ComponentUtils::GetAttachedParent(SceneComponentObject))
268   Если (ShouldOverrideMobility.Execute(AttachedParent->Mobility))
271     Выбор ветви — switch(NewMobilityType)
273       Ветка EComponentMobility::Stationary
275         Если (UStaticMeshComponent* StaticMeshParent = Cast<UStaticMeshComponent>(AttachedParent))
277           Вызывает StaticMeshParent->Modify()
280           Записывает в StaticMeshParent->Mobility значение EComponentMobility::Static
281           Вызывает StaticMeshParent->SetSimulatePhysics(false)
283         Выходит из ближайшего цикла или switch — break;
285       Ветка EComponentMobility::Static
287         Вызывает AttachedParent->Modify()
288         Если (UPrimitiveComponent* PrimitiveComponentParent = Cast<UPrimitiveComponent>(AttachedParent))
290           Вызывает PrimitiveComponentParent->SetSimulatePhysics(false)
292         Записывает в AttachedParent->Mobility значение NewMobilityType
293         Выходит из ближайшего цикла или switch — break;
295       Ветка default
296         Вызывает AttachedParent->Modify()
297         Записывает в AttachedParent->Mobility значение NewMobilityType
300     Вызывает AttachedParent->RecreatePhysicsState()
301     Операция — ++MobilityAlteredCount
303   Записывает в SceneComponentObject значение AttachedParent
306 Возвращает MobilityAlteredCount
```

<a id="sym-1322104"></a>

## UpdateAttachedMobility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 325 · function

```
void UpdateAttachedMobility(USceneComponent * ComponentThatChanged)
```

AST · строки 325–405

```
332 Объявляет — int32 NumMobilityChanges = 0;
335 Если (ComponentThatChanged->Mobility == EComponentMobility::Movable)
337   Обновляет NumMobilityChanges операцией += с SetDescendantMobility(ComponentThatChanged, EComponentMobility::Movable)
339 Иначе
339   Если (ComponentThatChanged->Mobility == EComponentMobility::Stationary)
342     Операция — struct FMobilityEqualityFunctor { bool operator()(EComponentMobility::Type CurrentMobility, EComponentMobility::Type CheckValue) { return CurrentMobility == CheckValue; } }
349     Объявляет — FMobilityEqualityFunctor EquivalenceFunctor;
352     Объявляет — FMobilityQueryDelegate IsStaticDelegate = FMobilityQueryDelegate::CreateRaw(&EquivalenceFunctor, &FMobilityEqualityFunctor::operator(), EComponentMobility::Static);
354     Объявляет — FMobilityQueryDelegate IsMovableDelegate = FMobilityQueryDelegate::CreateRaw(&EquivalenceFunctor, &FMobilityEqualityFunctor::operator(), EComponentMobility::Movable);
357     Обновляет NumMobilityChanges операцией += с SetDescendantMobility(ComponentThatChanged, EComponentMobility::Stationary, IsStaticDelegate)
360     Обновляет NumMobilityChanges операцией += с SetAncestorMobility(ComponentThatChanged, EComponentMobility::Stationary, IsMovableDelegate)
362   Иначе
365     Вызывает ensure(ComponentThatChanged->Mobility == EComponentMobility::Static)
367     Если (USceneComponent* ParentComponent = ComponentUtils::GetAttachedParent(ComponentThatChanged))
370       Если (ParentComponent->CanHaveStaticMobility())
372         Обновляет NumMobilityChanges операцией += с SetAncestorMobility(ComponentThatChanged, EComponentMobility::Static)
374       Иначе
376         Вызывает ComponentThatChanged->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
378         Если (GNotifyAboutMobilityUpdate)
381           Объявляет — FText NotificationText = FText::Format(LOCTEXT("ComponentDetachedFromParentDueToMobility", "Caused {0} to be detached from its parent {1} because it does not allow to be static"), FText::FromName(ComponentThatChanged->GetFName()), FText::FromName(ParentComponent->GetFName()));
382           Объявляет — FNotificationInfo Info(NotificationText);
383           Записывает в Info.bFireAndForget значение true
384           Записывает в Info.bUseThrobber значение true
385           Записывает в Info.ExpireDuration значение 2.0f
386           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
393 Если (GNotifyAboutMobilityUpdate && NumMobilityChanges > 0)
395   Объявляет — FText NotificationText = LOCTEXT("MobilityAlteredSingularNotification", "Caused 1 component to also change Mobility");
396   Если (NumMobilityChanges > 1)
398     Записывает в NotificationText значение FText::Format(LOCTEXT("MobilityAlteredPluralNotification", "Caused {0} other components to also change Mobility"), FText::AsNumber(NumMobilityChanges))
400   Объявляет — FNotificationInfo Info(NotificationText);
401   Записывает в Info.bFireAndForget значение true
402   Записывает в Info.bUseThrobber значение true
403   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1322105"></a>

## UpdateAttachedMobility::FMobilityEqualityFunctor::operator ()

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 344 · function

```
bool UpdateAttachedMobility::FMobilityEqualityFunctor::operator ()(EComponentMobility::Type CurrentMobility,EComponentMobility::Type CheckValue)
```

Результат определяет оператор == для левого операнда CurrentMobility и правого операнда CheckValue.

AST · строки 344–347

```
346 Возвращает CurrentMobility == CheckValue
```

<a id="sym-1322106"></a>

## SetDescendantIsEditorOnly

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 415 · function

```
int32 SetDescendantIsEditorOnly(USceneComponent const * SceneComponentObject)
```

AST · строки 415–457

```
417 Если (!ensure(SceneComponentObject != nullptr))
419   Возвращает 0
422 Объявляет — TArray<USceneComponent*> AttachedChildren = SceneComponentObject->GetAttachChildren();
426 Объявляет — USCS_Node* SCSNode = ComponentUtils::FindCorrespondingSCSNode(SceneComponentObject);
427 Если (SCSNode != nullptr)
430   Перебор — for (USCS_Node* SCSChild : SCSNode->GetChildNodes())
432     Объявляет — USceneComponent* ChildSceneComponent = Cast<USceneComponent>(SCSChild->ComponentTemplate);
433     Если (ChildSceneComponent != nullptr)
435       Вызывает AttachedChildren.Add(ChildSceneComponent)
440 Объявляет — int32 NumDescendantsChanged = 0;
442 Перебор — for (USceneComponent* ChildSceneComponent : AttachedChildren)
444   Если (ChildSceneComponent != nullptr)
446     Если (!ChildSceneComponent->bIsEditorOnly)
448       Вызывает ChildSceneComponent->Modify()
449       Записывает в ChildSceneComponent->bIsEditorOnly значение true
450       Операция — ++NumDescendantsChanged
452     Обновляет NumDescendantsChanged операцией += с SetDescendantIsEditorOnly(ChildSceneComponent)
456 Возвращает NumDescendantsChanged
```

<a id="sym-1322107"></a>

## UpdateAttachedIsEditorOnly

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 466 · function

```
void UpdateAttachedIsEditorOnly(USceneComponent * ComponentThatChanged)
```

AST · строки 466–483

```
468 Объявляет — const int32 NumComponentsChanged = SetDescendantIsEditorOnly(ComponentThatChanged);
471 Если (NumComponentsChanged > 0 && !ComponentThatChanged->HasAllFlags(RF_ArchetypeObject))
473   Объявляет — FText NotificationText = LOCTEXT("IsEditorOnlyAlteredSingularNotification", "Caused 1 component to also change its IsEditorOnly behaviour");
474   Если (NumComponentsChanged > 1)
476     Записывает в NotificationText значение FText::Format(LOCTEXT("IsEditorOnlyAlteredPluralNotification", "Caused {0} other components to also change their IsEditorOnly behaviour"), FText::AsNumber(NumComponentsChanged))
478   Объявляет — FNotificationInfo Info(NotificationText);
479   Записывает в Info.bFireAndForget значение true
480   Записывает в Info.bUseThrobber значение true
481   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1322108"></a>

## SceneComponentNeedsLoadForTarget

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 485 · function

```
bool SceneComponentNeedsLoadForTarget(USceneComponent const * SceneComponentObject,const ITargetPlatform * TargetPlatform,USceneComponent const * ParentThatWillBeCulled=nullptr)
```

AST · строки 485–518

```
487 Если (UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(TargetPlatform->IniPlatformName()))
490   Объявляет — int32 CVarCullBasedOnDetailLevel;
491   Если (DeviceProfile->GetConsolidatedCVarValue(TEXT("r.CookOutUnusedDetailModeComponents"), CVarCullBasedOnDetailLevel) && CVarCullBasedOnDetailLevel == 1)
493     Объявляет — int32 CVarDetailMode;
494     Если (DeviceProfile->GetConsolidatedCVarValue(TEXT("r.DetailMode"), CVarDetailMode))
499       Объявляет — const bool bKeep = (int32)SceneComponentObject->DetailMode <= CVarDetailMode;
500       Вызывает UE_CLOGFMT(bKeep && ParentThatWillBeCulled, LogSceneComponent, Display, "SceneComponent {ChildComponent} will not be culled because its detail mode {DetailMode} is less than the maximum detail mode for the target platform {PlatformMaxDetailMode}, " "but its parent {ParentComponent} will be culled. Make sure that attached components have a detail mode equal or lower to their parent.", FSoftObjectPath(SceneComponentObject), SceneComponentObject->DetailMode, CVarDetailMode, FSoftObjectPath(ParentThatWillBeCulled))
504       Если (!bKeep)
506         Возвращает false
512 Объявляет — const bool bKeep = TargetPlatform->AllowsEditorObjects() || !SceneComponentObject->IsEditorOnly();
513 Вызывает UE_CLOGFMT(bKeep && ParentThatWillBeCulled, LogSceneComponent, Display, "SceneComponent {ChildComponent} will not be culled because it is not marked editor-only, but its parent {ParentComponent} will be culled." "Make sure that all attached children of editor-only components are also editor-only.", FSoftObjectPath(SceneComponentObject), FSoftObjectPath(ParentThatWillBeCulled))
517 Возвращает bKeep
```

<a id="sym-1322109"></a>

## CheckDescendantsAreAlsoCulledForTarget

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 521 · function

```
int32 CheckDescendantsAreAlsoCulledForTarget(USceneComponent const * SceneComponentObject,const ITargetPlatform * TargetPlatform)
```

AST · строки 521–550

```
523 Если (!ensure(SceneComponentObject != nullptr))
525   Возвращает 0
528 Объявляет — const TArray<USceneComponent*>& AttachedChildren = SceneComponentObject->GetAttachChildren();
529 Объявляет — int32 NumNotCulled = 0;
530 Перебор — for (USceneComponent* ChildSceneComponent : AttachedChildren)
532   Если (!ChildSceneComponent)
534     Переходит к следующей итерации — continue;
537   Вызывает UE_LOGFMT(LogSceneComponent, Verbose, "Checking attached component {ChildComponent} for culling", FSoftObjectPath(ChildSceneComponent))
538   Если (SceneComponentNeedsLoadForTarget(ChildSceneComponent, TargetPlatform, /* ParentThatWillBeCulled */ SceneComponentObject))
540     Вызывает UE_LOGFMT(LogSceneComponent, Verbose, "Scene component {ChildComponent} will not be culled", FSoftObjectPath(ChildSceneComponent))
541     Операция — NumNotCulled++
543   Иначе
545     Вызывает UE_LOGFMT(LogSceneComponent, Verbose, "Scene component {ChildComponent} will be culled", FSoftObjectPath(ChildSceneComponent))
549 Возвращает NumNotCulled
```

<a id="sym-1322110"></a>

## USceneComponent::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 552 · function

```
bool USceneComponent::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 552–572

```
554 Если (!SceneComponentNeedsLoadForTarget(this, TargetPlatform))
556   Вызывает UE_LOGFMT(LogSceneComponent, Log, "Scene component {ParentComponent} will be culled for target, checking children", FSoftObjectPath(this))
558   Объявляет — int32 DescendantsNotCulled = CheckDescendantsAreAlsoCulledForTarget(this, TargetPlatform);
561   Если (DescendantsNotCulled != 0)
563     Вызывает UE_LOGFMT(LogSceneComponent, Warning, "Component {ParentComponent} not removed from client data because {NumNotCulled} descendants could not be removed. See prior warnings for details.", FSoftObjectPath(this), DescendantsNotCulled)
565     Возвращает true
568   Возвращает false
571 Возвращает true
```

<a id="sym-1322111"></a>

## USceneComponent::IsDataValid

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 603 · function

```
EDataValidationResult USceneComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 603–659

```
605 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
606 Если (GValidateSceneComponentAttachmentEditorOnlySettings && IsEditorOnly())
608   Перебор — for (USceneComponent* ChildSceneComponent : GetAttachChildren())
610     Если ( ChildSceneComponent && !ChildSceneComponent->IsEditorOnly() && !(ChildSceneComponent->GetOwner() && ChildSceneComponent->GetOwner()->IsEditorOnly()))
614       Вызывает Context.AddError(FText::Format(LOCTEXT("SceneComponent_AttachmentEditorOnlyMismatch", "Component {0} is editor-only but it has an attached child {1} that is not"), FText::FromString(GetPathName()), FText::FromString(ChildSceneComponent->GetPathName()) ))
619       Записывает в Result значение EDataValidationResult::Invalid
624 Если ( DetailMode != EDetailMode::DM_Low && (GValidateSceneComponentAttachmentDetailLevel_Low || GValidateSceneComponentAttachmentDetailLevel_Medium || GValidateSceneComponentAttachmentDetailLevel_High))
627   Объявляет — const AActor* const Owner = GetOwner();
628   Объявляет — const USceneComponent* const RootComponent = Owner ? Owner->GetRootComponent() : nullptr;
629   Объявляет — const bool bActorStrippedAtLow = RootComponent && RootComponent->DetailMode > EDetailMode::DM_Low;
630   Объявляет — const bool bActorStrippedAtMedium = RootComponent && RootComponent->DetailMode > EDetailMode::DM_Medium;
631   Объявляет — const bool bActorStrippedAtHigh = RootComponent && RootComponent->DetailMode > EDetailMode::DM_High;
632   Перебор — for (USceneComponent* ChildSceneComponent : GetAttachChildren())
634     Если (!ChildSceneComponent || ChildSceneComponent->IsEditorOnly())
636       Переходит к следующей итерации — continue;
639     Объявляет — const bool bBrokenAtLow = !bActorStrippedAtLow && DetailMode > EDetailMode::DM_Low && ChildSceneComponent->DetailMode <= EDetailMode::DM_Low;
640     Объявляет — const bool bBrokenAtMedium = !bActorStrippedAtMedium && DetailMode > EDetailMode::DM_Medium && ChildSceneComponent->DetailMode <= EDetailMode::DM_Medium;
641     Объявляет — const bool bBrokenAtHigh = !bActorStrippedAtHigh && DetailMode > EDetailMode::DM_High && ChildSceneComponent->DetailMode <= EDetailMode::DM_High;
642     Если ((GValidateSceneComponentAttachmentDetailLevel_Low && bBrokenAtLow) || (GValidateSceneComponentAttachmentDetailLevel_Medium && bBrokenAtMedium) || (GValidateSceneComponentAttachmentDetailLevel_High && bBrokenAtHigh))
647       Вызывает Context.AddError(FText::Format(LOCTEXT("SceneComponent_AttachmentDetailLevelMismatch", "Component {0} of detail level {1} cannot be removed because it has an attached child {2} of detail level {3}"), FText::FromString(GetPathName()), UEnum::GetDisplayValueAsText(DetailMode), FText::FromString(ChildSceneComponent->GetPathName()), UEnum::GetDisplayValueAsText(ChildSceneComponent->DetailMode) ))
654       Записывает в Result значение EDataValidationResult::Invalid
658 Возвращает CombineDataValidationResults(Result, Super::IsDataValid(Context))
```

<a id="sym-1322112"></a>

## USceneComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 661 · function

```
void USceneComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 661–705

```
663 Объявляет — const static FName LocationName("RelativeLocation");
664 Объявляет — const static FName RotationName("RelativeRotation");
665 Объявляет — const static FName ScaleName("RelativeScale3D");
667 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : FName();
668 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : FName();
671 Если (PropertyName == SceneComponentStatics::MobilityName)
673   Вызывает UpdateAttachedMobility(this)
675 Иначе
675   Если (bIsEditorOnly && PropertyName == GET_MEMBER_NAME_CHECKED(UActorComponent, bIsEditorOnly))
677     Вызывает UpdateAttachedIsEditorOnly(this)
679   Иначе
679     Если (PropertyName == USceneComponent::GetVisiblePropertyName())
681       Вызывает OnVisibilityChanged()
683     Иначе
683       Если (PropertyName == GET_MEMBER_NAME_CHECKED(USceneComponent, bHiddenInGame))
685         Вызывает OnHiddenInGameChanged()
689 Объявляет — TGuardValue<bool> MobilityNotificationGuard(GNotifyAboutMobilityUpdate, (IsTemplate() ? false : GNotifyAboutMobilityUpdate));
691 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
693 Объявляет — const bool bLocationChanged = (PropertyName == LocationName || MemberPropertyName == LocationName);
694 Если (bLocationChanged || (PropertyName == RotationName || MemberPropertyName == RotationName) || (PropertyName == ScaleName || MemberPropertyName == ScaleName))
696   Вызывает TransformUpdated.Broadcast(this, EUpdateTransformFlags::None, ETeleportType::ResetPhysics)
698   Вызывает FNavigationSystem::UpdateComponentData(*this)
700   Если (!GIsDemoMode)
702     Вызывает InvalidateLightingCacheDetailed(true, bLocationChanged)
```

<a id="sym-1322113"></a>

## USceneComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 707 · function

```
void USceneComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 707–723

```
710 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == SceneComponentStatics::MobilityName)
712   Вызывает UpdateAttachedMobility(this)
714 Если (bIsEditorOnly && PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UActorComponent, bIsEditorOnly))
716   Вызывает UpdateAttachedIsEditorOnly(this)
720 Объявляет — TGuardValue<bool> MobilityNotificationGuard(GNotifyAboutMobilityUpdate, (IsTemplate() ? false : GNotifyAboutMobilityUpdate));
722 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1322114"></a>

## USceneComponent::CalcNewComponentToWorld_GeneralCase

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 727 · function

```
FTransform USceneComponent::CalcNewComponentToWorld_GeneralCase(const FTransform & NewRelativeTransform,const USceneComponent * Parent,FName SocketName) const
```

AST · строки 727–754

```
729 Если (Parent != nullptr)
731   Объявляет — const FTransform ParentToWorld = Parent->GetSocketTransform(SocketName);
732   Объявляет — FTransform NewCompToWorld = NewRelativeTransform * ParentToWorld;
733   Если (IsUsingAbsoluteLocation())
735     Вызывает NewCompToWorld.CopyTranslation(NewRelativeTransform)
738   Если (IsUsingAbsoluteRotation())
740     Вызывает NewCompToWorld.CopyRotation(NewRelativeTransform)
743   Если (IsUsingAbsoluteScale())
745     Вызывает NewCompToWorld.CopyScale3D(NewRelativeTransform)
748   Возвращает NewCompToWorld
750 Иначе
752   Возвращает NewRelativeTransform
```

<a id="sym-1322115"></a>

## USceneComponent::OnUpdateTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 756 · function

```
void USceneComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 756–758

```
757 Пустое тело функции.
```

<a id="sym-1322116"></a>

## USceneComponent::UpdateComponentToWorldWithParent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 760 · function

```
void USceneComponent::UpdateComponentToWorldWithParent(USceneComponent * Parent,FName SocketName,EUpdateTransformFlags UpdateTransformFlags,const FQuat & RelativeRotationQuat,ETeleportType Teleport)
```

AST · строки 760–827

```
762 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateComponentToWorld)
763 Объявляет — FScopeCycleCounterUObject ComponentScope(this);
765 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
766   Если (RelativeRotationQuat.ContainsNaN())
768     Вызывает logOrEnsureNanError(TEXT("USceneComponent:UpdateComponentToWorldWithParent found NaN in parameter RelativeRotationQuat: %s"), *RelativeRotationQuat.ToString())
773 Если (Parent && !Parent->bComponentToWorldUpdated)
776   Вызывает Parent->UpdateComponentToWorld()
779   Если (bComponentToWorldUpdated)
781     Завершает вызов без значения
785 Записывает в bComponentToWorldUpdated значение true
787 Объявляет — FTransform NewTransform(NoInit);
792 Объявляет — const FTransform RelativeTransform(RelativeRotationQuat, GetRelativeLocation(), GetRelativeScale3D());
793 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
794   Если (!RelativeTransform.IsValid())
796     Вызывает logOrEnsureNanError(TEXT("USceneComponent:UpdateComponentToWorldWithParent found NaN/INF in new RelativeTransform: %s"), *RelativeTransform.ToString())
799 Записывает в NewTransform значение CalcNewComponentToWorld(RelativeTransform, Parent, SocketName)
802 Ветка препроцессора — #if DO_CHECK
803   Вызывает ensure(NewTransform.IsValid())
807 Объявляет — bool bHasChanged;
810 Записывает в bHasChanged значение !GetComponentTransform().Equals(NewTransform, UE_SMALL_NUMBER)
815 Если (bHasChanged || Teleport != ETeleportType::None)
819   Записывает в ComponentToWorld значение NewTransform
820   Вызывает PropagateTransformUpdate(true, UpdateTransformFlags, Teleport)
822 Иначе
825   Вызывает PropagateTransformUpdate(false)
```

<a id="sym-1322117"></a>

## USceneComponent::AttachToParent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 829 · function

```
void USceneComponent::AttachToParent()
```

AST · строки 829–850

```
834 Если (GetAttachParent())
836   Ветка препроцессора — #if DO_ENSURE
837     Вызывает ensureMsgf(!SceneComponentCVars::bCheckGarbageAttachments || IsValid(GetAttachParent()), TEXT("Trying to attach a scene component to a parent which is garbage"))
839   Если (AttachToComponent(GetAttachParent(), FAttachmentTransformRules::KeepRelativeTransform, GetAttachSocketName()) == false)
842     Вызывает SetAttachParent(nullptr)
843     Вызывает SetAttachSocketName(NAME_None)
844     Вызывает SetShouldBeAttached(false)
845     Вызывает SetShouldSnapLocationWhenAttached(false)
846     Вызывает SetShouldSnapRotationWhenAttached(false)
847     Вызывает SetShouldSnapScaleWhenAttached(false)
```

<a id="sym-1322118"></a>

## USceneComponent::OnPreRegister

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 852 · function

```
void USceneComponent::OnPreRegister()
```

AST с фрагментами · строки 852–857

```
854 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USceneComponent::OnPreRegister)
855 Вызывает AttachToParent()
856 Вызывает Super::OnPreRegister()
```

<a id="sym-1322119"></a>

## USceneComponent::OnRegister

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 859 · function

```
void USceneComponent::OnRegister()
```

AST с фрагментами · строки 859–886

```
861 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USceneComponent::OnRegister)
863 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
865   Если (!FUObjectMigrationContext::GetCurrentMigrationContext())
867     Вызывает AttachToParent()
869   Ветка препроцессора — #else
870     Вызывает AttachToParent()
874 Объявляет — const UWorld* const World = GetWorld();
875 Если (World)
877   Объявляет — const ULevel* const CachedLevel = GetComponentLevel();
878   Записывает в CachedLevelCollection значение CachedLevel ? CachedLevel->GetCachedLevelCollection() : nullptr
881 Вызывает Super::OnRegister()
883 Ветка препроцессора — #if WITH_EDITORONLY_DATA
884   Вызывает CreateSpriteComponent()
```

<a id="sym-1322120"></a>

## USceneComponent::CreateSpriteComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 889 · function

```
void USceneComponent::CreateSpriteComponent(UTexture2D * SpriteTexture)
```

Передаёт управление CreateSpriteComponent с аргументами SpriteTexture, true. Сам вызов записан как отдельная инструкция.

AST · строки 889–892

```
891 Вызывает CreateSpriteComponent(SpriteTexture, true)
```

<a id="sym-1322121"></a>

## USceneComponent::CreateSpriteComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 894 · function

```
void USceneComponent::CreateSpriteComponent(class UTexture2D * SpriteTexture,bool bRegister)
```

AST · строки 894–924

```
896 Если (bVisualizeComponent && SpriteComponent == nullptr && GetOwner() && !GetWorld()->IsGameWorld())
900   Объявляет — FCookLoadScope EditorOnlyLoadScope(ECookLoadType::EditorOnly);
901   Объявляет — const EObjectFlags TransactionalFlag = GetFlags() & RF_Transactional;
902   Записывает в SpriteComponent значение NewObject<UBillboardComponent>(GetOwner(), NAME_None, TransactionalFlag | RF_Transient | RF_TextExportTransient)
903   Записывает в SpriteComponent->Sprite значение SpriteTexture ? SpriteTexture : LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorResources/EmptyActor.EmptyActor"))
906   Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
907   Записывает в SpriteComponent->Mobility значение EComponentMobility::Movable
908   Записывает в SpriteComponent->AlwaysLoadOnClient значение false
909   Вызывает SpriteComponent->SetIsVisualizationComponent(true)
910   Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Misc")
911   Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Misc", "Misc")
912   Записывает в SpriteComponent->CreationMethod значение CreationMethod
913   Записывает в SpriteComponent->bIsScreenSizeScaled значение true
914   Записывает в SpriteComponent->bUseInEditorScaling значение true
915   Записывает в SpriteComponent->OpacityMaskRefVal значение .3f
917   Вызывает SpriteComponent->SetupAttachment(this)
919   Если (bRegister)
921     Вызывает SpriteComponent->RegisterComponent()
```

<a id="sym-1322122"></a>

## USceneComponent::OnUnregister

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 927 · function

```
void USceneComponent::OnUnregister()
```

AST · строки 927–936

```
929 Записывает в CachedLevelCollection значение nullptr
931 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
932   Записывает в TransformHandle значение {}
935 Вызывает Super::OnUnregister()
```

<a id="sym-1322123"></a>

## USceneComponent::EndPlay

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 938 · function

```
void USceneComponent::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 938–966

```
940 Вызывает Super::EndPlay(Reason)
942 Если (Reason == EEndPlayReason::RemovedFromWorld && !HasBeenInitialized())
946   Объявляет — UObject* Outermost = GetOutermostObject();
947   Если (AttachParent && AttachParent->GetOutermostObject() != Outermost)
949     Вызывает DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
952   Объявляет — TInlineComponentArray<USceneComponent*> ChildrenToDetach;
953   Цикл — for (int32 i = 0; i < AttachChildren.Num(); ++i)
955     Если (USceneComponent* AttachChild = AttachChildren[i].Get(); AttachChild && AttachChild->GetOutermostObject() != Outermost)
957       Вызывает ChildrenToDetach.Add(AttachChild)
961   Перебор — for (USceneComponent* Child : ChildrenToDetach)
963     Вызывает Child->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1322124"></a>

## USceneComponent::PropagateTransformUpdate

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 968 · function

```
void USceneComponent::PropagateTransformUpdate(bool bTransformChanged,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 968–1075

```
971 Если (IsDeferringMovementUpdates())
973   Объявляет — FScopedMovementUpdate* CurrentUpdate = GetCurrentScopedMovement();
975   Если (CurrentUpdate && Teleport != ETeleportType::None)
978     Вызывает CurrentUpdate->SetHasTeleported(Teleport)
982   Завершает вызов без значения
984 Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
985 Вызывает FPlatformMisc::Prefetch(AttachedChildren.GetData())
986 Если (bTransformChanged)
988   Вызывает TRACE_OBJECT_TRANSFORM(this, GetComponentToWorld(), Teleport)
994   Вызывает UpdateBounds()
998   Если (bRegistered)
1001     Если (bWantsOnUpdateTransform)
1004       Вызывает OnUpdateTransform(UpdateTransformFlags, Teleport)
1006     Вызывает TransformUpdated.Broadcast(this, UpdateTransformFlags, Teleport)
1009     Вызывает MarkRenderTransformDirty()
1011     Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
1012       Объявляет — FTransformDynamicState Ds;
1013       Вызывает Ds.SetLocalTransform(ComponentToWorld)
1014       Вызывает TransformHandle.Update(Ds)
1022   Если (AttachedChildren.Num() > 0)
1024     Объявляет — EUpdateTransformFlags ChildrenFlagNoPhysics = ~EUpdateTransformFlags::SkipPhysicsUpdate & UpdateTransformFlags;
1025     Вызывает UpdateChildTransforms(ChildrenFlagNoPhysics, Teleport)
1029   Ветка препроцессора — #if WITH_EDITOR
1031     Если (!IsTemplate())
1033       Вызывает GEngine->BroadcastOnComponentTransformChanged(this, Teleport)
1038   Если (bNavigationRelevant && bRegistered)
1040     Вызывает UpdateNavigationData()
1043 Иначе
1049   Вызывает UpdateBounds()
1055   Если (AttachedChildren.Num() > 0)
1057     Вызывает UpdateChildTransforms()
1062   Если (bRegistered)
1066     Вызывает MarkRenderTransformDirty()
1068     Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
1069       Объявляет — FTransformDynamicState Ds;
1070       Вызывает Ds.SetLocalTransform(ComponentToWorld)
1071       Вызывает TransformHandle.Update(Ds)
```

<a id="sym-1322125"></a>

## USceneComponent::IsDeferringMovementUpdates

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1077 · function

```
bool USceneComponent::IsDeferringMovementUpdates(const FScopedMovementUpdate & ScopedUpdate) const
```

Возвращает результат ScopedUpdate.IsDeferringUpdates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает ScopedUpdate.IsDeferringUpdates()
```

<a id="sym-1322126"></a>

## USceneComponent::HasGroupedMovementUpdate

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1082 · function

```
bool USceneComponent::HasGroupedMovementUpdate(const FScopedMovementUpdate & ScopedUpdate) const
```

Возвращает результат ScopedUpdate.IsGroupUpdate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1082–1085

```
1084 Возвращает ScopedUpdate.IsGroupUpdate()
```

<a id="sym-1322127"></a>

## USceneComponent::UpdateOverlaps

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1087 · function

```
bool USceneComponent::UpdateOverlaps(const TOverlapArrayView * PendingOverlaps,bool bDoNotifies,const TOverlapArrayView * OverlapsAtEndLocation)
```

AST с фрагментами · строки 1087–1100

```
1089 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USceneComponent::UpdateOverlaps)
1090 Если (IsDeferringMovementUpdates())
1092   Вызывает GetCurrentScopedMovement()->ForceOverlapUpdate()
1094 Иначе
1094   Если (!ShouldSkipUpdateOverlaps())
1096     Записывает в bSkipUpdateOverlaps значение UpdateOverlapsImpl(PendingOverlaps, bDoNotifies, OverlapsAtEndLocation)
1099 Возвращает bSkipUpdateOverlaps
```

<a id="sym-1322128"></a>

## GetOverlapsAtEnd

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1102 · function

```
TOptional<TOverlapArrayView> GetOverlapsAtEnd(UPrimitiveComponent & PrimComponent,TInlineOverlapInfoArray & OutEndOverlaps,const FDeferredComponentMoveData & GroupedMoveData)
```

AST · строки 1102–1167

```
1107 Объявляет — const bool bTransformChanged = GroupedMoveData.bHasTransformMovedForGroupUpdate;
1109 Объявляет — TOptional<TOverlapArrayView> Result;
1110 Выбор ветви — switch (GroupedMoveData.OverlapState)
1112   Ветка FScopedMovementUpdate::EOverlapState::eUseParent
1115     Если (bTransformChanged && PrimComponent.AreSymmetricRotations(GroupedMoveData.InitialTransform.GetRotation(), PrimComponent.GetComponentQuat(), PrimComponent.GetComponentScale()))
1117       Если (PrimComponent.ConvertRotationOverlapsToCurrentOverlaps(OutEndOverlaps, PrimComponent.GetOverlapInfos()))
1119         Записывает в Result значение OutEndOverlaps
1122     Иначе
1125       Записывает в Result значение PrimComponent.GetOverlapInfos()
1127     Выходит из ближайшего цикла или switch — break;
1129   Ветка FScopedMovementUpdate::EOverlapState::eUnknown
1130   Ветка FScopedMovementUpdate::EOverlapState::eForceUpdate
1132     Выходит из ближайшего цикла или switch — break;
1134   Ветка FScopedMovementUpdate::EOverlapState::eIncludesOverlaps
1136     Если (GroupedMoveData.FinalOverlapCandidatesIndex == INDEX_NONE)
1139       Записывает в Result значение OutEndOverlaps
1141     Иначе
1144       Объявляет — const bool bMatchingScale = FTransform::AreScale3DsEqual(GroupedMoveData.InitialTransform, PrimComponent.GetComponentTransform());
1145       Если (bMatchingScale)
1147         Объявляет — const bool bHasEndOverlaps = PrimComponent.ConvertSweptOverlapsToCurrentOverlaps( OutEndOverlaps, GroupedMoveData.PendingOverlaps, GroupedMoveData.FinalOverlapCandidatesIndex, PrimComponent.GetComponentLocation(), PrimComponent.GetComponentQuat());
1151         Если (bHasEndOverlaps)
1153           Записывает в Result значение OutEndOverlaps
1157     Выходит из ближайшего цикла или switch — break;
1159   Ветка default
1161     Вызывает checkf(false, TEXT("Unknown FScopedMovementUpdate::EOverlapState value"))
1162     Выходит из ближайшего цикла или switch — break;
1166 Возвращает Result
```

<a id="sym-1322129"></a>

## USceneComponent::ProcessDeferredMovementGroup

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1169 · function

```
void USceneComponent::ProcessDeferredMovementGroup(const FDeferredComponentMoveData & GroupedMoveData)
```

AST · строки 1169–1229

```
1171 Вызывает ensure(IsGroupedComponentMovementEnabled())
1174 Если (!bHasGroupedMoveThisFrame)
1176   Вызывает ensureMsgf(false, TEXT("Attempting to move a deferred group when none have been applied"))
1177   Завершает вызов без значения
1181 Если (GroupedMoveData.bHasTransformMovedForGroupUpdate)
1184   Вызывает PropagateTransformUpdate(true, EUpdateTransformFlags::None, GroupedMoveData.TeleportType)
1187 Если (GroupedMoveData.bHasTransformMovedForGroupUpdate || GroupedMoveData.bHasMoved)
1189   Если (UPrimitiveComponent* PrimitiveThis = Cast<UPrimitiveComponent>(this))
1192     Объявляет — TInlineOverlapInfoArray EndOverlaps;
1193     Объявляет — const TOverlapArrayView PendingOverlaps(GroupedMoveData.PendingOverlaps);
1194     Объявляет — const TOptional<TOverlapArrayView> EndOverlapsOptional = GetOverlapsAtEnd(*PrimitiveThis, EndOverlaps, GroupedMoveData);
1195     Вызывает UpdateOverlaps(&PendingOverlaps, true, EndOverlapsOptional.IsSet() ? &(EndOverlapsOptional.GetValue()) : nullptr)
1197   Иначе
1199     Вызывает UpdateOverlaps(nullptr, true, nullptr)
1204 Если (GroupedMoveData.BlockingHits.Num() > 0)
1206   Если (AActor* const Owner = GetOwner())
1209     Объявляет — UPrimitiveComponent* PrimitiveThis = CastChecked<UPrimitiveComponent>(this);
1210     Перебор — for (const FHitResult& Hit : GroupedMoveData.BlockingHits)
1213       Если (!IsValid(PrimitiveThis))
1215         Выходит из ближайшего цикла или switch — break;
1219       Если (PrimitiveThis->GetCollisionResponseToComponent(Hit.GetComponent()) == ECR_Block)
1221         Вызывает PrimitiveThis->DispatchBlockingHit(*Owner, Hit)
1228 Записывает в bHasGroupedMoveThisFrame значение false
```

<a id="sym-1322130"></a>

## USceneComponent::IsGroupedComponentMovementEnabled

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1231 · function

```
bool USceneComponent::IsGroupedComponentMovementEnabled()
```

AST · строки 1231–1234

```
1233 Возвращает SceneComponentCVars::bEnableGroupedComponentMovement
```

<a id="sym-1322131"></a>

## USceneComponent::BeginScopedMovementUpdate

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1236 · function

```
void USceneComponent::BeginScopedMovementUpdate(FScopedMovementUpdate & ScopedUpdate)
```

AST · строки 1236–1250

```
1238 Вызывает checkSlow(IsInGameThread())
1239 Вызывает checkSlow(IsDeferringMovementUpdates(ScopedUpdate) || HasGroupedMovementUpdate(ScopedUpdate))
1242 Если (ScopedUpdate.bIsGroupDeferedUpdate && IsGroupedComponentMovementEnabled())
1246   Записывает в bHasGroupedMoveThisFrame значение true
1249 Вызывает ScopedMovementStack.Push(&ScopedUpdate)
```

<a id="sym-1322132"></a>

## USceneComponent::EndScopedMovementUpdate

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1252 · function

```
void USceneComponent::EndScopedMovementUpdate(class FScopedMovementUpdate & CompletedScope)
```

AST · строки 1252–1348

```
1254 Вызывает SCOPE_CYCLE_COUNTER(STAT_EndScopedMovementUpdate)
1255 Вызывает checkSlow(IsInGameThread())
1258 Если (ScopedMovementStack.Num() == 0)
1260   Завершает вызов без значения
1264 Объявляет — FScopedMovementUpdate* CurrentScopedUpdate = ScopedMovementStack.Pop(EAllowShrinking::No);
1265 Вызывает checkSlow(CurrentScopedUpdate == &CompletedScope)
1267 Вызывает checkSlow(CurrentScopedUpdate->IsDeferringUpdates())
1268 Если (ScopedMovementStack.Num() == 0)
1271   Объявляет — const bool bTransformChanged = CurrentScopedUpdate->IsTransformDirty();
1275   Если (CurrentScopedUpdate->bIsGroupDeferedUpdate && IsGroupedComponentMovementEnabled())
1277     Вызывает ensure(bHasGroupedMoveThisFrame == true)
1281     Объявляет — UWorld* World = GetWorld();
1282     Вызывает check(World)
1284     Вызывает World->PushComponentGroupMove(CurrentScopedUpdate)
1286   Иначе
1288     Если (bTransformChanged)
1293       Вызывает PropagateTransformUpdate(true, EUpdateTransformFlags::None, CurrentScopedUpdate->TeleportType)
1298     Если (bTransformChanged || CurrentScopedUpdate->bHasMoved)
1300       Объявляет — UPrimitiveComponent* PrimitiveThis = Cast<UPrimitiveComponent>(this);
1301       Если (PrimitiveThis)
1304         Объявляет — TInlineOverlapInfoArray EndOverlaps;
1305         Объявляет — const TOverlapArrayView PendingOverlaps(CurrentScopedUpdate->GetPendingOverlaps());
1306         Объявляет — const TOptional<TOverlapArrayView> EndOverlapsOptional = CurrentScopedUpdate->GetOverlapsAtEnd(*PrimitiveThis, EndOverlaps, bTransformChanged);
1307         Вызывает UpdateOverlaps(&PendingOverlaps, true, EndOverlapsOptional.IsSet() ? &(EndOverlapsOptional.GetValue()) : nullptr)
1309       Иначе
1311         Вызывает UpdateOverlaps(nullptr, true, nullptr)
1316     Если (CurrentScopedUpdate->BlockingHits.Num() > 0)
1318       Объявляет — AActor* const Owner = GetOwner();
1319       Если (Owner)
1322         Объявляет — UPrimitiveComponent* PrimitiveThis = CastChecked<UPrimitiveComponent>(this);
1323         Перебор — for (const FHitResult& Hit : CurrentScopedUpdate->BlockingHits)
1326           Если (!IsValid(PrimitiveThis))
1328             Выходит из ближайшего цикла или switch — break;
1332           Если (PrimitiveThis->GetCollisionResponseToComponent(Hit.GetComponent()) == ECR_Block)
1334             Вызывает PrimitiveThis->DispatchBlockingHit(*Owner, Hit)
1341 Иначе
1344   Объявляет — FScopedMovementUpdate* OuterScopedUpdate = ScopedMovementStack.Last();
1345   Вызывает OuterScopedUpdate->OnInnerScopeComplete(*CurrentScopedUpdate)
```

<a id="sym-1322133"></a>

## USceneComponent::DestroyComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1351 · function

```
void USceneComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 1351–1469

```
1353 Если (bPromoteChildren)
1355   Объявляет — AActor* Owner = GetOwner();
1356   Если (Owner != nullptr)
1358     Вызывает Owner->Modify()
1359     Объявляет — USceneComponent* ChildToPromote = nullptr;
1361     Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
1363     Если (this == Owner->GetRootComponent())
1367       Объявляет — USceneComponent* const * FindResult = AttachedChildren.FindByPredicate([Owner](USceneComponent* Child){ return Child != nullptr && !Child->IsEditorOnly() && Child->GetOwner() == Owner; });
1370       Объявляет — const bool bIsNativeOwnerClass = Owner->GetClass()->IsNative();
1372       Если (FindResult != nullptr)
1374         Записывает в ChildToPromote значение *FindResult
1378       Иначе
1378         Если (!bIsNativeOwnerClass)
1382           Вызывает Rename(nullptr, GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors)
1385           Объявляет — USceneComponent* NewRootComponent = NewObject<USceneComponent>(Owner, USceneComponent::GetDefaultSceneRootVariableName(), RF_Transactional);
1386           Записывает в NewRootComponent->Mobility значение Mobility
1387           Вызывает NewRootComponent->SetWorldLocationAndRotation(GetComponentLocation(), GetComponentRotation())
1388           Ветка препроцессора — #if WITH_EDITORONLY_DATA
1389             Записывает в NewRootComponent->bVisualizeComponent значение true
1391           Вызывает Owner->AddInstanceComponent(NewRootComponent)
1392           Вызывает NewRootComponent->RegisterComponent()
1395           Записывает в ChildToPromote значение NewRootComponent
1398       Вызывает Owner->Modify()
1401       Вызывает Owner->SetRootComponent(ChildToPromote)
1403     Иначе
1406       Объявляет — USceneComponent* CachedAttachParent = GetAttachParent();
1407       Если (ensureMsgf(CachedAttachParent != nullptr, TEXT("Deleting a non-root scene component with no AttachParent: %s"), *GetFullName()))
1410         Объявляет — const TArray<USceneComponent*>& AttachSiblings = CachedAttachParent->GetAttachChildren();
1411         Объявляет — int32 Index = AttachSiblings.Find(this);
1412         Вызывает check(Index != INDEX_NONE)
1415         Вызывает DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1418         Если (AttachedChildren.Num() > 0)
1421           Объявляет — USceneComponent* const * FindResult = AttachedChildren.FindByPredicate([Owner](USceneComponent* Child) { return Child != nullptr && !Child->IsEditorOnly(); });
1424           Если (FindResult != nullptr)
1426             Записывает в ChildToPromote значение *FindResult
1428           Иначе
1431             Если (ensureMsgf(AttachedChildren[0] != nullptr, TEXT("Deleting a non-root scene component with no promotable AttachChildren: %s"), *GetFullName()))
1433               Записывает в ChildToPromote значение AttachedChildren[0]
1438         Если (ChildToPromote != nullptr)
1441           Вызывает ChildToPromote->AttachToComponent(CachedAttachParent, FAttachmentTransformRules::KeepWorldTransform)
1442           Вызывает CachedAttachParent->AttachChildren.Remove(ChildToPromote)
1444           Записывает в Index значение FMath::Clamp<int32>(Index, 0, AttachSiblings.Num())
1445           Вызывает CachedAttachParent->AttachChildren.Insert(ChildToPromote, Index)
1447           Вызывает CachedAttachParent->ModifiedAttachChildren()
1453     Объявляет — TArray<USceneComponent*> AttachChildrenLocalCopy(AttachedChildren);
1454     Перебор — for (USceneComponent* Child : AttachChildrenLocalCopy)
1456       Если (ensure(Child))
1459         Вызывает Child->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1460         Если (Child != ChildToPromote)
1462           Вызывает Child->AttachToComponent(ChildToPromote, FAttachmentTransformRules::KeepWorldTransform)
1468 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-1322134"></a>

## USceneComponent::DestroyComponent::__anon5309ed4e0102

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1368 · function

```
USceneComponent::DestroyComponent::__anon5309ed4e0102(USceneComponent* Child)
```

Лямбда AST · строки 1368–1368

```
1368 Захват лямбды — [Owner]
1368 Возвращает Child != nullptr && !Child->IsEditorOnly() && Child->GetOwner() == Owner
```

<a id="sym-1322135"></a>

## USceneComponent::DestroyComponent::__anon5309ed4e0202

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1422 · function

```
USceneComponent::DestroyComponent::__anon5309ed4e0202(USceneComponent* Child)
```

Лямбда AST · строки 1422–1422

```
1422 Захват лямбды — [Owner]
1422 Возвращает Child != nullptr && !Child->IsEditorOnly()
```

<a id="sym-1322136"></a>

## USceneComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1471 · function

```
void USceneComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST с фрагментами · строки 1471–1668

```
1473 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
1475 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1476   Если (SpriteComponent)
1478     Вызывает SpriteComponent->DestroyComponent()
1482 Вызывает ScopedMovementStack.Reset()
1485 Если (!GExitPurge && !bComputeBoundsOnceForGame)
1488   Объявляет — AActor* MyOwner = GetOwner();
1491   Объявляет — const EInternalObjectFlags SkipFlags = EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable;
1493   Если (bDestroyingHierarchy)
1497     Объявляет — bool bExternalAttachParentDetermined = false;
1498     Объявляет — USceneComponent* ExternalAttachParent = nullptr;
1500     Объявляет — int32 ChildCount = AttachChildren.Num();
1503     Объявляет — TArray<TObjectPtr<USceneComponent>> CachedChildren;
1504     Вызывает CachedChildren.Reserve(ChildCount)
1506     Цикл с условием — while (ChildCount > 0)
1508       Объявляет — USceneComponent* Child = AttachChildren.Last();
1509       Если (Child && Child->GetOwner() != MyOwner)
1511         Если (Child->GetAttachParent())
1513           Если (Child->GetAttachParent() == this)
1515             Объявляет — bool bNeedsDetach = true;
1517             Если (!Child->HasAnyInternalFlags(SkipFlags))
1519               Если (!bExternalAttachParentDetermined)
1521                 Записывает в ExternalAttachParent значение GetAttachParent()
1522                 Цикл с условием — while (ExternalAttachParent)
1525                   Если (!ExternalAttachParent->HasAnyInternalFlags(SkipFlags) && ExternalAttachParent->GetOwner() != MyOwner)
1527                     Выходит из ближайшего цикла или switch — break;
1529                   Записывает в ExternalAttachParent значение ExternalAttachParent->GetAttachParent()
1531                 Записывает в bExternalAttachParentDetermined значение true
1534               Если (ExternalAttachParent)
1536                 Записывает в bNeedsDetach значение (Child->AttachToComponent(ExternalAttachParent, FAttachmentTransformRules::KeepWorldTransform) == false)
1539             Если (bNeedsDetach)
1541               Вызывает Child->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1544           Иначе
1546             Ветка препроцессора — #if WITH_EDITORONLY_DATA
1548               Если (!ensureAlwaysMsgf(GIsTransacting, TEXT("Component '%s' has '%s' in its AttachChildren array, however, '%s' believes it is attached to '%s'"), *GetFullName(), *Child->GetFullName(), *Child->GetFullName(), *Child->GetAttachParent()->GetFullName()))
1548                 Операция — 
1553             Вызывает UE_LOGF(LogSceneComponent, Error, "Component '%ls' has '%ls' in its AttachChildren array, however, '%ls' believes it is attached to '%ls'", *GetFullName(), *Child->GetFullName(), *Child->GetFullName(), *Child->GetAttachParent()->GetFullName())
1555             Вызывает AttachChildren.Pop(EAllowShrinking::No)
1558         Иначе
1563           Если (IsValidChecked(this) && IsValid(Child))
1565             Вызывает UE_LOGF(LogSceneComponent, Error, "Component '%ls' has '%ls' in its AttachChildren array, however, '%ls' believes it is not attached to anything", *GetFullName(), *Child->GetFullName(), *Child->GetFullName())
1567           Вызывает AttachChildren.Pop(EAllowShrinking::No)
1569         Вызывает checkf(ChildCount > AttachChildren.Num(), TEXT("AttachChildren count increased while detaching '%s', likely caused by OnAttachmentChanged introducing new children, which could lead to an infinite loop."), *Child->GetName())
1571       Иначе
1573         Вызывает AttachChildren.Pop(EAllowShrinking::No)
1574         Если (Child)
1576           Вызывает CachedChildren.Add(Child)
1579       Записывает в ChildCount значение AttachChildren.Num()
1581     Записывает в AttachChildren значение MoveTemp(CachedChildren)
1583   Иначе
1585     Объявляет — int32 ChildCount = AttachChildren.Num();
1586     Цикл с условием — while (ChildCount > 0)
1588       Если (USceneComponent* Child = AttachChildren.Last())
1590         Объявляет — USceneComponent* ChildAttachParentWas = Child->GetAttachParent();
1591         Если (ChildAttachParentWas)
1593           Если (ChildAttachParentWas == this)
1595             Объявляет — bool bNeedsDetach = true;
1597             Если (!Child->HasAnyInternalFlags(SkipFlags))
1600               Объявляет — USceneComponent* NewParent = GetAttachParent();
1602               Цикл с условием — while (NewParent && NewParent->HasAnyInternalFlags(SkipFlags))
1604                 Записывает в NewParent значение NewParent->GetAttachParent()
1606               Если (NewParent)
1610                 Объявляет — const bool bAttachedToNewParent = Child->AttachToComponent(NewParent, FAttachmentTransformRules::KeepWorldTransform);
1611                 Если (bAttachedToNewParent)
1613                   Вызывает checkf(ChildCount > AttachChildren.Num(), TEXT("AttachChildren count did not decrease while reattaching '%s', likely caused by OnAttachmentChanged introducing new children, which could lead to an infinite loop."), *Child->GetName())
1615                 Записывает в bNeedsDetach значение !bAttachedToNewParent
1619             Если (bNeedsDetach)
1621               Вызывает checkf(ChildAttachParentWas->GetAttachChildren().Contains(Child), TEXT("Did not find '%s', in Child->AttachParent->AttachChildren. Child: '%s', Child->AttachParent: '%s'"), *GetFullName(), *Child->GetFullName(), *Child->GetAttachParent()->GetFullName())
1622               Вызывает Child->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1623               Вызывает checkf(ChildCount > AttachChildren.Num(), TEXT("AttachChildren count increased while detaching '%s', likely caused by OnAttachmentChanged introducing new children, which could lead to an infinite loop."), *Child->GetName())
1626           Иначе
1628             Ветка препроцессора — #if WITH_EDITORONLY_DATA
1630               Если (!ensureAlwaysMsgf(GIsTransacting || !bRegistered, TEXT("Component '%s' has '%s' in its AttachChildren array, however, '%s' believes it is attached to '%s'"), *GetFullName(), *Child->GetFullName(), *Child->GetFullName(), *Child->GetAttachParent()->GetFullName()))
1630                 Операция — 
1635             Вызывает UE_LOGF(LogSceneComponent, Error, "Component '%ls' has '%ls' in its AttachChildren array, however, '%ls' believes it is attached to '%ls'", *GetFullName(), *Child->GetFullName(), *Child->GetFullName(), *Child->GetAttachParent()->GetFullName())
1637             Вызывает AttachChildren.Pop(EAllowShrinking::No)
1640         Иначе
1645           Если (IsValidChecked(this) && IsValid(Child))
1647             Вызывает UE_LOGF(LogSceneComponent, Error, "Component '%ls' has '%ls' in its AttachChildren array, however, '%ls' believes it is not attached to anything", *GetFullName(), *Child->GetFullName(), *Child->GetFullName())
1649           Вызывает AttachChildren.Pop(EAllowShrinking::No)
1652       Иначе
1654         Вызывает AttachChildren.Pop(EAllowShrinking::No)
1656       Записывает в ChildCount значение AttachChildren.Num()
1662   Если (GetAttachParent() && (!bDestroyingHierarchy || GetAttachParent()->GetOwner() != MyOwner))
1665     Вызывает DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1322137"></a>

## USceneComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1670 · function

```
FBoxSphereBounds USceneComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 1670–1677

```
1672 Объявляет — FBoxSphereBounds NewBounds;
1673 Записывает в NewBounds.Origin значение LocalToWorld.GetLocation()
1674 Записывает в NewBounds.BoxExtent значение FVector::ZeroVector
1675 Записывает в NewBounds.SphereRadius значение 0.f
1676 Возвращает NewBounds
```

<a id="sym-1322138"></a>

## USceneComponent::CalcBoundingCylinder

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1679 · function

```
void USceneComponent::CalcBoundingCylinder(float & CylinderRadius,float & CylinderHalfHeight) const
```

AST · строки 1679–1683

```
1681 Записывает в CylinderRadius значение FMath::Sqrt( FMath::Square(Bounds.BoxExtent.X) + FMath::Square(Bounds.BoxExtent.Y) )
1682 Записывает в CylinderHalfHeight значение Bounds.BoxExtent.Z
```

<a id="sym-1322139"></a>

## USceneComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1685 · function

```
void USceneComponent::UpdateBounds()
```

AST · строки 1685–1720

```
1689 Если (!IsValidChecked(this))
1691   Завершает вызов без значения
1696 Если ( bUseAttachParentBound && GetAttachParent() != nullptr )
1698   Записывает в Bounds значение GetAttachParent()->Bounds
1700 Иначе
1703   Объявляет — const UWorld* const World = GetWorld();
1704   Объявляет — const bool bIsGameWorld = World && World->IsGameWorld();
1705   Если (!bComputeBoundsOnceForGame || !bIsGameWorld || !bComputedBoundsOnceForGame)
1707     Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentCalcBounds)
1708     Записывает в Bounds значение CalcBounds(GetComponentTransform())
1709     Записывает в bComputedBoundsOnceForGame значение (bIsGameWorld || IsRunningCookCommandlet()) && bComputeBoundsOnceForGame
1713 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
1714   Если (Bounds.ContainsNaN())
1716     Вызывает logOrEnsureNanError(TEXT("Bounds contains NaN for %s"), *GetPathName())
1717     Вызывает Bounds.DiagnosticCheckNaN()
```

<a id="sym-1322140"></a>

## USceneComponent::SetRelativeLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1723 · function

```
void USceneComponent::SetRelativeLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1723–1757

```
1725 Если (UNLIKELY(NeedsInitialization() || OwnerNeedsInitialization()))
1727   Вызывает SetRelativeLocation_Direct(NewLocation)
1728   Вызывает SetRelativeRotation_Direct(RelativeRotationCache.QuatToRotator(NewRotation))
1729   Завершает вызов без значения
1732 Вызывает ConditionalUpdateComponentToWorld()
1734 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
1735   Объявляет — const bool bNaN = NewRotation.ContainsNaN();
1736   Если (bNaN)
1738     Вызывает logOrEnsureNanError(TEXT("USceneComponent::SetRelativeLocationAndRotation contains NaN is NewRotation. %s "), *GetNameSafe(GetOwner()))
1740   Если (GEnsureOnNANDiagnostic)
1742     Объявляет — const bool bIsNormalized = NewRotation.IsNormalized();
1743     Если (!bIsNormalized)
1745       Вызывает UE_LOGF(LogSceneComponent, Warning, "USceneComponent::SetRelativeLocationAndRotation has unnormalized NewRotation (%ls). %ls", *NewRotation.ToString(), *GetNameSafe(GetOwner()))
1748   Ветка препроцессора — #else
1749     Объявляет — const bool bNaN = false;
1752 Объявляет — const FTransform DesiredRelTransform((bNaN ? FQuat::Identity : NewRotation), NewLocation);
1753 Объявляет — const FTransform DesiredWorldTransform = CalcNewComponentToWorld(DesiredRelTransform);
1754 Объявляет — const FVector DesiredDelta = FTransform::SubtractTranslations(DesiredWorldTransform, GetComponentTransform());
1756 Вызывает MoveComponent(DesiredDelta, DesiredWorldTransform.GetRotation(), bSweep, OutSweepHitResult, MOVECOMP_NoFlags, Teleport)
```

<a id="sym-1322141"></a>

## USceneComponent::SetRelativeLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1762 · function

```
void USceneComponent::SetRelativeLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1762–1774

```
1764 Если (NewLocation != GetRelativeLocation())
1767   Вызывает SetRelativeLocationAndRotation(NewLocation, RelativeRotationCache.RotatorToQuat_ReadOnly(NewRotation), bSweep, OutSweepHitResult, Teleport)
1769 Иначе
1769   Если (!NewRotation.Equals(GetRelativeRotation(), SCENECOMPONENT_ROTATOR_TOLERANCE))
1772     Вызывает SetRelativeLocationAndRotation(NewLocation, NewRotation.Quaternion(), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322142"></a>

## USceneComponent::SetRelativeRotationExact

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1776 · function

```
void USceneComponent::SetRelativeRotationExact(FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1776–1785

```
1778 Если (!NewRotation.Equals(GetRelativeRotation(), SCENECOMPONENT_ROTATOR_TOLERANCE))
1781   Объявляет — const FQuat NewQuat = NewRotation.Quaternion();
1782   Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewQuat, bSweep, OutSweepHitResult, Teleport)
1784 Вызывает SetRelativeRotation_Direct(NewRotation)
```

<a id="sym-1322143"></a>

## USceneComponent::SetRelativeRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1787 · function

```
void USceneComponent::SetRelativeRotation(FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1787–1794

```
1789 Если (!NewRotation.Equals(GetRelativeRotation(), SCENECOMPONENT_ROTATOR_TOLERANCE))
1792   Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewRotation.Quaternion(), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322144"></a>

## USceneComponent::AddRelativeRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1796 · function

```
void USceneComponent::AddRelativeRotation(const FQuat & DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1796–1801

```
1798 Объявляет — const FQuat CurRelRotQuat = RelativeRotationCache.RotatorToQuat(GetRelativeRotation());
1799 Объявляет — const FQuat NewRelRotQuat = DeltaRotation * CurRelRotQuat;
1800 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewRelRotQuat, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322145"></a>

## USceneComponent::AddLocalOffset

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1803 · function

```
void USceneComponent::AddLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1803–1808

```
1805 Объявляет — const FQuat CurRelRotQuat = RelativeRotationCache.RotatorToQuat(GetRelativeRotation());
1806 Объявляет — const FVector LocalOffset = CurRelRotQuat.RotateVector(DeltaLocation);
1807 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation() + LocalOffset, CurRelRotQuat, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322146"></a>

## USceneComponent::AddLocalRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1810 · function

```
void USceneComponent::AddLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1810–1815

```
1812 Объявляет — const FQuat CurRelRotQuat = RelativeRotationCache.RotatorToQuat(GetRelativeRotation());
1813 Объявляет — const FQuat NewRelRotQuat = CurRelRotQuat * DeltaRotation.Quaternion();
1814 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewRelRotQuat, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322147"></a>

## USceneComponent::AddLocalRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1817 · function

```
void USceneComponent::AddLocalRotation(const FQuat & DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1817–1822

```
1819 Объявляет — const FQuat CurRelRotQuat = RelativeRotationCache.RotatorToQuat(GetRelativeRotation());
1820 Объявляет — const FQuat NewRelRotQuat = CurRelRotQuat * DeltaRotation;
1821 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewRelRotQuat, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322148"></a>

## USceneComponent::AddLocalTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1824 · function

```
void USceneComponent::AddLocalTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1824–1829

```
1826 Объявляет — const FTransform RelativeTransform(RelativeRotationCache.RotatorToQuat(GetRelativeRotation()), GetRelativeLocation(), FVector(1,1,1) );
1827 Объявляет — const FTransform NewRelTransform = DeltaTransform * RelativeTransform;
1828 Вызывает SetRelativeTransform(NewRelTransform, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322149"></a>

## USceneComponent::AddWorldOffset

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1831 · function

```
void USceneComponent::AddWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1831–1835

```
1833 Объявляет — const FVector NewWorldLocation = DeltaLocation + GetComponentTransform().GetTranslation();
1834 Вызывает SetWorldLocation(NewWorldLocation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322150"></a>

## USceneComponent::AddWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1837 · function

```
void USceneComponent::AddWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1837–1841

```
1839 Объявляет — const FQuat NewWorldRotation = DeltaRotation.Quaternion() * GetComponentTransform().GetRotation();
1840 Вызывает SetWorldRotation(NewWorldRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322151"></a>

## USceneComponent::AddWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1843 · function

```
void USceneComponent::AddWorldRotation(const FQuat & DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1843–1847

```
1845 Объявляет — const FQuat NewWorldRotation = DeltaRotation * GetComponentTransform().GetRotation();
1846 Вызывает SetWorldRotation(NewWorldRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322152"></a>

## USceneComponent::AddWorldTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1849 · function

```
void USceneComponent::AddWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1849–1855

```
1851 Объявляет — const FTransform& LocalComponentTransform = GetComponentTransform();
1852 Объявляет — const FQuat NewWorldRotation = DeltaTransform.GetRotation() * LocalComponentTransform.GetRotation();
1853 Объявляет — const FVector NewWorldLocation = FTransform::AddTranslations(DeltaTransform, LocalComponentTransform);
1854 Вызывает SetWorldTransform(FTransform(NewWorldRotation, NewWorldLocation, FVector(1,1,1)),bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322153"></a>

## USceneComponent::AddWorldTransformKeepScale

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1857 · function

```
void USceneComponent::AddWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1857–1863

```
1859 Объявляет — const FTransform& LocalComponentTransform = GetComponentTransform();
1860 Объявляет — const FQuat NewWorldRotation = DeltaTransform.GetRotation() * LocalComponentTransform.GetRotation();
1861 Объявляет — const FVector NewWorldLocation = FTransform::AddTranslations(DeltaTransform, LocalComponentTransform);
1862 Вызывает SetWorldTransform(FTransform(NewWorldRotation, NewWorldLocation, LocalComponentTransform.GetScale3D()), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322154"></a>

## USceneComponent::SetRelativeScale3D

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1865 · function

```
void USceneComponent::SetRelativeScale3D(FVector NewScale3D)
```

AST · строки 1865–1899

```
1867 Если (NewScale3D != GetRelativeScale3D())
1869   Если (NewScale3D.ContainsNaN())
1871     Вызывает UE_LOGF(LogBlueprint, Warning, "SetRelativeScale3D : Invalid Scale (%ls) set for '%ls'. Resetting to 1.f.", *NewScale3D.ToString(), *GetFullName())
1872     Записывает в NewScale3D значение FVector(1.f)
1875   Вызывает SetRelativeScale3D_Direct(NewScale3D)
1877   Если (UNLIKELY(NeedsInitialization() || OwnerNeedsInitialization()))
1880     Завершает вызов без значения
1883   Вызывает UpdateComponentToWorld()
1885   Если (IsRegistered())
1887     Если (!IsDeferringMovementUpdates())
1889       Вызывает UpdateOverlaps()
1891     Иначе
1894       Объявляет — TArray<FOverlapInfo> EmptyOverlaps;
1895       Вызывает GetCurrentScopedMovement()->AppendOverlapsAfterMove(EmptyOverlaps, false, false)
```

<a id="sym-1322155"></a>

## USceneComponent::ResetRelativeTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1901 · function

```
void USceneComponent::ResetRelativeTransform()
```

AST · строки 1901–1905

```
1903 Вызывает SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
1904 Вызывает SetRelativeScale3D(FVector(1.f))
```

<a id="sym-1322156"></a>

## USceneComponent::SetRelativeTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1907 · function

```
void USceneComponent::SetRelativeTransform(const FTransform & NewTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1907–1911

```
1909 Вызывает SetRelativeLocationAndRotation(NewTransform.GetTranslation(), NewTransform.GetRotation(), bSweep, OutSweepHitResult, Teleport)
1910 Вызывает SetRelativeScale3D(NewTransform.GetScale3D())
```

<a id="sym-1322157"></a>

## USceneComponent::GetRelativeTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1913 · function

```
FTransform USceneComponent::GetRelativeTransform() const
```

AST · строки 1913–1917

```
1915 Объявляет — const FTransform RelativeTransform(RelativeRotationCache.RotatorToQuat(GetRelativeRotation()), GetRelativeLocation(), GetRelativeScale3D());
1916 Возвращает RelativeTransform
```

<a id="sym-1322158"></a>

## USceneComponent::SetWorldLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1919 · function

```
void USceneComponent::SetWorldLocation(FVector NewLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1919–1931

```
1921 Объявляет — FVector NewRelLocation = NewLocation;
1924 Если (GetAttachParent() != nullptr && !IsUsingAbsoluteLocation())
1926   Объявляет — FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
1927   Записывает в NewRelLocation значение ParentToWorld.InverseTransformPosition(NewLocation)
1930 Вызывает SetRelativeLocation(NewRelLocation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322159"></a>

## USceneComponent::GetRelativeRotationFromWorld

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1933 · function

```
FQuat USceneComponent::GetRelativeRotationFromWorld(const FQuat & NewRotation)
```

AST · строки 1933–1961

```
1935 Объявляет — FQuat NewRelRotation = NewRotation;
1938 Если (GetAttachParent() != nullptr && !IsUsingAbsoluteRotation())
1940   Объявляет — const FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
1943   Если (FTransform::AnyHasNegativeScale(GetRelativeScale3D(), ParentToWorld.GetScale3D()))
1945     Объявляет — FTransform NewTransform = GetComponentTransform();
1947     Вызывает NewTransform.SetRotation(NewRotation)
1949     Объявляет — const FQuat NewRelQuat = NewTransform.GetRelativeTransform(ParentToWorld).GetRotation();
1950     Записывает в NewRelRotation значение NewRelQuat
1952   Иначе
1954     Объявляет — const FQuat ParentToWorldQuat = ParentToWorld.GetRotation();
1956     Объявляет — const FQuat NewRelQuat = ParentToWorldQuat.Inverse() * NewRotation;
1957     Записывает в NewRelRotation значение NewRelQuat
1960 Возвращает NewRelRotation
```

<a id="sym-1322160"></a>

## USceneComponent::SetWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1963 · function

```
void USceneComponent::SetWorldRotation(const FQuat & NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1963–1967

```
1965 Объявляет — FQuat NewRelRotation = GetRelativeRotationFromWorld(NewRotation);
1966 Вызывает SetRelativeRotation(NewRelRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322161"></a>

## USceneComponent::SetWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1969 · function

```
void USceneComponent::SetWorldRotation(FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1969–1980

```
1971 Если (GetAttachParent() == nullptr)
1974   Вызывает SetRelativeRotation(NewRotation, bSweep, OutSweepHitResult, Teleport)
1976 Иначе
1978   Вызывает SetWorldRotation(NewRotation.Quaternion(), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322162"></a>

## USceneComponent::SetWorldScale3D

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1982 · function

```
void USceneComponent::SetWorldScale3D(FVector NewScale)
```

AST · строки 1982–1994

```
1984 Объявляет — FVector NewRelScale = NewScale;
1987 Если (GetAttachParent() != nullptr && !IsUsingAbsoluteScale())
1989   Объявляет — FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
1990   Записывает в NewRelScale значение NewScale * ParentToWorld.GetSafeScaleReciprocal(ParentToWorld.GetScale3D())
1993 Вызывает SetRelativeScale3D(NewRelScale)
```

<a id="sym-1322163"></a>

## USceneComponent::SetWorldTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 1996 · function

```
void USceneComponent::SetWorldTransform(const FTransform & NewTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1996–2026

```
1999 Если (GetAttachParent() != nullptr)
2001   Объявляет — const FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
2002   Объявляет — FTransform RelativeTM = NewTransform.GetRelativeTransform(ParentToWorld);
2005   Если (IsUsingAbsoluteLocation())
2007     Вызывает RelativeTM.CopyTranslation(NewTransform)
2010   Если (IsUsingAbsoluteRotation())
2012     Вызывает RelativeTM.CopyRotation(NewTransform)
2015   Если (IsUsingAbsoluteScale())
2017     Вызывает RelativeTM.CopyScale3D(NewTransform)
2020   Вызывает SetRelativeTransform(RelativeTM, bSweep, OutSweepHitResult, Teleport)
2022 Иначе
2024   Вызывает SetRelativeTransform(NewTransform, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322164"></a>

## USceneComponent::SetWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2028 · function

```
void USceneComponent::SetWorldLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 2028–2039

```
2030 Если (GetAttachParent() == nullptr)
2033   Вызывает SetRelativeLocationAndRotation(NewLocation, NewRotation, bSweep, OutSweepHitResult, Teleport)
2035 Иначе
2037   Вызывает SetWorldLocationAndRotation(NewLocation, NewRotation.Quaternion(), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322165"></a>

## USceneComponent::SetWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2041 · function

```
void USceneComponent::SetWorldLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 2041–2063

```
2044 Объявляет — FQuat NewFinalRotation = NewRotation;
2045 Если (GetAttachParent() != nullptr)
2047   Объявляет — FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
2049   Если (!IsUsingAbsoluteLocation())
2051     Записывает в NewLocation значение ParentToWorld.InverseTransformPosition(NewLocation)
2054   Если (!IsUsingAbsoluteRotation())
2057     Объявляет — FQuat NewRelQuat = ParentToWorld.GetRotation().Inverse() * NewRotation;
2058     Записывает в NewFinalRotation значение NewRelQuat
2062 Вызывает SetRelativeLocationAndRotation(NewLocation, NewFinalRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1322166"></a>

## USceneComponent::SetWorldLocationAndRotationNoPhysics

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2065 · function

```
void USceneComponent::SetWorldLocationAndRotationNoPhysics(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 2065–2099

```
2068 Если (GetAttachParent() != nullptr)
2070   Объявляет — const FTransform ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
2072   Если (IsUsingAbsoluteLocation())
2074     Вызывает SetRelativeLocation_Direct(NewLocation)
2076   Иначе
2078     Вызывает SetRelativeLocation_Direct(ParentToWorld.InverseTransformPosition(NewLocation))
2081   Если (IsUsingAbsoluteRotation())
2083     Вызывает SetRelativeRotation_Direct(NewRotation)
2085   Иначе
2088     Объявляет — const FQuat NewRelQuat = ParentToWorld.GetRotation().Inverse() * NewRotation.Quaternion();
2089     Вызывает SetRelativeRotation_Direct(RelativeRotationCache.QuatToRotator(NewRelQuat))
2092 Иначе
2094   Вызывает SetRelativeLocation_Direct(NewLocation)
2095   Вызывает SetRelativeRotation_Direct(NewRotation)
2098 Вызывает UpdateComponentToWorld(EUpdateTransformFlags::SkipPhysicsUpdate)
```

<a id="sym-1322167"></a>

## USceneComponent::SetAbsolute

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2101 · function

```
void USceneComponent::SetAbsolute(bool bNewAbsoluteLocation,bool bNewAbsoluteRotation,bool bNewAbsoluteScale)
```

AST · строки 2101–2108

```
2103 Вызывает SetUsingAbsoluteLocation(bNewAbsoluteLocation)
2104 Вызывает SetUsingAbsoluteRotation(bNewAbsoluteRotation)
2105 Вызывает SetUsingAbsoluteScale(bNewAbsoluteScale)
2107 Вызывает UpdateComponentToWorld()
```

<a id="sym-1322168"></a>

## USceneComponent::K2_GetComponentToWorld

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2110 · function

```
FTransform USceneComponent::K2_GetComponentToWorld() const
```

Возвращает результат GetComponentToWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2110–2113

```
2112 Возвращает GetComponentToWorld()
```

<a id="sym-1322169"></a>

## USceneComponent::GetForwardVector

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2115 · function

```
FVector USceneComponent::GetForwardVector() const
```

AST · строки 2115–2118

```
2117 Возвращает GetComponentTransform().GetUnitAxis( EAxis::X )
```

<a id="sym-1322170"></a>

## USceneComponent::GetRightVector

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2120 · function

```
FVector USceneComponent::GetRightVector() const
```

AST · строки 2120–2123

```
2122 Возвращает GetComponentTransform().GetUnitAxis( EAxis::Y )
```

<a id="sym-1322171"></a>

## USceneComponent::GetUpVector

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2125 · function

```
FVector USceneComponent::GetUpVector() const
```

AST · строки 2125–2128

```
2127 Возвращает GetComponentTransform().GetUnitAxis( EAxis::Z )
```

<a id="sym-1322172"></a>

## USceneComponent::K2_GetComponentLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2130 · function

```
FVector USceneComponent::K2_GetComponentLocation() const
```

Возвращает результат GetComponentLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2130–2133

```
2132 Возвращает GetComponentLocation()
```

<a id="sym-1322173"></a>

## USceneComponent::K2_GetComponentRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2135 · function

```
FRotator USceneComponent::K2_GetComponentRotation() const
```

Возвращает результат GetComponentRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2138

```
2137 Возвращает GetComponentRotation()
```

<a id="sym-1322174"></a>

## USceneComponent::K2_GetComponentScale

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2140 · function

```
FVector USceneComponent::K2_GetComponentScale() const
```

Возвращает результат GetComponentScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2140–2143

```
2142 Возвращает GetComponentScale()
```

<a id="sym-1322175"></a>

## USceneComponent::GetParentComponents

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2145 · function

```
void USceneComponent::GetParentComponents(TArray<class USceneComponent * > & Parents) const
```

AST · строки 2145–2155

```
2147 Вызывает Parents.Reset()
2149 Объявляет — USceneComponent* ParentIterator = GetAttachParent();
2150 Цикл с условием — while (ParentIterator != nullptr)
2152   Вызывает Parents.Add(ParentIterator)
2153   Записывает в ParentIterator значение ParentIterator->GetAttachParent()
```

<a id="sym-1322176"></a>

## USceneComponent::GetNumChildrenComponents

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2157 · function

```
int32 USceneComponent::GetNumChildrenComponents() const
```

AST · строки 2157–2160

```
2159 Возвращает GetAttachChildren().Num()
```

<a id="sym-1322177"></a>

## USceneComponent::GetChildComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2162 · function

```
USceneComponent * USceneComponent::GetChildComponent(int32 ChildIndex) const
```

AST · строки 2162–2178

```
2164 Если (ChildIndex < 0)
2166   Вызывает UE_LOGF(LogBlueprint, Log, "SceneComponent::GetChild called with a negative ChildIndex: %d", ChildIndex)
2167   Возвращает nullptr
2170 Объявляет — const TArray<TObjectPtr<USceneComponent>>& AttachedChildren = GetAttachChildren();
2171 Если (ChildIndex >= AttachedChildren.Num())
2173   Вызывает UE_LOGF(LogBlueprint, Log, "SceneComponent::GetChild called with an out of range ChildIndex: %d; Number of children is %d.", ChildIndex, AttachedChildren.Num())
2174   Возвращает nullptr
2177 Возвращает AttachedChildren[ChildIndex]
```

<a id="sym-1322178"></a>

## USceneComponent::GetChildrenComponents

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2180 · function

```
void USceneComponent::GetChildrenComponents(bool bIncludeAllDescendants,TArray<USceneComponent * > & Children) const
```

AST · строки 2180–2200

```
2182 Вызывает Children.Reset()
2184 Если (bIncludeAllDescendants)
2186   Вызывает AppendDescendants(Children)
2188 Иначе
2190   Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
2191   Вызывает Children.Reserve(AttachedChildren.Num())
2192   Перебор — for (USceneComponent* Child : AttachedChildren)
2194     Если (Child)
2196       Вызывает Children.Add(Child)
```

<a id="sym-1322179"></a>

## USceneComponent::AppendDescendants

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2202 · function

```
void USceneComponent::AppendDescendants(TArray<USceneComponent * > & Children) const
```

AST · строки 2202–2221

```
2204 Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
2205 Вызывает Children.Reserve(Children.Num() + AttachedChildren.Num())
2206 Перебор — for (USceneComponent* Child : AttachedChildren)
2208   Если (Child)
2210     Вызывает Children.Add(Child)
2214 Перебор — for (USceneComponent* Child : AttachedChildren)
2216   Если (Child)
2218     Вызывает Child->AppendDescendants(Children)
```

<a id="sym-1322180"></a>

## USceneComponent::SetRelativeRotationCache

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2223 · function

```
void USceneComponent::SetRelativeRotationCache(const FRotationConversionCache & InCache)
```

AST · строки 2223–2240

```
2225 Если (RelativeRotationCache.GetCachedRotator() != InCache.GetCachedRotator())
2229   Вызывает ConditionalUpdateComponentToWorld()
2238   Записывает в RelativeRotationCache значение InCache
```

<a id="sym-1322181"></a>

## USceneComponent::SetupAttachment

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2242 · function

```
void USceneComponent::SetupAttachment(class USceneComponent * InParent,FName InSocketName)
```

AST · строки 2242–2262

```
2244 Если (InParent != AttachParent || InSocketName != AttachSocketName)
2246   Если (ensureMsgf(!bRegistered, TEXT("SetupAttachment should only be used to initialize AttachParent and AttachSocketName for a future AttachToComponent. Once a component is registered you must use AttachToComponent. Component [%s] Owner [%s], InParent [%s], InSocketName [%s]"), *GetFullName(), *GetPathNameSafe(GetOwner()), *GetNameSafe(InParent), *InSocketName.ToString()))
2248     Если (ensureMsgf(InParent != this, TEXT("Cannot attach component %s to itself."), *GetFullName()))
2250       Если (ensureMsgf(InParent == nullptr || !InParent->IsAttachedTo(this), TEXT("Attaching %s to %s would create a cycle."), *GetFullName(), *InParent->GetFullName()))
2252         Если (ensureMsgf(AttachParent == nullptr || !AttachParent->AttachChildren.Contains(this), TEXT("SetupAttachment cannot be used once a component has already had AttachTo used to connect it to a parent. %s is already attached to %s"), *GetFullName(), *AttachParent->GetFullName()))
2254           Вызывает SetAttachParent(InParent)
2255           Вызывает SetAttachSocketName(InSocketName)
2256           Вызывает SetShouldBeAttached(AttachParent != nullptr)
```

<a id="sym-1322182"></a>

## USceneComponent::K2_AttachTo

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2265 · function

```
bool USceneComponent::K2_AttachTo(class USceneComponent * InParent,FName InSocketName,EAttachLocation::Type AttachLocationType,bool bWeldSimulatedBodies)
```

AST с фрагментами · строки 2265–2273

```
2267 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAttachmentTransformRules AttachmentRules(EAttachmentRule::KeepRelative, bWeldSimulatedBodies);
2269 Вызывает ConvertAttachLocation(AttachLocationType, AttachmentRules.LocationRule, AttachmentRules.RotationRule, AttachmentRules.ScaleRule)
2271 Возвращает AttachToComponent(InParent, AttachmentRules, InSocketName)
2272 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322183"></a>

## USceneComponent::K2_AttachToComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2276 · function

```
bool USceneComponent::K2_AttachToComponent(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule,bool bWeldSimulatedBodies)
```

AST · строки 2276–2279

```
2278 Возвращает AttachToComponent(Parent, FAttachmentTransformRules(LocationRule, RotationRule, ScaleRule, bWeldSimulatedBodies), SocketName)
```

<a id="sym-1322184"></a>

## USceneComponent::ConvertAttachLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2281 · function

```
void USceneComponent::ConvertAttachLocation(EAttachLocation::Type InAttachLocation,EAttachmentRule & InOutLocationRule,EAttachmentRule & InOutRotationRule,EAttachmentRule & InOutScaleRule)
```

AST · строки 2281–2309

```
2283 Выбор ветви — switch (InAttachLocation)
2285   Ветка EAttachLocation::KeepRelativeOffset
2286     Записывает в InOutLocationRule значение EAttachmentRule::KeepRelative
2287     Записывает в InOutRotationRule значение EAttachmentRule::KeepRelative
2288     Записывает в InOutScaleRule значение EAttachmentRule::KeepRelative
2289     Выходит из ближайшего цикла или switch — break;
2291   Ветка EAttachLocation::KeepWorldPosition
2292     Записывает в InOutLocationRule значение EAttachmentRule::KeepWorld
2293     Записывает в InOutRotationRule значение EAttachmentRule::KeepWorld
2294     Записывает в InOutScaleRule значение EAttachmentRule::KeepWorld
2295     Выходит из ближайшего цикла или switch — break;
2297   Ветка EAttachLocation::SnapToTarget
2298     Записывает в InOutLocationRule значение EAttachmentRule::SnapToTarget
2299     Записывает в InOutRotationRule значение EAttachmentRule::SnapToTarget
2300     Записывает в InOutScaleRule значение EAttachmentRule::KeepWorld
2301     Выходит из ближайшего цикла или switch — break;
2303   Ветка EAttachLocation::SnapToTargetIncludingScale
2304     Записывает в InOutLocationRule значение EAttachmentRule::SnapToTarget
2305     Записывает в InOutRotationRule значение EAttachmentRule::SnapToTarget
2306     Записывает в InOutScaleRule значение EAttachmentRule::SnapToTarget
2307     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1322185"></a>

## USceneComponent::AttachToComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2311 · function

```
bool USceneComponent::AttachToComponent(USceneComponent * Parent,const FAttachmentTransformRules & AttachmentRules,FName SocketName)
```

AST · строки 2311–2646

```
2313 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
2314 Если (ThreadContext.IsInConstructor > 0)
2317   Вызывает ensureMsgf(!AttachmentRules.bWeldSimulatedBodies, TEXT("AttachToComponent when called from a constructor cannot weld simulated bodies. Consider calling SetupAttachment directly instead."))
2318   Вызывает ensureMsgf(AttachmentRules.LocationRule == EAttachmentRule::KeepRelative && AttachmentRules.RotationRule == EAttachmentRule::KeepRelative && AttachmentRules.ScaleRule == EAttachmentRule::KeepRelative, TEXT("AttachToComponent when called from a constructor is only setting up attachment and will always be treated as KeepRelative. Consider calling SetupAttachment directly instead."))
2319   Вызывает SetupAttachment(Parent, SocketName)
2320   Вызывает SetShouldSnapLocationWhenAttached(false)
2321   Вызывает SetShouldSnapRotationWhenAttached(false)
2322   Вызывает SetShouldSnapScaleWhenAttached(false)
2324   Возвращает true
2327 Если (Parent != nullptr)
2329   Объявляет — const int32 LastAttachIndex = Parent->AttachChildren.Find(TObjectPtr<USceneComponent>(this));
2331   Объявляет — const bool bSameAttachParentAndSocket = (Parent == GetAttachParent() && SocketName == GetAttachSocketName());
2332   Если (bSameAttachParentAndSocket && LastAttachIndex != INDEX_NONE)
2335     Возвращает true
2338   Если (Parent == this)
2340     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("AttachToSelfWarning", "AttachTo: '{0}' cannot be attached to itself. Aborting."), FText::FromString(GetPathName())))
2342     Возвращает false
2345   Ветка препроцессора — #if DO_ENSURE
2346     Если (SceneComponentCVars::bCheckGarbageAttachments)
2348       Объявляет — bool ThisValid = IsValid(this);
2349       Объявляет — bool ParentValid = IsValid(Parent);
2351       Вызывает ensureMsgf(ThisValid == ParentValid, TEXT("Attempting to create attachment between garbage and non-garbage objects. Parent: %s Attachment: %s ParentValid: %d, AttachmentValid: %d"), *Parent->GetPathName(), *GetPathName(), ParentValid, ThisValid)
2356   Объявляет — AActor* MyActor = GetOwner();
2357   Объявляет — AActor* TheirActor = Parent->GetOwner();
2359   Если (MyActor == TheirActor && MyActor && MyActor->GetRootComponent() == this)
2361     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("AttachToSelfRootWarning", "AttachTo: '{0}' root component cannot be attached to other components in the same actor. Aborting."), FText::FromString(GetPathName())))
2363     Возвращает false
2366   Если (Parent->IsAttachedTo(this))
2368     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("AttachCycleWarning", "AttachTo: '{0}' already attached to '{1}', would form cycle. Aborting."), FText::FromString(Parent->GetPathName()), FText::FromString(GetPathName())))
2371     Возвращает false
2374   Если (!Parent->CanAttachAsChild(this, SocketName))
2376     Вызывает UE_LOGF(LogSceneComponent, Warning, "AttachTo: '%ls' will not allow '%ls' to be attached as a child.", *Parent->GetPathName(), *GetPathName())
2377     Возвращает false
2381   Если (!IsOwnerRunningUserConstructionScript() && Mobility == EComponentMobility::Static && Parent->Mobility != EComponentMobility::Static)
2383     Объявляет — FString ExtraBlueprintInfo;
2384     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2385       Объявляет — UClass* ParentClass = Parent->GetOuter()->GetClass();
2386       Если (ParentClass->ClassGeneratedBy && ParentClass->ClassGeneratedBy->IsA(UBlueprint::StaticClass()))
2388         Записывает в ExtraBlueprintInfo значение FString::Printf(TEXT(" (in blueprint \"%s\")"), *ParentClass->ClassGeneratedBy->GetName())
2391     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("NoStaticToDynamicWarning", "AttachTo: '{0}' is not static {1}, cannot attach '{2}' which is static to it. Aborting."), FText::FromString(Parent->GetPathName()), FText::FromString(ExtraBlueprintInfo), FText::FromString(GetPathName())))
2395     Возвращает false
2399   Если (Parent->IsTemplate() != IsTemplate())
2401     Если (Parent->IsTemplate())
2403       Вызывает ensureMsgf(false, TEXT("Template Mismatch during attachment. Attaching instanced component to template component. Parent '%s' (Owner '%s') Self '%s' (Owner '%s')."), *Parent->GetName(), *GetNameSafe(Parent->GetOwner()), *GetName(), *GetNameSafe(GetOwner()))
2405     Иначе
2407       Вызывает ensureMsgf(false, TEXT("Template Mismatch during attachment. Attaching template component to instanced component. Parent '%s' (Owner '%s') Self '%s' (Owner '%s')."), *Parent->GetName(), *GetNameSafe(Parent->GetOwner()), *GetName(), *GetNameSafe(GetOwner()))
2409     Возвращает false
2414   Объявляет — const bool bSavedDisableDetachmentUpdateOverlaps = bDisableDetachmentUpdateOverlaps;
2415   Записывает в bDisableDetachmentUpdateOverlaps значение true
2417   Если (!ShouldSkipUpdateOverlaps())
2419     Вызывает Parent->ClearSkipUpdateOverlaps()
2422   Объявляет — FDetachmentTransformRules DetachmentRules(AttachmentRules, true);
2425   Если (bSameAttachParentAndSocket && !IsRegistered() && AttachmentRules.LocationRule == EAttachmentRule::KeepRelative && AttachmentRules.RotationRule == EAttachmentRule::KeepRelative && AttachmentRules.ScaleRule == EAttachmentRule::KeepRelative && LastAttachIndex == INDEX_NONE)
2432   Иначе
2434     Вызывает DetachFromComponent(DetachmentRules)
2438   Записывает в bDisableDetachmentUpdateOverlaps значение bSavedDisableDetachmentUpdateOverlaps
2446   Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(this);
2447   Объявляет — FBodyInstance* BI = PrimitiveComponent ? PrimitiveComponent->GetBodyInstance() : nullptr;
2449   Если (BI && BI->bSimulatePhysics && !AttachmentRules.bWeldSimulatedBodies)
2451     Объявляет — UWorld* MyWorld = GetWorld();
2452     Если (MyWorld && MyWorld->IsGameWorld())
2454       Если (!MyWorld->bIsRunningConstructionScript && (GetOwner()->HasActorBegunPlay() || GetOwner()->IsActorBeginningPlay()))
2457         Записывает в bDisableDetachmentUpdateOverlaps значение true
2458         Вызывает DetachFromComponent(DetachmentRules)
2459         Записывает в bDisableDetachmentUpdateOverlaps значение bSavedDisableDetachmentUpdateOverlaps
2462         Если (AttachmentRules.LocationRule == EAttachmentRule::KeepRelative || AttachmentRules.RotationRule == EAttachmentRule::KeepRelative || AttachmentRules.ScaleRule == EAttachmentRule::KeepRelative)
2464           Вызывает UpdateComponentToWorldWithParent(Parent, SocketName, EUpdateTransformFlags::None, RelativeRotationCache.RotatorToQuat(GetRelativeRotation()))
2466           Если (AttachmentRules.LocationRule == EAttachmentRule::KeepRelative)
2468             Вызывает SetRelativeLocation_Direct(GetComponentLocation())
2470           Если (AttachmentRules.RotationRule == EAttachmentRule::KeepRelative)
2472             Вызывает SetRelativeRotation_Direct(GetComponentRotation())
2474           Если (AttachmentRules.ScaleRule == EAttachmentRule::KeepRelative)
2476             Вызывает SetRelativeScale3D_Direct(GetComponentScale())
2478           Если (IsRegistered())
2480             Вызывает UpdateOverlaps()
2484         Возвращает false
2491   Вызывает PrimaryComponentTick.AddPrerequisite(Parent, Parent->PrimaryComponentTick)
2494   Вызывает SetAttachParent(Parent)
2495   Вызывает SetAttachSocketName(SocketName)
2496   Вызывает SetShouldBeAttached(AttachParent != nullptr)
2499   Вызывает SetShouldSnapLocationWhenAttached(AttachmentRules.LocationRule == EAttachmentRule::SnapToTarget || (AttachmentRules.LocationRule == EAttachmentRule::KeepWorld && GetRelativeLocation() == Parent->GetRelativeLocation()))
2500   Вызывает SetShouldSnapRotationWhenAttached(AttachmentRules.RotationRule == EAttachmentRule::SnapToTarget || (AttachmentRules.RotationRule == EAttachmentRule::KeepWorld && GetRelativeRotation() == Parent->GetRelativeRotation()))
2501   Вызывает SetShouldSnapScaleWhenAttached( AttachmentRules.ScaleRule == EAttachmentRule::SnapToTarget || (AttachmentRules.ScaleRule == EAttachmentRule::KeepWorld && GetRelativeScale3D() == Parent->GetRelativeScale3D()))
2503   Вызывает OnAttachmentChanged()
2507   Если (LastAttachIndex != INDEX_NONE && !bNetUpdateAttachment)
2509     Вызывает Parent->AttachChildren.Insert(this, LastAttachIndex)
2511   Иначе
2513     Вызывает Parent->AttachChildren.Add(this)
2516   Вызывает Parent->ModifiedAttachChildren()
2517   Вызывает AddToCluster(Parent, true)
2519   Если (Parent->IsNetSimulating() && !IsNetSimulating())
2521     Вызывает Parent->ClientAttachedChildren.AddUnique(this)
2525   Объявляет — FTransform SocketTransform = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
2526   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
2527     Если (SocketTransform.ContainsNaN())
2529       Вызывает logOrEnsureNanError(TEXT("Attaching particle to SocketTransform that contains NaN, earlying out"))
2530       Возвращает false
2533   Объявляет — FTransform RelativeTM = GetComponentTransform().GetRelativeTransform(SocketTransform);
2534   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
2535     Если (RelativeTM.ContainsNaN())
2537       Вызывает logOrEnsureNanError(TEXT("Attaching particle to RelativeTM that contains NaN, earlying out"))
2538       Возвращает false
2542   Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
2543     Если (TransformHandle.IsValid())
2551   Выбор ветви — switch (AttachmentRules.LocationRule)
2553     Ветка EAttachmentRule::KeepRelative
2555       Выходит из ближайшего цикла или switch — break;
2556     Ветка EAttachmentRule::KeepWorld
2557       Если (IsUsingAbsoluteLocation())
2559         Вызывает SetRelativeLocation_Direct(GetComponentTransform().GetTranslation())
2561       Иначе
2563         Вызывает SetRelativeLocation_Direct(RelativeTM.GetTranslation())
2565       Выходит из ближайшего цикла или switch — break;
2566     Ветка EAttachmentRule::SnapToTarget
2567       Вызывает SetRelativeLocation_Direct(FVector::ZeroVector)
2568       Выходит из ближайшего цикла или switch — break;
2571   Выбор ветви — switch (AttachmentRules.RotationRule)
2573     Ветка EAttachmentRule::KeepRelative
2575       Выходит из ближайшего цикла или switch — break;
2576     Ветка EAttachmentRule::KeepWorld
2577       Если (IsUsingAbsoluteRotation())
2579         Вызывает SetRelativeRotation_Direct(GetComponentRotation())
2581       Иначе
2583         Вызывает SetRelativeRotation_Direct(RelativeRotationCache.QuatToRotator(RelativeTM.GetRotation()))
2585       Выходит из ближайшего цикла или switch — break;
2586     Ветка EAttachmentRule::SnapToTarget
2587       Вызывает SetRelativeRotation_Direct(FRotator::ZeroRotator)
2588       Выходит из ближайшего цикла или switch — break;
2591   Выбор ветви — switch (AttachmentRules.ScaleRule)
2593     Ветка EAttachmentRule::KeepRelative
2595       Выходит из ближайшего цикла или switch — break;
2596     Ветка EAttachmentRule::KeepWorld
2597       Если (IsUsingAbsoluteScale())
2599         Вызывает SetRelativeScale3D_Direct(GetComponentTransform().GetScale3D())
2601       Иначе
2603         Вызывает SetRelativeScale3D_Direct(RelativeTM.GetScale3D())
2605       Выходит из ближайшего цикла или switch — break;
2606     Ветка EAttachmentRule::SnapToTarget
2607       Вызывает SetRelativeScale3D_Direct(FVector(1.0f, 1.0f, 1.0f))
2608       Выходит из ближайшего цикла или switch — break;
2611   Ветка препроцессора — #if WITH_EDITOR
2612     Если (GEngine)
2614       Если (GetOwner() && this == GetOwner()->GetRootComponent())
2616         Вызывает GEngine->BroadcastLevelActorAttached(GetOwner(), GetAttachParent()->GetOwner())
2621   Вызывает GetAttachParent()->OnChildAttached(this)
2623   Вызывает UpdateComponentToWorld(EUpdateTransformFlags::None, ETeleportType::TeleportPhysics)
2625   Если (AttachmentRules.bWeldSimulatedBodies)
2627     Если (UPrimitiveComponent * PrimitiveComponent = Cast<UPrimitiveComponent>(this))
2629       Если (FBodyInstance* BI = PrimitiveComponent->GetBodyInstance())
2631         Вызывает PrimitiveComponent->WeldToImplementation(GetAttachParent(), GetAttachSocketName(), AttachmentRules.bWeldSimulatedBodies)
2636   Если (IsRegistered())
2639     Вызывает UpdateOverlaps()
2642   Возвращает true
2645 Возвращает false
```

<a id="sym-1322186"></a>

## USceneComponent::DetachFromParent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2648 · function

```
void USceneComponent::DetachFromParent(bool bMaintainWorldPosition,bool bCallModify)
```

AST · строки 2648–2670

```
2650 Объявляет — FDetachmentTransformRules DetachmentRules(EDetachmentRule::KeepRelative, bCallModify);
2651 Если (bMaintainWorldPosition)
2653   Записывает в DetachmentRules.LocationRule значение EDetachmentRule::KeepWorld
2656   Записывает в DetachmentRules.RotationRule значение EDetachmentRule::KeepWorld
2657   Записывает в DetachmentRules.ScaleRule значение EDetachmentRule::KeepWorld
2660 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
2661   Если (TransformHandle.IsValid())
2669 Вызывает DetachFromComponent(DetachmentRules)
```

<a id="sym-1322187"></a>

## USceneComponent::K2_DetachFromComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2672 · function

```
void USceneComponent::K2_DetachFromComponent(EDetachmentRule LocationRule,EDetachmentRule RotationRule,EDetachmentRule ScaleRule,bool bCallModify)
```

AST · строки 2672–2675

```
2674 Вызывает DetachFromComponent(FDetachmentTransformRules(LocationRule, RotationRule, ScaleRule, bCallModify))
```

<a id="sym-1322188"></a>

## USceneComponent::DetachFromComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2677 · function

```
void USceneComponent::DetachFromComponent(const FDetachmentTransformRules & DetachmentRules)
```

AST · строки 2677–2766

```
2679 Если (GetAttachParent() != nullptr)
2681   Объявляет — AActor* Owner = GetOwner();
2683   Если (UPrimitiveComponent * PrimComp = Cast<UPrimitiveComponent>(this))
2685     Вызывает PrimComp->UnWeldFromParent()
2689   Если ((Owner && Owner->GetLocalRole() == ROLE_Authority) || !(GetIsReplicated() || GetAttachParent()->GetIsReplicated()))
2692     Вызывает ensureMsgf(!bRegistered || GetAttachParent()->GetAttachChildren().Contains(this), TEXT("Attempt to detach SceneComponent '%s' owned by '%s' from AttachParent '%s' while not attached."), *GetName(), (Owner ? *Owner->GetName() : TEXT("Unowned")), *GetAttachParent()->GetName())
2695   Если (DetachmentRules.bCallModify && !HasAnyFlags(RF_Transient))
2697     Вызывает Modify()
2699     Вызывает GetAttachParent()->Modify(/*bAlwaysMarkDirty=*/false)
2702   Вызывает PrimaryComponentTick.RemovePrerequisite(GetAttachParent(), GetAttachParent()->PrimaryComponentTick)
2704   Вызывает GetAttachParent()->AttachChildren.Remove(this)
2705   Вызывает GetAttachParent()->ClientAttachedChildren.Remove(this)
2706   Вызывает GetAttachParent()->OnChildDetached(this)
2707   Вызывает GetAttachParent()->ModifiedAttachChildren()
2709   Ветка препроцессора — #if WITH_EDITOR
2710     Если (GEngine)
2712       Если (Owner && this == Owner->GetRootComponent())
2714         Вызывает GEngine->BroadcastLevelActorDetached(Owner, GetAttachParent()->GetOwner())
2718   Вызывает SetAttachParent(nullptr)
2719   Вызывает SetAttachSocketName(NAME_None)
2720   Вызывает SetShouldBeAttached(false)
2722   Вызывает SetShouldSnapLocationWhenAttached(false)
2723   Вызывает SetShouldSnapRotationWhenAttached(false)
2724   Вызывает SetShouldSnapScaleWhenAttached(false)
2726   Вызывает OnAttachmentChanged()
2729   Выбор ветви — switch (DetachmentRules.LocationRule)
2731     Ветка EDetachmentRule::KeepRelative
2732       Выходит из ближайшего цикла или switch — break;
2733     Ветка EDetachmentRule::KeepWorld
2734       Вызывает SetRelativeLocation_Direct(GetComponentTransform().GetTranslation())
2735       Выходит из ближайшего цикла или switch — break;
2738   Выбор ветви — switch (DetachmentRules.RotationRule)
2740     Ветка EDetachmentRule::KeepRelative
2741       Выходит из ближайшего цикла или switch — break;
2742     Ветка EDetachmentRule::KeepWorld
2743       Вызывает SetRelativeRotation_Direct(GetComponentRotation())
2744       Выходит из ближайшего цикла или switch — break;
2747   Выбор ветви — switch (DetachmentRules.ScaleRule)
2749     Ветка EDetachmentRule::KeepRelative
2750       Выходит из ближайшего цикла или switch — break;
2751     Ветка EDetachmentRule::KeepWorld
2752       Вызывает SetRelativeScale3D_Direct(GetComponentScale())
2753       Выходит из ближайшего цикла или switch — break;
2758   Вызывает UpdateComponentToWorld()
2761   Если (IsRegistered() && !bDisableDetachmentUpdateOverlaps)
2763     Вызывает UpdateOverlaps()
```

<a id="sym-1322189"></a>

## USceneComponent::GetAttachmentRoot

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2768 · function

```
USceneComponent * USceneComponent::GetAttachmentRoot() const
```

AST · строки 2768–2773

```
2770 Объявляет — const USceneComponent* Top;
2771 Цикл — for( Top=this; Top && Top->GetAttachParent(); Top=Top->GetAttachParent() )
2771   Операция — ;
2772 Возвращает const_cast<USceneComponent*>(Top)
```

<a id="sym-1322190"></a>

## USceneComponent::GetAttachmentRootActor

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2775 · function

```
AActor * USceneComponent::GetAttachmentRootActor() const
```

AST · строки 2775–2779

```
2777 Объявляет — const USceneComponent* const AttachmentRootComponent = GetAttachmentRoot();
2778 Возвращает AttachmentRootComponent ? AttachmentRootComponent->GetOwner() : nullptr
```

<a id="sym-1322191"></a>

## USceneComponent::GetActorPositionForRenderer

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2781 · function

```
FVector USceneComponent::GetActorPositionForRenderer() const
```

AST · строки 2781–2786

```
2783 Объявляет — const USceneComponent* Top;
2784 Цикл — for (Top = this; Top->GetAttachParent() && !Top->GetAttachParent()->bIsNotRenderAttachmentRoot; Top = Top->GetAttachParent())
2784   Операция — ;
2785 Возвращает (Top->GetOwner() != nullptr) ? Top->GetOwner()->GetActorLocation() : FVector(ForceInitToZero)
```

<a id="sym-1322192"></a>

## USceneComponent::GetAttachParentActor

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2788 · function

```
AActor * USceneComponent::GetAttachParentActor() const
```

AST · строки 2788–2792

```
2790 Объявляет — const USceneComponent* const AttachParentComponent = GetAttachParent();
2791 Возвращает AttachParentComponent ? AttachParentComponent->GetOwner() : nullptr
```

<a id="sym-1322193"></a>

## USceneComponent::IsAttachedTo

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2794 · function

```
bool USceneComponent::IsAttachedTo(const USceneComponent * TestComp) const
```

AST · строки 2794–2807

```
2796 Если (TestComp != nullptr)
2798   Цикл — for( const USceneComponent* Comp=this->GetAttachParent(); Comp!=nullptr; Comp=Comp->GetAttachParent() )
2800     Если ( TestComp == Comp )
2802       Возвращает true
2806 Возвращает false
```

<a id="sym-1322194"></a>

## FSceneComponentInstanceData::FSceneComponentInstanceData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2809 · prototype

```
FSceneComponentInstanceData::FSceneComponentInstanceData()
```

Явное объявление · строки 2809–2809

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1322195"></a>

## FSceneComponentInstanceData::FSceneComponentInstanceData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2811 · function

```
FSceneComponentInstanceData::FSceneComponentInstanceData(const USceneComponent * SourceComponent)
```

AST · строки 2811–2824

```
2812 Инициализирует — : FActorComponentInstanceData(SourceComponent)
2814 Объявляет — AActor* SourceOwner = SourceComponent->GetOwner();
2815 Объявляет — const TArray<USceneComponent*>& AttachedChildren = SourceComponent->GetAttachChildren();
2816 Цикл — for (int32 i = AttachedChildren.Num()-1; i >= 0; --i)
2818   Объявляет — USceneComponent* SceneComponent = AttachedChildren[i];
2819   Если (SceneComponent && SceneComponent->GetOwner() == SourceOwner && !SceneComponent->IsCreatedByConstructionScript() && !SceneComponent->HasAnyFlags(RF_DefaultSubObject))
2821     Вызывает AttachedInstanceComponents.Emplace(SceneComponent, FTransform(SceneComponent->GetRelativeRotation(), SceneComponent->GetRelativeLocation(), SceneComponent->GetRelativeScale3D()))
```

<a id="sym-1322196"></a>

## FSceneComponentInstanceData::~FSceneComponentInstanceData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2826 · prototype

```
FSceneComponentInstanceData::~FSceneComponentInstanceData()
```

Явное объявление · строки 2826–2826

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1322197"></a>

## FSceneComponentInstanceData::ContainsData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2828 · function

```
bool FSceneComponentInstanceData::ContainsData() const
```

AST · строки 2828–2831

```
2830 Возвращает AttachedInstanceComponents.Num() > 0 || Super::ContainsData()
```

<a id="sym-1322198"></a>

## FSceneComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2833 · function

```
void FSceneComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 2833–2856

```
2835 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
2837 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(Component);
2839 Если (SavedProperties.Num() > 0)
2841   Вызывает SceneComponent->UpdateComponentToWorld()
2844 Перебор — for (const auto& ChildComponentPair : AttachedInstanceComponents)
2846   Объявляет — USceneComponent* ChildComponent = ChildComponentPair.Key;
2850   Если (IsValid(ChildComponent) && !IsValid(ChildComponent->GetAttachParent()))
2852     Вызывает ChildComponent->SetRelativeTransform_Direct(ChildComponentPair.Value)
2853     Вызывает ChildComponent->AttachToComponent(SceneComponent, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-1322199"></a>

## FSceneComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2858 · function

```
void FSceneComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2858–2865

```
2860 Вызывает FActorComponentInstanceData::AddReferencedObjects(Collector)
2861 Перебор — for (auto& ChildComponentPair : AttachedInstanceComponents)
2863   Вызывает Collector.AddReferencedObject(ChildComponentPair.Key)
```

<a id="sym-1322200"></a>

## FSceneComponentInstanceData::FindAndReplaceInstances

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2867 · function

```
void FSceneComponentInstanceData::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 2867–2886

```
2869 Объявляет — TArray<TObjectPtr<USceneComponent>> SceneComponents;
2870 Вызывает AttachedInstanceComponents.GenerateKeyArray(SceneComponents)
2872 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
2874   Если (UObject* const* NewChildComponent = OldToNewInstanceMap.Find(SceneComponent))
2876     Если (*NewChildComponent)
2878       Вызывает AttachedInstanceComponents.Add(CastChecked<USceneComponent>(*NewChildComponent), AttachedInstanceComponents.FindAndRemoveChecked(SceneComponent))
2880     Иначе
2882       Вызывает AttachedInstanceComponents.Remove(SceneComponent)
```

<a id="sym-1322201"></a>

## USceneComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2888 · function

```
TStructOnScope<FActorComponentInstanceData> USceneComponent::GetComponentInstanceData() const
```

AST · строки 2888–2891

```
2890 Возвращает MakeStructOnScope<FActorComponentInstanceData, FSceneComponentInstanceData>(this)
2890 Операция — ;
```

<a id="sym-1322202"></a>

## USceneComponent::GetStreamingBounds

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2894 · function

```
FBox USceneComponent::GetStreamingBounds() const
```

AST · строки 2894–2906

```
2896 Объявляет — FBox Box = Bounds.GetBox();
2905 Возвращает Box
```

<a id="sym-1322203"></a>

## USceneComponent::UpdateChildTransforms

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2909 · function

```
void USceneComponent::UpdateChildTransforms(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 2909–2955

```
2911 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateChildTransforms)
2913 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
2914   Если (!GetComponentTransform().IsValid())
2916     Вызывает logOrEnsureNanError(TEXT("USceneComponent::UpdateChildTransforms found NaN/INF in ComponentToWorld: %s"), *GetComponentTransform().ToString())
2920 Если (AttachChildren.Num() > 0)
2922   Объявляет — const bool bOnlyUpdateIfUsingSocket = !!(UpdateTransformFlags & EUpdateTransformFlags::OnlyUpdateIfUsingSocket);
2924   Объявляет — const EUpdateTransformFlags UpdateTransformNoSocketSkip = ~EUpdateTransformFlags::OnlyUpdateIfUsingSocket & UpdateTransformFlags;
2925   Объявляет — const EUpdateTransformFlags UpdateTransformFlagsFromParent = UpdateTransformNoSocketSkip | EUpdateTransformFlags::PropagateFromParent;
2927   Перебор — for (USceneComponent* ChildComp : GetAttachChildren())
2929     Если (ChildComp != nullptr)
2932       Если (!ChildComp->bComponentToWorldUpdated)
2934         Вызывает ChildComp->UpdateComponentToWorld(UpdateTransformFlagsFromParent, Teleport)
2936       Иначе
2939         Если (bOnlyUpdateIfUsingSocket && (ChildComp->AttachSocketName == NAME_None))
2941           Переходит к следующей итерации — continue;
2945         Если (ChildComp->IsUsingAbsoluteLocation() && ChildComp->IsUsingAbsoluteRotation() && ChildComp->IsUsingAbsoluteScale())
2947           Переходит к следующей итерации — continue;
2950         Вызывает ChildComp->UpdateComponentToWorld(UpdateTransformFlagsFromParent, Teleport)
```

<a id="sym-1322204"></a>

## USceneComponent::GetAllSocketNames

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2957 · function

```
TArray<FName> USceneComponent::GetAllSocketNames() const
```

AST · строки 2957–2971

```
2959 Объявляет — TArray<FComponentSocketDescription> SocketList;
2960 Вызывает QuerySupportedSockets(/*out*/ SocketList)
2962 Объявляет — TArray<FName> ResultList;
2963 Вызывает ResultList.Reserve(SocketList.Num())
2965 Перебор — for (const FComponentSocketDescription& SocketDesc : SocketList)
2967   Вызывает ResultList.Add(SocketDesc.Name)
2970 Возвращает ResultList
```

<a id="sym-1322205"></a>

## USceneComponent::GetSocketTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2973 · function

```
FTransform USceneComponent::GetSocketTransform(FName SocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 2973–2991

```
2975 Выбор ветви — switch(TransformSpace)
2977   Ветка RTS_Actor
2979     Возвращает GetComponentTransform().GetRelativeTransform( GetOwner()->GetTransform() )
2981   Ветка RTS_Component
2982   Ветка RTS_ParentBoneSpace
2984     Возвращает FTransform::Identity
2986   Ветка default
2988     Возвращает GetComponentTransform()
```

<a id="sym-1322206"></a>

## USceneComponent::GetSocketLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2993 · function

```
FVector USceneComponent::GetSocketLocation(FName SocketName) const
```

AST · строки 2993–2996

```
2995 Возвращает GetSocketTransform(SocketName, RTS_World).GetTranslation()
```

<a id="sym-1322207"></a>

## USceneComponent::GetSocketRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 2998 · function

```
FRotator USceneComponent::GetSocketRotation(FName SocketName) const
```

AST · строки 2998–3001

```
3000 Возвращает GetSocketTransform(SocketName, RTS_World).GetRotation().Rotator()
```

<a id="sym-1322208"></a>

## USceneComponent::GetSocketQuaternion

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3003 · function

```
FQuat USceneComponent::GetSocketQuaternion(FName SocketName) const
```

AST · строки 3003–3006

```
3005 Возвращает GetSocketTransform(SocketName, RTS_World).GetRotation()
```

<a id="sym-1322209"></a>

## USceneComponent::DoesSocketExist

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3008 · function

```
bool USceneComponent::DoesSocketExist(FName InSocketName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3008–3011

```
3010 Возвращает false
```

<a id="sym-1322210"></a>

## USceneComponent::HasAnySockets

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3013 · function

```
bool USceneComponent::HasAnySockets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3013–3016

```
3015 Возвращает false
```

<a id="sym-1322211"></a>

## USceneComponent::QuerySupportedSockets

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3018 · function

```
void USceneComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 3018–3020

```
3019 Пустое тело функции.
```

<a id="sym-1322212"></a>

## USceneComponent::GetComponentVelocity

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3022 · function

```
FVector USceneComponent::GetComponentVelocity() const
```

AST · строки 3022–3025

```
3024 Возвращает ComponentVelocity
```

<a id="sym-1322213"></a>

## USceneComponent::GetSocketWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3027 · function

```
void USceneComponent::GetSocketWorldLocationAndRotation(FName InSocketName,FVector & OutLocation,FRotator & OutRotation) const
```

AST · строки 3027–3034

```
3029 Объявляет — FTransform const SocketWorldTransform = GetSocketTransform(InSocketName);
3032 Записывает в OutLocation значение SocketWorldTransform.GetLocation()
3033 Записывает в OutRotation значение SocketWorldTransform.Rotator()
```

<a id="sym-1322214"></a>

## USceneComponent::GetSocketWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3036 · function

```
void USceneComponent::GetSocketWorldLocationAndRotation(FName InSocketName,FVector & OutLocation,FQuat & OutRotation) const
```

AST · строки 3036–3043

```
3038 Объявляет — FTransform const SocketWorldTransform = GetSocketTransform(InSocketName);
3041 Записывает в OutLocation значение SocketWorldTransform.GetLocation()
3042 Записывает в OutRotation значение SocketWorldTransform.GetRotation()
```

<a id="sym-1322215"></a>

## USceneComponent::IsWorldGeometry

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3045 · function

```
bool USceneComponent::IsWorldGeometry() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3045–3048

```
3047 Возвращает false
```

<a id="sym-1322216"></a>

## USceneComponent::GetCollisionEnabled

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3050 · function

```
ECollisionEnabled::Type USceneComponent::GetCollisionEnabled() const
```

AST · строки 3050–3053

```
3052 Возвращает ECollisionEnabled::NoCollision
```

<a id="sym-1322217"></a>

## USceneComponent::GetCollisionResponseToChannels

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3055 · function

```
const FCollisionResponseContainer & USceneComponent::GetCollisionResponseToChannels() const
```

Возвращает результат FCollisionResponseContainer::GetDefaultResponseContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3055–3058

```
3057 Возвращает FCollisionResponseContainer::GetDefaultResponseContainer()
```

<a id="sym-1322218"></a>

## USceneComponent::GetCollisionResponseToChannel

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3060 · function

```
ECollisionResponse USceneComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

AST · строки 3060–3063

```
3062 Возвращает ECR_Ignore
```

<a id="sym-1322219"></a>

## USceneComponent::GetCollisionObjectType

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3065 · function

```
ECollisionChannel USceneComponent::GetCollisionObjectType() const
```

AST · строки 3065–3068

```
3067 Возвращает ECC_WorldDynamic
```

<a id="sym-1322220"></a>

## USceneComponent::GetCollisionResponseToComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3070 · function

```
ECollisionResponse USceneComponent::GetCollisionResponseToComponent(class USceneComponent * OtherComponent) const
```

AST · строки 3070–3096

```
3073 Если (OtherComponent == nullptr || GetCollisionEnabled() == ECollisionEnabled::NoCollision || OtherComponent->GetCollisionEnabled() == ECollisionEnabled::NoCollision)
3075   Возвращает ECR_Ignore
3078 Объявляет — ECollisionResponse OutResponse;
3079 Объявляет — ECollisionChannel MyCollisionObjectType = GetCollisionObjectType();
3080 Объявляет — ECollisionChannel OtherCollisionObjectType = OtherComponent->GetCollisionObjectType();
3089 Объявляет — ECollisionResponse MyResponse = GetCollisionResponseToChannel(OtherCollisionObjectType);
3090 Объявляет — ECollisionResponse OtherResponse = OtherComponent->GetCollisionResponseToChannel(MyCollisionObjectType);
3092 Записывает в OutResponse значение FMath::Min<ECollisionResponse>(MyResponse, OtherResponse)
3095 Возвращает OutResponse
```

<a id="sym-1322221"></a>

## USceneComponent::SetMobility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3098 · function

```
void USceneComponent::SetMobility(EComponentMobility::Type NewMobility)
```

AST · строки 3098–3116

```
3100 Если (NewMobility != Mobility)
3102   Объявляет — FComponentReregisterContext ReregisterContext(this);
3103   Записывает в Mobility значение NewMobility
3105   Если (Mobility == EComponentMobility::Movable)
3107     Перебор — for (USceneComponent* ChildComponent : GetAttachChildren())
3109       Если (ChildComponent)
3111         Вызывает ChildComponent->SetMobility(NewMobility)
```

<a id="sym-1322222"></a>

## USceneComponent::IsSimulatingPhysics

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3118 · function

```
bool USceneComponent::IsSimulatingPhysics(FName BoneName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3118–3121

```
3120 Возвращает false
```

<a id="sym-1322223"></a>

## USceneComponent::IsAnySimulatingPhysics

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3123 · function

```
bool USceneComponent::IsAnySimulatingPhysics() const
```

Возвращает результат IsSimulatingPhysics без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3123–3126

```
3125 Возвращает IsSimulatingPhysics()
```

<a id="sym-1322224"></a>

## USceneComponent::GetPhysicsVolume

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3128 · function

```
APhysicsVolume * USceneComponent::GetPhysicsVolume() const
```

AST · строки 3128–3140

```
3130 Если (APhysicsVolume* MyVolume = PhysicsVolume.Get())
3132   Возвращает MyVolume
3134 Иначе
3134   Если (const UWorld* MyWorld = GetWorld())
3136     Возвращает MyWorld->GetDefaultPhysicsVolume()
3139 Возвращает nullptr
```

<a id="sym-1322225"></a>

## USceneComponent::UpdatePhysicsVolume

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3142 · function

```
void USceneComponent::UpdatePhysicsVolume(bool bTriggerNotifiers)
```

AST · строки 3142–3222

```
3144 Если (bShouldUpdatePhysicsVolume && IsValidChecked(this))
3146   Если (UWorld* MyWorld = GetWorld())
3148     Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdatePhysicsVolume)
3150     Объявляет — APhysicsVolume* NewVolume = MyWorld->GetDefaultPhysicsVolume();
3152     Объявляет — const int32 NumVolumes = MyWorld->GetNonDefaultPhysicsVolumeCount();
3153     Если (NumVolumes > 0)
3156       Объявляет — static int32 MaxVolumesToCheck = 20;
3157       Объявляет — bool bAnyPotentialOverlap = true;
3160       Если (NumVolumes <= MaxVolumesToCheck)
3163         Записывает в bAnyPotentialOverlap значение false
3164         Цикл — for (auto VolumeIter = MyWorld->GetNonDefaultPhysicsVolumeIterator(); VolumeIter; ++VolumeIter)
3166           Объявляет — const APhysicsVolume* Volume = VolumeIter->Get();
3167           Если (Volume != nullptr)
3169             Объявляет — const USceneComponent* VolumeRoot = Volume->GetRootComponent();
3170             Если (VolumeRoot)
3172               Если (FBoxSphereBounds::SpheresIntersect(VolumeRoot->Bounds, Bounds))
3174                 Если (FBoxSphereBounds::BoxesIntersect(VolumeRoot->Bounds, Bounds))
3176                   Записывает в bAnyPotentialOverlap значение true
3177                   Выходит из ближайшего цикла или switch — break;
3185       Если (bAnyPotentialOverlap)
3189         Объявляет — TArray<FOverlapResult> Hits;
3190         Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(UpdatePhysicsVolume), GetOwner());
3191         Записывает в Params.bIgnoreBlocks значение true
3193         Объявляет — bool bOverlappedOrigin = false;
3194         Объявляет — const UPrimitiveComponent* SelfAsPrimitive = Cast<UPrimitiveComponent>(this);
3195         Если (SelfAsPrimitive)
3197           Вызывает MyWorld->ComponentOverlapMultiByChannel(Hits, SelfAsPrimitive, GetComponentLocation(), GetComponentQuat(), GetCollisionObjectType(), Params)
3199         Иначе
3201           Записывает в bOverlappedOrigin значение true
3202           Вызывает MyWorld->OverlapMultiByChannel(Hits, GetComponentLocation(), FQuat::Identity, GetCollisionObjectType(), FCollisionShape::MakeSphere(0.f), Params)
3205         Перебор — for (const FOverlapResult& Link : Hits)
3207           Объявляет — APhysicsVolume* const V = Link.OverlapObjectHandle.FetchActor<APhysicsVolume>();
3208           Если (V && (V->Priority > NewVolume->Priority))
3210             Если (bOverlappedOrigin || V->IsOverlapInVolume(*this))
3212               Записывает в NewVolume значение V
3219     Вызывает SetPhysicsVolume(NewVolume, bTriggerNotifiers)
```

<a id="sym-1322226"></a>

## USceneComponent::SetPhysicsVolume

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3224 · function

```
void USceneComponent::SetPhysicsVolume(APhysicsVolume * NewVolume,bool bTriggerNotifiers)
```

AST · строки 3224–3251

```
3229 Если ( bTriggerNotifiers )
3231   Объявляет — APhysicsVolume* OldPhysicsVolume = PhysicsVolume.Get();
3232   Если (NewVolume != OldPhysicsVolume)
3234     Объявляет — AActor *A = GetOwner();
3235     Если (OldPhysicsVolume)
3237       Вызывает OldPhysicsVolume->ActorLeavingVolume(A)
3239     Вызывает PhysicsVolumeChangedDelegate.Broadcast(NewVolume)
3240     Записывает в PhysicsVolume значение NewVolume
3241     Если (IsValid(NewVolume))
3243       Вызывает NewVolume->ActorEnteredVolume(A)
3247 Иначе
3249   Записывает в PhysicsVolume значение NewVolume
```

<a id="sym-1322227"></a>

## USceneComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3253 · function

```
bool USceneComponent::IsPostLoadThreadSafe() const
```

AST · строки 3253–3256

```
3255 Возвращает GetClass() == USceneComponent::StaticClass()
```

<a id="sym-1322228"></a>

## USceneComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3258 · function

```
void USceneComponent::BeginDestroy()
```

AST · строки 3258–3263

```
3260 Вызывает PhysicsVolumeChangedDelegate.Clear()
3262 Вызывает Super::BeginDestroy()
```

<a id="sym-1322229"></a>

## USceneComponent::InternalSetWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3265 · function

```
bool USceneComponent::InternalSetWorldLocationAndRotation(FVector NewLocation,const FQuat & RotationQuat,bool bNoPhysics,ETeleportType Teleport)
```

AST · строки 3265–3353

```
3267 Вызывает checkSlow(bComponentToWorldUpdated)
3268 Объявляет — FQuat NewRotationQuat(RotationQuat);
3270 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
3271   Если (NewRotationQuat.ContainsNaN())
3273     Вызывает logOrEnsureNanError(TEXT("USceneComponent:InternalSetWorldLocationAndRotation found NaN in NewRotationQuat: %s"), *NewRotationQuat.ToString())
3274     Записывает в NewRotationQuat значение FQuat::Identity
3279 Если (GetAttachParent() != nullptr)
3281   Объявляет — FTransform const ParentToWorld = GetAttachParent()->GetSocketTransform(GetAttachSocketName());
3284   Если (FTransform::AnyHasNegativeScale(GetRelativeScale3D(), ParentToWorld.GetScale3D()))
3286     Объявляет — FTransform const WorldTransform = FTransform(RotationQuat, NewLocation, GetRelativeScale3D() * ParentToWorld.GetScale3D());
3287     Объявляет — FTransform const RelativeTransform = WorldTransform.GetRelativeTransform(ParentToWorld);
3289     Если (!IsUsingAbsoluteLocation())
3291       Записывает в NewLocation значение RelativeTransform.GetLocation()
3294     Если (!IsUsingAbsoluteRotation())
3296       Записывает в NewRotationQuat значение RelativeTransform.GetRotation()
3299   Иначе
3301     Если (!IsUsingAbsoluteLocation())
3303       Записывает в NewLocation значение ParentToWorld.InverseTransformPosition(NewLocation)
3306     Если (!IsUsingAbsoluteRotation())
3309       Записывает в NewRotationQuat значение ParentToWorld.GetRotation().Inverse() * NewRotationQuat
3314 Объявляет — const FRotator NewRelativeRotation = RelativeRotationCache.QuatToRotator_ReadOnly(NewRotationQuat);
3315 Объявляет — bool bDiffLocation = !NewLocation.Equals(GetRelativeLocation());
3316 Объявляет — bool bDiffRotation = !NewRelativeRotation.Equals(GetRelativeRotation());
3317 Если (bDiffLocation || bDiffRotation)
3319   Вызывает SetRelativeLocation_Direct(NewLocation)
3328   Если (bDiffRotation)
3330     Вызывает SetRelativeRotation_Direct(NewRelativeRotation)
3331     Вызывает RelativeRotationCache.RotatorToQuat(NewRelativeRotation)
3334   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
3335     Если (GetRelativeRotation().ContainsNaN())
3337       Вызывает logOrEnsureNanError(TEXT("USceneComponent:InternalSetWorldLocationAndRotation found NaN in RelativeRotation: %s"), *GetRelativeRotation().ToString())
3338       Вызывает SetRelativeRotation_Direct(FRotator::ZeroRotator)
3341   Вызывает UpdateComponentToWorldWithParent(GetAttachParent(),GetAttachSocketName(), SkipPhysicsToEnum(bNoPhysics), RelativeRotationCache.GetCachedQuat(), Teleport)
3344   Если (IsRegistered() && bCanEverAffectNavigation)
3346     Вызывает PostUpdateNavigationData()
3349   Возвращает true
3352 Возвращает false
```

<a id="sym-1322230"></a>

## USceneComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3355 · function

```
bool USceneComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps,bool bDoNotifies,const TOverlapArrayView * OverlapsAtEndLocation)
```

AST · строки 3355–3381

```
3357 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateOverlaps)
3359 Объявляет — bool bCanSkipUpdateOverlaps = true;
3363 Объявляет — TInlineComponentArray<USceneComponent*> AttachedChildren;
3364 Вызывает AttachedChildren.Append(GetAttachChildren())
3365 Перебор — for (USceneComponent* ChildComponent : AttachedChildren)
3367   Если (ChildComponent)
3370     Обновляет bCanSkipUpdateOverlaps операцией &= с ChildComponent->UpdateOverlaps(nullptr, bDoNotifies)
3374 Если (bShouldUpdatePhysicsVolume)
3376   Вызывает UpdatePhysicsVolume(bDoNotifies)
3377   Записывает в bCanSkipUpdateOverlaps значение false
3380 Возвращает bCanSkipUpdateOverlaps
```

<a id="sym-1322231"></a>

## USceneComponent::CheckStaticMobilityAndWarn

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3383 · function

```
bool USceneComponent::CheckStaticMobilityAndWarn(const FText & ActionText) const
```

AST · строки 3383–3409

```
3386 Если (Mobility != EComponentMobility::Movable && IsRegistered())
3388   Если (UWorld * World = GetWorld())
3390     Если (World->IsGameWorld() && World->bIsWorldInitialized && !IsOwnerRunningUserConstructionScript())
3392       Объявляет — AActor* MyOwner = GetOwner();
3393       Если (MyOwner && MyOwner->IsActorInitialized())
3395         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3396           Если (SceneComponentCVars::bWarnSceneComponentStaticMobilityMove)
3398             Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("InvalidMustBeMovable", "Mobility of {0} : {1} has to be 'Movable' if you'd like to {2}. "), FText::FromString(GetPathNameSafe(GetOwner())), FText::FromString(GetName()), ActionText))
3402         Возвращает true
3408 Возвращает false
```

<a id="sym-1322232"></a>

## USceneComponent::MoveComponent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3414 · function

```
bool USceneComponent::MoveComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult * Hit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

AST · строки 3414–3431

```
3416 Если (GetAttachParent() == nullptr)
3418   Если (Delta.IsZero() && NewRotation.Equals(GetRelativeRotation(), SCENECOMPONENT_ROTATOR_TOLERANCE))
3420     Если (Hit)
3422       Вызывает Hit->Init()
3424     Возвращает true
3427   Возвращает MoveComponentImpl(Delta, RelativeRotationCache.RotatorToQuat_ReadOnly(NewRotation), bSweep, Hit, MoveFlags, Teleport)
3430 Возвращает MoveComponentImpl(Delta, NewRotation.Quaternion(), bSweep, Hit, MoveFlags, Teleport)
```

<a id="sym-1322233"></a>

## USceneComponent::MoveComponentImpl

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3434 · function

```
bool USceneComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

AST · строки 3434–3477

```
3436 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoveComponentSceneComponentTime)
3439 Если (!IsValidChecked(this) || CheckStaticMobilityAndWarn(SceneComponentStatics::MobilityWarnText))
3441   Если (OutHit)
3443     Записывает в *OutHit значение FHitResult()
3445   Возвращает false
3449 Если (OutHit)
3451   Записывает в *OutHit значение FHitResult(1.f)
3454 Вызывает ConditionalUpdateComponentToWorld()
3457 Если ( Delta.IsZero() )
3460   Если (NewRotation.Equals(GetComponentTransform().GetRotation(), SCENECOMPONENT_QUAT_TOLERANCE))
3462     Возвращает true
3467 Объявляет — const bool bMoved = InternalSetWorldLocationAndRotation(GetComponentLocation() + Delta, NewRotation, false, Teleport);
3470 Если (bMoved && !IsDeferringMovementUpdates())
3473   Вызывает UpdateOverlaps()
3476 Возвращает true
```

<a id="sym-1322234"></a>

## USceneComponent::IsVisibleInEditor

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3479 · function

```
bool USceneComponent::IsVisibleInEditor() const
```

Возвращает результат GetVisibleFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3479–3483

```
3482 Возвращает GetVisibleFlag()
```

<a id="sym-1322235"></a>

## USceneComponent::ShouldRender

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3485 · function

```
bool USceneComponent::ShouldRender() const
```

AST с фрагментами · строки 3485–3519

```
3487 Объявляет — AActor* Owner = GetOwner();
3488 Объявляет — UWorld* World = GetWorld();
3490 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3492   Если (World && World->bCreateRenderStateForHiddenComponentsWithCollsion && IsCollisionEnabled())
3494     Возвращает true
3498 Если (Owner)
3500   Если (UChildActorComponent* ParentComponent = Owner->GetParentComponent())
3502     Если (!ParentComponent->ShouldRender())
3504       Возвращает false
3509 Фрагмент с неоднозначным синтаксисом — const bool bShowInEditor =
3510 Ветка препроцессора — #if WITH_EDITOR
3511   Операция — GIsEditor ? !bHiddenEdTemporary && (!Owner || !Owner->IsHiddenEd()) : false
3512   Ветка препроцессора — #else
3513     Операция — false
3515 Объявляет — const bool bInGameWorld = World && World->UsesGameHiddenFlags();
3517 Объявляет — const bool bShowInGame = IsVisible() && (!Owner || !Owner->IsHidden());
3518 Возвращает ((bInGameWorld && bShowInGame) || (!bInGameWorld && bShowInEditor)) && GetVisibleFlag() == true
```

<a id="sym-1322236"></a>

## USceneComponent::CanEverRender

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3521 · function

```
bool USceneComponent::CanEverRender() const
```

AST с фрагментами · строки 3521–3547

```
3523 Объявляет — AActor* Owner = GetOwner();
3525 Если (Owner)
3527   Если (UChildActorComponent* ParentComponent = Owner->GetParentComponent())
3529     Если (!ParentComponent->CanEverRender())
3531       Возвращает false
3536 Фрагмент с неоднозначным синтаксисом — const bool bShowInEditor =
3537 Ветка препроцессора — #if WITH_EDITOR
3538   Операция — GIsEditor ? !bHiddenEdTemporary && (!Owner || !Owner->IsHiddenEd()) : false
3539   Ветка препроцессора — #else
3540     Операция — false
3542 Объявляет — UWorld *World = GetWorld();
3543 Объявляет — const bool bInGameWorld = World && World->UsesGameHiddenFlags();
3545 Объявляет — const bool bShowInGame = (!Owner || !Owner->IsHidden());
3546 Возвращает ((bInGameWorld && bShowInGame) || (!bInGameWorld && bShowInEditor))
```

<a id="sym-1322237"></a>

## USceneComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3549 · function

```
bool USceneComponent::ShouldComponentAddToScene() const
```

AST · строки 3549–3553

```
3552 Возвращает DetailMode <= GetCachedScalabilityCVars().DetailMode
```

<a id="sym-1322238"></a>

## USceneComponent::IsVisible

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3555 · function

```
bool USceneComponent::IsVisible() const
```

AST · строки 3555–3564

```
3558 Если (bHiddenInGame)
3560   Возвращает false
3563 Возвращает (GetVisibleFlag() && (!CachedLevelCollection || CachedLevelCollection->IsVisible()))
```

<a id="sym-1322239"></a>

## USceneComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3567 · function

```
bool USceneComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3567–3571

```
3570 Возвращает false
```

<a id="sym-1322240"></a>

## USceneComponent::OnVisibilityChanged

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3574 · function

```
void USceneComponent::OnVisibilityChanged()
```

AST · строки 3574–3586

```
3576 Вызывает MarkRenderStateDirty()
3578 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
3579   Если (TransformHandle.IsValid())
3581     Объявляет — FTransformDynamicState Ds;
3582     Вызывает Ds.SetVisible(IsVisible())
3583     Вызывает TransformHandle.Update(Ds)
```

<a id="sym-1322241"></a>

## USceneComponent::SetVisibility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3588 · function

```
void USceneComponent::SetVisibility(const bool bNewVisibility,const USceneComponent::EVisibilityPropagation PropagateToChildren)
```

AST · строки 3588–3626

```
3590 Объявляет — bool bRecurseChildren = (PropagateToChildren == EVisibilityPropagation::Propagate);
3591 Если ( bNewVisibility != GetVisibleFlag() )
3593   Записывает в bRecurseChildren значение bRecurseChildren || (PropagateToChildren == EVisibilityPropagation::DirtyOnly)
3594   Вызывает SetVisibleFlag(bNewVisibility)
3595   Вызывает OnVisibilityChanged()
3598 Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
3599 Если (bRecurseChildren && AttachedChildren.Num() > 0)
3603   Объявляет — TInlineComponentArray<USceneComponent*, NumInlinedActorComponents> ComponentStack;
3606   Вызывает ComponentStack.Append(AttachedChildren)
3608   Цикл с условием — while (ComponentStack.Num() > 0)
3610     Объявляет — USceneComponent* const CurrentComp = ComponentStack.Pop(EAllowShrinking::No);
3611     Если (CurrentComp)
3613       Вызывает ComponentStack.Append(CurrentComp->GetAttachChildren())
3615       Если (PropagateToChildren == EVisibilityPropagation::Propagate)
3617         Вызывает CurrentComp->SetVisibility(bNewVisibility, EVisibilityPropagation::NoPropagation)
3622       Вызывает CurrentComp->MarkRenderStateDirty()
```

<a id="sym-1322242"></a>

## USceneComponent::OnHiddenInGameChanged

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3628 · function

```
void USceneComponent::OnHiddenInGameChanged()
```

AST · строки 3628–3640

```
3630 Вызывает MarkRenderStateDirty()
3632 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
3633   Если (TransformHandle.IsValid())
3635     Объявляет — FTransformDynamicState Ds;
3636     Вызывает Ds.SetVisible(IsVisible())
3637     Вызывает TransformHandle.Update(Ds)
```

<a id="sym-1322243"></a>

## USceneComponent::SetHiddenInGame

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3643 · function

```
void USceneComponent::SetHiddenInGame(const bool bNewHiddenGame,const USceneComponent::EVisibilityPropagation PropagateToChildren)
```

AST · строки 3643–3681

```
3645 Объявляет — bool bRecurseChildren = (PropagateToChildren == EVisibilityPropagation::Propagate);
3646 Если ( bNewHiddenGame != bHiddenInGame )
3648   Записывает в bRecurseChildren значение bRecurseChildren || (PropagateToChildren == EVisibilityPropagation::DirtyOnly)
3649   Записывает в bHiddenInGame значение bNewHiddenGame
3650   Вызывает OnHiddenInGameChanged()
3653 Объявляет — const TArray<USceneComponent*>& AttachedChildren = GetAttachChildren();
3654 Если (bRecurseChildren && AttachedChildren.Num() > 0)
3658   Объявляет — TInlineComponentArray<USceneComponent*, NumInlinedActorComponents> ComponentStack;
3661   Вызывает ComponentStack.Append(AttachedChildren)
3663   Цикл с условием — while (ComponentStack.Num() > 0)
3665     Объявляет — USceneComponent* const CurrentComp = ComponentStack.Pop(EAllowShrinking::No);
3666     Если (CurrentComp)
3668       Вызывает ComponentStack.Append(CurrentComp->GetAttachChildren())
3670       Если (PropagateToChildren == EVisibilityPropagation::Propagate)
3672         Вызывает CurrentComp->SetHiddenInGame(bNewHiddenGame, EVisibilityPropagation::NoPropagation)
3677       Вызывает CurrentComp->MarkRenderStateDirty()
```

<a id="sym-1322244"></a>

## USceneComponent::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3685 · function

```
void USceneComponent::SetIsTemporarilyHiddenInEditor(const bool bInIsHidden)
```

AST · строки 3685–3692

```
3687 Если (bHiddenEdTemporary != bInIsHidden)
3689   Записывает в bHiddenEdTemporary значение bInIsHidden
3690   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322245"></a>

## USceneComponent::ApplyWorldOffset

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3696 · function

```
void USceneComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 3696–3745

```
3698 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
3703 Записывает в ComponentToWorld значение CalcNewComponentToWorld(GetRelativeTransform())
3707 Обновляет Bounds.Origin операцией += с InOffset
3710 Если (GetAttachParent() == nullptr || IsUsingAbsoluteLocation())
3712   Вызывает SetRelativeLocation_Direct(GetComponentLocation() + InOffset)
3715   Записывает в ComponentToWorld значение CalcNewComponentToWorld(GetRelativeTransform())
3721 Объявляет — const bool bSkipPhysicsTransform = (!bPhysicsStateCreated || (bWorldShift && FPhysScene::SupportsOriginShifting() && !InOffset.IsZero()));
3722 Вызывает OnUpdateTransform(SkipPhysicsToEnum(bSkipPhysicsTransform))
3726 Если (!bWorldShift || InOffset.IsZero())
3728   Вызывает MarkRenderTransformDirty()
3732 Если (bShouldUpdatePhysicsVolume && !bWorldShift)
3734   Вызывает UpdatePhysicsVolume(true)
3738 Перебор — for (USceneComponent* ChildComp : GetAttachChildren())
3740   Если (ChildComp != nullptr)
3742     Вызывает ChildComp->ApplyWorldOffset(InOffset, bWorldShift)
```

<a id="sym-1322246"></a>

## USceneComponent::GetPlacementExtent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3747 · function

```
FBoxSphereBounds USceneComponent::GetPlacementExtent() const
```

Возвращает результат CalcBounds с аргументами  FTransform::Identity . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3747–3750

```
3749 Возвращает CalcBounds( FTransform::Identity )
```

<a id="sym-1322247"></a>

## USceneComponent::GetOrCreateTransformHandle

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3753 · function

```
FTransformHandle & USceneComponent::GetOrCreateTransformHandle()
```

Границы Ctags · строки 3753–3774

```
3755 Если (TransformHandle.IsValid())
3757   Возвращает TransformHandle
3760 Объявляет — UWorld* World = GetWorld();
3761 Вызывает check(World)
3762 Объявляет — FTransformStaticState Ss;
3763 Объявляет — FTransformDynamicState Ds;
3765 Вызывает Ds.SetLocalTransform(ComponentToWorld)
3766 Вызывает Ds.SetVisible(IsVisible())
3767 Если (USceneComponent* Parent = GetAttachParent())
3772 Записывает в TransformHandle значение World->GetStateStream<ITransformStateStream>().Game_CreateInstance(Ss, Ds)
3773 Возвращает TransformHandle
```

<a id="sym-1322248"></a>

## USceneComponent::OnRep_Transform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3777 · function

```
void USceneComponent::OnRep_Transform()
```

Выполняет присваивание bNetUpdateTransform из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3777–3780

```
3779 Записывает в bNetUpdateTransform значение true
```

<a id="sym-1322249"></a>

## USceneComponent::OnRep_AttachParent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3782 · function

```
void USceneComponent::OnRep_AttachParent()
```

Выполняет присваивание bNetUpdateAttachment из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3782–3785

```
3784 Записывает в bNetUpdateAttachment значение true
```

<a id="sym-1322250"></a>

## USceneComponent::OnRep_AttachSocketName

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3787 · function

```
void USceneComponent::OnRep_AttachSocketName()
```

AST · строки 3787–3793

```
3789 Если (IsValid(AttachParent))
3791   Записывает в bNetUpdateAttachment значение true
```

<a id="sym-1322251"></a>

## USceneComponent::OnRep_AttachChildren

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3795 · function

```
void USceneComponent::OnRep_AttachChildren()
```

AST · строки 3795–3865

```
3804 Цикл — for (int32 SearchIndex = AttachChildren.Num()-1; SearchIndex >= 1; --SearchIndex)
3806   Если (USceneComponent* PossibleDuplicate = AttachChildren[SearchIndex])
3808     Цикл — for (int32 DuplicateCheckIndex = SearchIndex - 1; DuplicateCheckIndex >= 0; --DuplicateCheckIndex)
3810       Если (PossibleDuplicate == AttachChildren[DuplicateCheckIndex])
3812         Вызывает AttachChildren.RemoveAt(SearchIndex, EAllowShrinking::No)
3813         Выходит из ближайшего цикла или switch — break;
3819 Если (ClientAttachedChildren.Num())
3821   Перебор — for (USceneComponent* AttachChild : AttachChildren)
3824     Если (AttachChild && AttachChild->IsNetSimulating())
3826       Вызывает ClientAttachedChildren.Remove(AttachChild)
3832   Перебор — for (USceneComponent* ClientAttachChild : ClientAttachedChildren)
3834     Если (ClientAttachChild)
3836       Вызывает AttachChildren.AddUnique(ClientAttachChild)
3842 Перебор — for (USceneComponent* ChildComponent : AttachChildren)
3844   Если (ChildComponent)
3849     Если (SceneComponentCVars::bCheckRootComponentReplicationOnAttachedChildren)
3851       Объявляет — AActor* ChildOwner = ChildComponent->GetOwner();
3852       Если (ChildOwner && ChildOwner->GetRootComponent() == ChildComponent && !ChildComponent->GetIsReplicated())
3854         Переходит к следующей итерации — continue;
3858     Если (ChildComponent->GetAttachParent() != this)
3860       Вызывает ChildComponent->SetAttachParent(this)
3861       Вызывает ChildComponent->UpdateComponentToWorld()
```

<a id="sym-1322252"></a>

## USceneComponent::OnRep_Visibility

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3867 · function

```
void USceneComponent::OnRep_Visibility(bool OldValue)
```

AST · строки 3867–3872

```
3869 Объявляет — bool ReppedValue = IsVisible();
3870 Вызывает SetVisibleFlag(OldValue)
3871 Вызывает SetVisibility(ReppedValue)
```

<a id="sym-1322253"></a>

## USceneComponent::PreNetReceive

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3874 · function

```
void USceneComponent::PreNetReceive()
```

AST · строки 3874–3882

```
3876 Вызывает Super::PreNetReceive()
3878 Записывает в bNetUpdateTransform значение false
3879 Записывает в bNetUpdateAttachment значение false
3880 Записывает в NetOldAttachSocketName значение GetAttachSocketName()
3881 Записывает в NetOldAttachParent значение GetAttachParent()
```

<a id="sym-1322254"></a>

## USceneComponent::PostNetReceive

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3884 · function

```
void USceneComponent::PostNetReceive()
```

AST · строки 3884–3898

```
3886 Вызывает Super::PostNetReceive()
3889 Если (bShouldBeAttached && GetAttachParent() == nullptr)
3891   Объявляет — USceneComponent * ParentRoot = GetOwner()->GetRootComponent();
3892   Если (ParentRoot != this)
3894     Записывает в bNetUpdateAttachment значение true
3895     Вызывает SetAttachParent(ParentRoot)
```

<a id="sym-1322255"></a>

## USceneComponent::PostRepNotifies

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3900 · function

```
void USceneComponent::PostRepNotifies()
```

AST · строки 3900–3951

```
3902 Если (bNetUpdateAttachment)
3904   Вызывает Exchange(NetOldAttachParent, AttachParent)
3905   Вызывает Exchange(NetOldAttachSocketName, AttachSocketName)
3908   Если (bShouldSnapLocationWhenAttached && !bNetUpdateTransform)
3910     Вызывает SetRelativeLocation_Direct(FVector::ZeroVector)
3912   Если (bShouldSnapRotationWhenAttached && !bNetUpdateTransform)
3914     Вызывает SetRelativeRotation_Direct(FRotator::ZeroRotator)
3916   Если (bShouldSnapScaleWhenAttached && !bNetUpdateTransform)
3918     Вызывает SetRelativeScale3D_Direct(FVector::OneVector)
3922   Если (AttachParent && !bShouldBeAttached)
3924     Вызывает ensureMsgf(NetOldAttachParent == nullptr, TEXT("Local modification of AttachParent detected for replicated component %s, disable replication or execute detachment on host."), *GetFullName())
3925     Вызывает DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
3927   Иначе
3929     Объявляет — const bool bOldShouldBeAttached = bShouldBeAttached;
3930     Объявляет — const bool bOldShouldSnapLocationWhenAttached = bShouldSnapLocationWhenAttached;
3931     Объявляет — const bool bOldShouldSnapRotationWhenAttached = bShouldSnapRotationWhenAttached;
3932     Объявляет — const bool bOldShouldSnapScaleWhenAttached = bShouldSnapScaleWhenAttached;
3934     Вызывает AttachToComponent(NetOldAttachParent, FAttachmentTransformRules::KeepRelativeTransform, NetOldAttachSocketName)
3937     Вызывает SetShouldBeAttached(bOldShouldBeAttached)
3938     Вызывает SetShouldSnapLocationWhenAttached(bOldShouldSnapLocationWhenAttached)
3939     Вызывает SetShouldSnapRotationWhenAttached(bOldShouldSnapRotationWhenAttached)
3940     Вызывает SetShouldSnapScaleWhenAttached(bOldShouldSnapScaleWhenAttached)
3943   Записывает в bNetUpdateAttachment значение false
3946 Если (bNetUpdateTransform)
3948   Вызывает UpdateComponentToWorld()
3949   Записывает в bNetUpdateTransform значение false
```

<a id="sym-1322256"></a>

## USceneComponent::Serialize

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 3953 · function

```
void USceneComponent::Serialize(FArchive & Ar)
```

AST · строки 3953–4017

```
3955 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
3957 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3958   Объявляет — TArray<TObjectPtr<USceneComponent>> RestoreChildren;
3959   Если (Ar.IsMigratingRemoteObjects() && Ar.IsSaving() && !SceneComponentCVars::bAllowRemoteAttachedChildren)
3961     Цикл — for (int Index = AttachChildren.Num() - 1 ; Index >= 0 ; --Index)
3963       Объявляет — TObjectPtr<USceneComponent>& Child = AttachChildren[Index];
3965       Если (ensureMsgf(Child.GetResidence() != EResidence::Remote, TEXT("About to save a Remote Attached Child in %s"), *GetFullNameSafe(this)))
3967         Если (Child->GetOwner() != GetOwner())
3969           Вызывает UE_LOGF(LogSceneComponent, Warning, "Saving a Child %ls which is not within the same hierarchy as %ls (would become a RemoteReference - not sending it)", *Child->GetName(), *GetName())
3971           Вызывает RestoreChildren.Add(Child)
3972           Вызывает AttachChildren.RemoveAtSwap(Index)
3979 Вызывает Super::Serialize(Ar)
3981 Если (bComputeBoundsOnceForGame)
3983   Если (Ar.CustomVer(FUE5SpecialProjectStreamObjectVersion::GUID) >= FUE5SpecialProjectStreamObjectVersion::SerializeSceneComponentStaticBounds)
3985     Объявляет — bool bIsCooked = bComputedBoundsOnceForGame && Ar.IsCooking();
3986     Операция — Ar << bIsCooked
3988     Если (bIsCooked)
3990       Операция — Ar << Bounds
3995 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3996   Если (Ar.IsMigratingRemoteObjects())
3998     Операция — Ar << ComponentToWorld
3999     Операция — Ar << Bounds
4000     Если (Ar.IsLoading())
4003       Вызывает RelativeRotationCache.RotatorToQuat(RelativeRotation)
4004       Вызывает WorldRotationCache.QuatToRotator(ComponentToWorld.GetRotation())
4007     Вызывает AttachChildren.Append(RestoreChildren)
4008     Если (Ar.IsLoading() && !SceneComponentCVars::bAllowRemoteAttachedChildren)
4010       Перебор — for (TObjectPtr<USceneComponent>& Child : AttachChildren)
4012         Вызывает ensureMsgf(Child.GetResidence() != EResidence::Remote, TEXT("Loaded a Remote Attached Child in %s"), *GetFullNameSafe(this))
```

<a id="sym-1322257"></a>

## USceneComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4019 · function

```
void USceneComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 4019–4046

```
4021 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
4023 Объявляет — FDoRepLifetimeParams SharedParams;
4024 Записывает в SharedParams.bIsPushBased значение true
4028 Объявляет — FDoRepLifetimeParams RelativeLocationParams = SharedParams;
4029 Записывает в RelativeLocationParams.RepNotifyCondition значение REPNOTIFY_Always
4031 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bAbsoluteLocation, SharedParams)
4032 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bAbsoluteRotation, SharedParams)
4033 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bAbsoluteScale, SharedParams)
4034 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bVisible, SharedParams)
4035 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bShouldBeAttached, SharedParams)
4036 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bShouldSnapLocationWhenAttached, SharedParams)
4037 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bShouldSnapRotationWhenAttached, SharedParams)
4038 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, bShouldSnapScaleWhenAttached, SharedParams)
4039 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, AttachParent, SharedParams)
4040 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, AttachChildren, SharedParams)
4041 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, AttachSocketName, SharedParams)
4042 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, RelativeLocation, RelativeLocationParams)
4043 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, RelativeRotation, SharedParams)
4044 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, RelativeScale3D, SharedParams)
4045 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(USceneComponent, Mobility, SharedParams)
```

<a id="sym-1322258"></a>

## USceneComponent::PostEditComponentMove

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4049 · function

```
void USceneComponent::PostEditComponentMove(bool bFinished)
```

AST · строки 4049–4074

```
4051 Если (!bFinished)
4055   Объявляет — static const FProperty* MovementProperties[] = { USceneComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeLocation)), USceneComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeRotation)), USceneComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeScale3D)), };
4060   Вызывает SnapshotTransactionBuffer(this, MakeArrayView(MovementProperties))
4065 Объявляет — TArray<USceneComponent*> AttachChildrenCopy(GetAttachChildren());
4066 Перебор — for (USceneComponent* ChildComponent : AttachChildrenCopy)
4068   Если (ChildComponent)
4070     Вызывает ChildComponent->PostEditComponentMove(bFinished)
```

<a id="sym-1322259"></a>

## USceneComponent::CanEditChange

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4076 · function

```
bool USceneComponent::CanEditChange(const FProperty * Property) const
```

AST · строки 4076–4108

```
4078 Объявляет — bool bIsEditable = Super::CanEditChange( Property );
4079 Если ( bIsEditable && Property != nullptr )
4081   Объявляет — AActor* Owner = GetOwner();
4082   Если (Owner != nullptr)
4084     Если (Property->GetFName() == TEXT( "RelativeLocation" ) || Property->GetFName() == TEXT( "RelativeRotation" ) || Property->GetFName() == TEXT( "RelativeScale3D" ))
4088       Записывает в bIsEditable значение !Owner->IsLockLocation()
4092   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UActorComponent, bIsEditorOnly))
4094     Объявляет — const USceneComponent* SceneComponentObject = this;
4095     Цикл с условием — while (USceneComponent* AttachedParent = ComponentUtils::GetAttachedParent(SceneComponentObject))
4097       Если (AttachedParent->IsEditorOnly())
4099         Записывает в bIsEditable значение false
4100         Выходит из ближайшего цикла или switch — break;
4102       Записывает в SceneComponentObject значение AttachedParent
4107 Возвращает bIsEditable
```

<a id="sym-1322260"></a>

## USceneComponent::PostMigrate

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4112 · function

```
void USceneComponent::PostMigrate(const FUObjectMigrationContext & MigrationContext)
```

AST · строки 4112–4122

```
4114 Вызывает Super::PostMigrate(MigrationContext)
4116 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Send)
4119   Записывает в AttachParent значение nullptr
4120   Вызывает AttachChildren.Reset()
```

<a id="sym-1322261"></a>

## FScopedPreventAttachedComponentMove::FScopedPreventAttachedComponentMove

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4129 · function

```
FScopedPreventAttachedComponentMove::FScopedPreventAttachedComponentMove(USceneComponent * Component)
```

AST · строки 4129–4161

```
4130 Инициализирует — : Owner(Component)
4132 Если (Owner)
4135   Записывает в bSavedAbsoluteLocation значение Owner->IsUsingAbsoluteLocation()
4136   Записывает в bSavedAbsoluteRotation значение Owner->IsUsingAbsoluteRotation()
4137   Записывает в bSavedAbsoluteScale значение Owner->IsUsingAbsoluteScale()
4138   Записывает в bSavedNonAbsoluteComponent значение !(bSavedAbsoluteLocation && bSavedAbsoluteRotation && bSavedAbsoluteScale)
4142   Записывает в Owner->bAbsoluteLocation значение true
4143   Записывает в Owner->bAbsoluteRotation значение true
4144   Записывает в Owner->bAbsoluteScale значение true
4146   Если (bSavedNonAbsoluteComponent && Owner->GetAttachParent())
4149     Вызывает Component->ConditionalUpdateComponentToWorld()
4150     Записывает в Owner->RelativeLocation значение Owner->GetComponentLocation()
4151     Записывает в Owner->RelativeRotation значение Owner->GetComponentRotation()
4152     Записывает в Owner->RelativeScale3D значение Owner->GetComponentScale()
4155 Иначе
4157   Записывает в bSavedAbsoluteLocation значение false
4158   Записывает в bSavedAbsoluteRotation значение false
4159   Записывает в bSavedAbsoluteScale значение false
```

<a id="sym-1322262"></a>

## FScopedPreventAttachedComponentMove::~FScopedPreventAttachedComponentMove

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4163 · function

```
FScopedPreventAttachedComponentMove::~FScopedPreventAttachedComponentMove()
```

AST · строки 4163–4191

```
4165 Если (Owner)
4167   Записывает в Owner->bAbsoluteLocation значение bSavedAbsoluteLocation
4168   Записывает в Owner->bAbsoluteRotation значение bSavedAbsoluteRotation
4169   Записывает в Owner->bAbsoluteScale значение bSavedAbsoluteScale
4171   Если (bSavedNonAbsoluteComponent && Owner->GetAttachParent())
4174     Объявляет — const FTransform ParentToWorld = Owner->GetAttachParent()->GetSocketTransform(Owner->GetAttachSocketName());
4175     Объявляет — const FTransform ChildRelativeTM = Owner->GetComponentTransform().GetRelativeTransform(ParentToWorld);
4177     Если (!bSavedAbsoluteLocation)
4179       Вызывает Owner->SetRelativeLocation_Direct(ChildRelativeTM.GetTranslation())
4181     Если (!bSavedAbsoluteRotation)
4183       Вызывает Owner->SetRelativeRotation_Direct(Owner->RelativeRotationCache.QuatToRotator(ChildRelativeTM.GetRotation()))
4185     Если (!bSavedAbsoluteScale)
4187       Вызывает Owner->SetRelativeScale3D_Direct(ChildRelativeTM.GetScale3D())
```

<a id="sym-1322263"></a>

## USceneComponent::GetLocalBounds

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4201 · function

```
FBoxSphereBounds USceneComponent::GetLocalBounds() const
```

AST · строки 4201–4214

```
4203 Если (bComputeFastLocalBounds)
4205   Возвращает Bounds.TransformBy(ComponentToWorld.Inverse())
4208 Если (GLocalBoundsUseAttachParentBound && bUseAttachParentBound && GetAttachParent() != nullptr)
4210   Возвращает GetAttachParent()->Bounds.TransformBy(ComponentToWorld.Inverse())
4213 Возвращает CalcBounds(FTransform::Identity)
```

<a id="sym-1322264"></a>

## USceneComponent::ClearSkipUpdateOverlaps

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4216 · function

```
void USceneComponent::ClearSkipUpdateOverlaps()
```

AST · строки 4216–4226

```
4218 Если (ShouldSkipUpdateOverlaps())
4220   Записывает в bSkipUpdateOverlaps значение false
4221   Если (GetAttachParent())
4223     Вызывает GetAttachParent()->ClearSkipUpdateOverlaps()
```

<a id="sym-1322265"></a>

## USceneComponent::SetShouldUpdatePhysicsVolume

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4228 · function

```
void USceneComponent::SetShouldUpdatePhysicsVolume(bool bInShouldUpdatePhysicsVolume)
```

AST · строки 4228–4236

```
4230 Если (bInShouldUpdatePhysicsVolume)
4232   Вызывает ClearSkipUpdateOverlaps()
4235 Записывает в bShouldUpdatePhysicsVolume значение bInShouldUpdatePhysicsVolume
```

<a id="sym-1322266"></a>

## USceneComponent::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4242 · function

```
const int32 USceneComponent::GetNumUncachedStaticLightingInteractions() const
```

AST · строки 4242–4253

```
4244 Объявляет — int32 NumUncachedStaticLighting = 0;
4245 Перебор — for (USceneComponent* ChildComponent : GetAttachChildren())
4247   Если (ChildComponent)
4249     Обновляет NumUncachedStaticLighting операцией += с ChildComponent->GetNumUncachedStaticLightingInteractions()
4252 Возвращает NumUncachedStaticLighting
```

<a id="sym-1322267"></a>

## USceneComponent::UpdateNavigationData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4256 · function

```
void USceneComponent::UpdateNavigationData()
```

AST · строки 4256–4268

```
4258 Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentUpdateNavData)
4260 Если (IsRegistered())
4262   Если (GetWorld() != nullptr)
4265     Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1322268"></a>

## USceneComponent::PostUpdateNavigationData

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4270 · function

```
void USceneComponent::PostUpdateNavigationData()
```

AST · строки 4270–4274

```
4272 Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentPostUpdateNavData)
4273 Вызывает FNavigationSystem::OnComponentTransformChanged(*this)
```

<a id="sym-1322269"></a>

## USceneComponent::K2_SetRelativeLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4281 · function

```
void USceneComponent::K2_SetRelativeLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4281–4284

```
4283 Вызывает SetRelativeLocationAndRotation(NewLocation, NewRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322270"></a>

## USceneComponent::K2_SetWorldLocationAndRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4286 · function

```
void USceneComponent::K2_SetWorldLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4286–4289

```
4288 Вызывает SetWorldLocationAndRotation(NewLocation, NewRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322271"></a>

## USceneComponent::K2_SetRelativeLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4291 · function

```
void USceneComponent::K2_SetRelativeLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4291–4294

```
4293 Вызывает SetRelativeLocation(NewLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322272"></a>

## USceneComponent::K2_SetRelativeRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4296 · function

```
void USceneComponent::K2_SetRelativeRotation(FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4296–4299

```
4298 Вызывает SetRelativeRotation(NewRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322273"></a>

## USceneComponent::K2_SetRelativeTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4301 · function

```
void USceneComponent::K2_SetRelativeTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4301–4304

```
4303 Вызывает SetRelativeTransform(NewTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322274"></a>

## USceneComponent::K2_AddRelativeLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4306 · function

```
void USceneComponent::K2_AddRelativeLocation(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4306–4309

```
4308 Вызывает AddRelativeLocation(DeltaLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322275"></a>

## USceneComponent::K2_AddRelativeRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4311 · function

```
void USceneComponent::K2_AddRelativeRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4311–4314

```
4313 Вызывает AddRelativeRotation(DeltaRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322276"></a>

## USceneComponent::K2_AddLocalOffset

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4316 · function

```
void USceneComponent::K2_AddLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4316–4319

```
4318 Вызывает AddLocalOffset(DeltaLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322277"></a>

## USceneComponent::K2_AddLocalRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4321 · function

```
void USceneComponent::K2_AddLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4321–4324

```
4323 Вызывает AddLocalRotation(DeltaRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322278"></a>

## USceneComponent::K2_AddLocalTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4326 · function

```
void USceneComponent::K2_AddLocalTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4326–4329

```
4328 Вызывает AddLocalTransform(DeltaTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322279"></a>

## USceneComponent::K2_SetWorldLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4331 · function

```
void USceneComponent::K2_SetWorldLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4331–4334

```
4333 Вызывает SetWorldLocation(NewLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322280"></a>

## USceneComponent::K2_SetWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4336 · function

```
void USceneComponent::K2_SetWorldRotation(FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4336–4339

```
4338 Вызывает SetWorldRotation(NewRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322281"></a>

## USceneComponent::K2_SetWorldTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4341 · function

```
void USceneComponent::K2_SetWorldTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4341–4344

```
4343 Вызывает SetWorldTransform(NewTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322282"></a>

## USceneComponent::K2_AddWorldOffset

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4346 · function

```
void USceneComponent::K2_AddWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4346–4349

```
4348 Вызывает AddWorldOffset(DeltaLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322283"></a>

## USceneComponent::K2_AddWorldRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4351 · function

```
void USceneComponent::K2_AddWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4351–4354

```
4353 Вызывает AddWorldRotation(DeltaRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322284"></a>

## USceneComponent::K2_AddWorldTransform

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4356 · function

```
void USceneComponent::K2_AddWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4356–4359

```
4358 Вызывает AddWorldTransform(DeltaTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322285"></a>

## USceneComponent::K2_AddWorldTransformKeepScale

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4361 · function

```
void USceneComponent::K2_AddWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 4361–4364

```
4363 Вызывает AddWorldTransformKeepScale(DeltaTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1322286"></a>

## USceneComponent::SetVisibleFlag

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4366 · function

```
void USceneComponent::SetVisibleFlag(const bool bNewVisible)
```

AST · строки 4366–4370

```
4368 Записывает в bVisible значение bNewVisible
4369 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bVisible, this)
```

<a id="sym-1322287"></a>

## USceneComponent::GetRelativeLocation_DirectMutable

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4372 · function

```
FVector & USceneComponent::GetRelativeLocation_DirectMutable()
```

Границы Ctags · строки 4372–4376

```
4374 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, RelativeLocation, this)
4375 Возвращает RelativeLocation
```

<a id="sym-1322288"></a>

## USceneComponent::SetRelativeLocation_Direct

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4378 · function

```
void USceneComponent::SetRelativeLocation_Direct(const FVector NewRelativeLocation)
```

AST · строки 4378–4381

```
4380 Записывает в GetRelativeLocation_DirectMutable() значение NewRelativeLocation
```

<a id="sym-1322289"></a>

## USceneComponent::GetRelativeRotation_DirectMutable

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4383 · function

```
FRotator & USceneComponent::GetRelativeRotation_DirectMutable()
```

Границы Ctags · строки 4383–4387

```
4385 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, RelativeRotation, this)
4386 Возвращает RelativeRotation
```

<a id="sym-1322290"></a>

## USceneComponent::SetRelativeRotation_Direct

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4389 · function

```
void USceneComponent::SetRelativeRotation_Direct(const FRotator NewRelativeRotation)
```

AST · строки 4389–4392

```
4391 Записывает в GetRelativeRotation_DirectMutable() значение NewRelativeRotation
```

<a id="sym-1322291"></a>

## USceneComponent::GetRelativeScale3D_DirectMutable

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4394 · function

```
FVector & USceneComponent::GetRelativeScale3D_DirectMutable()
```

Границы Ctags · строки 4394–4398

```
4396 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, RelativeScale3D, this)
4397 Возвращает RelativeScale3D
```

<a id="sym-1322292"></a>

## USceneComponent::SetRelativeScale3D_Direct

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4400 · function

```
void USceneComponent::SetRelativeScale3D_Direct(const FVector NewRelativeScale3D)
```

AST · строки 4400–4403

```
4402 Записывает в GetRelativeScale3D_DirectMutable() значение NewRelativeScale3D
```

<a id="sym-1322293"></a>

## USceneComponent::SetUsingAbsoluteLocation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4405 · function

```
void USceneComponent::SetUsingAbsoluteLocation(bool bInAbsoluteLocation)
```

AST · строки 4405–4409

```
4407 Записывает в bAbsoluteLocation значение bInAbsoluteLocation
4408 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bAbsoluteLocation, this)
```

<a id="sym-1322294"></a>

## USceneComponent::SetUsingAbsoluteRotation

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4411 · function

```
void USceneComponent::SetUsingAbsoluteRotation(bool bInAbsoluteRotation)
```

AST · строки 4411–4415

```
4413 Записывает в bAbsoluteRotation значение bInAbsoluteRotation
4414 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bAbsoluteRotation, this)
```

<a id="sym-1322295"></a>

## USceneComponent::SetUsingAbsoluteScale

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4417 · function

```
void USceneComponent::SetUsingAbsoluteScale(bool bInAbsoluteScale)
```

AST · строки 4417–4421

```
4419 Записывает в bAbsoluteScale значение bInAbsoluteScale
4420 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bAbsoluteScale, this)
```

<a id="sym-1322296"></a>

## USceneComponent::SetAttachParent

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4423 · function

```
void USceneComponent::SetAttachParent(USceneComponent * NewAttachParent)
```

AST · строки 4423–4427

```
4425 Записывает в AttachParent значение NewAttachParent
4426 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, AttachParent, this)
```

<a id="sym-1322297"></a>

## USceneComponent::SetAttachSocketName

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4429 · function

```
void USceneComponent::SetAttachSocketName(FName NewSocketName)
```

AST · строки 4429–4433

```
4431 Записывает в AttachSocketName значение NewSocketName
4432 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, AttachSocketName, this)
```

<a id="sym-1322298"></a>

## USceneComponent::ModifiedAttachChildren

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4435 · function

```
void USceneComponent::ModifiedAttachChildren()
```

Передаёт управление MARK_PROPERTY_DIRTY_FROM_NAME с аргументами USceneComponent, AttachChildren, this. Сам вызов записан как отдельная инструкция.

AST · строки 4435–4438

```
4437 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, AttachChildren, this)
```

<a id="sym-1322299"></a>

## USceneComponent::SetShouldBeAttached

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4440 · function

```
void USceneComponent::SetShouldBeAttached(bool bNewShouldBeAttached)
```

AST · строки 4440–4444

```
4442 Записывает в bShouldBeAttached значение bNewShouldBeAttached
4443 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bShouldBeAttached, this)
```

<a id="sym-1322300"></a>

## USceneComponent::SetShouldSnapLocationWhenAttached

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4446 · function

```
void USceneComponent::SetShouldSnapLocationWhenAttached(bool bShouldSnapLocation)
```

AST · строки 4446–4450

```
4448 Записывает в bShouldSnapLocationWhenAttached значение bShouldSnapLocation
4449 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bShouldSnapLocationWhenAttached, this)
```

<a id="sym-1322301"></a>

## USceneComponent::SetShouldSnapRotationWhenAttached

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4452 · function

```
void USceneComponent::SetShouldSnapRotationWhenAttached(bool bShouldSnapRotation)
```

AST · строки 4452–4456

```
4454 Записывает в bShouldSnapRotationWhenAttached значение bShouldSnapRotation
4455 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bShouldSnapRotationWhenAttached, this)
```

<a id="sym-1322302"></a>

## USceneComponent::SetShouldSnapScaleWhenAttached

Source/Runtime/Engine/Private/Components/SceneComponent.cpp, строка 4458 · function

```
void USceneComponent::SetShouldSnapScaleWhenAttached(bool bShouldSnapScale)
```

AST · строки 4458–4462

```
4460 Записывает в bShouldSnapScaleWhenAttached значение bShouldSnapScale
4461 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USceneComponent, bShouldSnapScaleWhenAttached, this)
```

<a id="sym-1322303"></a>

## FShapeComponentCustomVersion::FShapeComponentCustomVersion

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 37 · function

```
FShapeComponentCustomVersion::FShapeComponentCustomVersion()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1322304"></a>

## UShapeComponent::UShapeComponent

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 45 · function

```
UShapeComponent::UShapeComponent(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 45–75

```
46 Инициализирует — : Super(ObjectInitializer)
48 Объявляет — static const FName CollisionProfileName("OverlapAllDynamic");
49 Вызывает SetCollisionProfileName(CollisionProfileName)
50 Записывает в BodyInstance.bAutoWeld значение true
52 Записывает в bHiddenInGame значение true
53 Записывает в bCastDynamicShadow значение false
54 Записывает в bExcludeFromLightAttachmentGroup значение true
55 Записывает в ShapeColor значение FColor(223, 149, 157, 255)
56 Записывает в bShouldCollideWhenPlacing значение false
58 Записывает в bUseArchetypeBodySetup значение !IsTemplate()
60 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
61 Записывает в bCanEverAffectNavigation значение true
62 Записывает в bDynamicObstacle значение false
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AreaClass = FNavigationSystem::GetDefaultObstacleArea();
67   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
71 Вызывает SetIgnoreStreamingManagerUpdate(true)
73 Записывает в bUseSystemDefaultObstacleAreaClass значение true
74 Записывает в AreaClassOverride значение nullptr
```

<a id="sym-1322305"></a>

## UShapeComponent::SetLineThickness

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 77 · function

```
void UShapeComponent::SetLineThickness(float Thickness)
```

AST · строки 77–81

```
79 Записывает в LineThickness значение Thickness
80 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322306"></a>

## UShapeComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 83 · function

```
FPrimitiveSceneProxy * UShapeComponent::CreateSceneProxy()
```

AST · строки 83–87

```
85 Вызывает check( false && "Subclass needs to Implement this" )
86 Возвращает NULL
```

<a id="sym-1322307"></a>

## UShapeComponent::CalcBounds

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 89 · function

```
FBoxSphereBounds UShapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 89–93

```
91 Вызывает check( false && "Subclass needs to Implement this" )
92 Возвращает FBoxSphereBounds()
```

<a id="sym-1322308"></a>

## UShapeComponent::UpdateBodySetup

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 95 · function

```
void UShapeComponent::UpdateBodySetup()
```

Передаёт управление check с аргументами  false && "Subclass needs to Implement this" . Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает check( false && "Subclass needs to Implement this" )
```

<a id="sym-1322309"></a>

## UShapeComponent::GetBodySetup

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 100 · function

```
UBodySetup * UShapeComponent::GetBodySetup()
```

AST · строки 100–104

```
102 Вызывает UpdateBodySetup()
103 Возвращает ShapeBodySetup
```

<a id="sym-1322310"></a>

## UShapeComponent::Serialize

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 106 · function

```
void UShapeComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 106–146

```
108 Вызывает Super::Serialize(Ar)
110 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
111   Если (Ar.IsMigratingRemoteObjects() && Ar.IsLoading())
117     Если (ShapeBodySetup.GetResidence() == EResidence::Remote)
119       Записывает в ShapeBodySetup значение nullptr
124 Ветка препроцессора — #if WITH_EDITOR
125   Вызывает Ar.UsingCustomVersion(FShapeComponentCustomVersion::GUID)
127   Если (Ar.IsLoading())
129     Объявляет — const int32 Version = Ar.CustomVer(FShapeComponentCustomVersion::GUID);
135     Если (Version < FShapeComponentCustomVersion::AreaClassRework)
138       Записывает в bUseSystemDefaultObstacleAreaClass значение false
140       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AreaClassOverride = AreaClass;
142       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322311"></a>

## UShapeComponent::DeclareConstructClasses

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 149 · function

```
void UShapeComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 149–153

```
151 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
152 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UBodySetup::StaticClass()))
```

<a id="sym-1322312"></a>

## UShapeComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 157 · function

```
void UShapeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 157–165

```
159 Если (!IsTemplate())
161   Вызывает UpdateBodySetup()
164 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1322313"></a>

## UShapeComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 168 · function

```
bool UShapeComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

Возвращает результат применения оператора ! к bDynamicObstacle.

AST · строки 168–171

```
170 Возвращает !bDynamicObstacle
```

<a id="sym-1322314"></a>

## UShapeComponent::GetNavigationData

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 173 · function

```
void UShapeComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 173–181

```
175 Вызывает Super::GetNavigationData(Data)
177 Если (bDynamicObstacle)
179   Вызывает Data.Modifiers.CreateAreaModifiers(this, GetDesiredAreaClass())
```

<a id="sym-1322315"></a>

## UShapeComponent::IsNavigationRelevant

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 183 · function

```
bool UShapeComponent::IsNavigationRelevant() const
```

AST · строки 183–189

```
188 Возвращает (bDynamicObstacle && CanEverAffectNavigation()) || Super::IsNavigationRelevant()
```

<a id="sym-1322316"></a>

## UShapeComponent::GetDesiredAreaClass

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 191 · function

```
TSubclassOf<class UNavAreaBase> UShapeComponent::GetDesiredAreaClass() const
```

AST · строки 191–194

```
193 Возвращает bUseSystemDefaultObstacleAreaClass ? FNavigationSystem::GetDefaultObstacleArea() : AreaClassOverride
```

<a id="sym-1322317"></a>

## UShapeComponent::SetAreaClassOverride

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 196 · function

```
void UShapeComponent::SetAreaClassOverride(TSubclassOf<class UNavAreaBase> InAreaClassOverride)
```

AST · строки 196–200

```
198 Записывает в AreaClassOverride значение InAreaClassOverride
199 Записывает в bUseSystemDefaultObstacleAreaClass значение false
```

<a id="sym-1322318"></a>

## UShapeComponent::SetUseSystemDefaultObstacleAreaClass

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 202 · function

```
void UShapeComponent::SetUseSystemDefaultObstacleAreaClass()
```

Выполняет присваивание bUseSystemDefaultObstacleAreaClass из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в bUseSystemDefaultObstacleAreaClass значение true
```

<a id="sym-1322319"></a>

## UShapeComponent::AddShapeToGeomArray

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 207 · function

```
void UShapeComponent::AddShapeToGeomArray()
```

Границы Ctags · строки 207–207

```
207 Вызывает ShapeBodySetup->AggGeom.BoxElems.Add(FKBoxElem())
```

<a id="sym-1322320"></a>

## UShapeComponent::AddShapeToGeomArray

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 208 · function

```
void UShapeComponent::AddShapeToGeomArray()
```

Границы Ctags · строки 208–208

```
208 Вызывает ShapeBodySetup->AggGeom.SphereElems.Add(FKSphereElem())
```

<a id="sym-1322321"></a>

## UShapeComponent::AddShapeToGeomArray

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 209 · function

```
void UShapeComponent::AddShapeToGeomArray()
```

Границы Ctags · строки 209–209

```
209 Вызывает ShapeBodySetup->AggGeom.SphylElems.Add(FKSphylElem())
```

<a id="sym-1322322"></a>

## UShapeComponent::SetShapeToNewGeom

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 212 · function

```
void UShapeComponent::SetShapeToNewGeom(const FPhysicsShapeHandle & Shape)
```

Границы Ctags · строки 212–215

```
214 Вызывает FPhysicsInterface::SetUserData(Shape, (void*)ShapeBodySetup->AggGeom.BoxElems[0].GetUserData())
```

<a id="sym-1322323"></a>

## UShapeComponent::SetShapeToNewGeom

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 218 · function

```
void UShapeComponent::SetShapeToNewGeom(const FPhysicsShapeHandle & Shape)
```

Границы Ctags · строки 218–221

```
220 Вызывает FPhysicsInterface::SetUserData(Shape, (void*)ShapeBodySetup->AggGeom.SphereElems[0].GetUserData())
```

<a id="sym-1322324"></a>

## UShapeComponent::SetShapeToNewGeom

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 224 · function

```
void UShapeComponent::SetShapeToNewGeom(const FPhysicsShapeHandle & Shape)
```

Границы Ctags · строки 224–227

```
226 Вызывает FPhysicsInterface::SetUserData(Shape, (void*)ShapeBodySetup->AggGeom.SphylElems[0].GetUserData())
```

<a id="sym-1322325"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 230 · function

```
void UShapeComponent::CreateShapeBodySetupIfNeeded()
```

AST · строки 230–276

```
232 Если (!IsValid(ShapeBodySetup))
234   Записывает в ShapeBodySetup значение NewObject<UBodySetup>(this, NAME_None, RF_Transient)
235   Если (GUObjectArray.IsDisregardForGC(this))
237     Вызывает ShapeBodySetup->AddToRoot()
241   Вызывает ShapeBodySetup->AddToCluster(this)
244   Если (ShapeBodySetup->HasAnyInternalFlags(EInternalObjectFlags::Async) && GUObjectClusters.GetObjectCluster(ShapeBodySetup))
246     Вызывает ShapeBodySetup->ClearInternalFlags(EInternalObjectFlags::Async)
249   Записывает в ShapeBodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
250   Вызывает AddShapeToGeomArray<ShapeElemType>()
251   Записывает в ShapeBodySetup->bNeverNeedsCookedCollisionData значение true
252   Записывает в bUseArchetypeBodySetup значение false
255   Записывает в BodyInstance.BodySetup значение ShapeBodySetup
257   Если (BodyInstance.IsValidBodyInstance())
259     Вызывает FPhysicsCommand::ExecuteWrite(BodyInstance.GetPhysicsActorWeldRoot(), [this](const FPhysicsActorHandle& Actor) { TArray<FPhysicsShapeHandle> Shapes; BodyInstance.GetAllShapes_AssumesLocked(Shapes); for(FPhysicsShapeHandle& Shape : Shapes) //The reason we iterate is we may have multiple scenes and thus multiple shapes, but they are all pointing to the same geometry { //Update shape with the new body setup. Make sure to only update shapes owned by this body instance if(BodyInstance.IsShapeBoundToBody(Shape)) { SetShapeToNewGeom<ShapeElemType>(Shape); } } })
```

<a id="sym-1322326"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded::__anon47059b510102

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 260 · function

```
UShapeComponent::CreateShapeBodySetupIfNeeded::__anon47059b510102(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 260–272

```
259 Захват лямбды — [this]
261 Объявляет — TArray<FPhysicsShapeHandle> Shapes;
262 Вызывает BodyInstance.GetAllShapes_AssumesLocked(Shapes)
264 Перебор — for(FPhysicsShapeHandle& Shape : Shapes) //The reason we iterate is we may have multiple scenes and thus multiple shapes, but they are all pointing to the same geometry
267   Если (BodyInstance.IsShapeBoundToBody(Shape))
269     Вызывает SetShapeToNewGeom<ShapeElemType>(Shape)
```

<a id="sym-1322327"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 279 · prototype

```
void UShapeComponent::CreateShapeBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322325)

Комментарий исходника

```
Explicit instantiation of the different shape components
```

<a id="sym-1322328"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 280 · prototype

```
void UShapeComponent::CreateShapeBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322325)

<a id="sym-1322329"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded

Source/Runtime/Engine/Private/Components/ShapeComponent.cpp, строка 281 · prototype

```
void UShapeComponent::CreateShapeBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322325)

<a id="sym-1322330"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 72 · prototype

```
LLM_DEFINE_TAG(SkeletalMesh_TransformData)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1322331"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 124 · prototype

```
DEFINE_STAT(STAT_AnimSpawnTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1322332"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 125 · prototype

```
DEFINE_STAT(STAT_PostAnimEvaluation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1322333"></a>

## UE::Private::GraphContainsSetSkeletalMeshAssetNode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 152 · prototype

```
bool UE::Private::GraphContainsSetSkeletalMeshAssetNode(UEdGraph * Graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1322334"></a>

## SkeletalMeshUCSModifiedDataCleanupHelper::CleanupData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 157 · function

```
void SkeletalMeshUCSModifiedDataCleanupHelper::CleanupData(USkeletalMeshComponent * Component)
```

AST · строки 157–224

```
159 Объявляет — static const FName SkeletalMeshPropertyName("SkeletalMesh");
161 Объявляет — AActor* OwningActor = Component->GetOwner();
162 Если (!OwningActor || !OwningActor->GetLevel())
164   Завершает вызов без значения
167 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(OwningActor->GetClass()->ClassGeneratedBy);
168 Если (!Blueprint)
170   Завершает вызов без значения
173 Объявляет — UEdGraph* CSGraph = FBlueprintEditorUtils::FindUserConstructionScript(Blueprint);
174 Если (!CSGraph || UE::Private::GraphContainsSetSkeletalMeshAssetNode(CSGraph))
176   Завершает вызов без значения
180 Объявляет — UClass* ComponentClass = Component->GetClass();
181 Объявляет — FProperty* MeshAssetProperty = ComponentClass->FindPropertyByName(SkeletalMeshPropertyName);
182 Если (MeshAssetProperty)
184   Объявляет — UObject* ComponentArchetype = Component->GetArchetype();
185   Объявляет — uint8* DataPtr = MeshAssetProperty->ContainerPtrToValuePtr<uint8>((uint8*)Component);
186   Объявляет — uint8* DefaultValue = MeshAssetProperty->ContainerPtrToValuePtrForDefaults<uint8>(ComponentClass, (uint8*)ComponentArchetype);
188   Если (MeshAssetProperty->Identical(DataPtr, DefaultValue, PPF_DeepCompareInstances))
190     Завершает вызов без значения
194 Объявляет — bool bFoundUCSEntry = false;
195 Объявляет — TArray<FSimpleMemberReference> UCSModifiedProperties;
198 Объявляет — UE::TRWScopeLock Lock(Component->AllUCSModifiedPropertiesLock, SLT_Write);
199 Объявляет — TArray<FSimpleMemberReference>* UCSModifiedPropertiesPtr = Component->AllUCSModifiedProperties.Find(Component);
200 Если (UCSModifiedPropertiesPtr)
202   Цикл — for (int32 Index = 0; Index < UCSModifiedPropertiesPtr->Num(); Index++)
204     Объявляет — FSimpleMemberReference& Reference = (*UCSModifiedPropertiesPtr)[Index];
205     Если (Reference.MemberName == SkeletalMeshPropertyName)
207       Записывает в bFoundUCSEntry значение true
208       Записывает в UCSModifiedProperties значение *UCSModifiedPropertiesPtr
209       Вызывает UCSModifiedProperties.RemoveAt(Index)
210       Выходит из ближайшего цикла или switch — break;
215 Если (bFoundUCSEntry)
217   Вызывает Component->AllUCSModifiedProperties.Remove(Component)
218   Если (UCSModifiedProperties.Num() > 0)
220     Вызывает Component->AllUCSModifiedProperties.Add(Component, MoveTemp(UCSModifiedProperties))
```

<a id="sym-1322335"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 229 · prototype

```
CSV_DEFINE_CATEGORY(AnimationParallelEvaluation,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1322336"></a>

## FParallelAnimationEvaluationStats::Get

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 232 · function

```
FParallelAnimationEvaluationStats & FParallelAnimationEvaluationStats::Get()
```

Границы Ctags · строки 232–236

```
234 Объявляет — static FParallelAnimationEvaluationStats Stats;
235 Возвращает Stats
```

<a id="sym-1322337"></a>

## FParallelAnimationEvaluationStats::AddTiming

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 238 · function

```
void FParallelAnimationEvaluationStats::AddTiming(float Value)
```

AST · строки 238–244

```
240 Вызывает AtomicFloatAddRelaxed(TotalTime, Value)
241 Вызывает AtomicFloatMinRelaxed(MinTime, Value)
242 Вызывает AtomicFloatMaxRelaxed(MaxTime, Value)
243 Вызывает NumberOfTasks.fetch_add(1, std::memory_order_release)
```

<a id="sym-1322338"></a>

## FParallelAnimationEvaluationStats::FParallelAnimationEvaluationStats

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 247 · function

```
FParallelAnimationEvaluationStats::FParallelAnimationEvaluationStats()
```

AST · строки 247–254

```
249 Записывает в EndOfFrameHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FParallelAnimationEvaluationStats::OnEndFrame)
250 Вызывает MinTime.store(TNumericLimits<float>::Max(), std::memory_order_relaxed)
251 Вызывает MaxTime.store(0.f, std::memory_order_relaxed)
252 Вызывает TotalTime.store(0.f, std::memory_order_relaxed)
253 Вызывает NumberOfTasks.store(0, std::memory_order_release)
```

<a id="sym-1322339"></a>

## FParallelAnimationEvaluationStats::~FParallelAnimationEvaluationStats

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 256 · function

```
FParallelAnimationEvaluationStats::~FParallelAnimationEvaluationStats()
```

Передаёт управление FCoreDelegates::OnEndFrame.Remove с аргументами EndOfFrameHandle. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameHandle)
```

<a id="sym-1322340"></a>

## FParallelAnimationEvaluationStats::OnEndFrame

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 261 · function

```
void FParallelAnimationEvaluationStats::OnEndFrame()
```

AST · строки 261–284

```
264 Объявляет — const int32 NumTasks = NumberOfTasks.load(std::memory_order_acquire);
265 Если (NumTasks > 0)
267   Объявляет — const float Min = MinTime.load(std::memory_order_relaxed);
268   Объявляет — const float Max = MaxTime.load(std::memory_order_relaxed);
269   Объявляет — const float Total = TotalTime.load(std::memory_order_relaxed);
270   Объявляет — const float AvgTime = FMath::IsNearlyZero(Total) ? 0.f : Total / NumTasks;
272   Вызывает CSV_CUSTOM_STAT(AnimationParallelEvaluation, TotalTaskTime, Total, ECsvCustomStatOp::Set)
273   Вызывает CSV_CUSTOM_STAT(AnimationParallelEvaluation, AverageTaskTime, AvgTime, ECsvCustomStatOp::Set)
274   Вызывает CSV_CUSTOM_STAT(AnimationParallelEvaluation, NumberOfTasks, NumTasks, ECsvCustomStatOp::Set)
276   Вызывает CSV_CUSTOM_STAT(AnimationParallelEvaluation, MinTaskTime, Min, ECsvCustomStatOp::Set)
277   Вызывает CSV_CUSTOM_STAT(AnimationParallelEvaluation, MaxTaskTime, Max, ECsvCustomStatOp::Set)
280 Вызывает MinTime.store(TNumericLimits<float>::Max(), std::memory_order_relaxed)
281 Вызывает MaxTime.store(0.f, std::memory_order_relaxed)
282 Вызывает TotalTime.store(0.f, std::memory_order_relaxed)
283 Вызывает NumberOfTasks.store(0, std::memory_order_release)
```

<a id="sym-1322341"></a>

## FParallelAnimationEvaluationStats::AtomicFloatAddRelaxed

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 286 · function

```
void FParallelAnimationEvaluationStats::AtomicFloatAddRelaxed(std::atomic<float> & Atomic,float Value)
```

AST · строки 286–294

```
288 Объявляет — float OldAtomic = Atomic.load(std::memory_order_relaxed);
289 Объявляет — float NewAtomic;
290 Тело цикла — do
292   Записывает в NewAtomic значение OldAtomic + Value
290 Условие продолжения — (!Atomic.compare_exchange_weak(OldAtomic, NewAtomic, std::memory_order_relaxed))
```

<a id="sym-1322342"></a>

## FParallelAnimationEvaluationStats::AtomicFloatMinRelaxed

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 296 · function

```
void FParallelAnimationEvaluationStats::AtomicFloatMinRelaxed(std::atomic<float> & Atomic,float Value)
```

AST · строки 296–304

```
298 Объявляет — float OldAtomic = Atomic.load(std::memory_order_relaxed);
299 Объявляет — float NewAtomic;
300 Тело цикла — do
302   Записывает в NewAtomic значение (OldAtomic < Value) ? OldAtomic : Value
300 Условие продолжения — (!Atomic.compare_exchange_weak(OldAtomic, NewAtomic, std::memory_order_relaxed))
```

<a id="sym-1322343"></a>

## FParallelAnimationEvaluationStats::AtomicFloatMaxRelaxed

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 306 · function

```
void FParallelAnimationEvaluationStats::AtomicFloatMaxRelaxed(std::atomic<float> & Atomic,float Value)
```

AST · строки 306–314

```
308 Объявляет — float OldAtomic = Atomic.load(std::memory_order_relaxed);
309 Объявляет — float NewAtomic;
310 Тело цикла — do
312   Записывает в NewAtomic значение (OldAtomic < Value) ? Value : OldAtomic
310 Условие продолжения — (!Atomic.compare_exchange_weak(OldAtomic, NewAtomic, std::memory_order_relaxed))
```

<a id="sym-1322344"></a>

## __anon9401cb820102

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 326 · function

```
void __anon9401cb820102()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Вызывает FParallelAnimationEvaluationStats::Get()
```

<a id="sym-1322345"></a>

## FParallelAnimationEvaluationTask::FParallelAnimationEvaluationTask

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 337 · function

```
FParallelAnimationEvaluationTask::FParallelAnimationEvaluationTask(TWeakObjectPtr<USkeletalMeshComponent> InSkeletalMeshComponent)
```

AST · строки 337–340

```
338 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent)
339 Пустое тело функции.
```

<a id="sym-1322346"></a>

## FParallelAnimationEvaluationTask::GetStatId

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 342 · function

```
TStatId FParallelAnimationEvaluationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FParallelAnimationEvaluationTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FParallelAnimationEvaluationTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1322347"></a>

## FParallelAnimationEvaluationTask::GetDesiredThread

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 346 · function

```
ENamedThreads::Type FParallelAnimationEvaluationTask::GetDesiredThread()
```

Возвращает результат CPrio_ParallelAnimationEvaluationTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает CPrio_ParallelAnimationEvaluationTask.Get()
```

<a id="sym-1322348"></a>

## FParallelAnimationEvaluationTask::GetSubsequentsMode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 350 · function

```
ESubsequentsMode::Type FParallelAnimationEvaluationTask::GetSubsequentsMode()
```

Границы Ctags · строки 350–353

```
352 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1322349"></a>

## FParallelAnimationEvaluationTask::DoTask

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 355 · function

```
void FParallelAnimationEvaluationTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 355–384

```
357 Если (USkeletalMeshComponent* Comp = SkeletalMeshComponent.Get())
359   Вызывает UE_LOG_CONTEXT("SkeletalMeshComponent", FSoftObjectPath(Comp))
360   Объявляет — FScopedFTZFloatMode FTZ;
362   Объявляет — FScopeCycleCounterUObject ContextScope(Comp);
363   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
364     Объявляет — float Stall = CVarStallParallelAnimation.GetValueOnAnyThread();
365     Если (Stall > 0.0f)
367       Вызывает FPlatformProcess::Sleep(Stall / 1000.0f)
370   Если (CurrentThread != ENamedThreads::GameThread)
372     Вызывает GInitRunaway()
375   Ветка препроцессора — #if !UE_BUILD_SHIPPING
376     Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
377     Вызывает Comp->ParallelAnimationEvaluation()
378     Объявляет — const float EvaluationTimeMS = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartTime);
379     Вызывает FParallelAnimationEvaluationStats::Get().AddTiming(EvaluationTimeMS)
380     Ветка препроцессора — #else
381       Вызывает Comp->ParallelAnimationEvaluation()
```

<a id="sym-1322350"></a>

## FParallelAnimationCompletionTask::FParallelAnimationCompletionTask

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 392 · function

```
FParallelAnimationCompletionTask::FParallelAnimationCompletionTask(TWeakObjectPtr<USkeletalMeshComponent> InSkeletalMeshComponent)
```

AST · строки 392–395

```
393 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent)
394 Пустое тело функции.
```

<a id="sym-1322351"></a>

## FParallelAnimationCompletionTask::GetStatId

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 397 · function

```
TStatId FParallelAnimationCompletionTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FParallelAnimationCompletionTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FParallelAnimationCompletionTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1322352"></a>

## FParallelAnimationCompletionTask::GetDesiredThread

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 401 · function

```
ENamedThreads::Type FParallelAnimationCompletionTask::GetDesiredThread()
```

AST · строки 401–408

```
403 Если (GParallelAnimCompletionTaskHighPriority)
405   Возвращает static_cast<ENamedThreads::Type>(ENamedThreads::GameThread | ENamedThreads::HighTaskPriority)
407 Возвращает ENamedThreads::GameThread
```

<a id="sym-1322353"></a>

## FParallelAnimationCompletionTask::GetSubsequentsMode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 409 · function

```
ESubsequentsMode::Type FParallelAnimationCompletionTask::GetSubsequentsMode()
```

AST · строки 409–412

```
411 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1322354"></a>

## FParallelAnimationCompletionTask::DoTask

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 414 · function

```
void FParallelAnimationCompletionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 414–432

```
416 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimGameThreadTime)
417 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Animation)
419 Если (USkeletalMeshComponent* Comp = SkeletalMeshComponent.Get())
421   Объявляет — FScopedFTZFloatMode FTZ;
423   Объявляет — FScopeCycleCounterUObject ComponentScope(Comp);
424   Объявляет — FScopeCycleCounterUObject MeshScope(Comp->GetSkeletalMeshAsset());
426   Если (IsValidRef(Comp->ParallelAnimationEvaluationTask))
428     Объявляет — const bool bPerformPostAnimEvaluation = true;
429     Вызывает Comp->CompleteParallelAnimationEvaluation(bPerformPostAnimEvaluation)
```

<a id="sym-1322355"></a>

## USkeletalMeshComponent::USkeletalMeshComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 435 · function

```
USkeletalMeshComponent::USkeletalMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 435–526

```
436 Инициализирует — : Super(ObjectInitializer)
438 Записывает в bAutoActivate значение true
439 Записывает в PrimaryComponentTick.bCanEverTick значение true
440 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение false
441 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
443 Записывает в bWantsInitializeComponent значение true
444 Записывает в GlobalAnimRateScale значение 1.0f
445 Записывает в bNoSkeletonUpdate значение false
446 Записывает в VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
447 Записывает в KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipSimulatingBones
448 Записывает в PhysicsTransformUpdateMode значение EPhysicsTransformUpdateMode::SimulationUpatesComponentTransform
449 Вызывает SetGenerateOverlapEvents(false)
450 Записывает в LineCheckBoundsScale значение FVector(1.0f, 1.0f, 1.0f)
452 Записывает в EndPhysicsTickFunction.TickGroup значение TG_EndPhysics
453 Записывает в EndPhysicsTickFunction.bCanEverTick значение true
454 Записывает в EndPhysicsTickFunction.bStartWithTickEnabled значение true
455 Записывает в EndPhysicsTickFunction.bRunTransactionally значение true
457 Записывает в ClothTickFunction.TickGroup значение TG_PrePhysics
458 Записывает в ClothTickFunction.EndTickGroup значение TG_PostPhysics
459 Записывает в ClothTickFunction.bCanEverTick значение true
462 Записывает в ClothEndTickFunction.TickGroup значение TG_LastDemotable
463 Записывает в ClothEndTickFunction.EndTickGroup значение TG_LastDemotable
464 Записывает в ClothEndTickFunction.bCanEverTick значение true
465 Записывает в ClothEndTickFunction.bStartWithTickEnabled значение true
467 Записывает в bWaitForParallelClothTask значение false
468 Записывает в bNotifySyncComponentToRBPhysics значение false
470 Записывает в ClothMaxDistanceScale значение 1.0f
471 Записывает в bResetAfterTeleport значение true
472 Записывает в TeleportDistanceThreshold значение 300.0f
473 Записывает в TeleportRotationThreshold значение 0.0f
474 Записывает в ClothBlendWeight значение 1.0f
476 Записывает в ClothTeleportMode значение EClothingTeleportMode::None
477 Записывает в PrevRootBoneMatrix значение GetBoneMatrix(0)
478 Записывает в PrevRootRigidBodyScale значение FVector3f(GetRelativeScale3D())
481 Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
482 Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
484 Записывает в bBindClothToLeaderComponent значение false
485 Записывает в bClothingSimulationSuspended значение false
487 Ветка препроцессора — #if WITH_EDITORONLY_DATA
488   Записывает в DefaultPlayRate_DEPRECATED значение 1.0f
489   Записывает в bDefaultPlaying_DEPRECATED значение true
490   Записывает в bOverrideDefaultAnimatingRig значение false
492 Записывает в bEnablePhysicsOnDedicatedServer значение UPhysicsSettings::Get()->bSimulateSkeletalMeshOnDedicatedServer
493 Записывает в bEnableUpdateRateOptimizations значение false
494 Записывает в RagdollAggregateThreshold значение UPhysicsSettings::Get()->RagdollAggregateThreshold
496 Записывает в bSuppressNotifyEventDispatch значение false
498 Записывает в bUpdateMeshWhenKinematic значение false
499 Записывает в bEnableAnimation значение true
501 Записывает в LastPoseTickFrame значение 0u
503 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
505 Записывает в bTickInEditor значение true
507 Записывает в CachedAnimCurveUidVersion значение 0
508 Вызывает ResetRootBodyIndex()
510 Записывает в bAllowClothActors значение true
511 Записывает в bPostEvaluatingAnimation значение false
512 Записывает в bValidMeshPoseTransformsUpToDate значение false
513 Записывает в bDisableAnimDynamicsAnimNode значение false
514 Записывает в bAllowAnimCurveEvaluation значение true
515 Записывает в bDisablePostProcessBlueprint значение false
518 Записывает в bUpdateOverlapsOnAnimationFinalize значение true
520 Записывает в bPropagateCurvesToFollowers значение false
522 Записывает в bSkipKinematicUpdateWhenInterpolating значение false
523 Записывает в bSkipBoundsUpdateWhenInterpolating значение false
525 Записывает в DeferredKinematicUpdateIndex значение INDEX_NONE
```

<a id="sym-1322356"></a>

## USkeletalMeshComponent::GetSkeletalMeshAsset

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 528 · function

```
USkeletalMesh * USkeletalMeshComponent::GetSkeletalMeshAsset() const
```

AST · строки 528–531

```
530 Возвращает Cast<USkeletalMesh>(GetSkinnedAsset())
```

<a id="sym-1322357"></a>

## USkeletalMeshComponent::RefreshSkeletalMeshAsset

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 533 · function

```
void USkeletalMeshComponent::RefreshSkeletalMeshAsset()
```

AST с фрагментами · строки 533–541

```
535 Ветка препроцессора — #if WITH_EDITORONLY_DATA
536   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyIfSkinnedAssetChanged();
538   Записывает в SkeletalMeshAsset значение GetSkeletalMeshAsset()
539   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322358"></a>

## USkeletalMeshComponent::GetSharedRequiredBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 543 · function

```
TSharedPtr<FBoneContainer> USkeletalMeshComponent::GetSharedRequiredBones()
```

AST · строки 543–551

```
545 Если (!SharedRequiredBones)
547   Записывает в SharedRequiredBones значение MakeShared<FBoneContainer>()
550 Возвращает SharedRequiredBones
```

<a id="sym-1322359"></a>

## USkeletalMeshComponent::Serialize

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 553 · function

```
void USkeletalMeshComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 553–654

```
555 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
556 Ветка препроцессора — #if WITH_EDITORONLY_DATA
557   Если (Ar.IsSaving())
559     Если ((NULL != AnimationBlueprint_DEPRECATED) && (NULL == AnimBlueprintGeneratedClass))
561       Записывает в AnimBlueprintGeneratedClass значение Cast<UAnimBlueprintGeneratedClass>(AnimationBlueprint_DEPRECATED->GeneratedClass)
566 Вызывает Super::Serialize(Ar)
568 Ветка препроцессора — #if WITH_EDITOR
575   Если (Ar.IsLoading())
577     Если (CreationMethod == EComponentCreationMethod::SimpleConstructionScript || CreationMethod == EComponentCreationMethod::UserConstructionScript)
579       Объявляет — FEngineVersionBase ArVersion = Ar.EngineVer();
580       Объявляет — uint16 Major = ArVersion.GetMajor();
581       Объявляет — uint16 Minor = ArVersion.GetMinor();
582       Объявляет — uint16 Patch = ArVersion.GetPatch();
583       Если (Major == 5 && ((GExtendSkeletalMeshDataCleanupRange && Minor == 6 && Patch == 0) || (Minor == 5 && (Patch == 0 || Patch == 1))))
585         Вызывает SkeletalMeshUCSModifiedDataCleanupHelper::CleanupData(this)
592 Если (Ar.IsCountingMemory())
594   Вызывает BoneSpaceTransforms.CountBytes(Ar)
595   Вызывает RequiredBones.CountBytes(Ar)
598 Если (Ar.UEVer() < VER_UE4_REMOVE_SKELETALMESH_COMPONENT_BODYSETUP_SERIALIZATION)
601   Если (bEnablePerPolyCollision)
603     Операция — Ar << BodySetup
609 Если (BodyInstance.bSimulatePhysics)
611   Записывает в bBlendPhysics значение true
614 Ветка препроцессора — #if WITH_EDITORONLY_DATA
615   Если (Ar.IsLoading() && (Ar.UEVer() < VER_UE4_EDITORONLY_BLUEPRINTS))
617     Если ((NULL != AnimationBlueprint_DEPRECATED))
620       Записывает в AnimBlueprintGeneratedClass значение Cast<UAnimBlueprintGeneratedClass>(AnimationBlueprint_DEPRECATED->GeneratedClass)
621       Записывает в AnimationBlueprint_DEPRECATED значение NULL
625   Если (Ar.IsLoading() && (Ar.UEVer() < VER_UE4_NO_ANIM_BP_CLASS_IN_GAMEPLAY_CODE))
627     Если (nullptr != AnimBlueprintGeneratedClass)
629       Записывает в AnimClass значение AnimBlueprintGeneratedClass
633   Если (Ar.IsLoading() && AnimBlueprintGeneratedClass)
635     Записывает в AnimBlueprintGeneratedClass значение nullptr
639 Если (Ar.IsLoading() && (Ar.UEVer() < VER_UE4_AUTO_WELDING))
641   Записывает в BodyInstance.bAutoWeld значение false
644 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
646 Ветка препроцессора — #if WITH_EDITORONLY_DATA
647   Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::RenameDisableAnimCurvesToAllowAnimCurveEvaluation)
649     Записывает в bAllowAnimCurveEvaluation значение !bDisableAnimCurves_DEPRECATED
653 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322360"></a>

## USkeletalMeshComponent::PostDuplicate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 656 · function

```
void USkeletalMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 656–661

```
658 Вызывает Super::PostDuplicate(bDuplicateForPIE)
660 Вызывает RefreshSkeletalMeshAsset()
```

<a id="sym-1322361"></a>

## USkeletalMeshComponent::PostLoad

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 663 · function

```
void USkeletalMeshComponent::PostLoad()
```

AST · строки 663–675

```
665 Вызывает Super::PostLoad()
668 Если (MinLodModel > 0)
670   Записывает в bOverrideMinLod значение true
674 Вызывает RefreshSkeletalMeshAsset()
```

<a id="sym-1322362"></a>

## USkeletalMeshComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 677 · function

```
void USkeletalMeshComponent::PostInitProperties()
```

AST · строки 677–690

```
679 Вызывает Super::PostInitProperties()
681 Если (!HasAnyFlags(RF_ClassDefaultObject))
683   Ветка препроцессора — #if WITH_EDITORONLY_DATA
684     Если (!GetDefault<UAnimBlueprintSettings>()->bAllowAnimBlueprints && AnimationMode == EAnimationMode::AnimationBlueprint)
686       Записывает в AnimationMode значение EAnimationMode::AnimationSingleNode
```

<a id="sym-1322363"></a>

## USkeletalMeshComponent::PostEditImport

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 693 · function

```
void USkeletalMeshComponent::PostEditImport()
```

AST · строки 693–699

```
695 Вызывает Super::PostEditImport()
698 Вызывает RefreshSkeletalMeshAsset()
```

<a id="sym-1322364"></a>

## USkeletalMeshComponent::PostMigrate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 703 · function

```
void USkeletalMeshComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

AST · строки 703–730

```
706 Объявляет — EAnimationMode::Type RestoreAnimationMode = AnimationMode;
707 Записывает в AnimationMode значение EAnimationMode::AnimationCustomMode
709 Вызывает Super::PostMigrate(MigrationContext)
711 Записывает в AnimationMode значение RestoreAnimationMode
713 Если (!HasValidPhysicsState())
717   Если (!bEnablePerPolyCollision)
719     Вызывает OnComponentPhysicsStateChanged.RemoveDynamic(this, &USkeletalMeshComponent::HandlePostMigrationPhysicsStateChanged)
721     Вызывает RegisterOnPhysicsCreatedDelegate(FOnSkelMeshPhysicsCreated::CreateLambda([WeakThis = TWeakObjectPtr<USkeletalMeshComponent>(this)]() { if (USkeletalMeshComponent* SKComponent = WeakThis.Get()) { SKComponent->HandlePostMigrationPhysicsStateChanged(SKComponent, EComponentPhysicsStateChange::Created); } }))
```

<a id="sym-1322365"></a>

## USkeletalMeshComponent::PostMigrate::__anon9401cb820202

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 722 · function

```
USkeletalMeshComponent::PostMigrate::__anon9401cb820202()
```

Лямбда AST · строки 722–727

```
721 Захват лямбды — [WeakThis = TWeakObjectPtr<USkeletalMeshComponent>(this)]
723 Если (USkeletalMeshComponent* SKComponent = WeakThis.Get())
725   Вызывает SKComponent->HandlePostMigrationPhysicsStateChanged(SKComponent, EComponentPhysicsStateChange::Created)
```

<a id="sym-1322366"></a>

## USkeletalMeshComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 733 · function

```
void USkeletalMeshComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 733–746

```
735 Вызывает Super::RegisterComponentTickFunctions(bRegister)
736 Объявляет — const bool bDoHiPri = CVarHiPriSkinnedMeshesTicks.GetValueOnGameThread() > 0;
737 Если (PrimaryComponentTick.bHighPriority != bDoHiPri)
741   Вызывает PrimaryComponentTick.SetPriorityIncludingPrerequisites(bDoHiPri)
744 Вызывает UpdateEndPhysicsTickRegisteredState()
745 Вызывает UpdateClothTickRegisteredState()
```

<a id="sym-1322367"></a>

## USkeletalMeshComponent::SetComponentTickEnabled

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 748 · function

```
void USkeletalMeshComponent::SetComponentTickEnabled(bool bEnabled)
```

AST · строки 748–758

```
750 Вызывает Super::SetComponentTickEnabled(bEnabled)
753 Если (!bEnabled)
755   Вызывает RegisterClothTick(false)
756   Вызывает RegisterClothEndTick(false)
```

<a id="sym-1322368"></a>

## USkeletalMeshComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 760 · function

```
void USkeletalMeshComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 760–765

```
762 Вызывает ClearAnimScriptInstance()
764 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-1322369"></a>

## USkeletalMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 768 · function

```
TStructOnScope<FActorComponentInstanceData> USkeletalMeshComponent::GetComponentInstanceData() const
```

AST · строки 768–771

```
770 Возвращает MakeStructOnScope<FActorComponentInstanceData, FSkeletalMeshComponentInstanceData>(this)
```

<a id="sym-1322370"></a>

## USkeletalMeshComponent::RegisterEndPhysicsTick

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 774 · function

```
void USkeletalMeshComponent::RegisterEndPhysicsTick(bool bRegister)
```

AST · строки 774–796

```
776 Если (bRegister != EndPhysicsTickFunction.IsTickFunctionRegistered())
778   Если (bRegister)
780     Объявляет — UWorld* World = GetWorld();
781     Если (World->EndPhysicsTickFunction.IsTickFunctionRegistered() && SetupActorComponentTickFunction(&EndPhysicsTickFunction))
783       Записывает в EndPhysicsTickFunction.Target значение this
785       Если (World != nullptr)
787         Вызывает EndPhysicsTickFunction.AddPrerequisite(World, World->EndPhysicsTickFunction)
791   Иначе
793     Вызывает EndPhysicsTickFunction.UnRegisterTickFunction()
```

<a id="sym-1322371"></a>

## USkeletalMeshComponent::RegisterClothTick

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 798 · function

```
void USkeletalMeshComponent::RegisterClothTick(bool bRegister)
```

AST · строки 798–816

```
800 Если (bRegister != ClothTickFunction.IsTickFunctionRegistered())
802   Если (bRegister)
804     Если (SetupActorComponentTickFunction(&ClothTickFunction))
806       Записывает в ClothTickFunction.Target значение this
807       Вызывает ClothTickFunction.AddPrerequisite(this, PrimaryComponentTick)
808       Вызывает ClothTickFunction.AddPrerequisite(this, EndPhysicsTickFunction)
811   Иначе
813     Вызывает ClothTickFunction.UnRegisterTickFunction()
```

<a id="sym-1322372"></a>

## USkeletalMeshComponent::RegisterClothEndTick

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 818 · function

```
void USkeletalMeshComponent::RegisterClothEndTick(bool bRegister)
```

AST · строки 818–835

```
820 Если (bRegister != ClothEndTickFunction.IsTickFunctionRegistered())
822   Если (bRegister)
824     Если (SetupActorComponentTickFunction(&ClothEndTickFunction))
826       Записывает в ClothEndTickFunction.Target значение this
827       Вызывает ClothEndTickFunction.AddPrerequisite(this, ClothTickFunction)
830   Иначе
832     Вызывает ClothEndTickFunction.UnRegisterTickFunction()
```

<a id="sym-1322373"></a>

## USkeletalMeshComponent::ShouldRunEndPhysicsTick

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 837 · function

```
bool USkeletalMeshComponent::ShouldRunEndPhysicsTick() const
```

AST · строки 837–841

```
839 Возвращает (bEnablePhysicsOnDedicatedServer || !IsNetMode(NM_DedicatedServer)) && // Early out if we are on a dedicated server and not running physics. ((IsSimulatingPhysics() && RigidBodyIsAwake()) || ShouldBlendPhysicsBones())
```

<a id="sym-1322374"></a>

## USkeletalMeshComponent::UpdateEndPhysicsTickRegisteredState

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 843 · function

```
void USkeletalMeshComponent::UpdateEndPhysicsTickRegisteredState()
```

AST · строки 843–846

```
845 Вызывает RegisterEndPhysicsTick(PrimaryComponentTick.IsTickFunctionRegistered() && ShouldRunEndPhysicsTick())
```

<a id="sym-1322375"></a>

## USkeletalMeshComponent::ShouldRunClothTick

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 848 · function

```
bool USkeletalMeshComponent::ShouldRunClothTick() const
```

AST · строки 848–866

```
850 Если (bClothingSimulationSuspended)
852   Возвращает false
855 Если (!CanSimulateClothing())
857   Возвращает false
860 Если (GetSkeletalMeshAsset()->HasActiveClothingAssetsForLOD(GetPredictedLODLevel()))
862   Возвращает true
865 Возвращает false
```

<a id="sym-1322376"></a>

## USkeletalMeshComponent::CanSimulateClothing

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 871 · function

```
bool USkeletalMeshComponent::CanSimulateClothing() const
```

AST · строки 871–889

```
873 Если (!GetSkeletalMeshAsset() || !bAllowClothActors || !CVarEnableClothPhysics.GetValueOnAnyThread())
875   Возвращает false
878 Объявляет — const int32 LODThreshold = CVarClothPhysicsLODThreshold.GetValueOnAnyThread();
879 Если (LODThreshold >= 0)
881   Объявляет — const int32 LODIndex = GetPredictedLODLevel();
882   Если (LODIndex < 0 || LODIndex > LODThreshold)
884     Возвращает false
888 Возвращает GetSkeletalMeshAsset()->HasActiveClothingAssets() && !IsNetMode(NM_DedicatedServer)
```

<a id="sym-1322377"></a>

## USkeletalMeshComponent::UpdateClothTickRegisteredState

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 891 · function

```
void USkeletalMeshComponent::UpdateClothTickRegisteredState()
```

AST · строки 891–898

```
893 Объявляет — const bool bShouldRunClothTick = PrimaryComponentTick.IsTickFunctionRegistered() && ShouldRunClothTick();
894 Вызывает RegisterClothTick(bShouldRunClothTick)
897 Вызывает RegisterClothEndTick(bShouldRunClothTick && !ShouldWaitForClothInTickFunction() && ShouldUseClothEndTickWait())
```

<a id="sym-1322378"></a>

## USkeletalMeshComponent::FinalizePoseEvaluationResult

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 900 · function

```
void USkeletalMeshComponent::FinalizePoseEvaluationResult(const USkeletalMesh * InMesh,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FCompactPose & InFinalPose) const
```

AST · строки 900–933

```
902 Объявляет — const TArray<FTransform>& RefBonePose = InMesh->GetRefSkeleton().GetRefBonePose();
903 Если (InFinalPose.IsValid() && InFinalPose.GetNumBones() > 0)
905   Вызывает InFinalPose.NormalizeRotations()
908   Объявляет — const auto FillReferencePose = [&](int32 BeginIndex, int32 EndIndex) { for (int32 MeshPoseIndex = BeginIndex; MeshPoseIndex < EndIndex; ++MeshPoseIndex) { OutBoneSpaceTransforms[MeshPoseIndex] = RefBonePose[MeshPoseIndex]; } };
916   Объявляет — int32 LastMeshPoseIndex = 0;
917   Объявляет — const int32 BoneCount = RefBonePose.Num();
918   Вызывает OutBoneSpaceTransforms.SetNum(BoneCount)
919   Перебор — for (const FCompactPoseBoneIndex BoneIndex : InFinalPose.ForEachBoneIndex())
921     Объявляет — const int32 MeshPoseIndex = InFinalPose.GetBoneContainer().MakeMeshPoseIndex(BoneIndex).GetInt();
922     Вызывает FillReferencePose(LastMeshPoseIndex, MeshPoseIndex)
923     Записывает в OutBoneSpaceTransforms[MeshPoseIndex] значение InFinalPose[BoneIndex]
924     Записывает в LastMeshPoseIndex значение MeshPoseIndex + 1
926   Вызывает FillReferencePose(LastMeshPoseIndex, BoneCount)
928 Иначе
930   Записывает в OutBoneSpaceTransforms значение RefBonePose
932 Записывает в OutRootBoneTranslation значение OutBoneSpaceTransforms[0].GetTranslation() - RefBonePose[0].GetTranslation()
```

<a id="sym-1322379"></a>

## USkeletalMeshComponent::FinalizePoseEvaluationResult::__anon9401cb820302

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 909 · function

```
USkeletalMeshComponent::FinalizePoseEvaluationResult::__anon9401cb820302(int32 BeginIndex, int32 EndIndex)
```

Лямбда AST · строки 909–914

```
908 Захват лямбды — [&]
910 Цикл — for (int32 MeshPoseIndex = BeginIndex; MeshPoseIndex < EndIndex; ++MeshPoseIndex)
912   Записывает в OutBoneSpaceTransforms[MeshPoseIndex] значение RefBonePose[MeshPoseIndex]
```

<a id="sym-1322380"></a>

## USkeletalMeshComponent::FinalizeAttributeEvaluationResults

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 935 · function

```
void USkeletalMeshComponent::FinalizeAttributeEvaluationResults(const FBoneContainer & BoneContainer,const UE::Anim::FHeapAttributeContainer & FinalContainer,UE::Anim::FMeshAttributeContainer & OutContainer) const
```

Передаёт управление OutContainer.CopyFrom с аргументами FinalContainer, BoneContainer. Сам вызов записан как отдельная инструкция.

AST · строки 935–939

```
938 Вызывает OutContainer.CopyFrom(FinalContainer, BoneContainer)
```

<a id="sym-1322381"></a>

## USkeletalMeshComponent::NeedToSpawnAnimScriptInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 941 · function

```
bool USkeletalMeshComponent::NeedToSpawnAnimScriptInstance() const
```

AST · строки 941–973

```
943 Если (!IsRegistered() && !IsPreRegistering())
945   Возвращает false
948 Объявляет — USkeletalMesh* MeshAsset = GetSkeletalMeshAsset();
949 Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(AnimClass);
950 Объявляет — USkeleton* AnimSkeleton = (AnimClassInterface) ? AnimClassInterface->GetTargetSkeleton() : nullptr;
951 Если (AnimSkeleton == nullptr)
954   Записывает в AnimSkeleton значение MeshAsset ? MeshAsset->GetSkeleton() : nullptr
956 Объявляет — const bool bSkeletonsExist = (MeshAsset && AnimSkeleton && MeshAsset->GetSkeleton());
957 Объявляет — const bool bSkelMeshCompatible = (MeshAsset && AnimSkeleton) ? AnimSkeleton->IsCompatibleMesh(MeshAsset, false) : false;
958 Объявляет — const bool bAnimSkelValid = !AnimClassInterface || (bSkeletonsExist && bSkelMeshCompatible);
960 Если (AnimationMode == EAnimationMode::AnimationBlueprint && AnimClass && bAnimSkelValid)
966   Если ( (AnimScriptInstance == nullptr) || (AnimScriptInstance->GetClass() != AnimClass) || AnimScriptInstance->GetOuter() != this )
968     Возвращает true
972 Возвращает false
```

<a id="sym-1322382"></a>

## USkeletalMeshComponent::NeedToSpawnPostPhysicsInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 975 · function

```
bool USkeletalMeshComponent::NeedToSpawnPostPhysicsInstance(bool bForceReinit) const
```

AST · строки 975–1000

```
977 Если (GetSkeletalMeshAsset())
979   Объявляет — const UClass* MainInstanceClass = *AnimClass;
980   Объявляет — const UClass* ClassToUse = *GetPostProcessAnimBPClassToBeUsed();
981   Объявляет — const UClass* CurrentClass = PostProcessAnimInstance ? PostProcessAnimInstance->GetClass() : nullptr;
983   Объявляет — const IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(ClassToUse);
984   Объявляет — const USkeleton* AnimSkeleton = (AnimClassInterface) ? AnimClassInterface->GetTargetSkeleton() : nullptr;
985   Если (AnimSkeleton == nullptr)
987     Объявляет — const USkeletalMesh* MeshAsset = GetSkeletalMeshAsset();
989     Записывает в AnimSkeleton значение MeshAsset ? MeshAsset->GetSkeleton() : nullptr
993   Если (ClassToUse && (ClassToUse != CurrentClass || bForceReinit ) && MainInstanceClass != ClassToUse && AnimSkeleton)
995     Возвращает true
999 Возвращает false
```

<a id="sym-1322383"></a>

## USkeletalMeshComponent::IsAnimBlueprintInstanced

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1002 · function

```
bool USkeletalMeshComponent::IsAnimBlueprintInstanced() const
```

AST · строки 1002–1005

```
1004 Возвращает (AnimScriptInstance && AnimScriptInstance->GetClass() == AnimClass)
```

<a id="sym-1322384"></a>

## USkeletalMeshComponent::AreBoneTransformsValid

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1007 · function

```
bool USkeletalMeshComponent::AreBoneTransformsValid() const
```

AST · строки 1007–1010

```
1009 Возвращает Super::AreBoneTransformsValid() || bBoneTransformsInitialized
```

<a id="sym-1322385"></a>

## USkeletalMeshComponent::InitializeBeforeRegister

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1012 · function

```
void USkeletalMeshComponent::InitializeBeforeRegister()
```

Передаёт управление UpdateHasValidBodies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1012–1016

```
1015 Вызывает UpdateHasValidBodies()
```

<a id="sym-1322386"></a>

## USkeletalMeshComponent::InitializeOnRegister

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1018 · function

```
void USkeletalMeshComponent::InitializeOnRegister()
```

AST · строки 1018–1050

```
1020 Вызывает checkf(!bBoneTransformsInitialized, TEXT("BoneTransforms should not be initialized before skeletal registration setup."))
1024 Вызывает ResetLinkedAnimInstances()
1027 Записывает в PrimaryComponentTick.bRunOnAnyThread значение !bEnableAnimation
1029 Если (bEnableAnimation)
1036   Вызывает InitAnim(true)
1038 Иначе
1040   Вызывает RecalcRequiredBones(GetPredictedLODLevel())
1041   Вызывает ResetToRefPose()
1049 Записывает в bBoneTransformsInitialized значение true
```

<a id="sym-1322387"></a>

## USkeletalMeshComponent::OnRegister

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1052 · function

```
void USkeletalMeshComponent::OnRegister()
```

AST · строки 1052–1075

```
1054 Объявляет — const bool bHasBeenPreRegistered = IsPreRegistered();
1056 Если (!bHasBeenPreRegistered)
1058   Вызывает InitializeBeforeRegister()
1061 Вызывает Super::OnRegister()
1063 Если (!bHasBeenPreRegistered)
1065   Вызывает InitializeOnRegister()
1068 Если (bRenderStatic || (VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered && !FApp::CanEverRender()))
1070   Вызывает SetComponentTickEnabled(false)
1074 Вызывает RecreateClothingActors()
```

<a id="sym-1322388"></a>

## USkeletalMeshComponent::OnPreRegister

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1077 · function

```
void USkeletalMeshComponent::OnPreRegister()
```

AST · строки 1077–1095

```
1079 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeletalMeshComponent::OnPreRegister)
1086 Объявляет — FPhysScene* PhysScene = GetPhysicsScene();
1087 Вызывает check(PhysScene)
1088 Объявляет — FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs DeferJobs(PhysScene);
1090 Вызывает InitializeBeforeRegister()
1092 Вызывает Super::OnPreRegister()
1094 Вызывает InitializeOnRegister()
```

<a id="sym-1322389"></a>

## USkeletalMeshComponent::OnUnregister

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1097 · function

```
void USkeletalMeshComponent::OnUnregister()
```

AST · строки 1097–1149

```
1099 Объявляет — const bool bBlockOnTask = true;
1100 Объявляет — const bool bPerformPostAnimEvaluation = false;
1103 Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
1106 Вызывает ReleaseAllClothingResources()
1108 Ветка препроцессора — #if WITH_EDITOR
1109   Вызывает OnSkeletalMeshUnregistered.Broadcast(this)
1112 Если (AnimScriptInstance)
1114   Вызывает AnimScriptInstance->UninitializeAnimation()
1117 Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
1119   Вызывает LinkedInstance->UninitializeAnimation()
1121 Вызывает ResetLinkedAnimInstances()
1123 Если (PostProcessAnimInstance)
1125   Вызывает PostProcessAnimInstance->UninitializeAnimation()
1128 Если (DeferredKinematicUpdateIndex != INDEX_NONE)
1130   Объявляет — UWorld* World = GetWorld();
1131   Объявляет — FPhysScene* PhysScene = World ? World->GetPhysicsScene() : nullptr;
1133   Если (PhysScene != nullptr)
1135     Вызывает PhysScene->ClearPreSimKinematicUpdate(this)
1140 Вызывает RequiredBones.Reset()
1141 Записывает в bRequiredBonesUpToDate значение false
1142 Если (SharedRequiredBones)
1144   Вызывает SharedRequiredBones->Reset()
1146 Записывает в bBoneTransformsInitialized значение false
1148 Вызывает Super::OnUnregister()
```

<a id="sym-1322390"></a>

## USkeletalMeshComponent::InitAnim

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1151 · function

```
void USkeletalMeshComponent::InitAnim(bool bForceReinit)
```

AST · строки 1151–1236

```
1153 Вызывает CSV_SCOPED_TIMING_STAT(Animation, InitAnim)
1154 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkelMeshComp_InitAnim)
1155 Вызывает LLM_SCOPE(ELLMTag::Animation)
1157 Если (!bEnableAnimation)
1159   Завершает вызов без значения
1164 Если (GetSkeletalMeshAsset() != nullptr && (IsRegistered() || IsPreRegistering()))
1167   Записывает в CachedAnimCurveUidVersion значение 0
1170   Вызывает MorphTargetWeights.SetNumZeroed(GetSkeletalMeshAsset()->GetMorphTargets().Num())
1175   Объявляет — const bool bBlockOnTask = true;
1176   Объявляет — const bool bPerformPostAnimEvaluation = true;
1177   Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
1179   Объявляет — bool bBlueprintMismatch = (AnimClass != nullptr) && (AnimScriptInstance != nullptr) && (AnimScriptInstance->GetClass() != AnimClass);
1182   Объявляет — const USkeleton* AnimSkeleton = (AnimScriptInstance)? AnimScriptInstance->CurrentSkeleton : nullptr;
1184   Объявляет — const bool bClearAnimInstance = AnimScriptInstance && !AnimSkeleton;
1185   Объявляет — const bool bSkeletonMismatch = AnimSkeleton && (AnimScriptInstance->CurrentSkeleton!=GetSkeletalMeshAsset()->GetSkeleton());
1186   Объявляет — const bool bSkeletonsExist = AnimSkeleton && GetSkeletalMeshAsset()->GetSkeleton() && !bSkeletonMismatch;
1188   Записывает в LastPoseTickFrame значение 0
1190   Если (bBlueprintMismatch || bSkeletonMismatch || !bSkeletonsExist || bClearAnimInstance)
1192     Вызывает ClearAnimScriptInstance()
1196   Вызывает RecalcRequiredBones(GetPredictedLODLevel())
1200   Объявляет — const bool bTickAnimationNow = (((GetWorld()->WorldType == EWorldType::Editor) && !bForceRefpose) || UAnimationSettings::Get()->bTickAnimationOnSkeletalMeshInit) && !bUseRefPoseOnInitAnim;
1205   Объявляет — const bool bInitializedAnimInstance = InitializeAnimScriptInstance(bForceReinit, !bTickAnimationNow);
1209   Если (!LeaderPoseComponent.IsValid())
1211     Если (bInitializedAnimInstance || (AnimScriptInstance == nullptr))
1213       Если (bTickAnimationNow)
1215         Вызывает TickAnimation(0.f, false)
1216         Вызывает RefreshBoneTransforms()
1218       Иначе
1220         Вызывает ResetToRefPose()
1223       Записывает в bBoneTransformsInitialized значение true
1225       Если (bInitializedAnimInstance)
1228         Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1229         Вызывает OnAnimInitialized.Broadcast()
1234   Вызывает UpdateComponentToWorld()
```

<a id="sym-1322391"></a>

## USkeletalMeshComponent::ApplyEditedComponentSpaceTransforms

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1239 · function

```
void USkeletalMeshComponent::ApplyEditedComponentSpaceTransforms()
```

AST · строки 1239–1259

```
1242 Записывает в bNeedToFlipSpaceBaseBuffers значение true
1243 Записывает в bHasValidBoneTransform значение false
1244 Вызывает FlipEditableSpaceBases()
1245 Записывает в bHasValidBoneTransform значение true
1247 Вызывает InvalidateCachedBounds()
1248 Вызывает UpdateBounds()
1249 Вызывает MarkRenderTransformDirty()
1250 Вызывает MarkRenderDynamicDataDirty()
1252 Перебор — for (auto& FollowerComponent : GetFollowerPoseComponents())
1254   Если (FollowerComponent.IsValid())
1256     Вызывает FollowerComponent->UpdateFollowerComponent()
```

<a id="sym-1322392"></a>

## USkeletalMeshComponent::InitializeAnimScriptInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1262 · function

```
bool USkeletalMeshComponent::InitializeAnimScriptInstance(bool bForceReinit,bool bInDeferRootNodeInitialization)
```

AST · строки 1262–1416

```
1264 Объявляет — bool bInitializedMainInstance = false;
1265 Объявляет — bool bInitializedPostInstance = false;
1267 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
1268 Если (SkelMesh && (IsRegistered() || IsPreRegistering()))
1273   Объявляет — const bool bBlockOnTask = true;
1274   Объявляет — const bool bPerformPostAnimEvaluation = true;
1275   Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
1277   Если (NeedToSpawnAnimScriptInstance())
1279     Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSpawnTime)
1280     Записывает в AnimScriptInstance значение NewObject<UAnimInstance>(this, AnimClass)
1282     Если (AnimScriptInstance)
1285       Вызывает ResetLinkedAnimInstances()
1287       Вызывает AnimScriptInstance->InitializeAnimation(bInDeferRootNodeInitialization)
1290       Если (HasBegunPlay())
1292         Вызывает AnimScriptInstance->NativeBeginPlay()
1293         Вызывает AnimScriptInstance->BlueprintBeginPlay()
1296       Записывает в bInitializedMainInstance значение true
1299   Иначе
1301     Объявляет — bool bShouldSpawnSingleNodeInstance = SkelMesh && SkelMesh->GetSkeleton() && AnimationMode == EAnimationMode::AnimationSingleNode;
1302     Если (bShouldSpawnSingleNodeInstance)
1304       Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSpawnTime)
1306       Объявляет — UAnimSingleNodeInstance* OldInstance = nullptr;
1307       Если (!bForceReinit)
1309         Записывает в OldInstance значение Cast<UAnimSingleNodeInstance>(AnimScriptInstance)
1312       Если (bCVarUninitializeInstanceOnNewSingleNodeInstance && AnimScriptInstance)
1314         Вызывает AnimScriptInstance->UninitializeAnimation()
1317       Записывает в AnimScriptInstance значение NewObject<UAnimSingleNodeInstance>(this)
1319       Если (AnimScriptInstance)
1321         Вызывает ResetLinkedAnimInstances()
1323         Вызывает AnimScriptInstance->InitializeAnimation(bInDeferRootNodeInitialization)
1325         Если (HasBegunPlay())
1327           Вызывает AnimScriptInstance->NativeBeginPlay()
1328           Вызывает AnimScriptInstance->BlueprintBeginPlay()
1331         Записывает в bInitializedMainInstance значение true
1334       Если (OldInstance && AnimScriptInstance)
1337         Объявляет — FSingleAnimationPlayData CachedData;
1338         Вызывает CachedData.PopulateFrom(OldInstance)
1339         Вызывает CachedData.Initialize(Cast<UAnimSingleNodeInstance>(AnimScriptInstance))
1341       Иначе
1344         Вызывает AnimationData.Initialize(Cast<UAnimSingleNodeInstance>(AnimScriptInstance))
1347       Если (AnimScriptInstance)
1349         Вызывает AnimScriptInstance->AddToCluster(this)
1354   Если (AnimScriptInstance && !bInitializedMainInstance && bForceReinit)
1358     Вызывает ResetLinkedAnimInstances()
1360     Вызывает AnimScriptInstance->InitializeAnimation(bInDeferRootNodeInitialization)
1361     Записывает в bInitializedMainInstance значение true
1365   Объявляет — UClass* NewMeshInstanceClass = *GetPostProcessAnimBPClassToBeUsed();
1366   Если (!NewMeshInstanceClass || NewMeshInstanceClass == *AnimClass || (PostProcessAnimInstance && PostProcessAnimInstance->CurrentSkeleton != GetSkeletalMeshAsset()->GetSkeleton()) || !GetSkeletalMeshAsset()->GetSkeleton())
1368     Записывает в PostProcessAnimInstance значение nullptr
1371   Если (NeedToSpawnPostPhysicsInstance(bForceReinit))
1373     Записывает в PostProcessAnimInstance значение NewObject<UAnimInstance>(this, *GetPostProcessAnimBPClassToBeUsed())
1375     Если (PostProcessAnimInstance)
1377       Вызывает PostProcessAnimInstance->InitializeAnimation()
1380       Если (HasBegunPlay())
1382         Вызывает PostProcessAnimInstance->NativeBeginPlay()
1383         Вызывает PostProcessAnimInstance->BlueprintBeginPlay()
1386       Если (FAnimNode_LinkedInputPose* InputNode = PostProcessAnimInstance->GetLinkedInputPoseNode())
1388         Объявляет — const FBoneContainer& BoneContainer = PostProcessAnimInstance->GetRequiredBones();
1389         Если (BoneContainer.IsValid())
1391           Вызывает InputNode->CachedInputPose.SetBoneContainer(&BoneContainer)
1395         Записывает в InputNode->bIsCachedInputPoseInitialized значение false
1398       Записывает в bInitializedPostInstance значение true
1401   Иначе
1401     Если (!GetPostProcessAnimBPClassToBeUsed())
1403       Записывает в PostProcessAnimInstance значение nullptr
1406   Если (PostProcessAnimInstance && !bInitializedPostInstance && bForceReinit)
1408     Вызывает PostProcessAnimInstance->InitializeAnimation()
1409     Записывает в bInitializedPostInstance значение true
1413   Вызывает RefreshMorphTargets()
1415 Возвращает bInitializedMainInstance || bInitializedPostInstance
```

<a id="sym-1322393"></a>

## USkeletalMeshComponent::IsWindEnabled

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1418 · function

```
bool USkeletalMeshComponent::IsWindEnabled() const
```

AST · строки 1418–1422

```
1421 Возвращает GetWorld() && GetWorld()->IsGameWorld()
```

<a id="sym-1322394"></a>

## USkeletalMeshComponent::ClearAnimScriptInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1424 · function

```
void USkeletalMeshComponent::ClearAnimScriptInstance()
```

AST · строки 1424–1441

```
1426 Если (AnimScriptInstance)
1431   Объявляет — const bool bBlockOnTask = true;
1432   Объявляет — const bool bPerformPostAnimEvaluation = true;
1433   Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
1435   Вызывает AnimScriptInstance->EndNotifyStates()
1436   Вызывает AnimScriptInstance->UninitializeAnimation()
1438 Записывает в AnimScriptInstance значение nullptr
1439 Вызывает ResetLinkedAnimInstances()
1440 Вызывает ClearCachedAnimProperties()
```

<a id="sym-1322395"></a>

## USkeletalMeshComponent::ClearCachedAnimProperties

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1443 · function

```
void USkeletalMeshComponent::ClearCachedAnimProperties()
```

AST · строки 1443–1449

```
1445 Вызывает CachedBoneSpaceTransforms.Empty()
1446 Вызывает CachedComponentSpaceTransforms.Empty()
1447 Вызывает CachedCurve.Empty()
1448 Вызывает CachedAttributes.Empty()
```

<a id="sym-1322396"></a>

## USkeletalMeshComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1451 · function

```
void USkeletalMeshComponent::InitializeComponent()
```

AST · строки 1451–1456

```
1453 Вызывает Super::InitializeComponent()
1455 Вызывает InitAnim(false)
```

<a id="sym-1322397"></a>

## USkeletalMeshComponent::BeginPlay

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1458 · function

```
void USkeletalMeshComponent::BeginPlay()
```

AST · строки 1458–1470

```
1460 Вызывает Super::BeginPlay()
1463 Вызывает TRACE_SKELETAL_MESH_COMPONENT(this)
1465 Вызывает ForEachAnimInstance([](UAnimInstance* InAnimInstance) { InAnimInstance->NativeBeginPlay(); InAnimInstance->BlueprintBeginPlay(); })
```

<a id="sym-1322398"></a>

## USkeletalMeshComponent::BeginPlay::__anon9401cb820402

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1466 · function

```
USkeletalMeshComponent::BeginPlay::__anon9401cb820402(UAnimInstance* InAnimInstance)
```

Лямбда AST · строки 1466–1469

```
1465 Захват лямбды — []
1467 Вызывает InAnimInstance->NativeBeginPlay()
1468 Вызывает InAnimInstance->BlueprintBeginPlay()
```

<a id="sym-1322399"></a>

## USkeletalMeshComponent::RegisterOnSkeletalMeshUnregistered

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1473 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnSkeletalMeshUnregistered(const FOnSkeletalMeshUnregisteredDelegate & Delegate)
```

Возвращает результат OnSkeletalMeshUnregistered.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает OnSkeletalMeshUnregistered.Add(Delegate)
```

<a id="sym-1322400"></a>

## USkeletalMeshComponent::UnregisterOnSkeletalMeshUnregistered

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1478 · function

```
void USkeletalMeshComponent::UnregisterOnSkeletalMeshUnregistered(FDelegateHandle Handle)
```

Передаёт управление OnSkeletalMeshUnregistered.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1478–1481

```
1480 Вызывает OnSkeletalMeshUnregistered.Remove(Handle)
```

<a id="sym-1322401"></a>

## USkeletalMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1483 · function

```
void USkeletalMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 1483–1617

```
1485 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1488 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, SkeletalMeshAsset))
1491 Вызывает SetSkinnedAsset(SkeletalMeshAsset)
1493 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Super::PostEditChangeProperty(PropertyChangedEvent);
1498 Если ( PropertyThatChanged != nullptr )
1501   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( USkeletalMeshComponent, AnimationMode ) )
1503     Если (AnimationMode == EAnimationMode::AnimationBlueprint)
1505       Если (AnimClass == nullptr)
1507         Вызывает ClearAnimScriptInstance()
1509       Иначе
1511         Если (NeedToSpawnAnimScriptInstance())
1513           Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSpawnTime)
1514           Записывает в AnimScriptInstance значение NewObject<UAnimInstance>(this, AnimClass)
1515           Вызывает AnimScriptInstance->InitializeAnimation()
1517           Если (HasBegunPlay())
1519             Вызывает AnimScriptInstance->NativeBeginPlay()
1520             Вызывает AnimScriptInstance->BlueprintBeginPlay()
1527   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, AnimClass))
1529     Вызывает InitAnim(false)
1532   Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
1533   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1582   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( FBodyInstance, bSimulatePhysics ))
1584     Записывает в bBlendPhysics значение BodyInstance.bSimulatePhysics
1587   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( FSingleAnimationPlayData, AnimToPlay ))
1590     Если (AnimationData.AnimToPlay && AnimationData.AnimToPlay->GetSkeleton())
1592       Вызывает PlayAnimation(AnimationData.AnimToPlay, false)
1594     Иначе
1596       Вызывает UE_LOGF(LogAnimation, Warning, "Invalid animation skeleton")
1597       Записывает в AnimationData.AnimToPlay значение nullptr
1601   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( FSingleAnimationPlayData, SavedPosition ))
1603     Вызывает AnimationData.ValidatePosition()
1604     Вызывает SetPosition(AnimationData.SavedPosition, false)
1607   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( USkeletalMeshComponent, TeleportDistanceThreshold ) )
1609     Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
1612   Если ( PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED( USkeletalMeshComponent, TeleportRotationThreshold ) )
1614     Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
```

<a id="sym-1322402"></a>

## USkeletalMeshComponent::LoadedFromAnotherClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1619 · function

```
void USkeletalMeshComponent::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 1619–1647

```
1621 Вызывает Super::LoadedFromAnotherClass(OldClassName)
1623 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_SINGLENODEINSTANCE)
1625   Объявляет — static FName SingleAnimSkeletalComponent_NAME("SingleAnimSkeletalComponent");
1627   Если (OldClassName == SingleAnimSkeletalComponent_NAME)
1629     Вызывает SetAnimationMode(EAnimationMode::Type::AnimationSingleNode)
1632     Если (SequenceToPlay_DEPRECATED!=nullptr && AnimToPlay_DEPRECATED== nullptr)
1634       Записывает в AnimToPlay_DEPRECATED значение SequenceToPlay_DEPRECATED
1635       Записывает в SequenceToPlay_DEPRECATED значение nullptr
1638     Записывает в AnimationData.AnimToPlay значение AnimToPlay_DEPRECATED
1639     Записывает в AnimationData.bSavedLooping значение bDefaultLooping_DEPRECATED
1640     Записывает в AnimationData.bSavedPlaying значение bDefaultPlaying_DEPRECATED
1641     Записывает в AnimationData.SavedPosition значение DefaultPosition_DEPRECATED
1642     Записывает в AnimationData.SavedPlayRate значение DefaultPlayRate_DEPRECATED
1644     Вызывает MarkPackageDirty()
```

<a id="sym-1322403"></a>

## USkeletalMeshComponent::GetDefaultAnimatingRig

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1649 · function

```
TSoftObjectPtr<UObject> USkeletalMeshComponent::GetDefaultAnimatingRig() const
```

AST · строки 1649–1660

```
1651 Если (bOverrideDefaultAnimatingRig)
1653   Возвращает DefaultAnimatingRigOverride
1655 Если (GetSkeletalMeshAsset())
1657   Возвращает GetSkeletalMeshAsset()->GetDefaultAnimatingRig()
1659 Возвращает nullptr
```

<a id="sym-1322404"></a>

## USkeletalMeshComponent::SetDefaultAnimatingRigOverride

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1662 · function

```
void USkeletalMeshComponent::SetDefaultAnimatingRigOverride(TSoftObjectPtr<UObject> InAnimatingRig)
```

Выполняет присваивание DefaultAnimatingRigOverride из InAnimatingRig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1662–1665

```
1664 Записывает в DefaultAnimatingRigOverride значение InAnimatingRig
```

<a id="sym-1322405"></a>

## USkeletalMeshComponent::GetDefaultAnimatingRigOverride

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1667 · function

```
TSoftObjectPtr<UObject> USkeletalMeshComponent::GetDefaultAnimatingRigOverride() const
```

AST · строки 1667–1670

```
1669 Возвращает DefaultAnimatingRigOverride
```

<a id="sym-1322406"></a>

## USkeletalMeshComponent::ShouldOnlyTickMontages

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1677 · function

```
bool USkeletalMeshComponent::ShouldOnlyTickMontages(const float DeltaTime) const
```

AST · строки 1677–1684

```
1681 Возвращает VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesWhenNotRendered && !bRecentlyRendered && (DeltaTime > 0.f)
```

<a id="sym-1322407"></a>

## USkeletalMeshComponent::ShouldOnlyTickMontagesAndRefreshBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1686 · function

```
bool USkeletalMeshComponent::ShouldOnlyTickMontagesAndRefreshBones(const float DeltaTime) const
```

AST · строки 1686–1694

```
1690 Возвращает VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesAndRefreshBonesWhenPlayingMontages && !bRecentlyRendered && (DeltaTime > 0.f) && (GetAnimInstance() && GetAnimInstance()->IsAnyMontagePlaying())
```

<a id="sym-1322408"></a>

## USkeletalMeshComponent::TickAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1696 · function

```
void USkeletalMeshComponent::TickAnimation(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1696–1741

```
1698 Если (!bEnableAnimation)
1700   Завершает вызов без значения
1703 Вызывает SCOPED_NAMED_EVENT(USkeletalMeshComponent_TickAnimation, FColor::Yellow)
1704 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimGameThreadTime)
1705 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimTickTime)
1708 Если (!bRequiredBonesUpToDate)
1710   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_RecalcRequiredBones)
1711   Вызывает RecalcRequiredBones(GetPredictedLODLevel())
1714 Иначе
1714   Если (!AreRequiredCurvesUpToDate())
1716     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_RecalcRequiredCurves)
1717     Вызывает RecalcRequiredCurves()
1720 Объявляет — bool bIsCompiling = false;
1721 Ветка препроцессора — #if WITH_EDITOR
1722   Записывает в bIsCompiling значение GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling()
1724 Если (GetSkeletalMeshAsset() != nullptr && !bIsCompiling)
1727   Записывает в bNeedsQueuedAnimEventsDispatched значение !bSuppressNotifyEventDispatch
1730   Вызывает TickAnimInstances(DeltaTime, bNeedsValidRootMotion)
1736   Если (ShouldOnlyTickMontages(DeltaTime) || ShouldOnlyTickMontagesAndRefreshBones(DeltaTime))
1738     Вызывает ConditionallyDispatchQueuedAnimEvents()
```

<a id="sym-1322409"></a>

## USkeletalMeshComponent::SetPredictedLODLevel

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1743 · function

```
void USkeletalMeshComponent::SetPredictedLODLevel(int32 InPredictedLODLevel)
```

AST · строки 1743–1753

```
1745 Объявляет — int32 OldPredictedLODLevel = GetPredictedLODLevel();
1747 Вызывает Super::SetPredictedLODLevel(InPredictedLODLevel)
1749 Если (OldPredictedLODLevel != GetPredictedLODLevel())
1751   Записывает в bRequiredBonesUpToDate значение false
```

<a id="sym-1322410"></a>

## USkeletalMeshComponent::TickAnimInstances

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1755 · function

```
void USkeletalMeshComponent::TickAnimInstances(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1755–1786

```
1757 Если (!bEnableAnimation)
1759   Завершает вызов без значения
1763 Если (AnimScriptInstance != nullptr)
1765   Вызывает AnimScriptInstance->PreUpdateLinkedInstances(DeltaTime * GlobalAnimRateScale)
1770 Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
1773   Вызывает LinkedInstance->UpdateAnimation(DeltaTime * GlobalAnimRateScale, false, UAnimInstance::EUpdateAnimationFlag::ForceParallelUpdate)
1776 Если (AnimScriptInstance != nullptr)
1779   Вызывает AnimScriptInstance->UpdateAnimation(DeltaTime * GlobalAnimRateScale, bNeedsValidRootMotion)
1782 Если (ShouldUpdatePostProcessInstance())
1784   Вызывает PostProcessAnimInstance->UpdateAnimation(DeltaTime * GlobalAnimRateScale, false)
```

<a id="sym-1322411"></a>

## USkeletalMeshComponent::TickMontagesOnly

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1788 · function

```
void USkeletalMeshComponent::TickMontagesOnly(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1788–1813

```
1790 Если (!bEnableAnimation)
1792   Если (AnimScriptInstance)
1794     Если (!ShouldTickPose())
1796       Завершает вызов без значения
1800     Записывает в LastPoseTickFrame значение static_cast<uint32>(GFrameCounter)
1802     Вызывает AnimScriptInstance->TickMontageOnly(DeltaTime)
1804   Иначе
1806     Вызывает UE_LOGF(LogAnimation, Warning, "SkeletalMeshComponent in '%ls' tried to TickMontagesOnly but there is no valid AnimInstance", *GetNameSafe(GetOwner()))
1809 Иначе
1811   Вызывает UE_LOGF(LogAnimation, Warning, "SkeletalMeshComponent in '%ls' tried to call TickMontagesOnly when animations are enabled. This is likely an error and will be skipped.", *GetNameSafe(GetOwner()))
```

<a id="sym-1322412"></a>

## USkeletalMeshComponent::UpdateLODStatus

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1815 · function

```
bool USkeletalMeshComponent::UpdateLODStatus()
```

AST · строки 1815–1825

```
1817 Если (Super::UpdateLODStatus())
1819   Записывает в bRequiredBonesUpToDate значение false
1820   Записывает в bValidMeshPoseTransformsUpToDate значение false
1821   Возвращает true
1824 Возвращает false
```

<a id="sym-1322413"></a>

## USkeletalMeshComponent::UpdateVisualizeLODString

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1827 · function

```
void USkeletalMeshComponent::UpdateVisualizeLODString(FString & DebugString)
```

AST · строки 1827–1845

```
1829 Вызывает Super::UpdateVisualizeLODString(DebugString)
1831 Объявляет — uint32 NumVertices = 0;
1832 Если (GetSkeletalMeshAsset())
1834   Если (FSkeletalMeshRenderData* RenderData = GetSkeletalMeshAsset()->GetResourceForRendering())
1836     Если (RenderData->LODRenderData.IsValidIndex(GetPredictedLODLevel()))
1838       Записывает в NumVertices значение RenderData->LODRenderData[GetPredictedLODLevel()].GetNumVertices()
1843 Записывает в DebugString значение DebugString + FString::Printf(TEXT("\nRequiredBones(%d) NumVerts(%d)"), RequiredBones.Num(), NumVertices)
```

<a id="sym-1322414"></a>

## USkeletalMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1847 · function

```
bool USkeletalMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

AST · строки 1847–1881

```
1849 Ветка препроцессора — #if WITH_EDITOR
1852   Если (GetWorld()->WorldType == EWorldType::Editor)
1854     Если ( bUpdateAnimationInEditor )
1856       Возвращает true
1860     Если (LeaderPoseComponent.IsValid())
1862       Объявляет — const USkeletalMeshComponent* Leader = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get());
1863       Если (Leader && Leader->GetUpdateAnimationInEditor())
1865         Возвращает true
1869     Возвращает bLODHasChanged
1874 Объявляет — const bool bSkipBecauseOfRefPose = bForceRefpose && bOldForceRefPose && (MorphTargetCurves.Num() == 0) && ((AnimScriptInstance) ? !AnimScriptInstance->HasMorphTargetCurves() : true);
1876 Объявляет — const bool bShouldUpdateTransform = Super::ShouldUpdateTransform(bLODHasChanged) || (GetAnimInstance() && GetAnimInstance()->IsAnyMontagePlaying() && VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesAndRefreshBonesWhenPlayingMontages);
1880 Возвращает (bShouldUpdateTransform && !bNoSkeletonUpdate && !bSkipBecauseOfRefPose)
```

<a id="sym-1322415"></a>

## USkeletalMeshComponent::ShouldTickPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1883 · function

```
bool USkeletalMeshComponent::ShouldTickPose() const
```

AST · строки 1883–1916

```
1885 Если (LeaderPoseComponent.IsValid() && !bFollowerShouldTickPose)
1887   Возвращает false
1892 Объявляет — const bool bAlreadyTickedThisFrame = PoseTickedThisFrame();
1894 Ветка препроцессора — #if WITH_EDITOR
1895   Если (GetWorld()->WorldType == EWorldType::Editor)
1897     Если (bUpdateAnimationInEditor)
1899       Возвращает true
1905 Объявляет — const bool bShouldTickBasedOnMontage = (VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesWhenNotRendered || VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesAndRefreshBonesWhenPlayingMontages) && !bRecentlyRendered && (GetAnimInstance() && GetAnimInstance()->IsAnyMontagePlaying());
1910 Объявляет — const bool bShouldTickBasedOnAutonomousCheck = bIsAutonomousTickPose || (!bOnlyAllowAutonomousTickPose && !bAlreadyTickedThisFrame);
1913 Объявляет — const bool bShouldTickBasedOnVisibility = (bShouldTickBasedOnMontage || (VisibilityBasedAnimTickOption <= EVisibilityBasedAnimTickOption::AlwaysTickPose) || bRecentlyRendered || IsPlayingNetworkedRootMotionMontage());
1915 Возвращает (bShouldTickBasedOnVisibility && bShouldTickBasedOnAutonomousCheck && IsRegistered() && (AnimScriptInstance || PostProcessAnimInstance) && !bPauseAnims && GetWorld()->AreActorsInitialized() && !bNoSkeletonUpdate)
```

<a id="sym-1322416"></a>

## USkeletalMeshComponent::ShouldTickAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1918 · function

```
bool USkeletalMeshComponent::ShouldTickAnimation() const
```

AST · строки 1918–1928

```
1920 Если (bExternalTickRateControlled)
1922   Возвращает bExternalUpdate
1924 Иначе
1926   Возвращает (AnimUpdateRateParams != nullptr) && (!ShouldUseUpdateRateOptimizations() || !AnimUpdateRateParams->ShouldSkipUpdate())
```

<a id="sym-1322417"></a>

## USkeletalMeshComponent::TickPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1938 · function

```
void USkeletalMeshComponent::TickPose(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1938–1991

```
1940 Вызывает Super::TickPose(DeltaTime, bNeedsValidRootMotion)
1942 Если (ShouldTickAnimation())
1945   Записывает в LastPoseTickFrame значение static_cast<uint32>(GFrameCounter)
1947   Объявляет — float DeltaTimeForTick;
1948   Если (bExternalTickRateControlled)
1950     Записывает в DeltaTimeForTick значение ExternalDeltaTime
1952   Иначе
1952     Если (ShouldUseUpdateRateOptimizations())
1954       Записывает в DeltaTimeForTick значение DeltaTime + AnimUpdateRateParams->GetTimeAdjustment()
1956     Иначе
1958       Записывает в DeltaTimeForTick значение DeltaTime
1961   Вызывает TickAnimation(DeltaTimeForTick, bNeedsValidRootMotion)
1962   Если (CVarSpewAnimRateOptimization.GetValueOnGameThread() > 0 && Ticked.Increment()==500)
1964     Вызывает UE_LOGF(LogTemp, Display, "%d Ticked %d NotTicked", Ticked.GetValue(), NotTicked.GetValue())
1965     Вызывает Ticked.Reset()
1966     Вызывает NotTicked.Reset()
1969 Иначе
1969   Если (!bExternalTickRateControlled)
1971     Если (AnimScriptInstance)
1973       Вызывает AnimScriptInstance->OnUROSkipTickAnimation()
1976     Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
1978       Вызывает LinkedInstance->OnUROSkipTickAnimation()
1981     Если (PostProcessAnimInstance)
1983       Вызывает PostProcessAnimInstance->OnUROSkipTickAnimation()
1986     Если (CVarSpewAnimRateOptimization.GetValueOnGameThread())
1988       Вызывает NotTicked.Increment()
```

<a id="sym-1322418"></a>

## USkeletalMeshComponent::ResetMorphTargetCurves

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 1993 · function

```
void USkeletalMeshComponent::ResetMorphTargetCurves()
```

AST · строки 1993–2013

```
1995 Вызывает ActiveMorphTargets.Reset()
1997 Если (GetSkeletalMeshAsset())
1999   Вызывает MorphTargetWeights.SetNum(GetSkeletalMeshAsset()->GetMorphTargets().Num())
2004   Если (MorphTargetWeights.Num() > 0)
2006     Вызывает FMemory::Memzero(MorphTargetWeights.GetData(), MorphTargetWeights.GetAllocatedSize())
2009 Иначе
2011   Вызывает MorphTargetWeights.Reset()
```

<a id="sym-1322419"></a>

## USkeletalMeshComponent::UpdateMorphTargetOverrideCurves

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2015 · function

```
void USkeletalMeshComponent::UpdateMorphTargetOverrideCurves()
```

AST · строки 2015–2024

```
2017 Если (GetSkeletalMeshAsset())
2019   Если (MorphTargetCurves.Num() > 0)
2021     Вызывает FAnimationRuntime::AppendActiveMorphTargets(GetSkeletalMeshAsset(), MorphTargetCurves, ActiveMorphTargets, MorphTargetWeights)
```

<a id="sym-1322420"></a>

## USkeletalMeshComponent::TickComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2031 · function

```
void USkeletalMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST с фрагментами · строки 2031–2112

```
2033 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Animation)
2035 Ветка препроцессора — #if WITH_EDITOR
2037   Если (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
2039     Завершает вызов без значения
2043 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
2045 Если (!PrimaryComponentTick.bRunOnAnyThread)
2049   Вызывает UpdateEndPhysicsTickRegisteredState()
2050   Вызывает UpdateClothTickRegisteredState()
2051   Если (!ClothTickFunction.IsTickFunctionRegistered())
2054     Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
2055     Объявляет — const int32 PredictedLOD = GetPredictedLODLevel();
2059     Если (!CVarEnableClothPhysics.GetValueOnGameThread() || bClothingSimulationSuspended)
2061       Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
2065         Объявляет — constexpr bool bIsInitialization = false;
2066         Вызывает ClothingSimulationInstance.FillContextAndPrepareTick(this, DeltaTime, bIsInitialization)
2069       Вызывает WritebackClothingSimulationData()
2071     Иначе
2074       Вызывает ForceClothNextUpdateTeleportAndReset()
2078   Вызывает PendingRadialForces.Reset()
2081   Записывает в bOldForceRefPose значение bForceRefpose
2084   Объявляет — const bool bDoLateEnd = CVarAnimationDelaysEndGroup.GetValueOnGameThread() > 0;
2085   Объявляет — const bool bRequiresPhysics = EndPhysicsTickFunction.IsTickFunctionRegistered();
2086   Объявляет — const ETickingGroup EndTickGroup = bDoLateEnd && !bRequiresPhysics ? TG_PostPhysics : TG_PrePhysics;
2087   Если (ThisTickFunction)
2089     Записывает в ThisTickFunction->EndTickGroup значение EndTickGroup
2091     Объявляет — const bool bDoHiPri = CVarHiPriSkinnedMeshesTicks.GetValueOnGameThread() > 0;
2092     Вызывает check(PrimaryComponentTick.bHighPriority == bDoHiPri)
2101   Если (!IsRunningParallelEvaluation() && !bRequiresPhysics)
2109     Вызывает ConditionallyDispatchQueuedAnimEvents()
```

<a id="sym-1322421"></a>

## USkeletalMeshComponent::ConditionallyDispatchQueuedAnimEvents

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2114 · function

```
void USkeletalMeshComponent::ConditionallyDispatchQueuedAnimEvents()
```

AST · строки 2114–2136

```
2116 Если (bNeedsQueuedAnimEventsDispatched)
2118   Записывает в bNeedsQueuedAnimEventsDispatched значение false
2121   Перебор — for (UAnimInstance* LinkedInstance : TArray<TObjectPtr<UAnimInstance>, TInlineAllocator<8>>(LinkedInstances))
2123     Вызывает LinkedInstance->DispatchQueuedAnimEvents()
2126   Если (AnimScriptInstance)
2128     Вызывает AnimScriptInstance->DispatchQueuedAnimEvents()
2131   Если (PostProcessAnimInstance)
2133     Вызывает PostProcessAnimInstance->DispatchQueuedAnimEvents()
```

<a id="sym-1322422"></a>

## IntersectBoneIndexArrays

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2142 · function

```
void IntersectBoneIndexArrays(TArray<FBoneIndexType> & Output,const TArray<FBoneIndexType> & A,const TArray<FBoneIndexType> & B)
```

AST · строки 2142–2166

```
2144 Объявляет — int32 APos = 0;
2145 Объявляет — int32 BPos = 0;
2146 Цикл с условием — while( APos < A.Num() && BPos < B.Num() )
2149   Если ( A[APos] < B[BPos] )
2151     Операция — APos++
2154   Иначе
2154     Если ( B[BPos] < A[APos] )
2156       Операция — BPos++
2159     Иначе
2161       Вызывает Output.Add( A[APos] )
2162       Операция — APos++
2163       Операция — BPos++
```

<a id="sym-1322423"></a>

## USkeletalMeshComponent::RecalcRequiredCurves

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2170 · function

```
void USkeletalMeshComponent::RecalcRequiredCurves()
```

AST · строки 2170–2196

```
2172 Если (!GetSkeletalMeshAsset())
2174   Завершает вызов без значения
2177 Объявляет — UE::Anim::FCurveFilterSettings CurveFilterSettings = GetCurveFilterSettings();
2180 Если (AnimScriptInstance)
2182   Вызывает AnimScriptInstance->RecalcRequiredCurves(CurveFilterSettings)
2185 Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
2187   Вызывает LinkedInstance->RecalcRequiredCurves(CurveFilterSettings)
2190 Если (PostProcessAnimInstance)
2192   Вызывает PostProcessAnimInstance->RecalcRequiredCurves(CurveFilterSettings)
2195 Вызывает MarkRequiredCurveUpToDate()
```

<a id="sym-1322424"></a>

## USkeletalMeshComponent::ComputeRequiredBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2198 · function

```
void USkeletalMeshComponent::ComputeRequiredBones(TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & OutFillComponentSpaceTransformsRequiredBones,int32 LODIndex,bool bIgnorePhysicsAsset) const
```

AST · строки 2198–2277

```
2200 Вызывает OutRequiredBones.Reset()
2201 Вызывает OutFillComponentSpaceTransformsRequiredBones.Reset()
2203 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
2204 Если (!SkelMesh)
2206   Завершает вызов без значения
2209 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
2210 Если (!SkelMeshRenderData)
2214   Вызывает UE_LOGF(LogAnimation, Warning, "Skeletal Mesh asset '%ls' has no render data", *SkelMesh->GetName())
2215   Завершает вызов без значения
2220 Если (SkelMeshRenderData->LODRenderData.Num() == 0)
2223   Вызывает UE_LOGF(LogAnimation, Warning, "Skeletal Mesh asset '%ls' has no LODs", *SkelMesh->GetName())
2224   Завершает вызов без значения
2227 Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, SkelMeshRenderData->LODRenderData.Num() - 1)
2230 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
2231 Записывает в OutRequiredBones значение LODData.RequiredBones
2234 Вызывает GetRequiredVirtualBones(SkelMesh, OutRequiredBones)
2236 Объявляет — const UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
2239 Если (!bIgnorePhysicsAsset && PhysicsAsset)
2241   Вызывает GetPhysicsRequiredBones(SkelMesh, PhysicsAsset, OutRequiredBones)
2247 Перебор — for (const TWeakObjectPtr<USkinnedMeshComponent>& FollowerPoseComponent : FollowerPoseComponents)
2249   Если (const USkinnedMeshComponent* const FollowerPoseComponentPtr = FollowerPoseComponent.Get())
2251     Вызывает FollowerPoseComponentPtr->GetAdditionalRequiredBonesForLeader(LODIndex, OutRequiredBones)
2258 Вызывает ExcludeHiddenBones(this, SkelMesh, OutRequiredBones)
2261 Объявляет — TArray<FBoneIndexType> NeededBonesForFillComponentSpaceTransforms;
2262 Вызывает GetSocketRequiredBones(SkelMesh, OutRequiredBones, NeededBonesForFillComponentSpaceTransforms)
2265 Вызывает GetShadowShapeRequiredBones(this, OutRequiredBones)
2268 Вызывает FAnimationRuntime::EnsureParentsPresent(OutRequiredBones, SkelMesh->GetRefSkeleton())
2269 Вызывает OutRequiredBones.Sort()
2271 Вызывает OutFillComponentSpaceTransformsRequiredBones.Reset(OutRequiredBones.Num() + NeededBonesForFillComponentSpaceTransforms.Num())
2272 Записывает в OutFillComponentSpaceTransformsRequiredBones значение OutRequiredBones
2274 Вызывает NeededBonesForFillComponentSpaceTransforms.Sort()
2275 Вызывает MergeInBoneIndexArrays(OutFillComponentSpaceTransformsRequiredBones, NeededBonesForFillComponentSpaceTransforms)
2276 Вызывает FAnimationRuntime::EnsureParentsPresent(OutFillComponentSpaceTransformsRequiredBones, SkelMesh->GetRefSkeleton())
```

<a id="sym-1322425"></a>

## USkeletalMeshComponent::ComputeValidMeshPoseTransforms

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2279 · function

```
void USkeletalMeshComponent::ComputeValidMeshPoseTransforms(TArray<FBoneIndexType> & InRequiredBones,TBitArray<> & OutValidTransforms) const
```

AST · строки 2279–2286

```
2281 Вызывает OutValidTransforms.Init(false, GetNumComponentSpaceTransforms())
2282 Цикл — for (int32 i = 0; i < InRequiredBones.Num(); ++i)
2284   Записывает в OutValidTransforms[InRequiredBones[i]] значение true
```

<a id="sym-1322426"></a>

## USkeletalMeshComponent::GetRequiredVirtualBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2288 · function

```
void USkeletalMeshComponent::GetRequiredVirtualBones(const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

AST · строки 2288–2294

```
2290 Вызывает check (SkeletalMesh != nullptr)
2293 Вызывает MergeInBoneIndexArrays(OutRequiredBones, SkeletalMesh->GetRefSkeleton().GetRequiredVirtualBones())
```

<a id="sym-1322427"></a>

## USkeletalMeshComponent::ExcludeHiddenBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2296 · function

```
void USkeletalMeshComponent::ExcludeHiddenBones(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

AST · строки 2296–2336

```
2298 Вызывает check(SkeletalMeshComponent != nullptr)
2299 Вызывает check(SkeletalMesh != nullptr)
2301 Объявляет — const TArray<uint8>& EditableBoneVisibilityStates = SkeletalMeshComponent->GetEditableBoneVisibilityStates();
2302 Если (SkeletalMeshComponent->ShouldUpdateBoneVisibility() && EditableBoneVisibilityStates.Num() > 0)
2304   Если (!ensureMsgf(EditableBoneVisibilityStates.Num() == SkeletalMeshComponent->GetNumComponentSpaceTransforms(), TEXT("Skeletal Mesh asset '%s' has incorrect BoneVisibilityStates. # of BoneVisibilityStates (%d), # of SkeletalMeshComponent->GetNumComponentSpaceTransforms() (%d)"), *SkeletalMesh->GetName(), EditableBoneVisibilityStates.Num(), SkeletalMeshComponent->GetNumComponentSpaceTransforms()))
2308     Завершает вызов без значения
2311   Если (ensureMsgf(EditableBoneVisibilityStates.Num() >= OutRequiredBones.Num(), TEXT("Skeletal Mesh asset '%s' has incorrect BoneVisibilityStates. # of BoneVisibilityStates (%d), # of OutRequiredBones (%d)"), *SkeletalMesh->GetName(), EditableBoneVisibilityStates.Num(), OutRequiredBones.Num()))
2315     Объявляет — int32 VisibleBoneWriteIndex = 0;
2316     Цикл — for (int32 i = 0; i < OutRequiredBones.Num(); ++i)
2318       Объявляет — FBoneIndexType CurBoneIndex = OutRequiredBones[i];
2321       Если (EditableBoneVisibilityStates[CurBoneIndex] == BVS_Visible || SkeletalMeshComponent->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones)
2324         Записывает в OutRequiredBones[VisibleBoneWriteIndex++] значение CurBoneIndex
2329     Объявляет — const int32 NumBonesHidden = OutRequiredBones.Num() - VisibleBoneWriteIndex;
2330     Если (NumBonesHidden > 0)
2332       Вызывает OutRequiredBones.RemoveAt(VisibleBoneWriteIndex, NumBonesHidden)
```

<a id="sym-1322428"></a>

## USkeletalMeshComponent::GetMirroringRequiredBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2338 · function

```
void USkeletalMeshComponent::GetMirroringRequiredBones(const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

AST · строки 2338–2340

```
2339 Пустое тело функции.
```

<a id="sym-1322429"></a>

## USkeletalMeshComponent::GetShadowShapeRequiredBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2342 · function

```
void USkeletalMeshComponent::GetShadowShapeRequiredBones(const USkeletalMeshComponent * SkeletalMeshComponent,TArray<FBoneIndexType> & OutRequiredBones)
```

AST · строки 2342–2355

```
2344 Если (SkeletalMeshComponent->SceneProxy && !SkeletalMeshComponent->SceneProxy->IsNaniteMesh())
2346   Объявляет — FSkeletalMeshSceneProxy* SkeletalMeshProxy = (FSkeletalMeshSceneProxy*)SkeletalMeshComponent->SceneProxy;
2347   Объявляет — const TArray<FBoneIndexType>& ShadowShapeBones = SkeletalMeshProxy->GetSortedShadowBoneIndices();
2349   Если (ShadowShapeBones.Num())
2352     Вызывает MergeInBoneIndexArrays(OutRequiredBones, ShadowShapeBones)
```

<a id="sym-1322430"></a>

## USkeletalMeshComponent::RecalcRequiredBones

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2358 · function

```
void USkeletalMeshComponent::RecalcRequiredBones(int32 LODIndex)
```

AST · строки 2358–2408

```
2360 Если (!GetSkeletalMeshAsset())
2362   Завершает вызов без значения
2365 Вызывает ComputeRequiredBones(RequiredBones, FillComponentSpaceTransformsRequiredBones, LODIndex, /*bIgnorePhysicsAsset=*/ false)
2368 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneSpaceTransforms = GetSkeletalMeshAsset()->GetRefSkeleton().GetRefBonePose();
2370 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Make sure no other parallel task is ongoing since we need to reset the shared required bones // and they might be in use HandleExistingParallelEvaluationTask(true, false);
2377 Если (SharedRequiredBones)
2379   Вызывает SharedRequiredBones->Reset()
2383 Если (AnimScriptInstance)
2385   Вызывает AnimScriptInstance->RecalcRequiredBones()
2388 Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
2390   Вызывает LinkedInstance->RecalcRequiredBones()
2393 Если (PostProcessAnimInstance)
2395   Вызывает PostProcessAnimInstance->RecalcRequiredBones()
2400 Вызывает MarkRequiredCurveUpToDate()
2401 Записывает в bRequiredBonesUpToDate значение true
2404 Вызывает ClearCachedAnimProperties()
2406 Вызывает OnLODRequiredBonesUpdate_Static.Broadcast(this, LODIndex, RequiredBones)
2407 Вызывает OnLODRequiredBonesUpdate_Member.Broadcast(this, LODIndex, RequiredBones)
```

<a id="sym-1322431"></a>

## USkeletalMeshComponent::MarkRequiredCurveUpToDate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2410 · function

```
void USkeletalMeshComponent::MarkRequiredCurveUpToDate()
```

AST · строки 2410–2428

```
2412 Если (USkeletalMesh* Mesh = GetSkeletalMeshAsset())
2414   Если (USkeleton* Skeleton = Mesh->GetSkeleton())
2416     Записывает в CachedAnimCurveUidVersion значение GetSkeletalMeshAsset()->GetSkeleton()->GetAnimCurveUidVersion()
2419   Если (UAnimCurveMetaData* AnimCurveMetaData = Mesh->GetAssetUserData<UAnimCurveMetaData>())
2421     Записывает в CachedMeshCurveMetaDataVersion значение AnimCurveMetaData->GetVersionNumber()
2423   Иначе
2425     Записывает в CachedMeshCurveMetaDataVersion значение 0
```

<a id="sym-1322432"></a>

## USkeletalMeshComponent::AreRequiredCurvesUpToDate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2430 · function

```
bool USkeletalMeshComponent::AreRequiredCurvesUpToDate() const
```

AST · строки 2430–2450

```
2432 Если (USkeletalMesh* Mesh = GetSkeletalMeshAsset())
2434   Объявляет — uint16 MeshVersion = 0;
2435   Если (UAnimCurveMetaData* AnimCurveMetaData = Mesh->GetAssetUserData<UAnimCurveMetaData>())
2437     Записывает в MeshVersion значение AnimCurveMetaData->GetVersionNumber()
2440   Объявляет — uint16 SkeletonVersion = 0;
2441   Если (USkeleton* Skeleton = Mesh->GetSkeleton())
2443     Записывает в SkeletonVersion значение Skeleton->GetAnimCurveUidVersion()
2446   Возвращает CachedAnimCurveUidVersion == SkeletonVersion && CachedMeshCurveMetaDataVersion == MeshVersion
2449 Возвращает true
```

<a id="sym-1322433"></a>

## USkeletalMeshComponent::EvaluateAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2452 · function

```
void USkeletalMeshComponent::EvaluateAnimation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInForceRefPose,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,FCompactPose & OutPose,UE::Anim::FHeapAttributeContainer & OutAttributes) const
```

AST · строки 2452–2482

```
2454 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(SkeletalComponentAnimEvaluate, !IsInGameThread())
2456 Если ( !InSkeletalMesh )
2458   Завершает вызов без значения
2462 Если ( InSkeletalMesh->GetSkeleton() && InAnimInstance && InAnimInstance->ParallelCanEvaluate(InSkeletalMesh))
2466   Вызывает UE_ADD_CRASH_CONTEXT_SCOPE([&](FCrashContextExtendedWriter& Writer) { const FString Context = FString::Printf( TEXT("SkeletalMeshComponent='%s' SkeletalMesh='%s' Skeleton='%s' AnimInstance='%s' bForceRefPose=%s"), *GetNameSafe(this), *GetNameSafe(InSkeletalMesh), *GetNameSafe(InSkeletalMesh ? InSkeletalMesh->GetSkeleton() : nullptr), *GetNameSafe(InAnimInstance), bInForceRefPose ? TEXT("true") : TEXT("false") ); Writer.AddString(TEXT("AnimationContext"), *Context); })
2479   Объявляет — FParallelEvaluationData EvaluationData = { OutCurve, OutPose, OutAttributes };
2480   Вызывает InAnimInstance->ParallelEvaluateAnimation(bInForceRefPose, InSkeletalMesh, EvaluationData)
```

<a id="sym-1322434"></a>

## USkeletalMeshComponent::EvaluateAnimation::__anon9401cb820502

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2467 · function

```
USkeletalMeshComponent::EvaluateAnimation::__anon9401cb820502(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 2467–2477

```
2466 Захват лямбды — [&]
2468 Объявляет — const FString Context = FString::Printf( TEXT("SkeletalMeshComponent='%s' SkeletalMesh='%s' Skeleton='%s' AnimInstance='%s' bForceRefPose=%s"), *GetNameSafe(this), *GetNameSafe(InSkeletalMesh), *GetNameSafe(InSkeletalMesh ? InSkeletalMesh->GetSkeleton() : nullptr), *GetNameSafe(InAnimInstance), bInForceRefPose ? TEXT("true") : TEXT("false") );
2476 Вызывает Writer.AddString(TEXT("AnimationContext"), *Context)
```

<a id="sym-1322435"></a>

## USkeletalMeshComponent::UpdateFollowerComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2484 · function

```
void USkeletalMeshComponent::UpdateFollowerComponent()
```

AST · строки 2484–2519

```
2486 Вызывает ResetMorphTargetCurves()
2488 Если (ensure(LeaderPoseComponent.IsValid()))
2490   Если (USkeletalMeshComponent* LeaderSMC = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get()))
2493     Если (LeaderSMC->AnimScriptInstance)
2495       Вызывает LeaderSMC->AnimScriptInstance->RefreshCurves(this)
2501     Если (GetSkeletalMeshAsset())
2503       Вызывает check(MorphTargetWeights.Num() == GetSkeletalMeshAsset()->GetMorphTargets().Num())
2504       Если (LeaderSMC->MorphTargetCurves.Num() > 0)
2506         Вызывает FAnimationRuntime::AppendActiveMorphTargets(GetSkeletalMeshAsset(), LeaderSMC->MorphTargetCurves, ActiveMorphTargets, MorphTargetWeights)
2510       Если (MorphTargetCurves.Num() > 0)
2512         Вызывает FAnimationRuntime::AppendActiveMorphTargets(GetSkeletalMeshAsset(), MorphTargetCurves, ActiveMorphTargets, MorphTargetWeights)
2518 Вызывает Super::UpdateFollowerComponent()
```

<a id="sym-1322436"></a>

## USkeletalMeshComponent::PerformAnimationEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2523 · function

```
void USkeletalMeshComponent::PerformAnimationEvaluation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

Передаёт управление PerformAnimationProcessing с аргументами InSkeletalMesh, InAnimInstance, true, false, OutSpaceBases, OutBoneSpaceTransforms, OutRootBoneTranslation, OutCurve, OutAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 2523–2526

```
2525 Вызывает PerformAnimationProcessing(InSkeletalMesh, InAnimInstance, true, false, OutSpaceBases, OutBoneSpaceTransforms, OutRootBoneTranslation, OutCurve, OutAttributes)
```

<a id="sym-1322437"></a>

## USkeletalMeshComponent::PerformAnimationEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2528 · function

```
void USkeletalMeshComponent::PerformAnimationEvaluation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve)
```

AST · строки 2528–2532

```
2530 Объявляет — UE::Anim::FMeshAttributeContainer Attributes;
2531 Вызывает PerformAnimationEvaluation(InSkeletalMesh, InAnimInstance, OutSpaceBases, OutBoneSpaceTransforms, OutRootBoneTranslation, OutCurve, Attributes)
```

<a id="sym-1322438"></a>

## USkeletalMeshComponent::PerformAnimationProcessing

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2536 · function

```
void USkeletalMeshComponent::PerformAnimationProcessing(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInDoEvaluation,bool bInForceRefPose,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

AST · строки 2536–2582

```
2538 Вызывает CSV_SCOPED_TIMING_STAT(Animation, WorkerThreadTickTime)
2539 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(PerformAnimEvaluation, !IsInGameThread())
2542 Если (!InSkeletalMesh)
2544   Завершает вызов без значения
2548 Если (InAnimInstance && InAnimInstance->NeedsUpdate())
2550   Вызывает InAnimInstance->ParallelUpdateAnimation()
2553 Если (ShouldPostUpdatePostProcessInstance())
2556   Вызывает PostProcessAnimInstance->ParallelUpdateAnimation()
2560 Если (bInDoEvaluation && OutSpaceBases.Num() > 0)
2562   Объявляет — FMemMark Mark(FMemStack::Get());
2563   Объявляет — FCompactPose EvaluatedPose;
2565   Объявляет — UE::Anim::FHeapAttributeContainer Attributes;
2568   Вызывает EvaluateAnimation(InSkeletalMesh, InAnimInstance, bInForceRefPose, OutRootBoneTranslation, OutCurve, EvaluatedPose, Attributes)
2569   Вызывает EvaluatePostProcessMeshInstance(OutBoneSpaceTransforms, EvaluatedPose, OutCurve, InSkeletalMesh, OutRootBoneTranslation, Attributes, bInForceRefPose)
2572   Вызывает FinalizePoseEvaluationResult(InSkeletalMesh, OutBoneSpaceTransforms, OutRootBoneTranslation, EvaluatedPose)
2574   Если (EvaluatedPose.IsValid())
2576     Вызывает FinalizeAttributeEvaluationResults(EvaluatedPose.GetBoneContainer(), Attributes, OutAttributes)
2580   Вызывает InSkeletalMesh->FillComponentSpaceTransforms(OutBoneSpaceTransforms, FillComponentSpaceTransformsRequiredBones, OutSpaceBases)
```

<a id="sym-1322439"></a>

## USkeletalMeshComponent::PerformAnimationProcessing

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2585 · function

```
void USkeletalMeshComponent::PerformAnimationProcessing(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInDoEvaluation,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

Передаёт управление PerformAnimationProcessing с аргументами InSkeletalMesh, InAnimInstance, bInDoEvaluation, false, OutSpaceBases, OutBoneSpaceTransforms, OutRootBoneTranslation, OutCurve, OutAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 2585–2588

```
2587 Вызывает PerformAnimationProcessing(InSkeletalMesh, InAnimInstance, bInDoEvaluation, false, OutSpaceBases, OutBoneSpaceTransforms, OutRootBoneTranslation, OutCurve, OutAttributes)
```

<a id="sym-1322440"></a>

## USkeletalMeshComponent::EvaluatePostProcessMeshInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2590 · function

```
void USkeletalMeshComponent::EvaluatePostProcessMeshInstance(TArray<FTransform> & OutBoneSpaceTransforms,FCompactPose & InOutPose,FBlendedHeapCurve & OutCurve,const USkeletalMesh * InSkeletalMesh,FVector & OutRootBoneTranslation,UE::Anim::FHeapAttributeContainer & OutAttributes) const
```

Передаёт управление EvaluatePostProcessMeshInstance с аргументами OutBoneSpaceTransforms, InOutPose, OutCurve, InSkeletalMesh, OutRootBoneTranslation, OutAttributes, false. Сам вызов записан как отдельная инструкция.

AST · строки 2590–2593

```
2592 Вызывает EvaluatePostProcessMeshInstance(OutBoneSpaceTransforms, InOutPose, OutCurve, InSkeletalMesh, OutRootBoneTranslation, OutAttributes, false)
```

<a id="sym-1322441"></a>

## USkeletalMeshComponent::EvaluatePostProcessMeshInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2595 · function

```
void USkeletalMeshComponent::EvaluatePostProcessMeshInstance(TArray<FTransform> & OutBoneSpaceTransforms,FCompactPose & InOutPose,FBlendedHeapCurve & OutCurve,const USkeletalMesh * InSkeletalMesh,FVector & OutRootBoneTranslation,UE::Anim::FHeapAttributeContainer & OutAttributes,bool bInForceRefPose) const
```

AST · строки 2595–2620

```
2597 Если (ShouldEvaluatePostProcessInstance())
2600   Если (FAnimNode_LinkedInputPose* InputNode = PostProcessAnimInstance->GetLinkedInputPoseNode())
2602     Если (InOutPose.IsValid())
2604       Вызывает InputNode->CachedInputPose.CopyBonesFrom(InOutPose)
2605       Вызывает InputNode->CachedInputCurve.CopyFrom(OutCurve)
2606       Вызывает InputNode->CachedAttributes.CopyFrom(OutAttributes)
2607       Записывает в InputNode->bIsCachedInputPoseInitialized значение true
2609     Иначе
2611       Объявляет — const FBoneContainer& RequiredBone = PostProcessAnimInstance->GetRequiredBonesOnAnyThread();
2612       Вызывает InputNode->CachedInputPose.ResetToRefPose(RequiredBone)
2613       Вызывает InputNode->CachedInputCurve.InitFrom(RequiredBone)
2614       Записывает в InputNode->bIsCachedInputPoseInitialized значение true
2618   Вызывает EvaluateAnimation(InSkeletalMesh, PostProcessAnimInstance, bInForceRefPose, OutRootBoneTranslation, OutCurve, InOutPose, OutAttributes)
```

<a id="sym-1322442"></a>

## USkeletalMeshComponent::GetClothingSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2624 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const IClothingSimulation * USkeletalMeshComponent::GetClothingSimulation() const
```

AST · строки 2624–2631

```
2626 Если (const IClothingSimulationInterface* const ClothingSimulation = GetClothingSimulationInstances().Num() ? ClothingSimulationInstances[0].GetClothingSimulation() : nullptr)
2628   Возвращает ClothingSimulation->DynamicCastToIClothingSimulation()
2630 Возвращает nullptr
```

<a id="sym-1322443"></a>

## USkeletalMeshComponent::GetClothingSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2636 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulation * USkeletalMeshComponent::GetClothingSimulation()
```

AST · строки 2636–2643

```
2638 Если (IClothingSimulationInterface* const ClothingSimulation = GetClothingSimulationInstances().Num() ? ClothingSimulationInstances[0].GetClothingSimulation() : nullptr)
2640   Возвращает ClothingSimulation->DynamicCastToIClothingSimulation()
2642 Возвращает nullptr
```

<a id="sym-1322444"></a>

## USkeletalMeshComponent::GetClothingSimulationContext

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2647 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IClothingSimulationContext * USkeletalMeshComponent::GetClothingSimulationContext() const
```

AST · строки 2647–2650

```
2649 Возвращает GetClothingSimulationInstances().Num() ? ClothingSimulationInstances[0].GetClothingSimulationContext() : nullptr
```

<a id="sym-1322445"></a>

## USkeletalMeshComponent::GetClothingSimulationContext

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2653 · function

```
IClothingSimulationContext * USkeletalMeshComponent::GetClothingSimulationContext()
```

AST · строки 2653–2657

```
2655 Вызывает check(IsInGameThread())
2656 Возвращает GetClothingSimulationInstances().Num() ? ClothingSimulationInstances[0].GetClothingSimulationContext() : nullptr
```

<a id="sym-1322446"></a>

## USkeletalMeshComponent::GetClothingSimulationInteractor

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2659 · function

```
UClothingSimulationInteractor * USkeletalMeshComponent::GetClothingSimulationInteractor(const FName ClothingDataName) const
```

AST · строки 2659–2687

```
2661 Вызывает check(IsInGameThread())
2662 Если (ClothingDataName != NAME_None)
2664   Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : GetClothingSimulationInstances())
2666     Если (UClothingSimulationInteractor* const ClothingSimulationInteractor = ClothingSimulationInstance.GetClothingSimulationInteractor())
2668       Если (ClothingSimulationInteractor->ClothingInteractors.Contains(ClothingDataName))
2670         Возвращает ClothingSimulationInteractor
2675 Иначе
2675   Если (ClothingSimulationInstances.Num())
2678     Вызывает UE_CLOGF( ClothingSimulationInstances.Num() > 1, LogSkeletalMesh, Warning, "GetClothingSimulationInteractor must be passed a valid Clothing Data name to retrieve a Clothing Simulation Interactor for Skeletal Mesh [%ls], because this asset requires multiple simulation types.", GetSkeletalMeshAsset() ? *GetSkeletalMeshAsset()->GetName() : TEXT(""))
2684     Возвращает ClothingSimulationInstances[0].GetClothingSimulationInteractor()
2686 Возвращает nullptr
```

<a id="sym-1322447"></a>

## USkeletalMeshComponent::CompleteParallelClothSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2689 · function

```
void USkeletalMeshComponent::CompleteParallelClothSimulation()
```

AST · строки 2689–2699

```
2691 Если (IsValidRef(ParallelClothTask))
2694   Вызывает ParallelClothTask.SafeRelease()
2697   Вызывает WritebackClothingSimulationData()
```

<a id="sym-1322448"></a>

## USkeletalMeshComponent::UpdateClothSimulationContext

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2701 · function

```
void USkeletalMeshComponent::UpdateClothSimulationContext(float InDeltaTime)
```

AST · строки 2701–2743

```
2704 Вызывает CheckClothTeleport()
2706 Объявляет — bool bMustUpdateClothTransform = bForceCollisionUpdate;
2708 Объявляет — const bool bNeedsHardReset = ClothTeleportMode == EClothingTeleportMode::HardReset;
2709 Если (bPendingClothTransformUpdate)
2711   Записывает в bPendingClothTransformUpdate значение false
2712   Если (PendingTeleportType == ETeleportType::TeleportPhysics)
2714     Записывает в ClothTeleportMode значение (ClothTeleportMode > EClothingTeleportMode::Teleport) ? ClothTeleportMode : EClothingTeleportMode::Teleport
2716   Иначе
2716     Если (PendingTeleportType == ETeleportType::ResetPhysics)
2718       Записывает в ClothTeleportMode значение (ClothTeleportMode > EClothingTeleportMode::TeleportAndReset) ? ClothTeleportMode : EClothingTeleportMode::TeleportAndReset
2720   Записывает в bMustUpdateClothTransform значение true
2722 Если (bMustUpdateClothTransform)
2724   Вызывает UpdateClothTransformImp()
2728 Объявляет — const int32 PredictedLOD = GetPredictedLODLevel();
2729 Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
2731   Объявляет — constexpr bool bIsInitialization = false;
2732   Вызывает ClothingSimulationInstance.FillContextAndPrepareTick(this, InDeltaTime, bIsInitialization)
2733   Если (bNeedsHardReset)
2735     Вызывает ClothingSimulationInstance.HardResetSimulation()
2738   Вызывает ClothingSimulationInstance.SyncClothingInteractor()
2741 Записывает в PendingTeleportType значение ETeleportType::None
2742 Записывает в ClothTeleportMode значение EClothingTeleportMode::None
```

<a id="sym-1322449"></a>

## USkeletalMeshComponent::HandleExistingParallelClothSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2745 · function

```
void USkeletalMeshComponent::HandleExistingParallelClothSimulation()
```

AST · строки 2745–2765

```
2747 Если (bBindClothToLeaderComponent)
2749   Если (USkeletalMeshComponent* LeaderComp = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get()))
2751     Вызывает LeaderComp->HandleExistingParallelClothSimulation()
2755 Если (IsValidRef(ParallelClothTask))
2757   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EndParallelClothTask)
2758   Вызывает CSV_SCOPED_SET_WAIT_STAT(Cloth)
2761   Вызывает check(IsInGameThread())
2762   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ParallelClothTask, ENamedThreads::GameThread)
2763   Вызывает CompleteParallelClothSimulation()
```

<a id="sym-1322450"></a>

## USkeletalMeshComponent::WritebackClothingSimulationData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2767 · function

```
void USkeletalMeshComponent::WritebackClothingSimulationData()
```

AST · строки 2767–2805

```
2769 Если (ClothingSimulationInstances.Num())
2771   Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
2773   Объявляет — const USkinnedMeshComponent* OverrideComponent = nullptr;
2774   Если (LeaderPoseComponent.IsValid())
2776     Записывает в OverrideComponent значение LeaderPoseComponent.Get()
2779     Если (GetLeaderBoneMap().Num() == 0)
2781       Вызывает CurrentSimulationData.Reset()
2782       Завершает вызов без значения
2787   Цикл — for (TMap<int32, FClothSimulData>::TIterator DataIter = CurrentSimulationData.CreateIterator(); DataIter; ++DataIter)
2789     Вызывает DataIter.Value().Reset()
2792   Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
2794     Вызывает ClothingSimulationInstance.AppendSimulationData(CurrentSimulationData, this, OverrideComponent)
2797   Цикл — for (TMap<int32, FClothSimulData>::TIterator DataIter = CurrentSimulationData.CreateIterator(); DataIter; ++DataIter)
2799     Если (DataIter.Value().IsReset())
2801       Вызывает DataIter.RemoveCurrent()
```

<a id="sym-1322451"></a>

## USkeletalMeshComponent::DoInstancePreEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2807 · function

```
void USkeletalMeshComponent::DoInstancePreEvaluation()
```

AST · строки 2807–2823

```
2809 Если (AnimScriptInstance)
2811   Вызывает AnimScriptInstance->PreEvaluateAnimation()
2813   Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
2815     Вызывает LinkedInstance->PreEvaluateAnimation()
2819 Если (ShouldEvaluatePostProcessInstance())
2821   Вызывает PostProcessAnimInstance->PreEvaluateAnimation()
```

<a id="sym-1322452"></a>

## USkeletalMeshComponent::DoInstancePostEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2825 · function

```
void USkeletalMeshComponent::DoInstancePostEvaluation()
```

AST · строки 2825–2841

```
2827 Если (AnimScriptInstance)
2829   Вызывает AnimScriptInstance->PostEvaluateAnimation()
2831   Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
2833     Вызывает LinkedInstance->PostEvaluateAnimation()
2837 Если (PostProcessAnimInstance)
2839   Вызывает PostProcessAnimInstance->PostEvaluateAnimation()
```

<a id="sym-1322453"></a>

## USkeletalMeshComponent::DoInstanceFinalizeAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2843 · function

```
void USkeletalMeshComponent::DoInstanceFinalizeAnimation(bool bWasEvaluated)
```

AST · строки 2843–2859

```
2845 Если (AnimScriptInstance)
2847   Вызывает AnimScriptInstance->FinalizeAnimation(bWasEvaluated)
2849   Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
2851     Вызывает LinkedInstance->FinalizeAnimation(bWasEvaluated)
2855 Если (PostProcessAnimInstance)
2857   Вызывает PostProcessAnimInstance->FinalizeAnimation(bWasEvaluated)
```

<a id="sym-1322454"></a>

## USkeletalMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 2862 · function

```
void USkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST с фрагментами · строки 2862–3041

```
2864 Если (!bEnableAnimation)
2866   Завершает вызов без значения
2869 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimGameThreadTime)
2870 Вызывает SCOPE_CYCLE_COUNTER(STAT_RefreshBoneTransforms)
2872 Вызывает check(IsInGameThread())
2874 Если (!GetSkeletalMeshAsset() || GetNumComponentSpaceTransforms() == 0)
2876   Завершает вызов без значения
2880 Если (!bRequiredBonesUpToDate)
2882   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_RecalcRequiredBones)
2883   Вызывает RecalcRequiredBones(GetPredictedLODLevel())
2886 Иначе
2886   Если (!AreRequiredCurvesUpToDate())
2888     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_RecalcRequiredCurves)
2889     Вызывает RecalcRequiredCurves()
2892 Объявляет — const bool bCachedShouldUseUpdateRateOptimizations = ShouldUseUpdateRateOptimizations() && AnimUpdateRateParams != nullptr;
2893 Объявляет — const bool bDoEvaluationRateOptimization = (bExternalTickRateControlled && bExternalEvaluationRateLimited) || (bCachedShouldUseUpdateRateOptimizations && AnimUpdateRateParams->DoEvaluationRateOptimizations());
2897 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bInvalidCachedBones = bDoEvaluationRateOptimization && ((BoneSpaceTransforms.Num() != GetSkeletalMeshAsset()->GetRefSkeleton().GetNum()) || (BoneSpaceTransforms.Num() != CachedBoneSpaceTransforms.Num()) || (GetNumComponentSpaceTransforms() != CachedComponentSpaceTransforms.Num()));
2903 Объявляет — const bool bInvalidCachedCurve = bDoEvaluationRateOptimization && CachedCurve.Num() != AnimCurves.Num();
2904 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const bool bInvalidCachedAttributes = bDoEvaluationRateOptimization && CachedAttributes != CustomAttributes;
2907 Объявляет — const bool bShouldDoEvaluation = !bDoEvaluationRateOptimization || bInvalidCachedBones || bInvalidCachedCurve || (bExternalTickRateControlled && bExternalUpdate) || (bCachedShouldUseUpdateRateOptimizations && !AnimUpdateRateParams->ShouldSkipEvaluation());
2909 Объявляет — const bool bShouldInterpolateSkippedFrames = (bExternalTickRateControlled && bExternalInterpolate) || (bCachedShouldUseUpdateRateOptimizations && AnimUpdateRateParams->ShouldInterpolateSkippedFrames());
2911 Объявляет — const bool bShouldDoInterpolation = TickFunction != nullptr && bDoEvaluationRateOptimization && !bInvalidCachedBones && bShouldInterpolateSkippedFrames;
2913 Объявляет — const bool bShouldDoParallelInterpolation = bShouldDoInterpolation && CVarUseParallelAnimationInterpolation.GetValueOnGameThread() == 1;
2915 Объявляет — const bool bDoPAE = !!CVarUseParallelAnimationEvaluation.GetValueOnGameThread() && (FApp::ShouldUseThreadingForPerformance() || FForkProcessHelper::SupportsMultithreadingPostFork());
2917 Объявляет — const bool bMainInstanceValidForParallelWork = AnimScriptInstance == nullptr || AnimScriptInstance->CanRunParallelWork();
2918 Объявляет — const bool bPostInstanceValidForParallelWork = PostProcessAnimInstance == nullptr || PostProcessAnimInstance->CanRunParallelWork();
2919 Объявляет — const bool bHasValidInstanceForParallelWork = HasValidAnimationInstance() && bMainInstanceValidForParallelWork && bPostInstanceValidForParallelWork;
2920 Объявляет — const bool bDoParallelEvaluation = bHasValidInstanceForParallelWork && bDoPAE && (bShouldDoEvaluation || bShouldDoParallelInterpolation) && TickFunction && TickFunction->IsCompletionHandleValid();
2921 Объявляет — const bool bBlockOnTask = !bDoParallelEvaluation;
2924 Объявляет — const bool bPerformPostAnimEvaluation = true;
2925 Если (HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation))
2927   Завершает вызов без значения
2930 Записывает в AnimEvaluationContext.SkeletalMesh значение GetSkeletalMeshAsset()
2931 Записывает в AnimEvaluationContext.AnimInstance значение AnimScriptInstance
2932 Записывает в AnimEvaluationContext.PostProcessAnimInstance значение (ShouldEvaluatePostProcessInstance())? ToRawPtr(PostProcessAnimInstance): nullptr
2934 Записывает в AnimEvaluationContext.bDoEvaluation значение bShouldDoEvaluation
2935 Записывает в AnimEvaluationContext.bDoInterpolation значение bShouldDoInterpolation
2936 Записывает в AnimEvaluationContext.bDuplicateToCacheBones значение bInvalidCachedBones || (bDoEvaluationRateOptimization && AnimEvaluationContext.bDoEvaluation && !AnimEvaluationContext.bDoInterpolation)
2937 Записывает в AnimEvaluationContext.bDuplicateToCacheCurve значение bInvalidCachedCurve || (bDoEvaluationRateOptimization && AnimEvaluationContext.bDoEvaluation && !AnimEvaluationContext.bDoInterpolation)
2939 Записывает в AnimEvaluationContext.bDuplicateToCachedAttributes значение bInvalidCachedAttributes || (bDoEvaluationRateOptimization && AnimEvaluationContext.bDoEvaluation && !AnimEvaluationContext.bDoInterpolation)
2940 Записывает в AnimEvaluationContext.bForceRefPose значение bForceRefpose
2942 Если (!bDoEvaluationRateOptimization)
2945   Вызывает CachedBoneSpaceTransforms.Reset()
2946   Вызывает CachedComponentSpaceTransforms.Reset()
2947   Вызывает CachedCurve.Empty()
2948   Вызывает CachedAttributes.Empty()
2951 Если (bShouldDoEvaluation)
2955   Вызывает DoInstancePreEvaluation()
2961   Объявляет — bool bShouldTickAnimation = false;
2962   Если (AnimScriptInstance && !AnimScriptInstance->NeedsUpdate())
2964     Записывает в bShouldTickAnimation значение !AnimScriptInstance->GetUpdateCounter().HasEverBeenUpdated()
2967   Если (!bDisablePostProcessBlueprint && PostProcessAnimInstance && ShouldEvaluatePostProcessAnimBP() && !PostProcessAnimInstance->NeedsUpdate())
2969     Записывает в bShouldTickAnimation значение bShouldTickAnimation || !PostProcessAnimInstance->GetUpdateCounter().HasEverBeenUpdated()
2972   Если (bShouldTickAnimation)
2975     Вызывает TickAnimation(0.f, false)
2980 Если (bDoParallelEvaluation)
2982   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_SetupParallel)
2984   Вызывает DispatchParallelEvaluationTasks(TickFunction)
2986 Иначе
2988   Если (AnimEvaluationContext.bDoEvaluation || AnimEvaluationContext.bDoInterpolation)
2990     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_GamethreadEval)
2992     Вызывает DoParallelEvaluationTasks_OnGameThread()
2994   Иначе
2996     Если (!AnimEvaluationContext.bDoInterpolation)
2998       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_CopyBones)
3000       Если (CachedBoneSpaceTransforms.Num())
3002         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneSpaceTransforms.Reset();
3004         Вызывает BoneSpaceTransforms.Append(CachedBoneSpaceTransforms)
3005         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3007       Если (CachedComponentSpaceTransforms.Num())
3009         Объявляет — TArray<FTransform>& LocalEditableSpaceBases = GetEditableComponentSpaceTransforms();
3010         Вызывает LocalEditableSpaceBases.Reset()
3011         Вызывает LocalEditableSpaceBases.Append(CachedComponentSpaceTransforms)
3013       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AnimCurves.CopyFrom(CachedCurve);
3015       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CachedAttributes.ContainsData())
3018       Вызывает CustomAttributes.CopyFrom(CachedAttributes)
3021     Если (AnimScriptInstance && AnimScriptInstance->NeedsUpdate())
3023       Вызывает AnimScriptInstance->ParallelUpdateAnimation()
3026     Если (ShouldPostUpdatePostProcessInstance())
3028       Вызывает PostProcessAnimInstance->ParallelUpdateAnimation()
3032   Вызывает PostAnimEvaluation(AnimEvaluationContext)
3033   Вызывает AnimEvaluationContext.Clear()
3036 Если (TickFunction == nullptr && ShouldBlendPhysicsBones())
3039   Вызывает FinalizeBoneTransform()
```

<a id="sym-1322455"></a>

## USkeletalMeshComponent::SwapEvaluationContextBuffers

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3043 · function

```
void USkeletalMeshComponent::SwapEvaluationContextBuffers()
```

AST · строки 3043–3059

```
3045 Вызывает Exchange(AnimEvaluationContext.ComponentSpaceTransforms, GetEditableComponentSpaceTransforms())
3046 Вызывает Exchange(AnimEvaluationContext.CachedComponentSpaceTransforms, CachedComponentSpaceTransforms)
3047 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Exchange(AnimEvaluationContext.BoneSpaceTransforms, BoneSpaceTransforms);
3049 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Exchange(AnimEvaluationContext.CachedBoneSpaceTransforms, CachedBoneSpaceTransforms);
3051 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Exchange(AnimEvaluationContext.Curve, AnimCurves);
3053 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Exchange(AnimEvaluationContext.CachedCurve, CachedCurve);
3055 Вызывает Exchange(AnimEvaluationContext.RootBoneTranslation, RootBoneTranslation)
3057 Вызывает Exchange(AnimEvaluationContext.CustomAttributes, CustomAttributes)
3058 Вызывает Exchange(AnimEvaluationContext.CachedCustomAttributes, CachedAttributes)
```

<a id="sym-1322456"></a>

## USkeletalMeshComponent::DispatchParallelEvaluationTasks

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3061 · function

```
void USkeletalMeshComponent::DispatchParallelEvaluationTasks(FActorComponentTickFunction * TickFunction)
```

AST · строки 3061–3097

```
3065 Если (AutoRTFM::IsTransactional())
3067   Вызывает ensureMsgf(false, TEXT("Should not be calling `DispatchParallelEvaluationTasks` from within a transaction!"))
3068   Вызывает check(!IsValidRef(ParallelAnimationEvaluationTask))
3069   Вызывает DoParallelEvaluationTasks_OnGameThread()
3070   Завершает вызов без значения
3073 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
3074 Вызывает SwapEvaluationContextBuffers()
3076 Ветка препроцессора — #if WITH_EDITOR
3078   Если (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
3080     Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ GetSkeletalMeshAsset() })
3085 Вызывает check(!IsValidRef(ParallelAnimationEvaluationTask))
3086 Записывает в ParallelAnimationEvaluationTask значение TGraphTask<FParallelAnimationEvaluationTask>::CreateTask().ConstructAndDispatchWhenReady(this)
3089 Объявляет — FGraphEventArray Prerequistes;
3090 Вызывает Prerequistes.Add(ParallelAnimationEvaluationTask)
3091 Объявляет — FGraphEventRef TickCompletionEvent = TGraphTask<FParallelAnimationCompletionTask>::CreateTask(&Prerequistes).ConstructAndDispatchWhenReady(this);
3093 Если ( TickFunction )
3095   Вызывает TickFunction->GetCompletionHandle()->DontCompleteUntil(TickCompletionEvent)
```

<a id="sym-1322457"></a>

## USkeletalMeshComponent::DoParallelEvaluationTasks_OnGameThread

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3099 · function

```
void USkeletalMeshComponent::DoParallelEvaluationTasks_OnGameThread()
```

AST · строки 3099–3116

```
3101 Ветка препроцессора — #if WITH_EDITOR
3104   Если (GIsReinstancing)
3106     Завершает вызов без значения
3111 Вызывает SwapEvaluationContextBuffers()
3113 Вызывает ParallelAnimationEvaluation()
3115 Вызывает SwapEvaluationContextBuffers()
```

<a id="sym-1322458"></a>

## USkeletalMeshComponent::DispatchParallelTickPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3118 · function

```
void USkeletalMeshComponent::DispatchParallelTickPose(FActorComponentTickFunction * TickFunction)
```

AST с фрагментами · строки 3118–3179

```
3120 Вызывает check(TickFunction)
3122 Если (GetSkeletalMeshAsset() != nullptr)
3124   Если ((AnimScriptInstance && AnimScriptInstance->NeedsUpdate()) || (PostProcessAnimInstance && PostProcessAnimInstance->NeedsUpdate()))
3127     Если (ShouldTickAnimation())
3129       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkeletalMeshComponent_RefreshBoneTransforms_DispatchParallelTickPose)
3132       Объявляет — const bool bDoPAE = !!CVarUseParallelAnimationEvaluation.GetValueOnGameThread() && (FApp::ShouldUseThreadingForPerformance() || FForkProcessHelper::SupportsMultithreadingPostFork());
3134       Объявляет — const bool bDoParallelUpdate = bDoPAE && TickFunction->IsCompletionHandleValid();
3136       Объявляет — const bool bBlockOnTask = !bDoParallelUpdate;
3139       Объявляет — const bool bPerformPostAnimEvaluation = true;
3140       Если (HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation))
3142         Завершает вызов без значения
3146       Записывает в AnimEvaluationContext.SkeletalMesh значение GetSkeletalMeshAsset()
3147       Записывает в AnimEvaluationContext.AnimInstance значение AnimScriptInstance
3150       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AnimCurves.Empty();
3152       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CustomAttributes.Empty();
3157       Записывает в AnimEvaluationContext.bDoEvaluation значение false
3158       Записывает в AnimEvaluationContext.bDoInterpolation значение false
3159       Записывает в AnimEvaluationContext.bDuplicateToCacheBones значение false
3160       Записывает в AnimEvaluationContext.bDuplicateToCacheCurve значение false
3161       Записывает в AnimEvaluationContext.bDuplicateToCachedAttributes значение false
3164       Вызывает DoInstancePreEvaluation()
3166       Если (bDoParallelUpdate)
3168         Вызывает DispatchParallelEvaluationTasks(TickFunction)
3170       Иначе
3173         Вызывает DoParallelEvaluationTasks_OnGameThread()
3174         Вызывает PostAnimEvaluation(AnimEvaluationContext)
```

<a id="sym-1322459"></a>

## USkeletalMeshComponent::PostAnimEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3181 · function

```
void USkeletalMeshComponent::PostAnimEvaluation(FAnimationEvaluationContext & EvaluationContext)
```

AST с фрагментами · строки 3181–3381

```
3183 Ветка препроцессора — #if DO_CHECK
3184   Вызывает checkf(!bPostEvaluatingAnimation, TEXT("PostAnimEvaluation already in progress, recursion detected for SkeletalMeshComponent [%s], AnimInstance [%s]"), *GetPathNameSafe(this), *GetPathNameSafe(EvaluationContext.AnimInstance))
3186   Вызывает FGuardValue_Bitfield(bPostEvaluatingAnimation, true)
3189 Вызывает SCOPE_CYCLE_COUNTER(STAT_PostAnimEvaluation)
3191 Если (EvaluationContext.AnimInstance)
3193   Вызывает EvaluationContext.AnimInstance->PostUpdateAnimation()
3196 Если (ShouldPostUpdatePostProcessInstance())
3198   Вызывает PostProcessAnimInstance->PostUpdateAnimation()
3201 Если (!IsRegistered() && !IsPreRegistering())
3203   Завершает вызов без значения
3206 Если (CVarUseParallelAnimationInterpolation.GetValueOnGameThread() == 0)
3208   Если (EvaluationContext.bDuplicateToCacheCurve)
3210     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CachedCurve.CopyFrom(AnimCurves);
3212     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3215   Если (EvaluationContext.bDuplicateToCachedAttributes)
3217     Вызывает CachedAttributes.CopyFrom(CustomAttributes)
3220   Если (EvaluationContext.bDuplicateToCacheBones)
3222     Вызывает CachedComponentSpaceTransforms.Reset()
3223     Вызывает CachedComponentSpaceTransforms.Append(GetEditableComponentSpaceTransforms())
3224     Вызывает CachedBoneSpaceTransforms.Reset()
3225     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CachedBoneSpaceTransforms.Append(BoneSpaceTransforms);
3227     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3230   Если (EvaluationContext.bDoInterpolation)
3232     Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateSkippedFrames)
3234     Объявляет — float Alpha;
3235     Если (bEnableUpdateRateOptimizations && AnimUpdateRateParams)
3237       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3243       Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
3245         Вызывает LinkedInstance->OnUROPreInterpolation()
3248       Если (PostProcessAnimInstance)
3250         Вызывает PostProcessAnimInstance->OnUROPreInterpolation()
3252       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Alpha = AnimUpdateRateParams->GetInterpolationAlpha();
3256     Иначе
3258       Записывает в Alpha значение ExternalInterpolationAlpha
3261     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimationRuntime::LerpBoneTransforms(BoneSpaceTransforms, CachedBoneSpaceTransforms, Alpha, RequiredBones);
3263     Вызывает GetSkeletalMeshAsset()->FillComponentSpaceTransforms(BoneSpaceTransforms, FillComponentSpaceTransformsRequiredBones, GetEditableComponentSpaceTransforms())
3266     Вызывает AnimCurves.LerpTo(CachedCurve, Alpha)
3267     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Interpolate custom attributes UE::Anim::Attributes::InterpolateAttributes(CustomAttributes, CachedAttributes, Alpha);
3276 Если (EvaluationContext.bDoEvaluation || EvaluationContext.bDoInterpolation)
3279   Вызывает ResetMorphTargetCurves()
3281   Если (AnimScriptInstance)
3283     Ветка препроцессора — #if WITH_EDITOR
3284       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetEditableAnimationCurves() = AnimCurves;
3286       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3288     Записывает в GetEditableCustomAttributes() значение CustomAttributes
3291     Вызывает AnimScriptInstance->UpdateCurvesPostEvaluation()
3295     Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
3297       Вызывает LinkedInstance->CopyCurveValues(*AnimScriptInstance)
3302   Вызывает UpdateMorphTargetOverrideCurves()
3304   Если (PostProcessAnimInstance)
3306     Если (AnimScriptInstance)
3310       Вызывает PostProcessAnimInstance->CopyCurveValues(*AnimScriptInstance)
3312     Иначе
3315       Вызывает PostProcessAnimInstance->UpdateCurvesPostEvaluation()
3320   Если (EvaluationContext.bDoEvaluation)
3322     Вызывает DoInstancePostEvaluation()
3325   Вызывает DoInstanceFinalizeAnimation(EvaluationContext.bDoEvaluation)
3327   Записывает в bNeedToFlipSpaceBaseBuffers значение true
3329   Если (Bodies.Num() > 0 || bEnablePerPolyCollision)
3332     Если (bSkipKinematicUpdateWhenInterpolating)
3334       Если (EvaluationContext.bDoEvaluation)
3337         Вызывает UpdateKinematicBonesToAnim(EvaluationContext.bDoInterpolation ? CachedComponentSpaceTransforms : GetEditableComponentSpaceTransforms(), ETeleportType::None, true)
3338         Вызывает UpdateRBJointMotors()
3341     Иначе
3343       Вызывает UpdateKinematicBonesToAnim(GetEditableComponentSpaceTransforms(), ETeleportType::None, true)
3344       Вызывает UpdateRBJointMotors()
3349   Ветка препроцессора — #if WITH_EDITOR
3351     Если (!ShouldBlendPhysicsBones() || GetWorld()->WorldType == EWorldType::Editor)
3354       Вызывает FinalizeAnimationUpdate()
3356     Ветка препроцессора — #else
3357       Если (!ShouldBlendPhysicsBones())
3360         Вызывает FinalizeAnimationUpdate()
3364 Иначе
3366   Вызывает DoInstanceFinalizeAnimation(false)
3377   Вызывает ConditionallyDispatchQueuedAnimEvents()
3380 Вызывает AnimEvaluationContext.Clear()
```

<a id="sym-1322460"></a>

## USkeletalMeshComponent::ApplyAnimationCurvesToComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3383 · function

```
void USkeletalMeshComponent::ApplyAnimationCurvesToComponent(const TMap<FName,float> * InMaterialParameterCurves,const TMap<FName,float> * InAnimationMorphCurves)
```

AST · строки 3383–3415

```
3385 Объявляет — const bool bContainsMaterialCurves = InMaterialParameterCurves && InMaterialParameterCurves->Num() > 0;
3386 Если (bContainsMaterialCurves)
3388   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAnimInstanceProxy_UpdateComponentsMaterialParameters)
3389   Цикл — for (auto Iter = InMaterialParameterCurves->CreateConstIterator(); Iter; ++Iter)
3391     Объявляет — FName ParameterName = Iter.Key();
3392     Объявляет — float ParameterValue = Iter.Value();
3393     Вызывает SetScalarParameterValueOnMaterials(ParameterName, ParameterValue)
3397 Объявляет — const bool bContainsMorphCurves = InAnimationMorphCurves && InAnimationMorphCurves->Num() > 0;
3398 Если (GetSkeletalMeshAsset() && bContainsMorphCurves)
3401   Вызывает FAnimationRuntime::AppendActiveMorphTargets(GetSkeletalMeshAsset(), *InAnimationMorphCurves, ActiveMorphTargets, MorphTargetWeights)
3405 Если (bPropagateCurvesToFollowers && (bContainsMorphCurves || bContainsMaterialCurves) && FollowerPoseComponents.Num() > 0)
3407   Перебор — for (TWeakObjectPtr<USkinnedMeshComponent> MeshComponent : FollowerPoseComponents)
3409     Если (USkeletalMeshComponent* SKComponent = Cast<USkeletalMeshComponent>(MeshComponent.Get()))
3411       Вызывает SKComponent->ApplyAnimationCurvesToComponent(InMaterialParameterCurves, InAnimationMorphCurves)
```

<a id="sym-1322461"></a>

## USkeletalMeshComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3417 · function

```
FBoxSphereBounds USkeletalMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 3417–3506

```
3419 Вызывает SCOPE_CYCLE_COUNTER(STAT_CalcSkelMeshBounds)
3424 Если (bCachedWorldSpaceBoundsUpToDate || bCachedLocalBoundsUpToDate)
3426   Объявляет — FBoxSphereBounds Result;
3427   Если (bCachedLocalBoundsUpToDate)
3429     Записывает в Result значение CachedWorldOrLocalSpaceBounds.TransformBy(LocalToWorld)
3431   Иначе
3433     Записывает в Result значение CachedWorldOrLocalSpaceBounds.TransformBy(CachedWorldToLocalTransform * LocalToWorld.ToMatrixWithScale())
3436   Если (bIncludeComponentLocationIntoBounds)
3438     Объявляет — const FVector ComponentLocation = GetComponentLocation();
3439     Возвращает Result + FBoxSphereBounds(ComponentLocation, FVector(1.0f), 1.0f)
3441   Иначе
3443     Возвращает Result
3447 Иначе
3449   Объявляет — FVector RootBoneOffset = RootBoneTranslation;
3453   Если (LeaderPoseComponent.IsValid())
3455     Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
3456     Вызывает check(LeaderPoseComponentInst)
3457     Если (LeaderPoseComponentInst->GetSkinnedAsset() && LeaderPoseComponentInst->bComponentUseFixedSkelBounds && LeaderPoseComponentInst->IsA((USkeletalMeshComponent::StaticClass())))
3461       Объявляет — const USkeletalMeshComponent* BaseComponent = CastChecked<USkeletalMeshComponent>(LeaderPoseComponentInst);
3462       Записывает в RootBoneOffset значение BaseComponent->RootBoneTranslation
3466   Объявляет — const bool bCacheLocalSpaceBounds = CVarCacheLocalSpaceBounds.GetValueOnAnyThread() != 0;
3468   Объявляет — const FTransform CachedBoundsTransform = bCacheLocalSpaceBounds ? FTransform::Identity : LocalToWorld;
3470   Объявляет — FBoxSphereBounds NewBounds = CalcMeshBound((FVector3f)RootBoneOffset, bHasValidBodies, CachedBoundsTransform);
3472   Если (bIncludeComponentLocationIntoBounds)
3474     Объявляет — const FVector ComponentLocation = GetComponentLocation();
3475     Объявляет — const FBoxSphereBounds ComponentLocationBounds(ComponentLocation, FVector(1.0f), 1.0f);
3476     Если (bCacheLocalSpaceBounds)
3478       Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld)
3479       Записывает в NewBounds значение NewBounds + ComponentLocationBounds
3480       Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld.ToInverseMatrixWithScale())
3482     Иначе
3484       Записывает в NewBounds значение NewBounds + ComponentLocationBounds
3488   Вызывает AddClothingBounds(NewBounds, CachedBoundsTransform)
3490   Записывает в CachedWorldOrLocalSpaceBounds значение NewBounds
3491   Записывает в bCachedLocalBoundsUpToDate значение bCacheLocalSpaceBounds
3492   Записывает в bCachedWorldSpaceBoundsUpToDate значение !bCacheLocalSpaceBounds
3494   Если (bCacheLocalSpaceBounds)
3496     Вызывает CachedWorldToLocalTransform.SetIdentity()
3497     Возвращает NewBounds.TransformBy(LocalToWorld)
3499   Иначе
3501     Записывает в CachedWorldToLocalTransform значение LocalToWorld.ToInverseMatrixWithScale()
3502     Возвращает NewBounds
```

<a id="sym-1322462"></a>

## USkeletalMeshComponent::SetSkeletalMesh

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3508 · function

```
void USkeletalMeshComponent::SetSkeletalMesh(USkeletalMesh * InSkelMesh,bool bReinitPose)
```

AST с фрагментами · строки 3508–3593

```
3510 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SetSkeletalMesh)
3511 Вызывает SCOPE_CYCLE_UOBJECT(NewSkelMesh, InSkelMesh)
3513 Если (InSkelMesh == GetSkeletalMeshAsset())
3516   Завершает вызов без значения
3520 Вызывает ReleaseAllClothingResources()
3523 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3524   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkeletalMeshAsset = InSkelMesh;
3526   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3532 Объявляет — const bool bBlockOnTask = true;
3533 Объявляет — const bool bPerformPostAnimEvaluation = true;
3534 Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
3536 Объявляет — UPhysicsAsset* OldPhysAsset = GetPhysicsAsset();
3539 Объявляет — FRenderStateRecreator RenderStateRecreator(this);
3545 Вызывает Super::SetSkinnedAssetAndUpdate(InSkelMesh, bReinitPose)
3547 Ветка препроцессора — #if WITH_EDITOR
3548   Вызывает ValidateAnimation()
3551 Если (IsPhysicsStateCreated())
3555   Записывает в bRequiredBonesUpToDate значение false
3557   Если (GetPhysicsAsset() == OldPhysAsset && OldPhysAsset && Bodies.Num() == OldPhysAsset->SkeletalBodySetups.Num())
3559     Вызывает UpdateBoneBodyMapping()
3561   Иначе
3563     Вызывает RecreatePhysicsState()
3567 Вызывает UpdateHasValidBodies()
3568 Вызывает ClearMorphTargets()
3572 Записывает в bRequiredBonesUpToDate значение false
3574 Если (bEnableAnimation)
3576   Вызывает InitAnim(bReinitPose)
3578 Иначе
3578   Если (IsRegistered() || IsPreRegistering())
3580     Вызывает RecalcRequiredBones(GetPredictedLODLevel())
3581     Вызывает ResetToRefPose()
3582     Записывает в bBoneTransformsInitialized значение true
3585 Вызывает RecreateClothingActors()
3589 Вызывает MarkCachedMaterialParameterNameIndicesDirty()
3592 Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
```

<a id="sym-1322463"></a>

## USkeletalMeshComponent::SetSkinnedAssetAndUpdate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3595 · function

```
void USkeletalMeshComponent::SetSkinnedAssetAndUpdate(USkinnedAsset * InSkinnedAsset,bool bReinitPose)
```

AST · строки 3595–3598

```
3597 Вызывает SetSkeletalMesh(Cast<USkeletalMesh>(InSkinnedAsset), bReinitPose)
```

<a id="sym-1322464"></a>

## USkeletalMeshComponent::SetSkeletalMeshWithoutResettingAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3600 · function

```
void USkeletalMeshComponent::SetSkeletalMeshWithoutResettingAnimation(USkeletalMesh * InSkelMesh)
```

Передаёт управление SetSkeletalMesh с аргументами InSkelMesh,false. Сам вызов записан как отдельная инструкция.

AST · строки 3600–3603

```
3602 Вызывает SetSkeletalMesh(InSkelMesh,false)
```

<a id="sym-1322465"></a>

## USkeletalMeshComponent::AllocateTransformData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3605 · function

```
bool USkeletalMeshComponent::AllocateTransformData()
```

AST с фрагментами · строки 3605–3630

```
3607 Вызывает LLM_SCOPE_BYNAME("SkeletalMesh/TransformData")
3610 Если ( Super::AllocateTransformData() )
3612   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if(BoneSpaceTransforms.Num() != GetSkeletalMeshAsset()->GetRefSkeleton().GetNum() )
3615   Записывает в BoneSpaceTransforms значение GetSkeletalMeshAsset()->GetRefSkeleton().GetRefBonePose()
3617   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GetMutableValidMeshPoseTransforms().Init(false, GetNumComponentSpaceTransforms());
3620   Записывает в bValidMeshPoseTransformsUpToDate значение false
3622   Возвращает true
3625 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneSpaceTransforms.Empty();
3627 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GetMutableValidMeshPoseTransforms().Empty();
3629 Возвращает false
```

<a id="sym-1322466"></a>

## USkeletalMeshComponent::DeallocateTransformData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3632 · function

```
void USkeletalMeshComponent::DeallocateTransformData()
```

AST с фрагментами · строки 3632–3638

```
3634 Вызывает Super::DeallocateTransformData()
3635 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneSpaceTransforms.Empty();
3637 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322467"></a>

## USkeletalMeshComponent::SetForceRefPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3640 · function

```
void USkeletalMeshComponent::SetForceRefPose(bool bNewForceRefPose)
```

AST · строки 3640–3644

```
3642 Записывает в bForceRefpose значение bNewForceRefPose
3643 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322468"></a>

## USkeletalMeshComponent::ToggleDisablePostProcessBlueprint

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3646 · function

```
void USkeletalMeshComponent::ToggleDisablePostProcessBlueprint()
```

Передаёт управление SetDisablePostProcessBlueprint с аргументами !bDisablePostProcessBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 3646–3649

```
3648 Вызывает SetDisablePostProcessBlueprint(!bDisablePostProcessBlueprint)
```

<a id="sym-1322469"></a>

## USkeletalMeshComponent::GetDisablePostProcessBlueprint

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3651 · function

```
bool USkeletalMeshComponent::GetDisablePostProcessBlueprint() const
```

AST · строки 3651–3654

```
3653 Возвращает bDisablePostProcessBlueprint
```

<a id="sym-1322470"></a>

## USkeletalMeshComponent::SetDisablePostProcessBlueprint

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3656 · function

```
void USkeletalMeshComponent::SetDisablePostProcessBlueprint(bool bInDisablePostProcess)
```

AST · строки 3656–3666

```
3660 Если (!bInDisablePostProcess && bDisablePostProcessBlueprint && PostProcessAnimInstance)
3662   Вызывает PostProcessAnimInstance->InitializeAnimation()
3665 Записывает в bDisablePostProcessBlueprint значение bInDisablePostProcess
```

<a id="sym-1322471"></a>

## USkeletalMeshComponent::K2_SetAnimInstanceClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3668 · function

```
void USkeletalMeshComponent::K2_SetAnimInstanceClass(class UClass * NewClass)
```

Передаёт управление SetAnimInstanceClass с аргументами NewClass. Сам вызов записан как отдельная инструкция.

AST · строки 3668–3671

```
3670 Вызывает SetAnimInstanceClass(NewClass)
```

<a id="sym-1322472"></a>

## USkeletalMeshComponent::SetAnimClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3673 · function

```
void USkeletalMeshComponent::SetAnimClass(class UClass * NewClass)
```

Передаёт управление SetAnimInstanceClass с аргументами NewClass. Сам вызов записан как отдельная инструкция.

AST · строки 3673–3676

```
3675 Вызывает SetAnimInstanceClass(NewClass)
```

<a id="sym-1322473"></a>

## USkeletalMeshComponent::GetAnimClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3678 · function

```
class:UClass * USkeletalMeshComponent::GetAnimClass()
```

AST · строки 3678–3681

```
3680 Возвращает AnimClass
```

<a id="sym-1322474"></a>

## USkeletalMeshComponent::SetAnimInstanceClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3683 · function

```
void USkeletalMeshComponent::SetAnimInstanceClass(class UClass * NewClass)
```

AST с фрагментами · строки 3683–3715

```
3685 Фрагмент с неоднозначным синтаксисом — if (bPostEvaluatingAnimation
3686 Ветка препроцессора — #if DO_CHECK
3687   Фрагмент с неоднозначным синтаксисом — || (AnimScriptInstance && (AnimScriptInstance->IsUpdatingAnimation() || AnimScriptInstance->IsPostUpdatingAnimation())) #endif )
3691   Вызывает UE_LOGF(LogAnimation, Warning, "USkeletalMeshComponent::SetAnimInstanceClass: Cannot set anim instance class while animation is still updating/evaluating. Apply a delay or perform the switch elsewhere.")
3692   Завершает вызов без значения
3694   Если (NewClass != nullptr)
3697     Объявляет — const bool bWasUsingBlueprintMode = AnimationMode == EAnimationMode::AnimationBlueprint;
3698     Записывает в AnimationMode значение EAnimationMode::Type::AnimationBlueprint
3700     Если (NewClass != AnimClass || !bWasUsingBlueprintMode)
3703       Записывает в AnimClass значение NewClass
3704       Вызывает ClearAnimScriptInstance()
3705       Вызывает InitAnim(true)
3708   Иначе
3712     Записывает в AnimClass значение nullptr
3713     Вызывает ClearAnimScriptInstance()
```

<a id="sym-1322475"></a>

## USkeletalMeshComponent::SetEnableAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3717 · function

```
void USkeletalMeshComponent::SetEnableAnimation(bool bNewEnableAnimation)
```

AST · строки 3717–3748

```
3720 Объявляет — AActor* OwningActor = GetOwner();
3721 Объявляет — const bool bRunningConstructionScript = OwningActor && OwningActor->IsRunningUserConstructionScript();
3722 Если (IsRegistered() == false || bRunningConstructionScript)
3724   Записывает в bEnableAnimation значение bNewEnableAnimation
3725   Записывает в PrimaryComponentTick.bRunOnAnyThread значение !bEnableAnimation
3726   Завершает вызов без значения
3730 Вызывает FTSTicker::GetCoreTicker().AddTicker(ANSI_TO_TCHAR(__FUNCTION__), 0.0f, [bNewEnableAnimation, WeakComponent = TWeakObjectPtr<USkeletalMeshComponent>(this)](float InDeltaTime) { if(USkeletalMeshComponent* Component = WeakComponent.Get()) { if (bNewEnableAnimation != Component->bEnableAnimation) { Component->bEnableAnimation = bNewEnableAnimation; Component->PrimaryComponentTick.bRunOnAnyThread = !bNewEnableAnimation; if (bNewEnableAnimation && Component->IsRegistered()) { Component->InitAnim(false); } } } return false; })
```

<a id="sym-1322476"></a>

## USkeletalMeshComponent::SetEnableAnimation::__anon9401cb820602

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3732 · function

```
USkeletalMeshComponent::SetEnableAnimation::__anon9401cb820602(float InDeltaTime)
```

Лямбда AST · строки 3732–3747

```
3731 Захват лямбды — [bNewEnableAnimation, WeakComponent = TWeakObjectPtr<USkeletalMeshComponent>(this)]
3733 Если (USkeletalMeshComponent* Component = WeakComponent.Get())
3735   Если (bNewEnableAnimation != Component->bEnableAnimation)
3737     Записывает в Component->bEnableAnimation значение bNewEnableAnimation
3738     Записывает в Component->PrimaryComponentTick.bRunOnAnyThread значение !bNewEnableAnimation
3740     Если (bNewEnableAnimation && Component->IsRegistered())
3742       Вызывает Component->InitAnim(false)
3746 Возвращает false
```

<a id="sym-1322477"></a>

## USkeletalMeshComponent::GetAnimInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3750 · function

```
UAnimInstance * USkeletalMeshComponent::GetAnimInstance() const
```

AST · строки 3750–3753

```
3752 Возвращает AnimScriptInstance
```

<a id="sym-1322478"></a>

## USkeletalMeshComponent::SetAnimInstanceClass_Internal

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3755 · function

```
void USkeletalMeshComponent::SetAnimInstanceClass_Internal(const TSubclassOf<UAnimInstance> & InAnimClass)
```

AST · строки 3755–3758

```
3757 Вызывает SetAnimInstanceClass(InAnimClass.Get())
```

<a id="sym-1322479"></a>

## USkeletalMeshComponent::GetPostProcessInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3760 · function

```
UAnimInstance * USkeletalMeshComponent::GetPostProcessInstance() const
```

AST · строки 3760–3763

```
3762 Возвращает PostProcessAnimInstance
```

<a id="sym-1322480"></a>

## USkeletalMeshComponent::ResetLinkedAnimInstances

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3765 · function

```
void USkeletalMeshComponent::ResetLinkedAnimInstances()
```

AST · строки 3765–3787

```
3768 Если (AnimScriptInstance)
3770   Если (FAnimSubsystem_SharedLinkedAnimLayers* SharedLinkedAnimLayers = FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh(this))
3772     Вызывает SharedLinkedAnimLayers->Reset()
3776 Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
3778   Если (LinkedInstance && LinkedInstance->bCreatedByLinkedAnimGraph)
3780     Вызывает LinkedInstance->UninitializeAnimation()
3781     Вызывает LinkedInstance->EndNotifyStates()
3782     Вызывает LinkedInstance->MarkAsGarbage()
3783     Записывает в LinkedInstance значение nullptr
3786 Вызывает LinkedInstances.Reset()
```

<a id="sym-1322481"></a>

## USkeletalMeshComponent::ResetToRefPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3789 · function

```
void USkeletalMeshComponent::ResetToRefPose()
```

AST · строки 3789–3801

```
3791 Если (USkeletalMesh* SkelMesh = GetSkeletalMeshAsset())
3793   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneSpaceTransforms = SkelMesh->GetRefSkeleton().GetRefBonePose();
3796   Вызывает SkelMesh->FillComponentSpaceTransforms(BoneSpaceTransforms, FillComponentSpaceTransformsRequiredBones, GetEditableComponentSpaceTransforms())
3797   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bNeedToFlipSpaceBaseBuffers = true;
3799   Вызывает FlipEditableSpaceBases()
```

<a id="sym-1322482"></a>

## USkeletalMeshComponent::AllowQueuedAnimEventsNextDispatch

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3803 · function

```
void USkeletalMeshComponent::AllowQueuedAnimEventsNextDispatch()
```

AST · строки 3803–3813

```
3805 Если (!bSuppressNotifyEventDispatch)
3807   Записывает в bNeedsQueuedAnimEventsDispatched значение true
3809 Иначе
3811   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "AllowQueuedAnimEventsNextDispatch called when notify dispatch is disabled on mesh %ls. Re-enable dispatch to allow this.", *GetName())
```

<a id="sym-1322483"></a>

## USkeletalMeshComponent::GetLinkedAnimGraphInstanceByTag

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3815 · function

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimGraphInstanceByTag(FName InName) const
```

AST · строки 3815–3822

```
3817 Если (bEnableAnimation && AnimScriptInstance)
3819   Возвращает AnimScriptInstance->GetLinkedAnimGraphInstanceByTag(InName)
3821 Возвращает nullptr
```

<a id="sym-1322484"></a>

## USkeletalMeshComponent::GetLinkedAnimGraphInstancesByTag

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3824 · function

```
void USkeletalMeshComponent::GetLinkedAnimGraphInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutLinkedInstances) const
```

AST с фрагментами · строки 3824–3832

```
3826 Если (bEnableAnimation && AnimScriptInstance)
3828   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AnimScriptInstance->GetLinkedAnimGraphInstancesByTag(InTag, OutLinkedInstances);
3830   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322485"></a>

## USkeletalMeshComponent::LinkAnimGraphByTag

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3834 · function

```
void USkeletalMeshComponent::LinkAnimGraphByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

AST · строки 3834–3840

```
3836 Если (bEnableAnimation && AnimScriptInstance)
3838   Вызывает AnimScriptInstance->LinkAnimGraphByTag(InTag, InClass)
```

<a id="sym-1322486"></a>

## USkeletalMeshComponent::LinkAnimClassLayers

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3842 · function

```
void USkeletalMeshComponent::LinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

AST · строки 3842–3848

```
3844 Если (bEnableAnimation && AnimScriptInstance)
3846   Вызывает AnimScriptInstance->LinkAnimClassLayers(InClass)
```

<a id="sym-1322487"></a>

## USkeletalMeshComponent::UnlinkAnimClassLayers

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3850 · function

```
void USkeletalMeshComponent::UnlinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

AST · строки 3850–3856

```
3852 Если (bEnableAnimation && AnimScriptInstance)
3854   Вызывает AnimScriptInstance->UnlinkAnimClassLayers(InClass)
```

<a id="sym-1322488"></a>

## USkeletalMeshComponent::GetLinkedAnimLayerInstanceByGroup

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3858 · function

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimLayerInstanceByGroup(FName InGroup) const
```

AST · строки 3858–3865

```
3860 Если (bEnableAnimation && AnimScriptInstance)
3862   Возвращает AnimScriptInstance->GetLinkedAnimLayerInstanceByGroup(InGroup)
3864 Возвращает nullptr
```

<a id="sym-1322489"></a>

## USkeletalMeshComponent::GetLinkedAnimLayerInstanceByClass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3867 · function

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimLayerInstanceByClass(TSubclassOf<UAnimInstance> InClass) const
```

AST · строки 3867–3874

```
3869 Если (bEnableAnimation && AnimScriptInstance)
3871   Возвращает AnimScriptInstance->GetLinkedAnimLayerInstanceByClass(InClass)
3873 Возвращает nullptr
```

<a id="sym-1322490"></a>

## USkeletalMeshComponent::ForEachAnimInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3876 · function

```
void USkeletalMeshComponent::ForEachAnimInstance(TFunctionRef<void (UAnimInstance *)> InFunction)
```

AST · строки 3876–3896

```
3878 Если (AnimScriptInstance)
3880   Вызывает InFunction(AnimScriptInstance)
3884 Перебор — for(UAnimInstance* LinkedInstance : TArray<TObjectPtr<UAnimInstance>, TInlineAllocator<8>>(LinkedInstances))
3886   Если (LinkedInstance)
3888     Вызывает InFunction(LinkedInstance)
3892 Если (PostProcessAnimInstance)
3894   Вызывает InFunction(PostProcessAnimInstance)
```

<a id="sym-1322491"></a>

## USkeletalMeshComponent::HasValidAnimationInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3898 · function

```
bool USkeletalMeshComponent::HasValidAnimationInstance() const
```

AST · строки 3898–3901

```
3900 Возвращает AnimScriptInstance || PostProcessAnimInstance
```

<a id="sym-1322492"></a>

## USkeletalMeshComponent::ResetAnimInstanceDynamics

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3903 · function

```
void USkeletalMeshComponent::ResetAnimInstanceDynamics(ETeleportType InTeleportType)
```

AST · строки 3903–3922

```
3905 Если (AnimScriptInstance)
3907   Вызывает AnimScriptInstance->ResetDynamics(InTeleportType)
3910 Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
3912   Если (LinkedInstance)
3914     Вызывает LinkedInstance->ResetDynamics(InTeleportType)
3918 Если (PostProcessAnimInstance)
3920   Вызывает PostProcessAnimInstance->ResetDynamics(InTeleportType)
```

<a id="sym-1322493"></a>

## USkeletalMeshComponent::NotifySkelControlBeyondLimit

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3924 · function

```
void USkeletalMeshComponent::NotifySkelControlBeyondLimit(USkelControlLookAt * LookAt)
```

AST · строки 3924–3924

```
3924 Пустое тело функции.
```

<a id="sym-1322494"></a>

## USkeletalMeshComponent::SkelMeshCompOnParticleSystemFinished

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3926 · function

```
void USkeletalMeshComponent::SkelMeshCompOnParticleSystemFinished(UParticleSystemComponent * PSC)
```

AST · строки 3926–3930

```
3928 Вызывает PSC->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
3929 Вызывает PSC->UnregisterComponent()
```

<a id="sym-1322495"></a>

## USkeletalMeshComponent::HideBone

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3933 · function

```
void USkeletalMeshComponent::HideBone(int32 BoneIndex,EPhysBodyOp PhysBodyOption)
```

AST · строки 3933–3965

```
3935 Вызывает Super::HideBone(BoneIndex, PhysBodyOption)
3937 Если (!GetSkeletalMeshAsset())
3939   Завершает вызов без значения
3942 Если (LeaderPoseComponent.IsValid())
3944   Завершает вызов без значения
3948 Если (BoneIndex >= 0 && GetNumBones() > BoneIndex)
3950   Записывает в bRequiredBonesUpToDate значение false
3952   Если (PhysBodyOption != PBO_None)
3954     Объявляет — FName HideBoneName = GetSkeletalMeshAsset()->GetRefSkeleton().GetBoneName(BoneIndex);
3955     Если (PhysBodyOption == PBO_Term)
3957       Вызывает TermBodiesBelow(HideBoneName)
3961 Иначе
3963   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "HideBone[%ls]: Invalid Body Index (%d) has entered. This component doesn't contain buffer for the given body.", *GetPathNameSafe(GetSkeletalMeshAsset()), BoneIndex)
```

<a id="sym-1322496"></a>

## USkeletalMeshComponent::UnHideBone

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3967 · function

```
void USkeletalMeshComponent::UnHideBone(int32 BoneIndex)
```

AST · строки 3967–3995

```
3969 Вызывает Super::UnHideBone(BoneIndex)
3971 Если (!GetSkeletalMeshAsset())
3973   Завершает вызов без значения
3976 Если (LeaderPoseComponent.IsValid())
3978   Завершает вызов без значения
3981 Если (BoneIndex >= 0 && GetNumBones() > BoneIndex)
3983   Записывает в bRequiredBonesUpToDate значение false
3991 Иначе
3993   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "UnHideBone[%ls]: Invalid Body Index (%d) has entered. This component doesn't contain buffer for the given body.", *GetPathNameSafe(GetSkeletalMeshAsset()), BoneIndex)
```

<a id="sym-1322497"></a>

## USkeletalMeshComponent::IsAnySimulatingPhysics

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 3998 · function

```
bool USkeletalMeshComponent::IsAnySimulatingPhysics() const
```

AST · строки 3998–4009

```
4000 Цикл — for ( int32 BodyIndex=0; BodyIndex<Bodies.Num(); ++BodyIndex )
4002   Если (Bodies[BodyIndex]->IsInstanceSimulatingPhysics())
4004     Возвращает true
4008 Возвращает false
```

<a id="sym-1322498"></a>

## USkeletalMeshComponent::SetMorphTarget

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4011 · function

```
void USkeletalMeshComponent::SetMorphTarget(FName MorphTargetName,float Value,bool bRemoveZeroWeight)
```

AST · строки 4011–4035

```
4013 Объявляет — float *CurveValPtr = MorphTargetCurves.Find(MorphTargetName);
4014 Объявляет — bool bShouldAddToList = !bRemoveZeroWeight || FPlatformMath::Abs(Value) > ZERO_ANIMWEIGHT_THRESH;
4015 Если ( bShouldAddToList )
4017   Если ( CurveValPtr )
4021     Записывает в *CurveValPtr значение Value
4023   Иначе
4025     Вызывает MorphTargetCurves.Add(MorphTargetName, Value)
4030 Иначе
4033   Вызывает MorphTargetCurves.Remove(MorphTargetName)
```

<a id="sym-1322499"></a>

## USkeletalMeshComponent::ClearMorphTargets

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4037 · function

```
void USkeletalMeshComponent::ClearMorphTargets()
```

Передаёт управление MorphTargetCurves.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4037–4040

```
4039 Вызывает MorphTargetCurves.Empty()
```

<a id="sym-1322500"></a>

## USkeletalMeshComponent::GetMorphTarget

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4042 · function

```
float USkeletalMeshComponent::GetMorphTarget(FName MorphTargetName) const
```

AST · строки 4042–4054

```
4044 Объявляет — const float *CurveValPtr = MorphTargetCurves.Find(MorphTargetName);
4046 Если (CurveValPtr)
4048   Возвращает *CurveValPtr
4050 Иначе
4052   Возвращает 0.0f
```

<a id="sym-1322501"></a>

## USkeletalMeshComponent::GetClosestCollidingRigidBodyLocation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4056 · function

```
FVector USkeletalMeshComponent::GetClosestCollidingRigidBodyLocation(const FVector & TestLocation) const
```

AST · строки 4056–4081

```
4058 Объявляет — float BestDistSq = UE_BIG_NUMBER;
4059 Объявляет — FVector Best = TestLocation;
4061 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
4062 Если ( PhysicsAsset )
4064   Цикл — for (int32 i=0; i<Bodies.Num(); i++)
4066     Объявляет — FBodyInstance* BodyInst = Bodies[i];
4067     Если ( BodyInst && BodyInst->IsValidBodyInstance() && (BodyInst->GetCollisionEnabled() != ECollisionEnabled::NoCollision) )
4069       Объявляет — const FVector BodyLocation = BodyInst->GetUnrealWorldTransform().GetTranslation();
4070       Объявляет — const float DistSq = (BodyLocation - TestLocation).SizeSquared();
4071       Если ( DistSq < BestDistSq )
4073         Записывает в Best значение BodyLocation
4074         Записывает в BestDistSq значение DistSq
4080 Возвращает Best
```

<a id="sym-1322502"></a>

## USkeletalMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4083 · function

```
void USkeletalMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 4083–4094

```
4085 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
4087 Цикл — for (int32 i=0; i < Bodies.Num(); ++i)
4089   Если (Bodies[i] != nullptr && Bodies[i]->IsValidBodyInstance())
4091     Вызывает Bodies[i]->GetBodyInstanceResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1322503"></a>

## USkeletalMeshComponent::MigratePhysicsState

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4098 · function

```
void USkeletalMeshComponent::MigratePhysicsState(FArchive & Ar)
```

AST · строки 4098–4172

```
4100 Объявляет — const FUObjectMigrationContext* MigrationContext = Ar.GetMigrationContext();
4101 Вызывает check(MigrationContext)
4103 Если (Ar.IsLoading())
4105   Объявляет — Chaos::FSerializedDataBufferPtr MigratedStateData = MakeUnique<Chaos::FSerializedDataBuffer>();
4107   Операция — Ar << (*MigratedStateData)
4109   Объявляет — const EObjectMigrationRecvType ObjMigrationRecvType = MigrationContext->GetObjectMigrationRecvType(this);
4111   Если (MigratedStateData->GetDataAsByteArrayRef().IsEmpty())
4113     Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Migrated an empty physics state (this can be expected) | [%ls] will use its default physics state or the one already had | Migration Context [%ls].", *GetPathNameSafe(this), ToString(ObjMigrationRecvType))
4114     Завершает вызов без значения
4117   Если (const bool bFinishedDestroy = HasAnyFlags(EObjectFlags::RF_MirroredGarbage))
4119     Завершает вызов без значения
4122   Объявляет — FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this);
4123   Если (ensure(PhysicsScene))
4125     Вызывает PhysicsScene->PushPendingSerializedStateForObject(this, MoveTemp(MigratedStateData))
4128 Иначе
4128   Если (Ar.IsSaving())
4130     Объявляет — const EObjectMigrationSendType ObjMigrationSendType = MigrationContext->GetObjectMigrationSendType(this);
4132     Если (CanSendMigratedPhysicsState(MigrationContext, ObjMigrationSendType))
4134       Объявляет — Chaos::FSerializedMultiPhysicsState MigratedState(ObjMigrationSendType == EObjectMigrationSendType::ReassignOwnership ? Chaos::ESerializedDataContext::Both : Chaos::ESerializedDataContext::External);
4135       Вызывает MigratedState.SetNumOfBodies(Bodies.Num())
4136       Вызывает MigratedState.SetNumOfConstraints(Constraints.Num())
4138       Перебор — for (FBodyInstance* PhysicsBody : Bodies)
4140         Вызывает check(PhysicsBody)
4141         Вызывает MigratedState.AppendDataFromElement(*PhysicsBody)
4144       Перебор — for (FConstraintInstance* ConstraintInstance : Constraints)
4146         Вызывает check(ConstraintInstance)
4147         Вызывает MigratedState.AppendDataFromElement(*ConstraintInstance)
4151       Объявляет — Chaos::FSerializedDataBuffer MigratedStateAsBytes;
4152       Объявляет — FMemoryWriter MigratedStateWriter(MigratedStateAsBytes.GetDataAsByteArrayRef());
4153       Вызывает MigratedState.Serialize(MigratedStateWriter)
4155       Операция — Ar << MigratedStateAsBytes
4157     Иначе
4160       Объявляет — FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this);
4161       Объявляет — Chaos::FSerializedDataBufferPtr RawMigratedData = PhysicsScene ? PhysicsScene->PopPendingSerializedStateForObject(this) : nullptr;
4162       Если (!ensure(!RawMigratedData))
4164         Вызывает UE_LOGF(LogSkeletalMesh, Error, "[%s] Attempted to migrated an object physics state, before processing a previous pending physics state| Discarding pending physics state and sending an empty one...", __func__)
4168       Объявляет — Chaos::FSerializedDataBuffer EmptyPhysicsState;
4169       Операция — Ar << EmptyPhysicsState
```

<a id="sym-1322504"></a>

## USkeletalMeshComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4174 · function

```
void USkeletalMeshComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData)
```

AST · строки 4174–4242

```
4176 Объявляет — Chaos::FSerializedDataBufferPtr RawMigratedData;
4178 Если (MigratedStateData)
4180   Записывает в RawMigratedData значение MoveTemp(MigratedStateData)
4182 Иначе
4182   Если (FPhysScene* PhysicsScene = FPhysicsInterface::GetCurrentSceneForComponent(this))
4184     Записывает в RawMigratedData значение PhysicsScene->PopPendingSerializedStateForObject(this)
4187 Если (RawMigratedData)
4189   Объявляет — FMemoryReader MultiBodyStateReader(RawMigratedData->GetDataAsByteArrayRef());
4191   Объявляет — Chaos::FSerializedMultiPhysicsState MigratedState;
4192   Вызывает MigratedState.Serialize(MultiBodyStateReader)
4194   Объявляет — const Chaos::FSerializedMultiPhysicsState::FHeader& MigratedStateHeader = MigratedState.GetHeader();
4195   Объявляет — const bool bIsValidMigratedState = MigratedStateHeader.IsValid() && MigratedStateHeader.NumBodies == Bodies.Num() && MigratedStateHeader.NumConstraints == Constraints.Num();
4196   Если (!ensure(bIsValidMigratedState))
4198     Завершает вызов без значения
4201   Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "[%s] Applying migrated physics state | Data context [%ls]", __func__, Chaos::LexToString( MigratedState.GetHeader().DataContext))
4203   Перебор — for (FBodyInstance* BodyInstanceIt : Bodies)
4205     Вызывает check(BodyInstanceIt)
4206     Вызывает MigratedState.ApplyDataToElement(*BodyInstanceIt)
4209   Перебор — for (FConstraintInstance* ConstraintInstance : Constraints)
4211     Вызывает check(ConstraintInstance)
4215     Объявляет — auto ApplyMigratedData = [&MigratedState, ConstraintInstance](Chaos::ESerializedDataContext ContextToApply) { Chaos::FSerializedDataBufferPtr DataBuffer = MakeUnique<Chaos::FSerializedDataBuffer>(); MigratedState.ReadElementDataIntoBuffer(*DataBuffer); if (!DataBuffer->GetDataAsByteArrayRef().IsEmpty()) { ConstraintInstance->ApplySerializedState(MoveTemp(DataBuffer), ContextToApply); } else { UE_LOGF(LogSkeletalMesh, Log, "[%s]: Constraint %ls has empty data when migrated so it is skipped.",__func__, *ConstraintInstance->JointName.ToString()); } };
4231     Если (MigratedState.GetHeader().DataContext == Chaos::ESerializedDataContext::Both)
4233       Вызывает ApplyMigratedData(Chaos::ESerializedDataContext::Internal)
4234       Вызывает ApplyMigratedData(Chaos::ESerializedDataContext::External)
4236     Иначе
4238       Вызывает ApplyMigratedData(MigratedState.GetHeader().DataContext)
```

<a id="sym-1322505"></a>

## USkeletalMeshComponent::ApplyMigratedPhysicsState::__anon9401cb820702

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4216 · function

```
USkeletalMeshComponent::ApplyMigratedPhysicsState::__anon9401cb820702(Chaos::ESerializedDataContext ContextToApply)
```

Лямбда AST · строки 4216–4229

```
4215 Захват лямбды — [&MigratedState, ConstraintInstance]
4217 Объявляет — Chaos::FSerializedDataBufferPtr DataBuffer = MakeUnique<Chaos::FSerializedDataBuffer>();
4219 Вызывает MigratedState.ReadElementDataIntoBuffer(*DataBuffer)
4221 Если (!DataBuffer->GetDataAsByteArrayRef().IsEmpty())
4223   Вызывает ConstraintInstance->ApplySerializedState(MoveTemp(DataBuffer), ContextToApply)
4225 Иначе
4227   Вызывает UE_LOGF(LogSkeletalMesh, Log, "[%s]: Constraint %ls has empty data when migrated so it is skipped.",__func__, *ConstraintInstance->JointName.ToString())
```

<a id="sym-1322506"></a>

## USkeletalMeshComponent::SetAnimationMode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4246 · function

```
void USkeletalMeshComponent::SetAnimationMode(EAnimationMode::Type InAnimationMode,bool bForceInitAnimScriptInstance)
```

AST · строки 4246–4271

```
4248 Если (!bEnableAnimation)
4250   Вызывает UE_LOGF(LogAnimation, Warning, "SetAnimationMode: Animation is currently disabled")
4251   Завершает вызов без значения
4254 Объявляет — const bool bNeedChange = AnimationMode != InAnimationMode;
4255 Если (bNeedChange)
4257   Записывает в AnimationMode значение InAnimationMode
4258   Вызывает ClearAnimScriptInstance()
4264 Если (GetSkeletalMeshAsset() != nullptr && (bNeedChange || (AnimationMode == EAnimationMode::AnimationBlueprint && bForceInitAnimScriptInstance)))
4266   Если (InitializeAnimScriptInstance(true))
4268     Вызывает OnAnimInitialized.Broadcast()
```

<a id="sym-1322507"></a>

## USkeletalMeshComponent::GetAnimationMode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4273 · function

```
EAnimationMode::Type USkeletalMeshComponent::GetAnimationMode() const
```

AST · строки 4273–4276

```
4275 Возвращает AnimationMode
```

<a id="sym-1322508"></a>

## USkeletalMeshComponent::PlayAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4278 · function

```
void USkeletalMeshComponent::PlayAnimation(class UAnimationAsset * NewAnimToPlay,bool bLooping)
```

AST · строки 4278–4289

```
4280 Если (!bEnableAnimation)
4282   Вызывает UE_LOGF(LogAnimation, Warning, "PlayAnimation: Animation is currently disabled")
4283   Завершает вызов без значения
4286 Вызывает SetAnimationMode(EAnimationMode::AnimationSingleNode)
4287 Вызывает SetAnimation(NewAnimToPlay)
4288 Вызывает Play(bLooping)
```

<a id="sym-1322509"></a>

## USkeletalMeshComponent::SetAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4291 · function

```
void USkeletalMeshComponent::SetAnimation(UAnimationAsset * NewAnimToPlay)
```

AST · строки 4291–4309

```
4293 Если (!bEnableAnimation)
4295   Вызывает UE_LOGF(LogAnimation, Warning, "SetAnimation: Animation is currently disabled")
4296   Завершает вызов без значения
4299 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4300 Если (SingleNodeInstance)
4302   Вызывает SingleNodeInstance->SetAnimationAsset(NewAnimToPlay, false)
4303   Вызывает SingleNodeInstance->SetPlaying(false)
4305 Иначе
4305   Если ( AnimScriptInstance != nullptr )
4307     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
```

<a id="sym-1322510"></a>

## USkeletalMeshComponent::Play

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4311 · function

```
void USkeletalMeshComponent::Play(bool bLooping)
```

AST · строки 4311–4329

```
4313 Если (!bEnableAnimation)
4315   Вызывает UE_LOGF(LogAnimation, Warning, "Play: Animation is currently disabled")
4316   Завершает вызов без значения
4319 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4320 Если (SingleNodeInstance)
4322   Вызывает SingleNodeInstance->SetPlaying(true)
4323   Вызывает SingleNodeInstance->SetLooping(bLooping)
4325 Иначе
4325   Если ( AnimScriptInstance != nullptr )
4327     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
```

<a id="sym-1322511"></a>

## USkeletalMeshComponent::Stop

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4331 · function

```
void USkeletalMeshComponent::Stop()
```

AST · строки 4331–4348

```
4333 Если (!bEnableAnimation)
4335   Вызывает UE_LOGF(LogAnimation, Warning, "Stop: Animation is currently disabled")
4336   Завершает вызов без значения
4339 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4340 Если (SingleNodeInstance)
4342   Вызывает SingleNodeInstance->SetPlaying(false)
4344 Иначе
4344   Если ( AnimScriptInstance != nullptr )
4346     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
```

<a id="sym-1322512"></a>

## USkeletalMeshComponent::IsPlaying

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4350 · function

```
bool USkeletalMeshComponent::IsPlaying() const
```

AST · строки 4350–4363

```
4352 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4353 Если (SingleNodeInstance)
4355   Возвращает SingleNodeInstance->IsPlaying()
4357 Иначе
4357   Если ( AnimScriptInstance != nullptr )
4359     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
4362 Возвращает false
```

<a id="sym-1322513"></a>

## USkeletalMeshComponent::SetPosition

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4365 · function

```
void USkeletalMeshComponent::SetPosition(float InPos,bool bFireNotifies)
```

AST · строки 4365–4382

```
4367 Если (!bEnableAnimation)
4369   Вызывает UE_LOGF(LogAnimation, Warning, "SetPosition: Animation is currently disabled")
4370   Завершает вызов без значения
4373 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4374 Если (SingleNodeInstance)
4376   Вызывает SingleNodeInstance->SetPosition(InPos, bFireNotifies)
4378 Иначе
4378   Если ( AnimScriptInstance != nullptr )
4380     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
```

<a id="sym-1322514"></a>

## USkeletalMeshComponent::GetPosition

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4384 · function

```
float USkeletalMeshComponent::GetPosition() const
```

AST · строки 4384–4397

```
4386 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4387 Если (SingleNodeInstance)
4389   Возвращает SingleNodeInstance->GetCurrentTime()
4391 Иначе
4391   Если ( AnimScriptInstance != nullptr )
4393     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
4396 Возвращает 0.f
```

<a id="sym-1322515"></a>

## USkeletalMeshComponent::SetPlayRate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4399 · function

```
void USkeletalMeshComponent::SetPlayRate(float Rate)
```

AST · строки 4399–4416

```
4401 Если (!bEnableAnimation)
4403   Вызывает UE_LOGF(LogAnimation, Warning, "SetPlayRate: Animation is currently disabled")
4404   Завершает вызов без значения
4407 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4408 Если (SingleNodeInstance)
4410   Вызывает SingleNodeInstance->SetPlayRate(Rate)
4412 Иначе
4412   Если ( AnimScriptInstance != nullptr )
4414     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
```

<a id="sym-1322516"></a>

## USkeletalMeshComponent::GetPlayRate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4418 · function

```
float USkeletalMeshComponent::GetPlayRate() const
```

AST · строки 4418–4431

```
4420 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = GetSingleNodeInstance();
4421 Если (SingleNodeInstance)
4423   Возвращает SingleNodeInstance->GetPlayRate()
4425 Иначе
4425   Если ( AnimScriptInstance != nullptr )
4427     Вызывает UE_LOGF(LogAnimation, Warning, "Currently in Animation Blueprint mode. Please change AnimationMode to Use Animation Asset")
4430 Возвращает 0.f
```

<a id="sym-1322517"></a>

## USkeletalMeshComponent::OverrideAnimationData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4433 · function

```
void USkeletalMeshComponent::OverrideAnimationData(UAnimationAsset * InAnimToPlay,bool bIsLooping,bool bIsPlaying,float Position,float PlayRate)
```

AST · строки 4433–4449

```
4435 Если (!bEnableAnimation)
4437   Вызывает UE_LOGF(LogAnimation, Warning, "OverrideAnimationData: Animation is currently disabled")
4438   Завершает вызов без значения
4441 Записывает в AnimationData.AnimToPlay значение InAnimToPlay
4442 Записывает в AnimationData.bSavedLooping значение bIsLooping
4443 Записывает в AnimationData.bSavedPlaying значение bIsPlaying
4444 Записывает в AnimationData.SavedPosition значение Position
4445 Записывает в AnimationData.SavedPlayRate значение PlayRate
4446 Вызывает SetAnimationMode(EAnimationMode::AnimationSingleNode)
4447 Вызывает TickAnimation(0.f, false)
4448 Вызывает RefreshBoneTransforms()
```

<a id="sym-1322518"></a>

## USkeletalMeshComponent::GetSingleNodeInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4451 · function

```
class:UAnimSingleNodeInstance * USkeletalMeshComponent::GetSingleNodeInstance() const
```

AST · строки 4451–4454

```
4453 Возвращает Cast<class UAnimSingleNodeInstance>(AnimScriptInstance)
```

<a id="sym-1322519"></a>

## USkeletalMeshComponent::PoseTickedThisFrame

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4456 · function

```
bool USkeletalMeshComponent::PoseTickedThisFrame() const
```

Результат определяет оператор == для левого операнда GFrameCounter и правого операнда LastPoseTickFrame.

AST · строки 4456–4459

```
4458 Возвращает GFrameCounter == LastPoseTickFrame
```

<a id="sym-1322520"></a>

## USkeletalMeshComponent::ConvertLocalRootMotionToWorld

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4461 · function

```
FTransform USkeletalMeshComponent::ConvertLocalRootMotionToWorld(const FTransform & InTransform)
```

AST · строки 4461–4493

```
4464 Вызывает ConditionalUpdateComponentToWorld()
4466 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
4467   Если (GetComponentTransform().ContainsNaN())
4469     Вызывает logOrEnsureNanError(TEXT("SkeletalMeshComponent: GetComponentTransform() contains NaN!"))
4470     Вызывает SetComponentToWorld(FTransform::Identity)
4475 Объявляет — const FTransform ActorToWorld = GetOwner()->GetTransform();
4477 Объявляет — const FTransform ComponentToActor = ActorToWorld.GetRelativeTransform(GetComponentTransform());
4478 Объявляет — const FTransform NewComponentToWorld = InTransform * GetComponentTransform();
4479 Объявляет — const FTransform NewActorTransform = ComponentToActor * NewComponentToWorld;
4481 Объявляет — const FVector DeltaWorldTranslation = NewActorTransform.GetTranslation() - ActorToWorld.GetTranslation();
4483 Объявляет — const FQuat NewWorldRotation = GetComponentTransform().GetRotation() * InTransform.GetRotation();
4484 Объявляет — const FQuat DeltaWorldRotation = NewWorldRotation * GetComponentTransform().GetRotation().Inverse();
4486 Объявляет — const FTransform DeltaWorldTransform(DeltaWorldRotation, DeltaWorldTranslation);
4488 Вызывает UE_LOGF(LogRootMotion, Log, "ConvertLocalRootMotionToWorld LocalT: %ls, LocalR: %ls, WorldT: %ls, WorldR: %ls.", *InTransform.GetTranslation().ToCompactString(), *InTransform.GetRotation().Rotator().ToCompactString(), *DeltaWorldTransform.GetTranslation().ToCompactString(), *DeltaWorldTransform.GetRotation().Rotator().ToCompactString())
4492 Возвращает DeltaWorldTransform
```

<a id="sym-1322521"></a>

## USkeletalMeshComponent::ConsumeRootMotion

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4495 · function

```
FRootMotionMovementParams USkeletalMeshComponent::ConsumeRootMotion()
```

AST · строки 4495–4509

```
4497 Объявляет — float InterpAlpha;
4499 Если (bExternalTickRateControlled)
4501   Записывает в InterpAlpha значение ExternalInterpolationAlpha
4503 Иначе
4505   Записывает в InterpAlpha значение ShouldUseUpdateRateOptimizations() ? AnimUpdateRateParams->GetRootMotionInterp() : 1.f
4508 Возвращает ConsumeRootMotion_Internal(InterpAlpha)
```

<a id="sym-1322522"></a>

## FPoseWatchDynamicData::FPoseWatchDynamicData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4512 · function

```
FPoseWatchDynamicData::FPoseWatchDynamicData(USkeletalMeshComponent * InComponent)
```

AST · строки 4512–4524

```
4514 Вызывает check(InComponent)
4515 Если (InComponent->GetSkeletalMeshAsset())
4517   Записывает в PoseWatches значение InComponent->PoseWatches
4519   Перебор — for (FAnimNodePoseWatch& PoseWatch : PoseWatches)
4521     Вызывает PoseWatch.CopyPoseWatchData(InComponent->GetSkeletalMeshAsset()->GetRefSkeleton())
```

<a id="sym-1322523"></a>

## USkeletalMeshComponent::ConsumeRootMotion_Internal

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4527 · function

```
FRootMotionMovementParams USkeletalMeshComponent::ConsumeRootMotion_Internal(float InAlpha)
```

AST · строки 4527–4546

```
4529 Объявляет — FRootMotionMovementParams RootMotion;
4530 Если (AnimScriptInstance)
4532   Вызывает RootMotion.Accumulate(AnimScriptInstance->ConsumeExtractedRootMotion(InAlpha))
4534   Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
4536     Вызывает RootMotion.Accumulate(LinkedInstance->ConsumeExtractedRootMotion(InAlpha))
4540 Если (PostProcessAnimInstance)
4542   Вызывает RootMotion.Accumulate(PostProcessAnimInstance->ConsumeExtractedRootMotion(InAlpha))
4545 Возвращает RootMotion
```

<a id="sym-1322524"></a>

## USkeletalMeshComponent::CalculateMass

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4548 · function

```
float USkeletalMeshComponent::CalculateMass(FName BoneName)
```

AST · строки 4548–4586

```
4550 Объявляет — float Mass = 0.0f;
4552 Если (Bodies.Num())
4554   Цикл — for (int32 i = 0; i < Bodies.Num(); ++i)
4556     Объявляет — UBodySetup* BodySetupPtr = Bodies[i]->GetBodySetup();
4558     Если (BodySetupPtr && (BoneName == NAME_None || BoneName == BodySetupPtr->BoneName))
4560       Обновляет Mass операцией += с BodySetupPtr->CalculateMass(this)
4564 Иначе
4566   Операция — using BodySetupContainerType = decltype(UPhysicsAsset::SkeletalBodySetups);
4567   Объявляет — BodySetupContainerType* BodySetups = nullptr;
4568   Если (UPhysicsAsset* PhysicsAsset = GetPhysicsAsset())
4570     Записывает в BodySetups значение &PhysicsAsset->SkeletalBodySetups
4573   Если (BodySetups)
4575     Цикл — for (int32 i = 0; i < BodySetups->Num(); ++i)
4577       Если ((*BodySetups)[i] && (BoneName == NAME_None || BoneName == (*BodySetups)[i]->BoneName))
4579         Обновляет Mass операцией += с (*BodySetups)[i]->CalculateMass(this)
4585 Возвращает Mass
```

<a id="sym-1322525"></a>

## USkeletalMeshComponent::IsShown

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4588 · function

```
bool USkeletalMeshComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

AST · строки 4588–4591

```
4590 Возвращает ShowFlags.SkeletalMeshes
```

<a id="sym-1322526"></a>

## USkeletalMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4595 · function

```
bool USkeletalMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST с фрагментами · строки 4595–4640

```
4597 Если (!bConsiderOnlyBSP && MeshObject != nullptr)
4599   Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
4600   Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.Num() > 0)
4603     Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[0];
4606     Если (LODData.StaticVertexBuffers.PositionVertexBuffer.GetVertexData())
4608       Цикл — for (uint32 VertIdx = 0; VertIdx < LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices(); VertIdx++)
4610         Объявляет — const FVector3f& VertexPos(LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertIdx));
4611         Объявляет — const FVector Location = GetComponentTransform().TransformPosition((FVector)VertexPos);
4612         Объявляет — const bool bLocationIntersected = FMath::PointBoxIntersection(Location, InSelBBox);
4616         Если (!bMustEncompassEntireComponent && bLocationIntersected)
4618           Возвращает true
4623         Иначе
4623           Если (bMustEncompassEntireComponent && !bLocationIntersected)
4625             Возвращает false
4631       Если (bMustEncompassEntireComponent)
4633         Возвращает true
4639 Возвращает false
```

<a id="sym-1322527"></a>

## USkeletalMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4642 · function

```
bool USkeletalMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST с фрагментами · строки 4642–4687

```
4644 Если (!bConsiderOnlyBSP && MeshObject != nullptr)
4646   Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
4647   Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.Num() > 0)
4650     Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[0];
4653     Если (LODData.StaticVertexBuffers.PositionVertexBuffer.GetVertexData())
4655       Цикл — for (uint32 VertIdx = 0; VertIdx < LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices(); VertIdx++)
4657         Объявляет — const FVector3f& VertexPos(LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertIdx));
4658         Объявляет — const FVector Location = GetComponentTransform().TransformPosition((FVector)VertexPos);
4659         Объявляет — const bool bLocationIntersected = InFrustum.IntersectSphere(Location, 0.0f);
4663         Если (!bMustEncompassEntireComponent && bLocationIntersected)
4665           Возвращает true
4670         Иначе
4670           Если (bMustEncompassEntireComponent && !bLocationIntersected)
4672             Возвращает false
4678       Если (bMustEncompassEntireComponent)
4680         Возвращает true
4686 Возвращает false
```

<a id="sym-1322528"></a>

## USkeletalMeshComponent::UpdateCollisionProfile

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4690 · function

```
void USkeletalMeshComponent::UpdateCollisionProfile()
```

AST · строки 4690–4701

```
4692 Вызывает Super::UpdateCollisionProfile()
4694 Цикл — for(int32 i=0; i < Bodies.Num(); ++i)
4696   Если (Bodies[i]->BodySetup.IsValid())
4698     Вызывает Bodies[i]->LoadProfileData(false)
```

<a id="sym-1322529"></a>

## USkeletalMeshComponent::RegisterOnSkeletalMeshPropertyChanged

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4703 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnSkeletalMeshPropertyChanged(const FOnSkeletalMeshPropertyChanged & Delegate)
```

Возвращает результат OnSkeletalMeshPropertyChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4703–4706

```
4705 Возвращает OnSkeletalMeshPropertyChanged.Add(Delegate)
```

<a id="sym-1322530"></a>

## USkeletalMeshComponent::UnregisterOnSkeletalMeshPropertyChanged

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4708 · function

```
void USkeletalMeshComponent::UnregisterOnSkeletalMeshPropertyChanged(FDelegateHandle Handle)
```

Передаёт управление OnSkeletalMeshPropertyChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 4708–4711

```
4710 Вызывает OnSkeletalMeshPropertyChanged.Remove(Handle)
```

<a id="sym-1322531"></a>

## USkeletalMeshComponent::ValidateAnimation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4713 · function

```
void USkeletalMeshComponent::ValidateAnimation()
```

AST · строки 4713–4758

```
4715 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
4716 Если (SkelMesh && SkelMesh->GetSkeleton() == nullptr)
4718   Вызывает UE_LOGF(LogAnimation, Warning, "SkeletalMesh %ls has no skeleton. This needs to fixed before an animation can be set", *SkelMesh->GetFullName())
4719   Если (AnimationMode == EAnimationMode::AnimationSingleNode)
4721     Записывает в AnimationData.AnimToPlay значение nullptr
4723   Иначе
4723     Если (AnimationMode == EAnimationMode::AnimationBlueprint)
4725       Записывает в AnimClass значение nullptr
4727     Иначе
4730       Записывает в AnimScriptInstance значение nullptr
4732   Завершает вызов без значения
4735 Если (AnimationMode == EAnimationMode::AnimationSingleNode)
4737   Если (AnimationData.AnimToPlay && SkelMesh)
4739     Если (AnimationData.AnimToPlay->GetSkeleton() == nullptr)
4741       Вызывает UE_LOGF(LogAnimation, Warning, "Animation %ls is incompatible because it has no skeleton, removing animation from actor.", *AnimationData.AnimToPlay->GetName())
4742       Записывает в AnimationData.AnimToPlay значение nullptr
4746 Иначе
4746   Если (AnimationMode == EAnimationMode::AnimationBlueprint)
4748     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(AnimClass);
4749     Если (AnimClassInterface && SkelMesh)
4751       Если (SkelMesh->GetSkeleton() == nullptr)
4753         Вызывает UE_LOGF(LogAnimation, Warning, "AnimBP %ls is incompatible because mesh %ls has no skeleton, removing AnimBP from actor.", *AnimClass->GetName(), *SkelMesh->GetName())
4754         Записывает в AnimClass значение nullptr
```

<a id="sym-1322532"></a>

## USkeletalMeshComponent::IsPlayingRootMotion

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4762 · function

```
bool USkeletalMeshComponent::IsPlayingRootMotion() const
```

AST · строки 4762–4765

```
4764 Возвращает (IsPlayingRootMotionFromEverything() || IsPlayingNetworkedRootMotionMontage())
```

<a id="sym-1322533"></a>

## USkeletalMeshComponent::IsPlayingNetworkedRootMotionMontage

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4767 · function

```
bool USkeletalMeshComponent::IsPlayingNetworkedRootMotionMontage() const
```

AST · строки 4767–4781

```
4769 Если (AnimScriptInstance)
4771   Если (AnimScriptInstance->RootMotionMode == ERootMotionMode::RootMotionFromMontagesOnly)
4773     Если (const FAnimMontageInstance* MontageInstance = AnimScriptInstance->GetRootMotionMontageInstance())
4775       Возвращает !MontageInstance->IsRootMotionDisabled()
4780 Возвращает false
```

<a id="sym-1322534"></a>

## USkeletalMeshComponent::IsPlayingRootMotionFromEverything

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4783 · function

```
bool USkeletalMeshComponent::IsPlayingRootMotionFromEverything() const
```

AST · строки 4783–4786

```
4785 Возвращает AnimScriptInstance && (AnimScriptInstance->RootMotionMode == ERootMotionMode::RootMotionFromEverything)
```

<a id="sym-1322535"></a>

## USkeletalMeshComponent::ResetRootBodyIndex

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4788 · function

```
void USkeletalMeshComponent::ResetRootBodyIndex()
```

AST · строки 4788–4792

```
4790 Записывает в RootBodyData.BodyIndex значение INDEX_NONE
4791 Записывает в RootBodyData.TransformToRoot значение FTransform::Identity
```

<a id="sym-1322536"></a>

## USkeletalMeshComponent::SetRootBodyIndex

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4794 · function

```
void USkeletalMeshComponent::SetRootBodyIndex(int32 InBodyIndex)
```

AST · строки 4794–4817

```
4798 Если (InBodyIndex != INDEX_NONE)
4800   Записывает в RootBodyData.BodyIndex значение InBodyIndex
4801   Записывает в RootBodyData.TransformToRoot значение FTransform::Identity
4804   Если (Bodies.Num() > 0)
4806     Если (Bodies.IsValidIndex(RootBodyData.BodyIndex))
4808       Объявляет — FBodyInstance* BI = Bodies[RootBodyData.BodyIndex];
4809       Записывает в RootBodyData.TransformToRoot значение GetComponentToWorld().GetRelativeTransform(BI->GetUnrealWorldTransform())
4811     Иначе
4813       Вызывает ResetRootBodyIndex()
```

<a id="sym-1322537"></a>

## USkeletalMeshComponent::RefreshMorphTargets

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4819 · function

```
void USkeletalMeshComponent::RefreshMorphTargets()
```

AST · строки 4819–4848

```
4821 Вызывает ResetMorphTargetCurves()
4823 Если (GetSkeletalMeshAsset() && AnimScriptInstance)
4826   Вызывает check(!IsRunningParallelEvaluation())
4827   Вызывает AnimScriptInstance->RefreshCurves(this)
4829   Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
4831     Вызывает LinkedInstance->RefreshCurves(this)
4834   Если (PostProcessAnimInstance)
4836     Вызывает PostProcessAnimInstance->RefreshCurves(this)
4839 Иначе
4839   Если (USkeletalMeshComponent* LeaderSMC = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get()))
4841     Если (LeaderSMC->AnimScriptInstance)
4843       Вызывает LeaderSMC->AnimScriptInstance->RefreshCurves(this)
4847 Вызывает UpdateMorphTargetOverrideCurves()
```

<a id="sym-1322538"></a>

## USkeletalMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4850 · function

```
void USkeletalMeshComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 4850–4885

```
4852 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
4853   Если (true)
4854     Завершает вызов без значения
4857 Вызывает Super::SendRenderDynamicData_Concurrent()
4859 Ветка препроцессора — #if WITH_EDITOR
4860   Если (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
4862     Завершает вызов без значения
4865   Если (SceneProxy && !SceneProxy->IsNaniteMesh())
4867     Вызывает UpdatePoseWatches()
4868     Объявляет — FPoseWatchDynamicData* NewDynamicData = new FPoseWatchDynamicData(this);
4870     Объявляет — FSkeletalMeshSceneProxy* TargetProxy = (FSkeletalMeshSceneProxy*)SceneProxy;
4872     Вызывает ENQUEUE_RENDER_COMMAND(PoseWatchDynamicDataCommand)(UE::RenderCommandPipe::SkeletalMesh, [TargetProxy, NewDynamicData] { if (TargetProxy->PoseWatchDynamicData) { delete TargetProxy->PoseWatchDynamicData; } TargetProxy->PoseWatchDynamicData = NewDynamicData; } )
```

<a id="sym-1322539"></a>

## USkeletalMeshComponent::SendRenderDynamicData_Concurrent::__anon9401cb820802

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4874 · function

```
USkeletalMeshComponent::SendRenderDynamicData_Concurrent::__anon9401cb820802
```

Лямбда AST · строки 4874–4881

```
4873 Захват лямбды — [TargetProxy, NewDynamicData]
4875 Если (TargetProxy->PoseWatchDynamicData)
4877   Операция — delete TargetProxy->PoseWatchDynamicData
4880 Записывает в TargetProxy->PoseWatchDynamicData значение NewDynamicData
```

<a id="sym-1322540"></a>

## USkeletalMeshComponent::ParallelAnimationEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4887 · function

```
void USkeletalMeshComponent::ParallelAnimationEvaluation()
```

AST · строки 4887–4911

```
4889 Если (AnimEvaluationContext.bDoInterpolation)
4891   Вызывает PerformAnimationProcessing(AnimEvaluationContext.SkeletalMesh, AnimEvaluationContext.AnimInstance, AnimEvaluationContext.bDoEvaluation, AnimEvaluationContext.bForceRefPose, AnimEvaluationContext.CachedComponentSpaceTransforms, AnimEvaluationContext.CachedBoneSpaceTransforms, AnimEvaluationContext.RootBoneTranslation, AnimEvaluationContext.CachedCurve, AnimEvaluationContext.CachedCustomAttributes)
4893 Иначе
4895   Вызывает PerformAnimationProcessing(AnimEvaluationContext.SkeletalMesh, AnimEvaluationContext.AnimInstance, AnimEvaluationContext.bDoEvaluation, AnimEvaluationContext.bForceRefPose, AnimEvaluationContext.ComponentSpaceTransforms, AnimEvaluationContext.BoneSpaceTransforms, AnimEvaluationContext.RootBoneTranslation, AnimEvaluationContext.Curve, AnimEvaluationContext.CustomAttributes)
4898 Вызывает ParallelDuplicateAndInterpolate(AnimEvaluationContext)
4900 Если (AnimEvaluationContext.bDoEvaluation || AnimEvaluationContext.bDoInterpolation)
4902   Если (AnimEvaluationContext.AnimInstance)
4904     Вызывает AnimEvaluationContext.AnimInstance->UpdateCurvesToEvaluationContext(AnimEvaluationContext)
4906   Иначе
4906     Если (AnimEvaluationContext.PostProcessAnimInstance)
4908       Вызывает AnimEvaluationContext.PostProcessAnimInstance->UpdateCurvesToEvaluationContext(AnimEvaluationContext)
```

<a id="sym-1322541"></a>

## USkeletalMeshComponent::ParallelDuplicateAndInterpolate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4913 · function

```
void USkeletalMeshComponent::ParallelDuplicateAndInterpolate(FAnimationEvaluationContext & InAnimEvaluationContext)
```

AST · строки 4913–4978

```
4915 Если (CVarUseParallelAnimationInterpolation.GetValueOnAnyThread() != 0)
4917   Если (InAnimEvaluationContext.bDuplicateToCacheCurve)
4919     Вызывает InAnimEvaluationContext.CachedCurve.CopyFrom(InAnimEvaluationContext.Curve)
4922   Если (InAnimEvaluationContext.bDuplicateToCachedAttributes)
4924     Вызывает InAnimEvaluationContext.CachedCustomAttributes.CopyFrom(InAnimEvaluationContext.CustomAttributes)
4927   Если (InAnimEvaluationContext.bDuplicateToCacheBones)
4929     Вызывает InAnimEvaluationContext.CachedComponentSpaceTransforms.Reset()
4930     Вызывает InAnimEvaluationContext.CachedComponentSpaceTransforms.Append(InAnimEvaluationContext.ComponentSpaceTransforms)
4931     Вызывает InAnimEvaluationContext.CachedBoneSpaceTransforms.Reset()
4932     Вызывает InAnimEvaluationContext.CachedBoneSpaceTransforms.Append(InAnimEvaluationContext.BoneSpaceTransforms)
4935   Если (InAnimEvaluationContext.bDoInterpolation)
4937     Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateSkippedFrames)
4939     Объявляет — float Alpha;
4940     Если (bEnableUpdateRateOptimizations && AnimUpdateRateParams)
4942       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
4949       Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
4951         Вызывает LinkedInstance->OnUROPreInterpolation()
4952         Вызывает LinkedInstance->OnUROPreInterpolation_AnyThread(InAnimEvaluationContext)
4955       Если (PostProcessAnimInstance)
4957         Вызывает PostProcessAnimInstance->OnUROPreInterpolation()
4958         Вызывает PostProcessAnimInstance->OnUROPreInterpolation_AnyThread(InAnimEvaluationContext)
4960       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Alpha = AnimUpdateRateParams->GetInterpolationAlpha();
4964     Иначе
4966       Записывает в Alpha значение ExternalInterpolationAlpha
4969     Вызывает FAnimationRuntime::LerpBoneTransforms(InAnimEvaluationContext.BoneSpaceTransforms, InAnimEvaluationContext.CachedBoneSpaceTransforms, Alpha, RequiredBones)
4970     Вызывает InAnimEvaluationContext.SkeletalMesh->FillComponentSpaceTransforms(InAnimEvaluationContext.BoneSpaceTransforms, FillComponentSpaceTransformsRequiredBones, InAnimEvaluationContext.ComponentSpaceTransforms)
4973     Вызывает InAnimEvaluationContext.Curve.LerpTo(InAnimEvaluationContext.CachedCurve, Alpha)
4975     Вызывает UE::Anim::Attributes::InterpolateAttributes(InAnimEvaluationContext.CustomAttributes, InAnimEvaluationContext.CachedCustomAttributes, Alpha)
```

<a id="sym-1322542"></a>

## USkeletalMeshComponent::CompleteParallelAnimationEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4980 · function

```
void USkeletalMeshComponent::CompleteParallelAnimationEvaluation(bool bDoPostAnimEvaluation)
```

AST · строки 4980–4993

```
4982 Вызывает SCOPED_NAMED_EVENT(USkeletalMeshComponent_CompleteParallelAnimationEvaluation, FColor::Yellow)
4983 Вызывает ParallelAnimationEvaluationTask.SafeRelease()
4985 Если (bDoPostAnimEvaluation && (AnimEvaluationContext.AnimInstance == AnimScriptInstance) && (AnimEvaluationContext.SkeletalMesh == GetSkeletalMeshAsset()) && (AnimEvaluationContext.ComponentSpaceTransforms.Num() == GetNumComponentSpaceTransforms()))
4987   Вызывает SwapEvaluationContextBuffers()
4989   Вызывает PostAnimEvaluation(AnimEvaluationContext)
4992 Вызывает AnimEvaluationContext.Clear()
```

<a id="sym-1322543"></a>

## USkeletalMeshComponent::HandleExistingParallelEvaluationTask

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 4995 · function

```
bool USkeletalMeshComponent::HandleExistingParallelEvaluationTask(bool bBlockOnTask,bool bPerformPostAnimEvaluation)
```

AST · строки 4995–5041

```
4998 Если (IsRunningParallelEvaluation() && ParallelAnimationEvaluationTask->IsAwaitable())
5000   Если (bBlockOnTask)
5007     Если (AutoRTFM::IsTransactional())
5009       Операция — (void)AutoRTFM::Close([&] { AutoRTFM::OnRetry([strong_this = TObjectPtr<USkeletalMeshComponent>(this), bPerformPostAnimEvaluation] { UE_LOGF(LogSkeletalMesh, Display, "A call to `HandleExistingParallelEvaluationTask` that is blocking is causing Verse to abort and retry."); const bool bBlockOnTask = true; // Was true from the if block above! strong_this->HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation); UE_LOGF(LogSkeletalMesh, Display, "`HandleExistingParallelEvaluationTask` has completed after Verse aborted, and we are now retrying."); }); AutoRTFM::CascadingRetryTransaction(); })
5020       Возвращает true
5023     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeletalMeshComponent::BlockOnParallelEvaluationTask)
5024     Вызывает check(IsInGameThread())
5025     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ParallelAnimationEvaluationTask, ENamedThreads::GameThread)
5034     Вызывает CompleteParallelAnimationEvaluation(bPerformPostAnimEvaluation)
5037   Возвращает true
5040 Возвращает false
```

<a id="sym-1322544"></a>

## USkeletalMeshComponent::HandleExistingParallelEvaluationTask::__anon9401cb820902

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5010 · function

```
USkeletalMeshComponent::HandleExistingParallelEvaluationTask::__anon9401cb820902
```

Лямбда AST · строки 5010–5019

```
5009 Захват лямбды — [&]
5011 Вызывает AutoRTFM::OnRetry([strong_this = TObjectPtr<USkeletalMeshComponent>(this), bPerformPostAnimEvaluation] { UE_LOGF(LogSkeletalMesh, Display, "A call to `HandleExistingParallelEvaluationTask` that is blocking is causing Verse to abort and retry."); const bool bBlockOnTask = true; // Was true from the if block above! strong_this->HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation); UE_LOGF(LogSkeletalMesh, Display, "`HandleExistingParallelEvaluationTask` has completed after Verse aborted, and we are now retrying."); })
5018 Вызывает AutoRTFM::CascadingRetryTransaction()
```

<a id="sym-1322545"></a>

## USkeletalMeshComponent::HandleExistingParallelEvaluationTask::__anon9401cb820902::__anon9401cb820a02

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5012 · function

```
USkeletalMeshComponent::HandleExistingParallelEvaluationTask::__anon9401cb820902::__anon9401cb820a02
```

Лямбда AST · строки 5012–5017

```
5011 Захват лямбды — [strong_this = TObjectPtr<USkeletalMeshComponent>(this), bPerformPostAnimEvaluation]
5013 Вызывает UE_LOGF(LogSkeletalMesh, Display, "A call to `HandleExistingParallelEvaluationTask` that is blocking is causing Verse to abort and retry.")
5014 Объявляет — const bool bBlockOnTask = true;
5015 Вызывает strong_this->HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
5016 Вызывает UE_LOGF(LogSkeletalMesh, Display, "`HandleExistingParallelEvaluationTask` has completed after Verse aborted, and we are now retrying.")
```

<a id="sym-1322546"></a>

## USkeletalMeshComponent::SuspendClothingSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5043 · function

```
void USkeletalMeshComponent::SuspendClothingSimulation()
```

Выполняет присваивание bClothingSimulationSuspended из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5043–5046

```
5045 Записывает в bClothingSimulationSuspended значение true
```

<a id="sym-1322547"></a>

## USkeletalMeshComponent::ResumeClothingSimulation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5048 · function

```
void USkeletalMeshComponent::ResumeClothingSimulation()
```

AST · строки 5048–5052

```
5050 Записывает в bClothingSimulationSuspended значение false
5051 Вызывает ForceClothNextUpdateTeleport()
```

<a id="sym-1322548"></a>

## USkeletalMeshComponent::IsClothingSimulationSuspended

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5054 · function

```
bool USkeletalMeshComponent::IsClothingSimulationSuspended() const
```

AST · строки 5054–5057

```
5056 Возвращает bClothingSimulationSuspended
```

<a id="sym-1322549"></a>

## USkeletalMeshComponent::BindClothToLeaderPoseComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5059 · function

```
void USkeletalMeshComponent::BindClothToLeaderPoseComponent()
```

AST · строки 5059–5077

```
5061 Если (USkeletalMeshComponent* LeaderComp = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get()))
5063   Если (GetSkeletalMeshAsset() != LeaderComp->GetSkeletalMeshAsset())
5066     Завершает вызов без значения
5069   Если (ClothingSimulationInstances.Num() && LeaderComp->ClothingSimulationInstances.Num())
5071     Записывает в bDisableClothSimulation значение true
5074     Записывает в bBindClothToLeaderComponent значение true
```

<a id="sym-1322550"></a>

## USkeletalMeshComponent::UnbindClothFromLeaderPoseComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5079 · function

```
void USkeletalMeshComponent::UnbindClothFromLeaderPoseComponent(bool bRestoreSimulationSpace)
```

AST · строки 5079–5091

```
5081 Объявляет — USkeletalMeshComponent* LeaderComp = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get());
5082 Если (LeaderComp && bBindClothToLeaderComponent)
5084   Если (ClothingSimulationInstances.Num())
5086     Записывает в bDisableClothSimulation значение false
5089   Записывает в bBindClothToLeaderComponent значение false
```

<a id="sym-1322551"></a>

## USkeletalMeshComponent::ReinitializeAnimNodes

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5093 · function

```
void USkeletalMeshComponent::ReinitializeAnimNodes()
```

AST · строки 5093–5106

```
5095 Если (bRegistered && GetSkeletalMeshAsset() != nullptr)
5097   Если (AnimScriptInstance)
5099     Вызывает AnimScriptInstance->InitializeAnimation()
5101   Если (PostProcessAnimInstance)
5103     Вызывает PostProcessAnimInstance->InitializeAnimation()
```

<a id="sym-1322552"></a>

## USkeletalMeshComponent::SetAllowRigidBodyAnimNode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5108 · function

```
void USkeletalMeshComponent::SetAllowRigidBodyAnimNode(bool bInAllow,bool bReinitAnim)
```

AST · строки 5108–5120

```
5110 Если (bDisableRigidBodyAnimNode == bInAllow)
5112   Записывает в bDisableRigidBodyAnimNode значение !bInAllow
5114   Если (bReinitAnim)
5117     Вызывает ReinitializeAnimNodes()
```

<a id="sym-1322553"></a>

## USkeletalMeshComponent::SetAllowAnimDynamicsAnimNode

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5122 · function

```
void USkeletalMeshComponent::SetAllowAnimDynamicsAnimNode(bool bInAllow,bool bReinitAnim)
```

AST · строки 5122–5134

```
5124 Если (bDisableAnimDynamicsAnimNode == bInAllow)
5126   Записывает в bDisableAnimDynamicsAnimNode значение !bInAllow
5128   Если (bReinitAnim)
5131     Вызывает ReinitializeAnimNodes()
```

<a id="sym-1322554"></a>

## USkeletalMeshComponent::SetAllowClothActors

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5136 · function

```
void USkeletalMeshComponent::SetAllowClothActors(bool bInAllow)
```

Выполняет присваивание bAllowClothActors из bInAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5136–5139

```
5138 Записывает в bAllowClothActors значение bInAllow
```

<a id="sym-1322555"></a>

## USkeletalMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5141 · function

```
bool USkeletalMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 5141–5165

```
5143 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
5144 Если (PhysicsAsset && GetComponentTransform().GetScale3D().IsUniform())
5146   Объявляет — const int32 MaxBodies = PhysicsAsset->SkeletalBodySetups.Num();
5147   Цикл — for (int32 Idx = 0; Idx < MaxBodies; Idx++)
5149     Объявляет — UBodySetup* const BS = PhysicsAsset->SkeletalBodySetups[Idx];
5150     Объявляет — int32 const BoneIndex = BS ? GetBoneIndex(BS->BoneName) : INDEX_NONE;
5152     Если (BoneIndex != INDEX_NONE)
5154       Объявляет — FTransform WorldBoneTransform = GetBoneTransform(BoneIndex, GetComponentTransform());
5155       Если (FMath::Abs(WorldBoneTransform.GetDeterminant()) > (float)UE_KINDA_SMALL_NUMBER)
5157         Вызывает GeomExport.ExportRigidBodySetup(*BS, WorldBoneTransform)
5164 Возвращает false
```

<a id="sym-1322556"></a>

## USkeletalMeshComponent::FinalizeBoneTransform

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5167 · function

```
void USkeletalMeshComponent::FinalizeBoneTransform()
```

AST · строки 5167–5191

```
5169 Вызывает Super::FinalizeBoneTransform()
5171 Если (UE::Anim::bUseSafeMeshPoseIndices && bValidMeshPoseTransformsUpToDate == false)
5173   Вызывает ComputeValidMeshPoseTransforms(FillComponentSpaceTransformsRequiredBones, GetMutableValidMeshPoseTransforms())
5174   Записывает в bValidMeshPoseTransformsUpToDate значение true
5186 Вызывает ConditionallyDispatchQueuedAnimEvents()
5188 Вызывает OnBoneTransformsFinalizedMC.Broadcast()
5190 Вызывает TRACE_SKELETAL_MESH_COMPONENT(this)
```

<a id="sym-1322557"></a>

## USkeletalMeshComponent::ShouldEvaluatePostProcessAnimBP

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5193 · function

```
bool USkeletalMeshComponent::ShouldEvaluatePostProcessAnimBP() const
```

AST · строки 5193–5210

```
5195 Объявляет — const int32 LODLevel = GetPredictedLODLevel();
5196 Если (!(PostProcessAnimBPLODThreshold == INDEX_NONE || LODLevel <= PostProcessAnimBPLODThreshold))
5198   Возвращает false
5201 Если (USkeletalMesh* SkelMesh = GetSkeletalMeshAsset())
5203   Если (!SkelMesh->ShouldEvaluatePostProcessAnimGraph(LODLevel))
5205     Возвращает false
5209 Возвращает true
```

<a id="sym-1322558"></a>

## USkeletalMeshComponent::ShouldUpdatePostProcessInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5212 · function

```
bool USkeletalMeshComponent::ShouldUpdatePostProcessInstance() const
```

AST · строки 5212–5220

```
5214 Если (!ShouldEvaluatePostProcessAnimBP())
5216   Возвращает false
5219 Возвращает PostProcessAnimInstance && !bDisablePostProcessBlueprint
```

<a id="sym-1322559"></a>

## USkeletalMeshComponent::ShouldPostUpdatePostProcessInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5222 · function

```
bool USkeletalMeshComponent::ShouldPostUpdatePostProcessInstance() const
```

AST · строки 5222–5230

```
5224 Если (!ShouldEvaluatePostProcessAnimBP())
5226   Возвращает false
5229 Возвращает PostProcessAnimInstance && PostProcessAnimInstance->NeedsUpdate() && !bDisablePostProcessBlueprint
```

<a id="sym-1322560"></a>

## USkeletalMeshComponent::SetOverridePostProcessAnimBP

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5232 · function

```
void USkeletalMeshComponent::SetOverridePostProcessAnimBP(TSubclassOf<UAnimInstance> InPostProcessAnimBlueprint,bool ReinitAnimInstances)
```

AST · строки 5232–5240

```
5234 Записывает в OverridePostProcessAnimBP значение InPostProcessAnimBlueprint
5236 Если (ReinitAnimInstances)
5238   Вызывает InitializeAnimScriptInstance()
```

<a id="sym-1322561"></a>

## USkeletalMeshComponent::GetPostProcessAnimBPClassToBeUsed

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5242 · function

```
TSubclassOf<UAnimInstance> USkeletalMeshComponent::GetPostProcessAnimBPClassToBeUsed() const
```

AST · строки 5242–5255

```
5244 Если (OverridePostProcessAnimBP)
5246   Возвращает OverridePostProcessAnimBP
5249 Если (USkeletalMesh* SkelMesh = GetSkeletalMeshAsset())
5251   Возвращает SkelMesh->GetPostProcessAnimBlueprint()
5254 Возвращает nullptr
```

<a id="sym-1322562"></a>

## USkeletalMeshComponent::ShouldEvaluatePostProcessInstance

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5257 · function

```
bool USkeletalMeshComponent::ShouldEvaluatePostProcessInstance() const
```

AST · строки 5257–5268

```
5259 Если (!OverridePostProcessAnimBP)
5261   Если (!ShouldEvaluatePostProcessAnimBP())
5263     Возвращает false
5267 Возвращает PostProcessAnimInstance && !bDisablePostProcessBlueprint
```

<a id="sym-1322563"></a>

## USkeletalMeshComponent::SetRefPoseOverride

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5270 · function

```
void USkeletalMeshComponent::SetRefPoseOverride(const TArray<FTransform> & NewRefPoseTransforms)
```

AST · строки 5270–5274

```
5272 Вызывает Super::SetRefPoseOverride(NewRefPoseTransforms)
5273 Записывает в bRequiredBonesUpToDate значение false
```

<a id="sym-1322564"></a>

## USkeletalMeshComponent::ClearRefPoseOverride

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5276 · function

```
void USkeletalMeshComponent::ClearRefPoseOverride()
```

AST · строки 5276–5280

```
5278 Вызывает Super::ClearRefPoseOverride()
5279 Записывает в bRequiredBonesUpToDate значение false
```

<a id="sym-1322565"></a>

## USkeletalMeshComponent::RegisterOnPhysicsCreatedDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5282 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnPhysicsCreatedDelegate(const FOnSkelMeshPhysicsCreated & Delegate)
```

Возвращает результат OnSkelMeshPhysicsCreated.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5282–5285

```
5284 Возвращает OnSkelMeshPhysicsCreated.Add(Delegate)
```

<a id="sym-1322566"></a>

## USkeletalMeshComponent::UnregisterOnPhysicsCreatedDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5287 · function

```
void USkeletalMeshComponent::UnregisterOnPhysicsCreatedDelegate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnSkelMeshPhysicsCreated.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 5287–5290

```
5289 Вызывает OnSkelMeshPhysicsCreated.Remove(DelegateHandle)
```

<a id="sym-1322567"></a>

## USkeletalMeshComponent::RegisterOnTeleportDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5292 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnTeleportDelegate(const FOnSkelMeshTeleported & Delegate)
```

Возвращает результат OnSkelMeshPhysicsTeleported.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5292–5295

```
5294 Возвращает OnSkelMeshPhysicsTeleported.Add(Delegate)
```

<a id="sym-1322568"></a>

## USkeletalMeshComponent::UnregisterOnTeleportDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5297 · function

```
void USkeletalMeshComponent::UnregisterOnTeleportDelegate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnSkelMeshPhysicsTeleported.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 5297–5300

```
5299 Вызывает OnSkelMeshPhysicsTeleported.Remove(DelegateHandle)
```

<a id="sym-1322569"></a>

## USkeletalMeshComponent::RegisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5302 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnBoneTransformsFinalizedDelegate(const FOnBoneTransformsFinalizedMultiCast::FDelegate & Delegate)
```

Возвращает результат OnBoneTransformsFinalizedMC.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5302–5305

```
5304 Возвращает OnBoneTransformsFinalizedMC.Add(Delegate)
```

<a id="sym-1322570"></a>

## USkeletalMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5307 · function

```
void USkeletalMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnBoneTransformsFinalizedMC.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 5307–5310

```
5309 Вызывает OnBoneTransformsFinalizedMC.Remove(DelegateHandle)
```

<a id="sym-1322571"></a>

## USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5312 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate(const FOnLODRequiredBonesUpdate & Delegate)
```

Возвращает результат OnLODRequiredBonesUpdate_Static.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5312–5315

```
5314 Возвращает OnLODRequiredBonesUpdate_Static.Add(Delegate)
```

<a id="sym-1322572"></a>

## USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5317 · function

```
void USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnLODRequiredBonesUpdate_Static.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 5317–5320

```
5319 Вызывает OnLODRequiredBonesUpdate_Static.Remove(DelegateHandle)
```

<a id="sym-1322573"></a>

## USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate_Member

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5322 · function

```
FDelegateHandle USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate_Member(const FOnLODRequiredBonesUpdate & Delegate)
```

Возвращает результат OnLODRequiredBonesUpdate_Member.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5322–5325

```
5324 Возвращает OnLODRequiredBonesUpdate_Member.Add(Delegate)
```

<a id="sym-1322574"></a>

## USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate_Member

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5327 · function

```
void USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate_Member(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnLODRequiredBonesUpdate_Member.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 5327–5330

```
5329 Вызывает OnLODRequiredBonesUpdate_Member.Remove(DelegateHandle)
```

<a id="sym-1322575"></a>

## USkeletalMeshComponent::MoveComponentImpl

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5332 · function

```
bool USkeletalMeshComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

AST · строки 5332–5360

```
5334 Ветка препроцессора — #if WITH_EDITOR
5335   Объявляет — UWorld* World = GetWorld();
5336   Если (World && World->IsGameWorld())
5338     Если (FBodyInstance* BI = GetBodyInstance())
5341       Если (BI->IsInstanceSimulatingPhysics() && Teleport == ETeleportType::None && (MoveFlags&EMoveComponentFlags::MOVECOMP_SkipPhysicsMove) == 0)
5343         Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("MovingSimulatedSkeletalMesh", "Attempting to move a fully simulated skeletal mesh {0}. Please use the Teleport flag"), FText::FromString(GetPathNameSafe(this))))
5350 Объявляет — bool bSuccess = Super::MoveComponentImpl(Delta, NewRotation, bSweep, OutHit, MoveFlags, Teleport);
5351 Если (bSuccess && Teleport != ETeleportType::None)
5354   Вызывает ResetAnimInstanceDynamics(Teleport)
5356   Вызывает OnSkelMeshPhysicsTeleported.Broadcast()
5359 Возвращает bSuccess
```

<a id="sym-1322576"></a>

## USkeletalMeshComponent::AddFollowerPoseComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5362 · function

```
void USkeletalMeshComponent::AddFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 5362–5372

```
5364 Вызывает Super::AddFollowerPoseComponent(SkinnedMeshComponent)
5366 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SkinnedMeshComponent))
5368   Записывает в SkeletalMeshComponent->bRequiredBonesUpToDate значение false
5371 Записывает в bRequiredBonesUpToDate значение false
```

<a id="sym-1322577"></a>

## USkeletalMeshComponent::RemoveFollowerPoseComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5374 · function

```
void USkeletalMeshComponent::RemoveFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 5374–5384

```
5376 Вызывает Super::RemoveFollowerPoseComponent(SkinnedMeshComponent)
5378 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SkinnedMeshComponent))
5380   Записывает в SkeletalMeshComponent->bRequiredBonesUpToDate значение false
5383 Записывает в bRequiredBonesUpToDate значение false
```

<a id="sym-1322578"></a>

## USkeletalMeshComponent::SnapshotPose

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5386 · function

```
void USkeletalMeshComponent::SnapshotPose(FPoseSnapshot & Snapshot)
```

AST · строки 5386–5432

```
5388 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
5389 Если (ensureAsRuntimeWarning(SkelMesh != nullptr))
5391   Объявляет — const TArray<FTransform>& ComponentSpaceTMs = GetComponentSpaceTransforms();
5392   Объявляет — const FReferenceSkeleton& RefSkeleton = SkelMesh->GetRefSkeleton();
5393   Объявляет — const TArray<FTransform>& RefPoseSpaceBaseTMs = RefSkeleton.GetRefBonePose();
5395   Записывает в Snapshot.SkeletalMeshName значение SkelMesh->GetFName()
5397   Объявляет — const int32 NumSpaceBases = ComponentSpaceTMs.Num();
5398   Вызывает Snapshot.LocalTransforms.Reset(NumSpaceBases)
5399   Вызывает Snapshot.LocalTransforms.AddUninitialized(NumSpaceBases)
5400   Вызывает Snapshot.BoneNames.Reset(NumSpaceBases)
5401   Вызывает Snapshot.BoneNames.AddUninitialized(NumSpaceBases)
5404   Записывает в Snapshot.LocalTransforms[0] значение ComponentSpaceTMs[0]
5405   Записывает в Snapshot.BoneNames[0] значение RefSkeleton.GetBoneName(0)
5407   Объявляет — int32 CurrentRequiredBone = 1;
5408   Цикл — for (int32 ComponentSpaceIdx = 1; ComponentSpaceIdx < NumSpaceBases; ++ComponentSpaceIdx)
5410     Записывает в Snapshot.BoneNames[ComponentSpaceIdx] значение RefSkeleton.GetBoneName(ComponentSpaceIdx)
5412     Объявляет — const bool bBoneHasEvaluated = FillComponentSpaceTransformsRequiredBones.IsValidIndex(CurrentRequiredBone) && ComponentSpaceIdx == FillComponentSpaceTransformsRequiredBones[CurrentRequiredBone];
5413     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ComponentSpaceIdx);
5414     Вызывает ensureMsgf(ParentIndex != INDEX_NONE, TEXT("Getting an invalid parent bone for bone %d, but this should not be possible since this is not the root bone!"), ComponentSpaceIdx)
5416     Объявляет — const FTransform& ParentTransform = ComponentSpaceTMs[ParentIndex];
5417     Объявляет — const FTransform& ChildTransform = ComponentSpaceTMs[ComponentSpaceIdx];
5418     Записывает в Snapshot.LocalTransforms[ComponentSpaceIdx] значение bBoneHasEvaluated ? ChildTransform.GetRelativeTransform(ParentTransform) : RefPoseSpaceBaseTMs[ComponentSpaceIdx]
5420     Если (bBoneHasEvaluated)
5422       Операция — CurrentRequiredBone++
5426   Записывает в Snapshot.bIsValid значение true
5428 Иначе
5430   Записывает в Snapshot.bIsValid значение false
```

<a id="sym-1322579"></a>

## USkeletalMeshComponent::SetUpdateAnimationInEditor

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5434 · function

```
void USkeletalMeshComponent::SetUpdateAnimationInEditor(const bool NewUpdateState)
```

AST · строки 5434–5442

```
5436 Ветка препроцессора — #if WITH_EDITOR
5437   Если (IsRegistered())
5439     Записывает в bUpdateAnimationInEditor значение NewUpdateState
```

<a id="sym-1322580"></a>

## USkeletalMeshComponent::SetUpdateClothInEditor

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5444 · function

```
void USkeletalMeshComponent::SetUpdateClothInEditor(const bool NewUpdateState)
```

AST · строки 5444–5452

```
5446 Ветка препроцессора — #if WITH_EDITOR
5447   Если (IsRegistered())
5449     Записывает в bUpdateClothInEditor значение NewUpdateState
```

<a id="sym-1322581"></a>

## USkeletalMeshComponent::GetTeleportRotationThreshold

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5454 · function

```
float USkeletalMeshComponent::GetTeleportRotationThreshold() const
```

AST · строки 5454–5457

```
5456 Возвращает TeleportRotationThreshold
```

<a id="sym-1322582"></a>

## USkeletalMeshComponent::SetTeleportRotationThreshold

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5459 · function

```
void USkeletalMeshComponent::SetTeleportRotationThreshold(float Threshold)
```

AST · строки 5459–5463

```
5461 Записывает в TeleportRotationThreshold значение Threshold
5462 Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
```

<a id="sym-1322583"></a>

## USkeletalMeshComponent::GetTeleportDistanceThreshold

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5465 · function

```
float USkeletalMeshComponent::GetTeleportDistanceThreshold() const
```

AST · строки 5465–5468

```
5467 Возвращает TeleportDistanceThreshold
```

<a id="sym-1322584"></a>

## USkeletalMeshComponent::SetTeleportDistanceThreshold

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5470 · function

```
void USkeletalMeshComponent::SetTeleportDistanceThreshold(float Threshold)
```

AST · строки 5470–5474

```
5472 Записывает в TeleportDistanceThreshold значение Threshold
5473 Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
```

<a id="sym-1322585"></a>

## USkeletalMeshComponent::SetDisableAnimCurves

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5476 · function

```
void USkeletalMeshComponent::SetDisableAnimCurves(bool bInDisableAnimCurves)
```

Передаёт управление SetAllowAnimCurveEvaluation с аргументами !bInDisableAnimCurves. Сам вызов записан как отдельная инструкция.

AST · строки 5476–5479

```
5478 Вызывает SetAllowAnimCurveEvaluation(!bInDisableAnimCurves)
```

<a id="sym-1322586"></a>

## USkeletalMeshComponent::SetAllowAnimCurveEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5481 · function

```
void USkeletalMeshComponent::SetAllowAnimCurveEvaluation(bool bInAllow)
```

AST · строки 5481–5489

```
5483 Если (bAllowAnimCurveEvaluation != bInAllow)
5485   Записывает в bAllowAnimCurveEvaluation значение bInAllow
5487   Записывает в CachedAnimCurveUidVersion значение 0
```

<a id="sym-1322587"></a>

## USkeletalMeshComponent::AllowAnimCurveEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5491 · function

```
void USkeletalMeshComponent::AllowAnimCurveEvaluation(FName NameOfCurve,bool bAllow)
```

AST · строки 5491–5498

```
5493 Если (bAllow == bFilteredAnimCurvesIsAllowList)
5495   Вызывает FilteredAnimCurves.Add(NameOfCurve)
5496   Записывает в CachedAnimCurveUidVersion значение 0
```

<a id="sym-1322588"></a>

## USkeletalMeshComponent::ResetAllowedAnimCurveEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5500 · function

```
void USkeletalMeshComponent::ResetAllowedAnimCurveEvaluation()
```

AST · строки 5500–5504

```
5502 Вызывает FilteredAnimCurves.Reset()
5503 Записывает в CachedAnimCurveUidVersion значение 0
```

<a id="sym-1322589"></a>

## USkeletalMeshComponent::SetAllowedAnimCurvesEvaluation

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5506 · function

```
void USkeletalMeshComponent::SetAllowedAnimCurvesEvaluation(const TArray<FName> & List,bool bAllow)
```

AST · строки 5506–5512

```
5509 Вызывает ResetAllowedAnimCurveEvaluation()
5510 Вызывает FilteredAnimCurves.Append(List)
5511 Записывает в bFilteredAnimCurvesIsAllowList значение bAllow
```

<a id="sym-1322590"></a>

## USkeletalMeshComponent::GetCurveFilterSettings

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5514 · function

```
UE::Anim::FCurveFilterSettings USkeletalMeshComponent::GetCurveFilterSettings(int32 InLODOverride) const
```

AST · строки 5514–5544

```
5516 Объявляет — UE::Anim::FCurveFilterSettings CurveFilterSettings;
5517 Если (bAllowAnimCurveEvaluation)
5519   Если (FilteredAnimCurves.Num() > 0)
5521     Записывает в CurveFilterSettings.FilterMode значение bFilteredAnimCurvesIsAllowList ? UE::Anim::ECurveFilterMode::AllowOnlyFiltered : UE::Anim::ECurveFilterMode::DisallowFiltered
5522     Записывает в CurveFilterSettings.FilterCurves значение &FilteredAnimCurves
5524   Иначе
5526     Записывает в CurveFilterSettings.FilterMode значение UE::Anim::ECurveFilterMode::DisallowFiltered
5529 Иначе
5531   Записывает в CurveFilterSettings.FilterMode значение UE::Anim::ECurveFilterMode::DisallowAll
5534 Если (InLODOverride != INDEX_NONE)
5536   Записывает в CurveFilterSettings.LODIndex значение InLODOverride
5538 Иначе
5540   Записывает в CurveFilterSettings.LODIndex значение GetPredictedLODLevel()
5543 Возвращает CurveFilterSettings
```

<a id="sym-1322591"></a>

## USkeletalMeshComponent::GetCachedComponentSpaceTransforms

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5546 · function

```
const TArray<FTransform> & USkeletalMeshComponent::GetCachedComponentSpaceTransforms() const
```

Границы Ctags · строки 5546–5549

```
5548 Возвращает CachedComponentSpaceTransforms
```

<a id="sym-1322592"></a>

## USkeletalMeshComponent::GetFloatAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5552 · function

```
bool USkeletalMeshComponent::GetFloatAttribute_Ref(const FName & BoneName,const FName & AttributeName,float & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5552–5555

```
5554 Возвращает FindAttributeChecked<float, FFloatAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType)
```

<a id="sym-1322593"></a>

## USkeletalMeshComponent::GetVectorAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5557 · function

```
bool USkeletalMeshComponent::GetVectorAttribute_Ref(const FName & BoneName,const FName & AttributeName,FVector & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5557–5560

```
5559 Возвращает FindAttributeChecked<FVector, FVectorAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType)
```

<a id="sym-1322594"></a>

## USkeletalMeshComponent::GetQuaternionAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5562 · function

```
bool USkeletalMeshComponent::GetQuaternionAttribute_Ref(const FName & BoneName,const FName & AttributeName,FQuat & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5562–5565

```
5564 Возвращает FindAttributeChecked<FQuat, FQuaternionAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType)
```

<a id="sym-1322595"></a>

## USkeletalMeshComponent::GetTransformAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5567 · function

```
bool USkeletalMeshComponent::GetTransformAttribute_Ref(const FName & BoneName,const FName & AttributeName,FTransform & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5567–5571

```
5569 Объявляет — bool bResult = FindAttributeChecked<FTransform, FTransformAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType);
5570 Возвращает bResult
```

<a id="sym-1322596"></a>

## USkeletalMeshComponent::GetIntegerAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5573 · function

```
bool USkeletalMeshComponent::GetIntegerAttribute_Ref(const FName & BoneName,const FName & AttributeName,int32 & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5573–5576

```
5575 Возвращает FindAttributeChecked<int32, FIntegerAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType)
```

<a id="sym-1322597"></a>

## USkeletalMeshComponent::GetStringAttribute_Ref

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5578 · function

```
bool USkeletalMeshComponent::GetStringAttribute_Ref(const FName & BoneName,const FName & AttributeName,FString & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5578–5581

```
5580 Возвращает FindAttributeChecked<FString, FStringAnimationAttribute>(BoneName, AttributeName, OutValue, OutValue, LookupType)
```

<a id="sym-1322598"></a>

## USkeletalMeshComponent::GetFloatAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5583 · function

```
bool USkeletalMeshComponent::GetFloatAttribute(const FName & BoneName,const FName & AttributeName,float DefaultValue,float & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5583–5586

```
5585 Возвращает FindAttributeChecked<float, FFloatAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322599"></a>

## USkeletalMeshComponent::GetVectorAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5588 · function

```
bool USkeletalMeshComponent::GetVectorAttribute(const FName & BoneName,const FName & AttributeName,FVector DefaultValue,FVector & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5588–5591

```
5590 Возвращает FindAttributeChecked<FVector, FVectorAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322600"></a>

## USkeletalMeshComponent::GetQuaternionAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5593 · function

```
bool USkeletalMeshComponent::GetQuaternionAttribute(const FName & BoneName,const FName & AttributeName,FQuat DefaultValue,FQuat & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5593–5596

```
5595 Возвращает FindAttributeChecked<FQuat, FQuaternionAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322601"></a>

## USkeletalMeshComponent::GetTransformAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5598 · function

```
bool USkeletalMeshComponent::GetTransformAttribute(const FName & BoneName,const FName & AttributeName,FTransform DefaultValue,FTransform & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5598–5601

```
5600 Возвращает FindAttributeChecked<FTransform, FTransformAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322602"></a>

## USkeletalMeshComponent::GetIntegerAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5603 · function

```
bool USkeletalMeshComponent::GetIntegerAttribute(const FName & BoneName,const FName & AttributeName,int32 DefaultValue,int32 & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5603–5606

```
5605 Возвращает FindAttributeChecked<int32, FIntegerAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322603"></a>

## USkeletalMeshComponent::GetStringAttribute

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5608 · function

```
bool USkeletalMeshComponent::GetStringAttribute(const FName & BoneName,const FName & AttributeName,FString DefaultValue,FString & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5608–5611

```
5610 Возвращает FindAttributeChecked<FString, FStringAnimationAttribute>(BoneName, AttributeName, DefaultValue, OutValue, LookupType)
```

<a id="sym-1322604"></a>

## USkeletalMeshComponent::FindAttributeChecked

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5614 · function

```
bool USkeletalMeshComponent::FindAttributeChecked(const FName & BoneName,const FName & AttributeName,DataType DefaultValue,DataType & OutValue,ECustomBoneAttributeLookup LookupType)
```

AST · строки 5614–5664

```
5616 Записывает в OutValue значение DefaultValue
5617 Объявляет — bool bFound = false;
5619 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMeshAsset();
5620 Если (SkelMesh)
5622   Объявляет — const UE::Anim::FMeshAttributeContainer& Attributes = GetCustomAttributes();
5623   Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex(BoneName);
5625   Объявляет — const CustomAttributeType* AttributePtr = Attributes.Find<CustomAttributeType>(UE::Anim::FAttributeId(AttributeName, FCompactPoseBoneIndex(BoneIndex)));
5627   Если (AttributePtr == nullptr && BoneIndex != INDEX_NONE && LookupType != ECustomBoneAttributeLookup::BoneOnly)
5629     Если (LookupType == ECustomBoneAttributeLookup::ImmediateParent)
5631       Объявляет — const int32 ParentIndex = SkelMesh->GetRefSkeleton().GetParentIndex(BoneIndex);
5632       Если (ParentIndex != INDEX_NONE)
5634         Записывает в AttributePtr значение Attributes.Find<CustomAttributeType>(UE::Anim::FAttributeId(AttributeName, FCompactPoseBoneIndex(ParentIndex)))
5637     Иначе
5637       Если (LookupType == ECustomBoneAttributeLookup::ParentHierarchy)
5639         Объявляет — int32 SearchBoneIndex = BoneIndex;
5640         Объявляет — int32 ParentIndex = SkelMesh->GetRefSkeleton().GetParentIndex(SearchBoneIndex);
5642         Цикл с условием — while (ParentIndex != INDEX_NONE)
5644           Записывает в AttributePtr значение Attributes.Find<CustomAttributeType>(UE::Anim::FAttributeId(AttributeName, FCompactPoseBoneIndex(ParentIndex)))
5645           Если (AttributePtr)
5647             Выходит из ближайшего цикла или switch — break;
5650           Записывает в SearchBoneIndex значение ParentIndex
5651           Записывает в ParentIndex значение SkelMesh->GetRefSkeleton().GetParentIndex(SearchBoneIndex)
5656   Если (AttributePtr != nullptr)
5658     Записывает в OutValue значение AttributePtr->Value
5659     Записывает в bFound значение true
5663 Возвращает bFound
```

<a id="sym-1322605"></a>

## USkeletalMeshComponent::GetCurveValue

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5666 · function

```
bool USkeletalMeshComponent::GetCurveValue(FName CurveName,float DefaultValue,float & Value) const
```

AST с фрагментами · строки 5666–5673

```
5668 Объявляет — bool bHasElement = false;
5669 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Value = AnimCurves.Get(CurveName, bHasElement, DefaultValue);
5671 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bHasElement;
```

<a id="sym-1322606"></a>

## USkeletalMeshComponent::GetAnimCurves

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5675 · function

```
const FBlendedHeapCurve & USkeletalMeshComponent::GetAnimCurves() const
```

Границы Ctags с фрагментами · строки 5675–5680

```
5677 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AnimCurves;
5679 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322607"></a>

## USkeletalMeshComponent::GetAnimationModePropertyNameChecked

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5682 · function

```
const FName & USkeletalMeshComponent::GetAnimationModePropertyNameChecked()
```

Границы Ctags · строки 5682–5686

```
5684 Объявляет — static FName Name = GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, AnimationMode);
5685 Возвращает Name
```

<a id="sym-1322608"></a>

## USkeletalMeshComponent::GetSkeletalMeshAssetPropertyNameChecked

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5689 · function

```
FName USkeletalMeshComponent::GetSkeletalMeshAssetPropertyNameChecked()
```

AST с фрагментами · строки 5689–5694

```
5691 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, SkeletalMeshAsset);
5693 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322609"></a>

## USkeletalMeshComponent::GetBoneSpaceTransforms

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5697 · function

```
TArray<FTransform> USkeletalMeshComponent::GetBoneSpaceTransforms()
```

AST с фрагментами · строки 5697–5709

```
5702 Объявляет — const bool bBlockOnTask = true;
5703 Объявляет — const bool bPerformPostAnimEvaluation = true;
5704 Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
5706 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BoneSpaceTransforms;
5708 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322610"></a>

## USkeletalMeshComponent::GetBoneSpaceTransformsView

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5711 · function

```
TArrayView<const FTransform> USkeletalMeshComponent::GetBoneSpaceTransformsView()
```

AST с фрагментами · строки 5711–5723

```
5716 Объявляет — const bool bBlockOnTask = true;
5717 Объявляет — const bool bPerformPostAnimEvaluation = true;
5718 Вызывает HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
5720 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BoneSpaceTransforms;
5722 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322611"></a>

## USkeletalMeshComponent::UpdatePoseWatches

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5726 · function

```
void USkeletalMeshComponent::UpdatePoseWatches()
```

AST · строки 5726–5763

```
5728 Вызывает PoseWatches.Empty()
5730 Объявляет — auto CopyPoseWatches = [this](const UAnimInstance* InAnimInstance) { if (InAnimInstance && InAnimInstance->IsBeingDebugged()) { if (const UAnimBlueprintGeneratedClass* AnimBPGenClass = Cast<UAnimBlueprintGeneratedClass>(InAnimInstance->GetClass())) { if (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(AnimBPGenClass->ClassGeneratedBy)) { if (!GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, false)) { return; } UAnimBlueprint* RootAnimBlueprint = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint); AnimBlueprint = RootAnimBlueprint ? RootAnimBlueprint : AnimBlueprint; const FAnimBlueprintDebugData& DebugData = AnimBlueprint->GetAnimBlueprintGeneratedClass()->GetAnimBlueprintDebugData(); for (const FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch) { if (const UPoseWatchPoseElement* PoseWatchPoseElement = PoseWatch.PoseWatchPoseElement) { if (PoseWatchPoseElement->GetIsEnabled() && PoseWatchPoseElement->GetIsVisible()) { PoseWatches.Add(PoseWatch); } } } } } } };
5762 Вызывает ForEachAnimInstance(CopyPoseWatches)
```

<a id="sym-1322612"></a>

## USkeletalMeshComponent::UpdatePoseWatches::__anon9401cb820b02

Source/Runtime/Engine/Private/Components/SkeletalMeshComponent.cpp, строка 5731 · function

```
USkeletalMeshComponent::UpdatePoseWatches::__anon9401cb820b02(const UAnimInstance* InAnimInstance)
```

Лямбда AST · строки 5731–5760

```
5730 Захват лямбды — [this]
5732 Если (InAnimInstance && InAnimInstance->IsBeingDebugged())
5734   Если (const UAnimBlueprintGeneratedClass* AnimBPGenClass = Cast<UAnimBlueprintGeneratedClass>(InAnimInstance->GetClass()))
5736     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(AnimBPGenClass->ClassGeneratedBy))
5738       Если (!GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, false))
5740         Завершает вызов без значения
5743       Объявляет — UAnimBlueprint* RootAnimBlueprint = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
5744       Записывает в AnimBlueprint значение RootAnimBlueprint ? RootAnimBlueprint : AnimBlueprint
5746       Объявляет — const FAnimBlueprintDebugData& DebugData = AnimBlueprint->GetAnimBlueprintGeneratedClass()->GetAnimBlueprintDebugData();
5747       Перебор — for (const FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch)
5749         Если (const UPoseWatchPoseElement* PoseWatchPoseElement = PoseWatch.PoseWatchPoseElement)
5751           Если (PoseWatchPoseElement->GetIsEnabled() && PoseWatchPoseElement->GetIsVisible())
5753             Вызывает PoseWatches.Add(PoseWatch)
```

<a id="sym-1322613"></a>

## FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.cpp, строка 10 · function

```
FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData(const USkeletalMeshComponent * SourceComponent)
```

AST · строки 10–27

```
11 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , bUpdateAnimationInEditor(0) , bUpdateClothInEditor(0)
16 Ветка препроцессора — #if WITH_EDITOR
19   Объявляет — const bool bIsBlueprintCreatedComponent = SourceComponent->CreationMethod == EComponentCreationMethod::SimpleConstructionScript || SourceComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript;
21   Если (bIsBlueprintCreatedComponent)
23     Записывает в bUpdateAnimationInEditor значение SourceComponent->GetUpdateAnimationInEditor()
24     Записывает в bUpdateClothInEditor значение SourceComponent->GetUpdateClothInEditor()
```

<a id="sym-1322614"></a>

## FSkeletalMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.cpp, строка 29 · function

```
bool FSkeletalMeshComponentInstanceData::ContainsData() const
```

AST · строки 29–32

```
31 Возвращает bUpdateAnimationInEditor || bUpdateClothInEditor
```

<a id="sym-1322615"></a>

## FSkeletalMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.cpp, строка 34 · function

```
void FSkeletalMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 34–46

```
36 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (USkeletalMeshComponent * SkeletalMesh = Cast<USkeletalMeshComponent>(Component))
41     Вызывает SkeletalMesh->RefreshSkeletalMeshAsset()
42     Вызывает SkeletalMesh->SetUpdateAnimationInEditor(bUpdateAnimationInEditor)
43     Вызывает SkeletalMesh->SetUpdateClothInEditor(bUpdateClothInEditor)
```

<a id="sym-1322616"></a>

## FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.h, строка 16 · prototype

```
FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1322617"></a>

## FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.h, строка 17 · prototype

```
FSkeletalMeshComponentInstanceData::FSkeletalMeshComponentInstanceData(const USkeletalMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322613)

<a id="sym-1322618"></a>

## FSkeletalMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.h, строка 19 · prototype

```
bool FSkeletalMeshComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322614)

<a id="sym-1322619"></a>

## FSkeletalMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/Components/SkeletalMeshComponentInstanceData.h, строка 20 · prototype

```
void FSkeletalMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322615)

<a id="sym-1322620"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkinnedMeshComp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1322621"></a>

## __anonfb259e790102

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 135 · function

```
__anonfb259e790102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1322622"></a>

## USkinnedMeshComponent::ShouldRenderNaniteSkinnedMeshes

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 148 · function

```
bool USkinnedMeshComponent::ShouldRenderNaniteSkinnedMeshes()
```

AST · строки 148–151

```
150 Возвращает NaniteSkinnedMeshesSupported() && GSkinnedMeshRenderNanite != 0
```

<a id="sym-1322623"></a>

## FAnimUpdateRateManager::FShiftBucketParameters::SetFriendlyName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 161 · function

```
void FAnimUpdateRateManager::FShiftBucketParameters::SetFriendlyName(const EUpdateRateShiftBucket & InShiftBucket,const FName & InFriendlyName)
```

AST · строки 161–164

```
163 Записывает в ShiftTagFriendlyNames[(uint8)InShiftBucket] значение InFriendlyName
```

<a id="sym-1322624"></a>

## FAnimUpdateRateManager::FShiftBucketParameters::GetFriendlyName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 166 · function

```
const FName & FAnimUpdateRateManager::FShiftBucketParameters::GetFriendlyName(const EUpdateRateShiftBucket & InShiftBucket)
```

Границы Ctags · строки 166–169

```
168 Возвращает ShiftTagFriendlyNames[(uint8)InShiftBucket]
```

<a id="sym-1322625"></a>

## FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::FAnimUpdateRateParametersTracker

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 192 · function

```
FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::FAnimUpdateRateParametersTracker()
```

AST · строки 192–192

```
192 Инициализирует — : AnimUpdateRateFrameCount(0), AnimUpdateRateShiftTag(0)
192 Пустое тело функции.
```

<a id="sym-1322626"></a>

## FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::GetAnimUpdateRateShiftTag

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 194 · function

```
uint8 FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::GetAnimUpdateRateShiftTag(const EUpdateRateShiftBucket & ShiftBucket)
```

AST · строки 194–203

```
197 Если (AnimUpdateRateShiftTag == 0)
199   Записывает в AnimUpdateRateShiftTag значение ++FShiftBucketParameters::ShiftTagBuckets[(uint8)ShiftBucket]
202 Возвращает AnimUpdateRateShiftTag
```

<a id="sym-1322627"></a>

## FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::IsHumanControlled

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 205 · function

```
bool FAnimUpdateRateManager::FAnimUpdateRateParametersTracker::IsHumanControlled() const
```

AST · строки 205–210

```
207 Объявляет — AActor* Owner = RegisteredComponents[0]->GetOwner();
208 Объявляет — APlayerController* Controller = Owner ? Owner->GetInstigatorController<APlayerController>() : nullptr;
209 Возвращает Controller != nullptr
```

<a id="sym-1322628"></a>

## FAnimUpdateRateManager::GetMapIndexForComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 215 · function

```
UObject * FAnimUpdateRateManager::GetMapIndexForComponent(USkinnedMeshComponent * SkinnedComponent)
```

AST · строки 215–223

```
217 Объявляет — UObject* TrackerIndex = SkinnedComponent->GetOwner();
218 Если (TrackerIndex == nullptr)
220   Записывает в TrackerIndex значение SkinnedComponent
222 Возвращает TrackerIndex
```

<a id="sym-1322629"></a>

## FAnimUpdateRateManager::GetUpdateRateParameters

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 225 · function

```
FAnimUpdateRateParameters * FAnimUpdateRateManager::GetUpdateRateParameters(USkinnedMeshComponent * SkinnedComponent)
```

AST · строки 225–250

```
227 Если (!SkinnedComponent)
229   Возвращает nullptr
231 Объявляет — UObject* TrackerIndex = GetMapIndexForComponent(SkinnedComponent);
233 Объявляет — FAnimUpdateRateParametersTracker** ExistingTrackerPtr = ActorToUpdateRateParams.Find(TrackerIndex);
234 Если (!ExistingTrackerPtr)
236   Записывает в ExistingTrackerPtr значение &ActorToUpdateRateParams.Add(TrackerIndex)
237   Записывает в (*ExistingTrackerPtr) значение new FAnimUpdateRateParametersTracker()
240 Вызывает check(ExistingTrackerPtr)
241 Объявляет — FAnimUpdateRateParametersTracker* ExistingTracker = *ExistingTrackerPtr;
242 Вызывает check(ExistingTracker)
243 Вызывает checkSlow(!ExistingTracker->RegisteredComponents.Contains(SkinnedComponent))
245 Вызывает ExistingTracker->RegisteredComponents.Add(SkinnedComponent)
246 Объявляет — FAnimUpdateRateParameters* UpdateRateParams = &ExistingTracker->UpdateRateParameters;
247 Вызывает SkinnedComponent->OnAnimUpdateRateParamsCreated.ExecuteIfBound(UpdateRateParams)
249 Возвращает UpdateRateParams
```

<a id="sym-1322630"></a>

## FAnimUpdateRateManager::CleanupUpdateRateParametersRef

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 252 · function

```
void FAnimUpdateRateManager::CleanupUpdateRateParametersRef(USkinnedMeshComponent * SkinnedComponent)
```

AST · строки 252–266

```
254 Объявляет — const UObject* TrackerIndex = GetMapIndexForComponent(SkinnedComponent);
255 Объявляет — FAnimUpdateRateParametersTracker** TrackerPtr = ActorToUpdateRateParams.Find(TrackerIndex);
256 Если (TrackerPtr)
258   Объявляет — FAnimUpdateRateParametersTracker* Tracker = *TrackerPtr;
259   Вызывает Tracker->RegisteredComponents.Remove(SkinnedComponent)
260   Если (Tracker->RegisteredComponents.Num() == 0)
262     Вызывает ActorToUpdateRateParams.Remove(TrackerIndex)
263     Операция — delete Tracker
```

<a id="sym-1322631"></a>

## FAnimUpdateRateManager::AnimUpdateRateSetParams

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 283 · function

```
void FAnimUpdateRateManager::AnimUpdateRateSetParams(FAnimUpdateRateParametersTracker * Tracker,float DeltaTime,bool bRecentlyRendered,float MaxDistanceFactor,int32 MinLod,bool bNeedsValidRootMotion,bool bUsingRootMotionFromEverything)
```

AST · строки 283–370

```
288 Объявляет — const bool bHumanControlled = Tracker->IsHumanControlled();
290 Объявляет — bool bNeedsEveryFrame = bNeedsValidRootMotion && !bUsingRootMotionFromEverything;
293 Если (!bRecentlyRendered)
295   Объявляет — const int32 NewUpdateRate = ((bHumanControlled || bNeedsEveryFrame) ? 1 : Tracker->UpdateRateParameters.BaseNonRenderedUpdateRate);
296   Объявляет — const int32 NewEvaluationRate = Tracker->UpdateRateParameters.BaseNonRenderedUpdateRate;
297   Вызывает Tracker->UpdateRateParameters.SetTrailMode(DeltaTime, Tracker->GetAnimUpdateRateShiftTag(Tracker->UpdateRateParameters.ShiftBucket), NewUpdateRate, NewEvaluationRate, false)
300 Иначе
300   Если (bHumanControlled || bNeedsEveryFrame)
302     Вызывает Tracker->UpdateRateParameters.SetTrailMode(DeltaTime, Tracker->GetAnimUpdateRateShiftTag(Tracker->UpdateRateParameters.ShiftBucket), 1, 1, false)
304   Иначе
306     Объявляет — int32 DesiredEvaluationRate = 1;
308     Если (!Tracker->UpdateRateParameters.bShouldUseLodMap)
310       Записывает в DesiredEvaluationRate значение Tracker->UpdateRateParameters.BaseVisibleDistanceFactorThesholds.Num() + 1
311       Цикл — for(int32 Index = 0; Index < Tracker->UpdateRateParameters.BaseVisibleDistanceFactorThesholds.Num(); Index++)
313         Объявляет — const float& DistanceFactorThreadhold = Tracker->UpdateRateParameters.BaseVisibleDistanceFactorThesholds[Index];
314         Если (MaxDistanceFactor > DistanceFactorThreadhold)
316           Записывает в DesiredEvaluationRate значение Index + 1
317           Выходит из ближайшего цикла или switch — break;
321     Иначе
325       Если (int32* FrameSkip = Tracker->UpdateRateParameters.LODToFrameSkipMap.Find(MinLod))
328         Записывает в DesiredEvaluationRate значение (*FrameSkip) + 1
335       Иначе
335         Если (Tracker->UpdateRateParameters.LODToFrameSkipMap.Num() > 0)
337           Объявляет — TMap<int32, int32>& LODToFrameSkipMap = Tracker->UpdateRateParameters.LODToFrameSkipMap;
338           Цикл — for (auto Iter = LODToFrameSkipMap.CreateConstIterator(); Iter; ++Iter)
340             Если (Iter.Key() < MinLod)
342               Записывает в DesiredEvaluationRate значение FMath::Max(Iter.Value(), DesiredEvaluationRate)
347           Вызывает LODToFrameSkipMap.Add(MinLod, DesiredEvaluationRate)
350           Операция — DesiredEvaluationRate++
354     Объявляет — int32 ForceAnimRate = CVarForceAnimRate.GetValueOnGameThread();
355     Если (ForceAnimRate)
357       Записывает в DesiredEvaluationRate значение ForceAnimRate
360     Если (bUsingRootMotionFromEverything && DesiredEvaluationRate > 1)
363       Вызывает Tracker->UpdateRateParameters.SetLookAheadMode(DeltaTime, Tracker->GetAnimUpdateRateShiftTag(Tracker->UpdateRateParameters.ShiftBucket), TargetFrameTimeForUpdateRate*DesiredEvaluationRate)
365     Иначе
367       Вызывает Tracker->UpdateRateParameters.SetTrailMode(DeltaTime, Tracker->GetAnimUpdateRateShiftTag(Tracker->UpdateRateParameters.ShiftBucket), DesiredEvaluationRate, DesiredEvaluationRate, true)
```

<a id="sym-1322632"></a>

## FAnimUpdateRateManager::AnimUpdateRateTick

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 372 · function

```
void FAnimUpdateRateManager::AnimUpdateRateTick(FAnimUpdateRateParametersTracker * Tracker,float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 372–398

```
375 Объявляет — bool bRecentlyRendered = false;
376 Объявляет — bool bPlayingNetworkedRootMotionMontage = false;
377 Объявляет — bool bUsingRootMotionFromEverything = true;
378 Объявляет — float MaxDistanceFactor = 0.f;
379 Объявляет — int32 MinLod = MAX_int32;
381 Объявляет — const TArray<USkinnedMeshComponent*>& SkinnedComponents = Tracker->RegisteredComponents;
382 Перебор — for (USkinnedMeshComponent* Component : SkinnedComponents)
384   Если (Component->IsVisible())
386     Обновляет bRecentlyRendered операцией |= с Component->bRecentlyRendered
387     Записывает в MaxDistanceFactor значение FMath::Max(MaxDistanceFactor, Component->MaxDistanceFactor)
388     Обновляет bPlayingNetworkedRootMotionMontage операцией |= с Component->IsPlayingNetworkedRootMotionMontage()
389     Обновляет bUsingRootMotionFromEverything операцией &= с Component->IsPlayingRootMotionFromEverything()
390     Записывает в MinLod значение FMath::Min(MinLod, Tracker->UpdateRateParameters.bShouldUseMinLod ? Component->MinLodModel : Component->GetPredictedLODLevel())
394 Обновляет bNeedsValidRootMotion операцией &= с bPlayingNetworkedRootMotionMontage
397 Вызывает AnimUpdateRateSetParams(Tracker, DeltaTime, bRecentlyRendered, MaxDistanceFactor, MinLod, bNeedsValidRootMotion, bUsingRootMotionFromEverything)
```

<a id="sym-1322633"></a>

## FAnimUpdateRateManager::B

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 400 · function

```
const TCHAR * FAnimUpdateRateManager::B(bool b)
```

AST · строки 400–403

```
402 Возвращает b ? TEXT("true") : TEXT("false")
```

<a id="sym-1322634"></a>

## FAnimUpdateRateManager::TickUpdateRateParameters

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 405 · function

```
void FAnimUpdateRateManager::TickUpdateRateParameters(USkinnedMeshComponent * SkinnedComponent,float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 405–418

```
408 Объявляет — const uint32 CurrentFrame32 = uint32(GFrameCounter % MAX_uint32);
410 Объявляет — UObject* TrackerIndex = GetMapIndexForComponent(SkinnedComponent);
411 Объявляет — FAnimUpdateRateParametersTracker* Tracker = ActorToUpdateRateParams.FindChecked(TrackerIndex);
413 Если (CurrentFrame32 != Tracker->AnimUpdateRateFrameCount)
415   Записывает в Tracker->AnimUpdateRateFrameCount значение CurrentFrame32
416   Вызывает AnimUpdateRateTick(Tracker, DeltaTime, bNeedsValidRootMotion)
```

<a id="sym-1322635"></a>

## FExternalMorphSetWeights::UpdateNumActiveMorphTargets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 423 · function

```
void FExternalMorphSetWeights::UpdateNumActiveMorphTargets()
```

AST · строки 423–433

```
425 Записывает в NumActiveMorphTargets значение 0
426 Цикл — for (int32 Index = 0; Index < Weights.Num(); ++Index)
428   Если (FMath::Abs<float>(Weights[Index]) >= ActiveWeightThreshold)
430     Операция — NumActiveMorphTargets++
```

<a id="sym-1322636"></a>

## FExternalMorphSetWeights::ZeroWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 435 · function

```
void FExternalMorphSetWeights::ZeroWeights(bool bZeroNumActiveMorphTargets)
```

AST · строки 435–447

```
437 Объявляет — const int32 NumWeights = Weights.Num();
438 Цикл — for (int32 Index = 0; Index < NumWeights; ++Index)
440   Записывает в Weights[Index] значение 0.0f
443 Если (bZeroNumActiveMorphTargets)
445   Записывает в NumActiveMorphTargets значение 0
```

<a id="sym-1322637"></a>

## FExternalMorphWeightData::UpdateNumActiveMorphTargets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 451 · function

```
void FExternalMorphWeightData::UpdateNumActiveMorphTargets()
```

AST · строки 451–459

```
453 Записывает в NumActiveMorphTargets значение 0
454 Перебор — for (auto& MapItem : MorphSets)
456   Вызывает MapItem.Value.UpdateNumActiveMorphTargets()
457   Обновляет NumActiveMorphTargets операцией += с MapItem.Value.NumActiveMorphTargets
```

<a id="sym-1322638"></a>

## USkinnedMeshComponent::USkinnedMeshComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 463 · function

```
USkinnedMeshComponent::USkinnedMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 463–536

```
464 Инициализирует — : Super(ObjectInitializer) , MeshObjectFactory(nullptr) , MeshObjectFactoryUserData(nullptr) , PreviousMeshObject(nullptr) , AnimUpdateRateParams(nullptr)
470 Записывает в bAutoActivate значение true
471 Записывает в PrimaryComponentTick.bCanEverTick значение true
472 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
474 Записывает в VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
476 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
478 Записывает в StreamingDistanceMultiplier значение 1.0f
479 Записывает в bCanHighlightSelectedSections значение false
480 Записывает в CanCharacterStepUpOn значение ECB_Owner
481 Ветка препроцессора — #if WITH_EDITORONLY_DATA
482   Записывает в SectionIndexPreview значение -1
483   Записывает в MaterialIndexPreview значение -1
485   Записывает в SelectedEditorSection значение INDEX_NONE
486   Записывает в SelectedEditorMaterial значение INDEX_NONE
488 Записывает в bPerBoneMotionBlur значение true
489 Записывает в bCastCapsuleDirectShadow значение false
490 Записывает в bCastCapsuleIndirectShadow значение false
491 Записывает в CapsuleIndirectShadowMinVisibility значение .1f
493 Записывает в bEvaluateWorldPositionOffset значение true
494 Записывает в bDisallowNanite значение false
495 Записывает в bForceDisableNanite значение false
497 Записывает в bDoubleBufferedComponentSpaceTransforms значение true
498 Записывает в LastStreamerUpdateBoundsRadius значение -1.0
499 Записывает в CurrentEditableComponentTransforms значение 0
500 Записывает в CurrentReadComponentTransforms значение 1
501 Записывает в bNeedToFlipSpaceBaseBuffers значение false
502 Записывает в bValidMeshPoseTransformsUpToDate значение false
503 Записывает в bBoneVisibilityDirty значение false
505 Записывает в bCanEverAffectNavigation значение false
506 Записывает в LeaderBoneMapCacheCount значение 0
507 Записывает в bSyncAttachParentLOD значение true
508 Записывает в bIgnoreLeaderPoseComponentLOD значение false
510 Записывает в PreviousBoneTransformRevisionNumber значение 0
511 Записывает в CurrentBoneTransformRevisionNumber значение 0
512 Записывает в CurrentBoneTransformFrame значение 0
514 Записывает в ExternalInterpolationAlpha значение 0.0f
515 Записывает в ExternalDeltaTime значение 0.0f
516 Записывает в ExternalTickRate значение 1
517 Записывает в bExternalInterpolate значение false
518 Записывает в bExternalUpdate значение false
519 Записывает в bExternalEvaluationRateLimited значение false
520 Записывает в bExternalTickRateControlled значение false
522 Записывает в MaxFirstLODIdxInAttachmentTree значение 0
523 Записывает в bMipLevelCallbackRegistered значение false
525 Записывает в bFollowerShouldTickPose значение false
527 Записывает в bHasSocketAttachments значение false
529 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
530   Записывает в bDrawDebugSkeleton значение false
533 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PredictedLODLevel = 0;
535 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322639"></a>

## USkinnedMeshComponent::USkinnedMeshComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 538 · function

```
USkinnedMeshComponent::USkinnedMeshComponent(FVTableHelper & Helper)
```

AST · строки 538–538

```
538 Инициализирует — : Super(Helper)
538 Пустое тело функции.
```

<a id="sym-1322640"></a>

## USkinnedMeshComponent::~USkinnedMeshComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 539 · prototype

```
USkinnedMeshComponent::~USkinnedMeshComponent()
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1322641"></a>

## USkinnedMeshComponent::UpdateMorphMaterialUsageOnProxy

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 541 · function

```
void USkinnedMeshComponent::UpdateMorphMaterialUsageOnProxy()
```

AST · строки 541–593

```
543 Если (!SceneProxy)
545   Завершает вызов без значения
547 Объявляет — TArray<UMaterialInterface*> MaterialUsingMorphTarget;
550 Если (!ActiveMorphTargets.IsEmpty())
552   Объявляет — TSet<int32> UsedMaterialIndices;
554   Объявляет — const TIndirectArray<FSkeletalMeshLODRenderData>& LODRenderData = GetSkinnedAsset()->GetResourceForRendering()->LODRenderData;
555   Перебор — for (const TTuple<const UMorphTarget*, int32> ActiveMorphTargetInfo: ActiveMorphTargets)
557     Объявляет — const UMorphTarget* MorphTarget = ActiveMorphTargetInfo.Key;
558     Если (!MorphTarget)
560       Переходит к следующей итерации — continue;
563     Объявляет — const TArray<FMorphTargetLODModel>& MorphLODModels = MorphTarget->GetMorphLODModels();
564     Цикл — for (int32 LODIndex = 0; LODIndex < FMath::Min(LODRenderData.Num(), MorphLODModels.Num()); LODIndex++)
566       Объявляет — const FSkeletalMeshLODRenderData& RenderData = LODRenderData[LODIndex];
568       Перебор — for(const int32 MorphSectionIndex: MorphLODModels[LODIndex].SectionIndices)
570         Если (RenderData.RenderSections.IsValidIndex(MorphSectionIndex))
572           Вызывает UsedMaterialIndices.Add(RenderData.RenderSections[MorphSectionIndex].MaterialIndex)
577   Перебор — for (const int32 MaterialIndex: UsedMaterialIndices)
579     Вызывает MaterialUsingMorphTarget.Add(GetMaterial(MaterialIndex))
584 Если (SceneProxy->IsNaniteMesh())
589 Иначе
591   Вызывает static_cast<FSkeletalMeshSceneProxy*>(SceneProxy)->UpdateMorphMaterialUsage_GameThread(MaterialUsingMorphTarget)
```

<a id="sym-1322642"></a>

## USkinnedMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 596 · function

```
void USkinnedMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 596–605

```
598 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
601 Если (MeshObject)
603   Вызывает MeshObject->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1322643"></a>

## USkinnedMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 607 · function

```
FPrimitiveSceneProxy * USkinnedMeshComponent::CreateSceneProxy()
```

AST · строки 607–642

```
609 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
610 Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = GetWorld()->GetFeatureLevel();
611 Объявляет — FPrimitiveSceneProxy* Result = nullptr;
612 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
614 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
616   Вызывает UE_LOGF(LogSkinnedMeshComp, Verbose, "Skipping CreateSceneProxy for USkinnedMeshComponent %ls (USkinnedMeshComponent PSOs are still compiling)", *GetFullName())
617   Возвращает nullptr
621 Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(GetPredictedLODLevel()) && !bHideSkin && MeshObject)
626   Если (MeshObject->IsNaniteMesh() && ShouldNaniteSkin())
628     Вызывает check(MeshObject->GetNaniteMaterials())
629     Записывает в Result значение ::new Nanite::FSkinnedSceneProxy(*MeshObject->GetNaniteMaterials(), this, SkelMeshRenderData)
631   Иначе
633     Записывает в Result значение ::new FSkeletalMeshSceneProxy(this, SkelMeshRenderData)
637 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
638   Вызывает SendRenderDebugPhysics(Result)
641 Возвращает Result
```

<a id="sym-1322644"></a>

## USkinnedMeshComponent::AllowDuplicateTransformUpdates

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 644 · function

```
void USkinnedMeshComponent::AllowDuplicateTransformUpdates(bool bAllow)
```

AST с фрагментами · строки 644–652

```
646 Если (SceneProxy)
648   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneProxy->SetCanSkipRedundantTransformUpdates(!bAllow);
650   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322645"></a>

## USkinnedMeshComponent::Serialize

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 656 · function

```
void USkinnedMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 656–683

```
658 Вызывает NotifyIfSkinnedAssetChanged()
660 Вызывает Super::Serialize(Ar)
662 Если (Ar.IsCountingMemory())
665   Вызывает ComponentSpaceTransformsArray[0].CountBytes(Ar)
666   Вызывает ComponentSpaceTransformsArray[1].CountBytes(Ar)
667   Вызывает LeaderBoneMap.CountBytes(Ar)
670 Вызывает NotifyIfSkinnedAssetChanged()
672 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
673   Если (Ar.IsMigratingRemoteObjects())
677     Операция — Ar << ComponentSpaceTransformsArray[0]
678     Операция — Ar << ComponentSpaceTransformsArray[1]
```

<a id="sym-1322646"></a>

## USkinnedMeshComponent::PostLoad

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 685 · function

```
void USkinnedMeshComponent::PostLoad()
```

AST · строки 685–705

```
687 Вызывает Super::PostLoad()
689 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
694 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NotifyIfSkinnedAssetChanged();
698 Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AddSetMeshDeformerFlag)
701   Записывает в bSetMeshDeformer значение MeshDeformer != nullptr
704 Вызывает PrecachePSOs()
```

<a id="sym-1322647"></a>

## USkinnedMeshComponent::PostApplyToComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 707 · function

```
void USkinnedMeshComponent::PostApplyToComponent()
```

AST · строки 707–712

```
709 Вызывает NotifyIfSkinnedAssetChanged()
711 Вызывает Super::PostApplyToComponent()
```

<a id="sym-1322648"></a>

## USkinnedMeshComponent::PostReinitProperties

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 714 · function

```
void USkinnedMeshComponent::PostReinitProperties()
```

AST · строки 714–719

```
716 Вызывает NotifyIfSkinnedAssetChanged()
718 Вызывает Super::PostReinitProperties()
```

<a id="sym-1322649"></a>

## USkinnedMeshComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 721 · function

```
void USkinnedMeshComponent::PostInitProperties()
```

AST · строки 721–726

```
723 Вызывает NotifyIfSkinnedAssetChanged()
725 Вызывает Super::PostInitProperties()
```

<a id="sym-1322650"></a>

## USkinnedMeshComponent::PostMigrate

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 729 · function

```
void USkinnedMeshComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

AST · строки 729–747

```
731 Вызывает Super::PostMigrate(MigrationContext)
733 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Send)
736   Если (AnimUpdateRateParams)
738     Вызывает FAnimUpdateRateManager::CleanupUpdateRateParametersRef(this)
739     Записывает в AnimUpdateRateParams значение nullptr
742 Иначе
742   Если (ensure(MigrationContext.MigrationSide == EObjectMigrationSide::Receive))
745     Записывает в AnimUpdateRateParams значение FAnimUpdateRateManager::GetUpdateRateParameters(this)
```

<a id="sym-1322651"></a>

## USkinnedMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 750 · function

```
void USkinnedMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 750–847

```
752 Если (GetSkinnedAsset() == nullptr || GetSkinnedAsset()->GetResourceForRendering() == nullptr)
755   Завершает вызов без значения
758 Объявляет — FSkeletalMeshRenderData* RenderData = GetSkinnedAsset()->GetResourceForRendering();
762 Если (!RenderData->IsLODDataReady())
764   Завершает вызов без значения
769 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetWorld() ? GetWorld()->GetFeatureLevel() : GMaxRHIFeatureLevel;
770 Объявляет — int32 MinLODIndex = ComputeMinLOD();
771 Объявляет — bool bCPUSkin = bRenderStatic || ShouldCPUSkin();
773 Объявляет — FPSOPrecacheVertexFactoryDataPerMaterialIndexList VFsPerMaterials;
774 Вызывает GetSkinnedAsset()->GetVertexFactoryTypesPerMaterialIndex(VFsPerMaterials, this, MinLODIndex, bCPUSkin, FeatureLevel)
775 Объявляет — bool bAnySectionCastsShadows = RenderData->AnyRenderSectionCastsShadows(MinLODIndex);
777 Объявляет — FPSOPrecacheParams PrecachePSOParams = BasePrecachePSOParams;
778 Записывает в PrecachePSOParams.bCastShadow значение PrecachePSOParams.bCastShadow && bAnySectionCastsShadows
779 Записывает в PrecachePSOParams.bSkinnedMesh значение true
780 Записывает в PrecachePSOParams.bRequireRTDynamicGeometryUpdate значение PrecachePSOParams.bAnyMaterialHasWorldPositionOffset
785 Объявляет — bool bHasValidNaniteMaterials = false;
786 Если (ShouldNaniteSkin() && !ShouldCPUSkin())
788   Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
789   Вызывает AuditMaterials(this, NaniteMaterials, true /* Set material usage flags */)
790   Объявляет — const bool bIsMaskingAllowed = Nanite::IsMaskingAllowed(GetWorld(), false /* force Nanite for masked */);
791   Записывает в bHasValidNaniteMaterials значение NaniteMaterials.IsValid(bIsMaskingAllowed)
794 Перебор — for (FPSOPrecacheVertexFactoryDataPerMaterialIndex& VFsPerMaterial : VFsPerMaterials)
796   Объявляет — UMaterialInterface* MaterialInterface = GetMaterial(VFsPerMaterial.MaterialIndex);
797   Если (MaterialInterface == nullptr)
799     Записывает в MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
802   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
803   Записывает в ComponentParams.MaterialInterface значение MaterialInterface
804   Записывает в ComponentParams.VertexFactoryDataList значение VFsPerMaterial.VertexFactoryDataList
805   Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
807   Если (bHasValidNaniteMaterials)
809     Вызывает ComponentParams.VertexFactoryDataList.Add(&FNaniteVertexFactory::StaticType)
813 Объявляет — TArray<UMaterialInterface*> AllOverlayMaterials;
814 Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetAndComponentMaterialSlotsOverlayMaterial;
815 Вызывает GetMaterialSlotsOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial)
816 Объявляет — bool bHaveNullEntry = true;
817 Вызывает FMaterialOverlayHelper::AppendAllOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial, AllOverlayMaterials, bHaveNullEntry)
820 Если (GetOverlayMaterial())
822   Вызывает AllOverlayMaterials.AddUnique(GetOverlayMaterial())
825 Если (AllOverlayMaterials.Num() > 0 && VFsPerMaterials.Num() != 0)
827   Перебор — for(UMaterialInterface* OverlayMaterialInterface : AllOverlayMaterials)
829     Если (!OverlayMaterialInterface)
831       Переходит к следующей итерации — continue;
834     Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
836     Записывает в ComponentParams.MaterialInterface значение OverlayMaterialInterface
837     Записывает в ComponentParams.VertexFactoryDataList значение VFsPerMaterials[0].VertexFactoryDataList
838     Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
839     Записывает в ComponentParams.PSOPrecacheParams.bCastShadow значение false
841     Если (bHasValidNaniteMaterials)
843       Вызывает ComponentParams.VertexFactoryDataList.Add(&FNaniteVertexFactory::StaticType)
```

<a id="sym-1322652"></a>

## USkinnedMeshComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 849 · function

```
void USkinnedMeshComponent::InitializeComponent()
```

AST · строки 849–854

```
851 Вызывает NotifyIfSkinnedAssetChanged()
853 Вызывает Super::InitializeComponent()
```

<a id="sym-1322653"></a>

## USkinnedMeshComponent::InitializeBeforeRegister

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 856 · function

```
void USkinnedMeshComponent::InitializeBeforeRegister()
```

AST · строки 856–877

```
858 Вызывает NotifyIfSkinnedAssetChanged()
866 Записывает в AnimUpdateRateParams значение FAnimUpdateRateManager::GetUpdateRateParameters(this)
868 Если (LeaderPoseComponent.IsValid())
871   Вызывает SetLeaderPoseComponent(LeaderPoseComponent.Get(), true)
873 Иначе
875   Вызывает AllocateTransformData()
```

<a id="sym-1322654"></a>

## USkinnedMeshComponent::InitializeOnRegister

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 879 · function

```
void USkinnedMeshComponent::InitializeOnRegister()
```

AST · строки 879–912

```
881 Если (FSceneInterface* Scene = GetScene())
883   Записывает в CachedSceneFeatureLevel значение Scene->GetFeatureLevel()
885 Иначе
887   Записывает в CachedSceneFeatureLevel значение ERHIFeatureLevel::Num
890 Записывает в ForceStreamedLodModel значение GetForcedLOD()
892 Ветка препроцессора — #if WITH_EDITOR
895   Объявляет — const int32 OldForcedLOD = GetForcedLOD();
896   Если (GIsEditor)
898     Вызывает SetForcedLOD(1)
902 Вызывает UpdateLODStatus()
904 Ветка препроцессора — #if WITH_EDITOR
905   Если (GIsEditor)
907     Вызывает SetForcedLOD(OldForcedLOD)
911 Вызывает InvalidateCachedBounds()
```

<a id="sym-1322655"></a>

## USkinnedMeshComponent::OnPreRegister

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 914 · function

```
void USkinnedMeshComponent::OnPreRegister()
```

AST · строки 914–925

```
917 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkinnedMeshComponent::OnPreRegister)
920 Вызывает InitializeBeforeRegister()
922 Вызывает Super::OnPreRegister()
924 Вызывает InitializeOnRegister()
```

<a id="sym-1322656"></a>

## USkinnedMeshComponent::OnRegister

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 927 · function

```
void USkinnedMeshComponent::OnRegister()
```

AST · строки 927–949

```
929 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
931 Объявляет — const bool bHasBeenPreRegistered = IsPreRegistered();
932 Если (!bHasBeenPreRegistered)
934   Вызывает InitializeBeforeRegister()
937 Вызывает Super::OnRegister()
939 Если (!bHasBeenPreRegistered)
941   Вызывает InitializeOnRegister()
944 Вызывает CreateMeshDeformerInstances(GetActiveMeshDeformers())
946 Вызывает RefreshExternalMorphTargetWeights()
948 Вызывает PrecachePSOs()
```

<a id="sym-1322657"></a>

## USkinnedMeshComponent::OnUnregister

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 951 · function

```
void USkinnedMeshComponent::OnUnregister()
```

AST · строки 951–963

```
953 Вызывает DeallocateTransformData()
954 Вызывает Super::OnUnregister()
956 Если (AnimUpdateRateParams)
958   Вызывает FAnimUpdateRateManager::CleanupUpdateRateParametersRef(this)
959   Записывает в AnimUpdateRateParams значение nullptr
962 Вызывает CreateMeshDeformerInstances(FMeshDeformerSet())
```

<a id="sym-1322658"></a>

## USkinnedMeshComponent::BeginPlay

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 965 · function

```
void USkinnedMeshComponent::BeginPlay()
```

AST · строки 965–971

```
967 Вызывает Super::BeginPlay()
970 Вызывает CreateMeshDeformerInstances(GetActiveMeshDeformers())
```

<a id="sym-1322659"></a>

## USkinnedMeshComponent::GetExternalMorphWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 973 · function

```
const FExternalMorphWeightData & USkinnedMeshComponent::GetExternalMorphWeights(int32 LOD) const
```

Возвращает результат индексирования ExternalMorphWeightData значением LOD. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalMorphWeightData.

Границы Ctags · строки 973–976

```
975 Возвращает ExternalMorphWeightData[LOD]
```

<a id="sym-1322660"></a>

## USkinnedMeshComponent::GetExternalMorphWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 978 · function

```
FExternalMorphWeightData & USkinnedMeshComponent::GetExternalMorphWeights(int32 LOD)
```

Возвращает результат индексирования ExternalMorphWeightData значением LOD. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalMorphWeightData.

Границы Ctags · строки 978–981

```
980 Возвращает ExternalMorphWeightData[LOD]
```

<a id="sym-1322661"></a>

## USkinnedMeshComponent::IsValidExternalMorphSetLODIndex

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 983 · function

```
bool USkinnedMeshComponent::IsValidExternalMorphSetLODIndex(int32 LOD) const
```

AST · строки 983–986

```
985 Возвращает ExternalMorphWeightData.IsValidIndex(LOD) && ExternalMorphSets.IsValidIndex(LOD)
```

<a id="sym-1322662"></a>

## USkinnedMeshComponent::AddExternalMorphSet

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 988 · function

```
void USkinnedMeshComponent::AddExternalMorphSet(int32 LOD,int32 ID,TSharedPtr<FExternalMorphSet> MorphSet)
```

AST · строки 988–1000

```
990 Объявляет — const int32 NumLODs = GetNumLODs();
991 Если (NumLODs != ExternalMorphSets.Num())
993   Вызывает ResizeExternalMorphTargetSets()
996 Если (ExternalMorphSets.IsValidIndex(LOD))
998   Вызывает ExternalMorphSets[LOD].Add(ID, MorphSet)
```

<a id="sym-1322663"></a>

## USkinnedMeshComponent::RemoveExternalMorphSet

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1002 · function

```
void USkinnedMeshComponent::RemoveExternalMorphSet(int32 LOD,int32 ID)
```

AST · строки 1002–1019

```
1004 Объявляет — const int32 NumLODs = GetNumLODs();
1005 Если (NumLODs != ExternalMorphSets.Num())
1007   Вызывает ResizeExternalMorphTargetSets()
1010 Если (ExternalMorphSets.IsValidIndex(LOD))
1012   Вызывает ExternalMorphSets[LOD].Remove(ID)
1015 Если (ExternalMorphWeightData.IsValidIndex(LOD))
1017   Вызывает ExternalMorphWeightData[LOD].MorphSets.Remove(ID)
```

<a id="sym-1322664"></a>

## USkinnedMeshComponent::HasExternalMorphSet

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1021 · function

```
bool USkinnedMeshComponent::HasExternalMorphSet(int32 LOD,int32 ID) const
```

AST · строки 1021–1029

```
1023 Если (ExternalMorphSets.IsValidIndex(LOD))
1025   Возвращает (ExternalMorphSets[LOD].Find(ID) != nullptr)
1028 Возвращает false
```

<a id="sym-1322665"></a>

## USkinnedMeshComponent::ClearExternalMorphSets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1031 · function

```
void USkinnedMeshComponent::ClearExternalMorphSets(int32 LOD)
```

AST · строки 1031–1049

```
1033 Объявляет — const int32 NumLODs = GetNumLODs();
1034 Если (NumLODs != ExternalMorphSets.Num())
1036   Вызывает ResizeExternalMorphTargetSets()
1039 Если (ExternalMorphSets.IsValidIndex(LOD))
1042   Если (ExternalMorphWeightData.IsValidIndex(LOD))
1044     Вызывает ExternalMorphWeightData[LOD].MorphSets.Empty()
1047   Вызывает ExternalMorphSets[LOD].Empty()
```

<a id="sym-1322666"></a>

## USkinnedMeshComponent::ResizeExternalMorphTargetSets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1051 · function

```
void USkinnedMeshComponent::ResizeExternalMorphTargetSets()
```

AST · строки 1051–1073

```
1053 Объявляет — const int32 NewNumLODs = GetNumLODs();
1054 Если (ExternalMorphSets.Num() == NewNumLODs)
1056   Завершает вызов без значения
1059 Если (NewNumLODs > ExternalMorphSets.Num())
1061   Объявляет — const int32 NumLODsToAdd = NewNumLODs - ExternalMorphSets.Num();
1062   Вызывает ExternalMorphSets.AddDefaulted(NumLODsToAdd)
1064 Иначе
1066   Вызывает check(NewNumLODs < ExternalMorphSets.Num())
1067   Объявляет — const int32 NumLODsToRemove = ExternalMorphSets.Num() - NewNumLODs;
1068   Цикл — for (int32 Index = 0; Index < NumLODsToRemove; ++Index)
1070     Вызывает ExternalMorphSets.Pop(EAllowShrinking::No)
```

<a id="sym-1322667"></a>

## USkinnedMeshComponent::RefreshExternalMorphTargetWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1075 · function

```
void USkinnedMeshComponent::RefreshExternalMorphTargetWeights(bool bZeroOldWeights)
```

AST · строки 1075–1131

```
1078 Если (GetSkinnedAsset() == nullptr)
1080   Вызывает ExternalMorphWeightData.Empty()
1081   Вызывает ExternalMorphWeightData.AddDefaulted(GetNumLODs())
1082   Завершает вызов без значения
1085 Объявляет — const int32 NumLODs = GetNumLODs();
1086 Если (NumLODs != ExternalMorphSets.Num())
1088   Вызывает ResizeExternalMorphTargetSets()
1090 Вызывает check(ExternalMorphSets.Num() == NumLODs)
1092 Если (ExternalMorphWeightData.Num() != NumLODs)
1094   Вызывает ExternalMorphWeightData.SetNum(NumLODs)
1099 Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
1101   Объявляет — FExternalMorphWeightData& ExternalWeights = GetExternalMorphWeights(LOD);
1103   Объявляет — auto& MorphSets = ExternalMorphSets[LOD];
1104   Перебор — for (const auto& Item : MorphSets)
1106     Вызывает check(Item.Value.IsValid())
1107     Объявляет — const int32 MorphSetID = Item.Key;
1108     Объявляет — const FMorphTargetVertexInfoBuffers& MorphBuffer = Item.Value->MorphBuffers;
1110     Объявляет — FExternalMorphSetWeights* MorphSetWeights = ExternalWeights.MorphSets.Find(MorphSetID);
1111     Если (MorphSetWeights == nullptr)
1113       Записывает в MorphSetWeights значение &ExternalWeights.MorphSets.Add(MorphSetID)
1115     Вызывает check(MorphSetWeights != nullptr)
1117     Записывает в MorphSetWeights->Name значение Item.Value->Name
1118     Если (bZeroOldWeights)
1120       Вызывает MorphSetWeights->Weights.Reset()
1121       Вызывает MorphSetWeights->Weights.AddZeroed(MorphBuffer.GetNumMorphs())
1123     Иначе
1125       Вызывает MorphSetWeights->Weights.SetNumZeroed(MorphBuffer.GetNumMorphs())
1129   Вызывает ExternalWeights.UpdateNumActiveMorphTargets()
```

<a id="sym-1322668"></a>

## USkinnedMeshComponent::UpdateBoneTransformRevisionNumber

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1133 · function

```
void USkinnedMeshComponent::UpdateBoneTransformRevisionNumber()
```

AST · строки 1133–1152

```
1135 Если (CurrentBoneTransformFrame != GFrameCounter)
1138   Записывает в PreviousBoneTransformRevisionNumber значение CurrentBoneTransformRevisionNumber
1139   Записывает в CurrentBoneTransformFrame значение GFrameCounter
1142 Если (BoneTransformUpdateMethodQueue.Last() == EBoneTransformUpdateMethod::ClearMotionVector)
1146   Записывает в CurrentBoneTransformRevisionNumber значение PreviousBoneTransformRevisionNumber + 2
1148 Иначе
1150   Записывает в CurrentBoneTransformRevisionNumber значение PreviousBoneTransformRevisionNumber + 1
```

<a id="sym-1322669"></a>

## USkinnedMeshComponent::GetPreviousBoneTransformUpdateMode

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1154 · function

```
EPreviousBoneTransformUpdateMode USkinnedMeshComponent::GetPreviousBoneTransformUpdateMode()
```

AST · строки 1154–1191

```
1156 Объявляет — EPreviousBoneTransformUpdateMode PreviousUpdateMode = EPreviousBoneTransformUpdateMode::None;
1158 Если (BoneTransformUpdateMethodQueue.Num() > 0)
1160   Если (BoneTransformUpdateMethodQueue.Last() != EBoneTransformUpdateMethod::ClearMotionVector)
1162     Если (BoneTransformUpdateMethodQueue.Num() > 1)
1166       Записывает в PreviousUpdateMode значение EPreviousBoneTransformUpdateMode::UpdatePrevious
1170     Если (bExternalEvaluationRateLimited && !bExternalInterpolate)
1173       Объявляет — int32 AnimationUpdateIndex = -1;
1174       Цикл — for (int32 i = 0; i < BoneTransformUpdateMethodQueue.Num(); ++i)
1176         Если (BoneTransformUpdateMethodQueue[i] == EBoneTransformUpdateMethod::AnimationUpdate)
1178           Записывает в AnimationUpdateIndex значение i
1179           Выходит из ближайшего цикла или switch — break;
1182       Если (AnimationUpdateIndex > -1)
1184         Записывает в PreviousUpdateMode значение EPreviousBoneTransformUpdateMode::DuplicateCurrentToPrevious
1190 Возвращает PreviousUpdateMode
```

<a id="sym-1322670"></a>

## USkinnedMeshComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1193 · function

```
void USkinnedMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 1193–1380

```
1195 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
1196 Объявляет — UE::TScopeLock Lock(RenderStateLock);
1199 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
1200   Если (true)
1202     Если (GetSkinnedAsset() && FApp::CanEverRender() && ShouldComponentAddToScene())
1204       Объявляет — FSkinnedMeshStaticState Ss;
1205       Вызывает Ss.SetMaterialRelevance(GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(ERHIFeatureLevel::SM6)).Raw)
1206       Объявляет — FSkinnedMeshDynamicState Ds;
1207       Вызывает Ds.SetTransform(GetOrCreateTransformHandle())
1208       Вызывает Ds.SetSkinnedAsset(GetSkinnedAsset())
1209       Вызывает Ds.SetOverrideMaterials(OverrideMaterials)
1210       Записывает в MeshHandle значение GetWorld()->GetStateStream<ISkinnedMeshStateStream>().Game_CreateInstance(Ss, Ds)
1212     Записывает в bRenderStateCreated значение true
1213     Завершает вызов без значения
1218 Если ( GetSkinnedAsset() )
1220   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetSkinnedAsset()->GetPackage(), ELLMTagSet::Assets)
1221   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UWorld::StaticClass(), ELLMTagSet::AssetClasses)
1222   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UWorld::StaticClass()->GetFName(), GetSkinnedAsset()->GetPackage()->GetFName())
1225   Вызывает checkf(!GetSkinnedAsset()->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WillBeLoaded), TEXT("Attempting to create render state for a skeletal mesh that is is not fully loaded. Mesh: %s"), *GetSkinnedAsset()->GetName())
1228   Вызывает InitLODInfos()
1231   Если ( FApp::CanEverRender() && ShouldComponentAddToScene() )
1233     Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = GetWorld()->GetFeatureLevel();
1234     Если ( FSkeletalMeshRenderData* SkelMeshRenderData = GetSkinnedAsset()->GetResourceForRendering() )
1236       Объявляет — int32 MinLODIndex = ComputeMinLOD();
1238       Ветка препроцессора — #if DO_CHECK
1239         Цикл — for (int LODIndex = MinLODIndex; LODIndex < SkelMeshRenderData->LODRenderData.Num(); LODIndex++)
1241           Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
1242           Объявляет — const FPositionVertexBuffer* PositionVertexBufferPtr = &LODData.StaticVertexBuffers.PositionVertexBuffer;
1243           Если (!PositionVertexBufferPtr || (PositionVertexBufferPtr->GetNumVertices() <= 0))
1245             Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "Invalid Lod %i for Rendering Asset: %ls", LODIndex, *GetSkinnedAsset()->GetFullName())
1250       Если (MeshObjectFactory)
1252         Записывает в MeshObject значение MeshObjectFactory(MeshObjectFactoryUserData, this, SkelMeshRenderData, SceneFeatureLevel)
1255       Если (!MeshObject && ShouldNaniteSkin() && !ShouldCPUSkin() /* Needed for calls to GetCPUSkinnedVertices() */)
1257         Объявляет — FSkeletalMeshObjectNanite* NaniteMeshObject = ::new FSkeletalMeshObjectNanite(this, SkelMeshRenderData, SceneFeatureLevel);
1258         Если (NaniteMeshObject->HasValidMaterials())
1260           Записывает в MeshObject значение NaniteMeshObject
1262         Иначе
1264           Вызывает NaniteMeshObject->ReleaseResources()
1265           Вызывает BeginCleanup(NaniteMeshObject)
1269       Если (!MeshObject)
1271         Если (bRenderStatic)
1274           Записывает в MeshObject значение ::new FSkeletalMeshObjectStatic(this, SkelMeshRenderData, SceneFeatureLevel)
1276         Иначе
1276           Если (ShouldCPUSkin())
1278             Записывает в MeshObject значение ::new FSkeletalMeshObjectCPUSkin(this, SkelMeshRenderData, SceneFeatureLevel)
1280           Иначе
1282             Записывает в MeshObject значение ::new FSkeletalMeshObjectGPUSkin(this, SkelMeshRenderData, SceneFeatureLevel)
1287       Вызывает PostInitMeshObject(MeshObject)
1294 Если (PreviousMeshObject)
1296   Вызывает PreviousMeshObject->ReleaseResources()
1297   Вызывает BeginCleanup(PreviousMeshObject)
1299   Записывает в PreviousMeshObject значение nullptr
1302 Вызывает Super::CreateRenderState_Concurrent(Context)
1304 Объявляет — int32 UseLOD = 0;
1306 Если (GetSkinnedAsset())
1308   Вызывает BoneTransformUpdateMethodQueue.Reset()
1311   Если (MeshObject)
1319     Объявляет — const int32 MinLodIndex = ComputeMinLOD();
1320     Объявляет — const int32 MaxLODIndex = MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num() - 1;
1321     Записывает в UseLOD значение FMath::Clamp(GetPredictedLODLevel(), MinLodIndex, MaxLODIndex)
1324     Если ((GetSkinnedAsset()->IsStreamable() || !IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh)) && MeshObject)
1326       Записывает в UseLOD значение FMath::Max<int32>(UseLOD, MeshObject->GetSkeletalMeshRenderData().PendingFirstLODIdx)
1331     Если (GetSkinnedAsset()->IsValidLODIndex(UseLOD))
1333       Объявляет — const bool bMorphTargetsAllowed = CVarEnableMorphTargets.GetValueOnAnyThread(true) != 0;
1336       Если (bDisableMorphTarget || !bMorphTargetsAllowed)
1338         Вызывает ActiveMorphTargets.Empty()
1341       Объявляет — constexpr bool bZeroOldWeights = false;
1342       Вызывает RefreshExternalMorphTargetWeights(bZeroOldWeights)
1343       Вызывает MeshObject->Update(UseLOD, this, ActiveMorphTargets, MorphTargetWeights, EPreviousBoneTransformUpdateMode::UpdatePrevious, GetExternalMorphWeights(UseLOD))
1348   Вызывает UpdateMorphMaterialUsageOnProxy()
1351 Перебор — for (UMeshDeformerInstance* MeshDeformerInstance : MeshDeformerInstances.DeformerInstances)
1353   Если (MeshDeformerInstance != nullptr)
1355     Вызывает MeshDeformerInstance->AllocateResources()
1359 Если (UMeshDeformerInstance* MeshDeformerInstance = GetMeshDeformerInstanceForLOD(UseLOD))
1362   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1363     Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
1365       Вызывает MeshDeformerInstance->RequestReadbackDeformerGeometry(MoveTemp(Request))
1370   Объявляет — UMeshDeformerInstance::FEnqueueWorkDesc Desc;
1371   Записывает в Desc.Scene значение GetScene()
1372   Записывает в Desc.OwnerName значение GetSkinnedAsset() != nullptr ? GetSkinnedAsset()->GetFName() : GetFName()
1373   Вызывает MeshDeformerInstance->EnqueueWork(Desc)
1376 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1378   Вызывает GeometryReadbackRequests.Reset()
```

<a id="sym-1322671"></a>

## USkinnedMeshComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1382 · function

```
void USkinnedMeshComponent::DestroyRenderState_Concurrent()
```

AST · строки 1382–1414

```
1384 Объявляет — UE::TScopeLock Lock(RenderStateLock);
1386 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
1387   Записывает в MeshHandle значение {}
1390 Вызывает Super::DestroyRenderState_Concurrent()
1392 Вызывает ReleaseMeshDeformerInstances()
1394 Если (MeshObject)
1396   Если (bRenderStateRecreating)
1399     Записывает в PreviousMeshObject значение MeshObject
1400     Записывает в MeshObject значение nullptr
1402   Иначе
1406     Вызывает MeshObject->ReleaseResources()
1410     Вызывает BeginCleanup(MeshObject)
1411     Записывает в MeshObject значение nullptr
```

<a id="sym-1322672"></a>

## USkinnedMeshComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1416 · function

```
bool USkinnedMeshComponent::RequiresGameThreadEndOfFrameRecreate() const
```

AST · строки 1416–1421

```
1420 Возвращает LeaderPoseComponent.Get() != nullptr || FollowerPoseComponents.Num() > 0
```

<a id="sym-1322673"></a>

## USkinnedMeshComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1423 · function

```
FString USkinnedMeshComponent::GetDetailedInfoInternal() const
```

AST · строки 1423–1437

```
1425 Объявляет — FString Result;
1427 Если (GetSkinnedAsset() != nullptr )
1429   Записывает в Result значение GetSkinnedAsset()->GetDetailedInfoInternal()
1431 Иначе
1433   Записывает в Result значение TEXT("No_SkeletalMesh")
1436 Возвращает Result
```

<a id="sym-1322674"></a>

## USkinnedMeshComponent::UpdateSkinWeightProfileReadbackIfNeeded

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1439 · function

```
void USkinnedMeshComponent::UpdateSkinWeightProfileReadbackIfNeeded(int32 LODIndex)
```

AST · строки 1439–1494

```
1441 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USkinnedMeshComponent_UpdateSkinWeightProfileReadbackIfNeeded)
1443 Если (bSkinWeightProfilePending && IsSkinnedMeshSkinWeightProfilesOnRenderThread())
1445   Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
1446   Если (!SkelMeshRenderData)
1448     Завершает вызов без значения
1451   Объявляет — FSkeletalMeshLODRenderData& LODRenderData = SkelMeshRenderData->LODRenderData[LODIndex];
1452   Если (!LODRenderData.IsDataReady())
1456     Завершает вызов без значения
1459   Объявляет — USkinnedAsset* Asset = GetSkinnedAsset();
1460   Если (Asset != nullptr && Asset->HasPendingInitOrStreaming())
1462     Завершает вызов без значения
1465   Объявляет — FSkinWeightProfilesData& SkinWeightProfilesData = LODRenderData.SkinWeightProfilesData;
1466   Объявляет — const FSkinWeightProfileStack ProfileStack{ CurrentSkinWeightProfileLayers };
1471   Если (IStreamingManager::Get_Concurrent() && IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh) && SkinWeightProfilesData.ShouldEnqueueGPUReadback())
1473     Объявляет — IRenderAssetStreamingManager& RAMgr = IStreamingManager::Get().GetRenderAssetStreamingManager();
1474     Если (!RAMgr.TryRegisterStreamOutProtectedAsset(Asset))
1478       Завершает вызов без значения
1482     Если (FSkinWeightProfileManager* SWPMgr = FSkinWeightProfileManager::Get(GetWorld()))
1484       Вызывает SWPMgr->RegisterStreamOutProtection_AsyncSafe(Asset)
1488   Если (SkinWeightProfilesData.DoReadbackIfNeeded(ProfileStack))
1490     Записывает в bSkinWeightProfilePending значение false
1491     Записывает в bSkinWeightProfileBufferOverridePending значение true
```

<a id="sym-1322675"></a>

## USkinnedMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1496 · function

```
void USkinnedMeshComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 1496–1584

```
1498 Вызывает SCOPE_CYCLE_COUNTER(STAT_SkelCompUpdateTransform)
1501 Ветка препроцессора — #if WITH_EDITOR
1502   Если (GetSkinnedAsset() && GetSkinnedAsset()->IsCompiling())
1504     Завершает вызов без значения
1508 Объявляет — EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode = GetPreviousBoneTransformUpdateMode();
1510 Вызывает BoneTransformUpdateMethodQueue.Reset()
1514 Если ( MeshObject && GetSkinnedAsset() && (bForceMeshObjectUpdate || (bRecentlyRendered || VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones || GIsEditor || MeshObject->bHasBeenUpdatedAtLeastOnce == false)) )
1516   Вызывает SCOPE_CYCLE_COUNTER(STAT_MeshObjectUpdate)
1518   Объявляет — const int32 MinLodIndex = ComputeMinLOD();
1519   Объявляет — const int32 MaxLODIndex = MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num() - 1;
1520   Объявляет — int32 UseLOD = FMath::Clamp(GetPredictedLODLevel(), MinLodIndex, MaxLODIndex);
1523   Если ((GetSkinnedAsset()->IsStreamable() || !IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh)) && MeshObject)
1525     Записывает в UseLOD значение FMath::Max<int32>(UseLOD, MeshObject->GetSkeletalMeshRenderData().PendingFirstLODIdx)
1528   Вызывает UpdateSkinWeightProfileReadbackIfNeeded(UseLOD)
1531   Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
1532   Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(UseLOD))
1534     Объявляет — const bool bMorphTargetsAllowed = CVarEnableMorphTargets.GetValueOnAnyThread(true) != 0;
1537     Если (bDisableMorphTarget || !bMorphTargetsAllowed)
1539       Вызывает ActiveMorphTargets.Empty()
1542     Вызывает MeshObject->Update( UseLOD, this, ActiveMorphTargets, MorphTargetWeights, PreviousBoneTransformUpdateMode, GetExternalMorphWeights(UseLOD) )
1551     Записывает в MeshObject->bHasBeenUpdatedAtLeastOnce значение true
1552     Записывает в bForceMeshObjectUpdate значение false
1555     Вызывает UpdateMorphMaterialUsageOnProxy()
1558   Объявляет — UMeshDeformerInstance* DeformerInstanceForLOD = GetMeshDeformerInstanceForLOD(UseLOD);
1559   Если (DeformerInstanceForLOD)
1561     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1562       Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
1564         Вызывает DeformerInstanceForLOD->RequestReadbackDeformerGeometry(MoveTemp(Request))
1568     Объявляет — UMeshDeformerInstance::FEnqueueWorkDesc Desc;
1569     Записывает в Desc.Scene значение GetScene()
1570     Записывает в Desc.OwnerName значение GetSkinnedAsset() != nullptr ? GetSkinnedAsset()->GetFName() : GetFName()
1572     Вызывает Desc.FallbackDelegate.BindLambda([MeshObjectPtr = MeshObject, UseLOD]() { FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides(MeshObjectPtr, UseLOD); })
1574     Вызывает DeformerInstanceForLOD->EnqueueWork(Desc)
1578 Вызывает Super::SendRenderDynamicData_Concurrent()
1580 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1582   Вызывает GeometryReadbackRequests.Reset()
```

<a id="sym-1322676"></a>

## USkinnedMeshComponent::SendRenderDynamicData_Concurrent::__anonfb259e790202

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1572 · function

```
USkinnedMeshComponent::SendRenderDynamicData_Concurrent::__anonfb259e790202()
```

Лямбда AST · строки 1572–1572

```
1572 Захват лямбды — [MeshObjectPtr = MeshObject, UseLOD]
1572 Вызывает FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides(MeshObjectPtr, UseLOD)
```

<a id="sym-1322677"></a>

## USkinnedMeshComponent::ClearMotionVector

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1586 · function

```
void USkinnedMeshComponent::ClearMotionVector()
```

AST · строки 1586–1599

```
1588 Если (MeshObject)
1592   Вызывает BoneTransformUpdateMethodQueue.Add(EBoneTransformUpdateMethod::ClearMotionVector)
1594   Вызывает UpdateBoneTransformRevisionNumber()
1596   Записывает в bForceMeshObjectUpdate значение true
1597   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1322678"></a>

## USkinnedMeshComponent::ForceMotionVector

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1601 · function

```
void USkinnedMeshComponent::ForceMotionVector()
```

AST · строки 1601–1612

```
1603 Если (MeshObject)
1605   Вызывает BoneTransformUpdateMethodQueue.Add(EBoneTransformUpdateMethod::ForceMotionVector)
1607   Вызывает UpdateBoneTransformRevisionNumber()
1609   Записывает в bForceMeshObjectUpdate значение true
1610   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1322679"></a>

## USkinnedMeshComponent::CanEditChange

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1616 · function

```
bool USkinnedMeshComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1616–1634

```
1618 Если (InProperty)
1620   Объявляет — FString PropertyName = InProperty->GetName();
1622   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USkinnedMeshComponent, bCastCapsuleIndirectShadow))
1624     Возвращает CastShadow && bCastDynamicShadow
1627   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(USkinnedMeshComponent, CapsuleIndirectShadowMinVisibility))
1629     Возвращает bCastCapsuleIndirectShadow && CastShadow && bCastDynamicShadow
1633 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1322680"></a>

## USkinnedMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1636 · function

```
void USkinnedMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1636–1657

```
1638 Вызывает NotifyIfSkinnedAssetChanged()
1640 Если (const FProperty* Property = PropertyChangedEvent.Property)
1642   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(USkinnedMeshComponent, MeshDeformer) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(USkinnedMeshComponent, bSetMeshDeformer) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(USkinnedMeshComponent, bAlwaysUseMeshDeformer))
1646     Объявляет — const FMeshDeformerSet ActiveDeformers = GetActiveMeshDeformers();
1649     Вызывает check(ActiveDeformers.Deformers.Num() <= 1)
1650     Объявляет — UMeshDeformer* ActiveMeshDeformer = ActiveDeformers.Deformers.Num() > 0 ? ActiveDeformers.Deformers[0] : nullptr;
1652     Записывает в MeshDeformerInstanceSettings значение ActiveMeshDeformer ? ActiveMeshDeformer->CreateSettingsInstance(this) : nullptr
1656 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1322681"></a>

## USkinnedMeshComponent::PostEditUndo

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1659 · function

```
void USkinnedMeshComponent::PostEditUndo()
```

AST · строки 1659–1667

```
1661 Вызывает NotifyIfSkinnedAssetChanged()
1663 Вызывает Super::PostEditUndo()
1666 Вызывает UpdateCachedSocketAttachmentFlag()
```

<a id="sym-1322682"></a>

## USkinnedMeshComponent::PostDuplicate

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1669 · function

```
void USkinnedMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1669–1674

```
1671 Вызывает NotifyIfSkinnedAssetChanged()
1673 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1322683"></a>

## USkinnedMeshComponent::PostEditImport

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1676 · function

```
void USkinnedMeshComponent::PostEditImport()
```

AST · строки 1676–1681

```
1678 Вызывает NotifyIfSkinnedAssetChanged()
1680 Вызывает Super::PostEditImport()
```

<a id="sym-1322684"></a>

## USkinnedMeshComponent::IsDataValid

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1683 · function

```
EDataValidationResult USkinnedMeshComponent::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 1683–1743

```
1685 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
1687 Если (USkinnedAsset* Asset = GetSkinnedAsset())
1689   Объявляет — FMeshDeformerSet MeshDeformers = GetActiveMeshDeformers();
1691   Цикл — for (int32 LODIndex = 0; LODIndex < MeshDeformers.DeformerIndexForLOD.Num(); LODIndex++)
1693     Объявляет — int32 DeformerIndex = MeshDeformers.DeformerIndexForLOD[LODIndex];
1695     Если (DeformerIndex == INDEX_NONE)
1698       Переходит к следующей итерации — continue;
1700     Иначе
1700       Если (!MeshDeformers.DeformerIndexForLOD.IsValidIndex(DeformerIndex))
1703         Вызывает Context.AddWarning( FText::Format( LOCTEXT("InvalidDeformerIndexForLOD", "The deformer index {0} is invalid for Skeletal Mesh Asset {1} as " "there are only {2} deformers available."), DeformerIndex, FText::FromName(Asset->GetPackage()->GetFName()), MeshDeformers.Deformers.Num() ))
1712         Записывает в Result значение EDataValidationResult::Invalid
1713         Выходит из ближайшего цикла или switch — break;
1716     Объявляет — UMeshDeformer* Deformer = MeshDeformers.Deformers[DeformerIndex];
1717     Если (Cast<ISkeletalMeshHalfEdgeBufferAccessor>(Deformer))
1719       Если (SkeletalMeshHalfEdgeBufferAccessor::IsHalfEdgeRequired(Deformer))
1721         Если (!Asset->HasHalfEdgeBuffer(LODIndex))
1726           Вызывает Context.AddWarning( FText::Format( LOCTEXT("SkeletalMeshMissingHalfEdgeBuffer", "Please add Deformer Graph {0} to TargetMeshDeformers of Skeletal Mesh Asset {1} to " "make sure extra data required by the Deformer is cooked for non-editor builds."), FText::FromName(Deformer->GetPackage()->GetFName()), FText::FromName(Asset->GetPackage()->GetFName()) ))
1734           Записывает в Result значение EDataValidationResult::Invalid
1735           Выходит из ближайшего цикла или switch — break;
1742 Возвращает CombineDataValidationResults(Result, Super::IsDataValid(Context))
```

<a id="sym-1322685"></a>

## USkinnedMeshComponent::InitLODInfos

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1747 · function

```
void USkinnedMeshComponent::InitLODInfos()
```

AST · строки 1747–1792

```
1749 Если (GetSkinnedAsset() != nullptr)
1751   Если (GetSkinnedAsset()->GetLODNum() != LODInfo.Num())
1754     Если (!LODInfo.IsEmpty() && GReleasePreviousLODInfoOnInitialization)
1759       Объявляет — bool bNeedRenderFlush = false;
1761       Цикл — for (int32 Idx = 0; Idx < LODInfo.Num(); ++Idx)
1763         Если (LODInfo[Idx].BeginReleaseOverrideSkinWeights())
1765           Записывает в bNeedRenderFlush значение true
1768         Если (LODInfo[Idx].BeginReleaseOverrideVertexColors())
1770           Записывает в bNeedRenderFlush значение true
1774       Если (bNeedRenderFlush)
1776         Вызывает FlushRenderingCommands()
1777         Цикл — for (int32 Idx = 0; Idx < LODInfo.Num(); ++Idx)
1779           Вызывает LODInfo[Idx].EndReleaseOverrideSkinWeights()
1780           Вызывает LODInfo[Idx].EndReleaseOverrideVertexColors()
1785     Вызывает LODInfo.Empty(GetSkinnedAsset()->GetLODNum())
1786     Цикл — for (int32 Idx=0; Idx < GetSkinnedAsset()->GetLODNum(); Idx++)
1788       Операция — new(LODInfo) FSkelMeshComponentLODInfo()
```

<a id="sym-1322686"></a>

## USkinnedMeshComponent::ShouldTickPose

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1795 · function

```
bool USkinnedMeshComponent::ShouldTickPose() const
```

AST · строки 1795–1803

```
1797 Если (LeaderPoseComponent.IsValid() && !bFollowerShouldTickPose)
1799   Возвращает false
1802 Возвращает ((VisibilityBasedAnimTickOption < EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered) || bRecentlyRendered)
```

<a id="sym-1322687"></a>

## USkinnedMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1805 · function

```
bool USkinnedMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

AST · строки 1805–1808

```
1807 Возвращает (bRecentlyRendered || (VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones))
```

<a id="sym-1322688"></a>

## USkinnedMeshComponent::ShouldUseUpdateRateOptimizations

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1810 · function

```
bool USkinnedMeshComponent::ShouldUseUpdateRateOptimizations() const
```

AST · строки 1810–1813

```
1812 Возвращает bEnableUpdateRateOptimizations && CVarEnableAnimRateOptimization.GetValueOnAnyThread() > 0
```

<a id="sym-1322689"></a>

## USkinnedMeshComponent::TickPose

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1815 · function

```
void USkinnedMeshComponent::TickPose(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1815–1819

```
1817 Вызывает OnTickPose.Broadcast(this, DeltaTime, bNeedsValidRootMotion)
1818 Вызывает TickUpdateRate(DeltaTime, bNeedsValidRootMotion)
```

<a id="sym-1322690"></a>

## USkinnedMeshComponent::TickUpdateRate

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1821 · function

```
void USkinnedMeshComponent::TickUpdateRate(float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1821–1846

```
1823 Вызывает SCOPE_CYCLE_COUNTER(STAT_TickUpdateRate)
1824 Если (ShouldUseUpdateRateOptimizations())
1826   Если (GetOwner())
1829     Вызывает FAnimUpdateRateManager::TickUpdateRateParameters(this, DeltaTime, bNeedsValidRootMotion)
1831     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1832       Если ((CVarDrawAnimRateOptimization.GetValueOnGameThread() > 0) || bDisplayDebugUpdateRateOptimizations)
1834         Объявляет — FColor DrawColor = AnimUpdateRateParams->GetUpdateRateDebugColor();
1835         Вызывает DrawDebugBox(GetWorld(), Bounds.Origin, Bounds.BoxExtent, FQuat::Identity, DrawColor, false)
1837         Объявляет — FString DebugString = FString::Printf(TEXT("%s UpdateRate(%d) EvaluationRate(%d) ShouldInterpolateSkippedFrames(%d) ShouldSkipUpdate(%d) Interp Alpha (%f) AdditionalTime(%f)"), *GetNameSafe(GetSkinnedAsset()), AnimUpdateRateParams->UpdateRate, AnimUpdateRateParams->EvaluationRate, AnimUpdateRateParams->ShouldInterpolateSkippedFrames(), AnimUpdateRateParams->ShouldSkipUpdate(), AnimUpdateRateParams->GetInterpolationAlpha(), AnimUpdateRateParams->AdditionalTime);
1841         Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, FColor::Red, DebugString, false)
```

<a id="sym-1322691"></a>

## USkinnedMeshComponent::TickComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1848 · function

```
void USkinnedMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST с фрагментами · строки 1848–1920

```
1850 Вызывает SCOPED_NAMED_EVENT(USkinnedMeshComponent_TickComponent, FColor::Yellow)
1851 Вызывает SCOPE_CYCLE_COUNTER(STAT_SkinnedMeshCompTick)
1854 Если (!PrimaryComponentTick.bRunOnAnyThread)
1857   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
1861 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
1862   Записывает в bRecentlyRendered значение true
1863   Ветка препроцессора — #else
1864     Записывает в bRecentlyRendered значение ((bUseScreenRenderStateForUpdate ? GetLastRenderTimeOnScreen() : GetLastRenderTime()) > GetWorld()->TimeSeconds - 1.0f)
1869 Объявляет — const bool bLODHasChanged = UpdateLODStatus();
1872 Если (!PrimaryComponentTick.bRunOnAnyThread)
1875   Если (ShouldTickPose())
1877     Вызывает TickPose(DeltaTime, false)
1881   Если ( ShouldUpdateTransform(bLODHasChanged) )
1884     Если ( LeaderPoseComponent.IsValid() )
1886       Вызывает UpdateFollowerComponent()
1888     Иначе
1890       Вызывает RefreshBoneTransforms(ThisTickFunction)
1893   Иначе
1893     Если (VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPose)
1896       Вызывает DispatchParallelTickPose(ThisTickFunction)
1898   Ветка препроцессора — #if WITH_EDITOR
1899     Операция — else { // only do this for level viewport actors UWorld* World = GetWorld()
1903     Если (World && World->WorldType == EWorldType::Editor)
1905       Вызывает RefreshMorphTargets()
1907     Фрагмент с неоднозначным синтаксисом — }
1910   Если (IsSkinnedMeshSkinWeightProfilesOnRenderThread() && bSkinWeightProfileBufferOverridePending)
1915     Вызывает UpdateSkinWeightOverrideBuffer()
1916     Записывает в bSkinWeightProfileBufferOverridePending значение false
1917     Записывает в bSkinWeightProfileSet значение true
```

<a id="sym-1322692"></a>

## USkinnedMeshComponent::AdditionalStatObject

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1922 · function

```
UObject const * USkinnedMeshComponent::AdditionalStatObject() const
```

Возвращает результат GetSkinnedAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1922–1925

```
1924 Возвращает GetSkinnedAsset()
```

<a id="sym-1322693"></a>

## USkinnedMeshComponent::UpdateFollowerComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1927 · function

```
void USkinnedMeshComponent::UpdateFollowerComponent()
```

Передаёт управление MarkRenderDynamicDataDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1927–1930

```
1929 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1322694"></a>

## USkinnedMeshComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1933 · function

```
int32 USkinnedMeshComponent::GetNumMaterials() const
```

AST · строки 1933–1941

```
1935 Если (GetSkinnedAsset())
1937   Возвращает GetSkinnedAsset()->GetMaterials().Num()
1940 Возвращает 0
```

<a id="sym-1322695"></a>

## USkinnedMeshComponent::GetPrimitiveStats

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1943 · function

```
void USkinnedMeshComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 1943–1968

```
1945 Объявляет — const TIndirectArray<FSkeletalMeshLODRenderData>& LODRenderData = GetSkeletalMeshRenderData()->LODRenderData;
1946 Объявляет — const TArray<FSkeletalMaterial>& Materials = GetSkinnedAsset()->GetMaterials();
1947 Вызывает PrimitiveStats.LODStats.Reserve(LODRenderData.Num())
1948 Объявляет — int32 LOD = 0;
1949 Перебор — for (const FSkeletalMeshLODRenderData& RenderData : LODRenderData)
1951   Объявляет — FPrimitiveLODStats& LODStats = PrimitiveStats.LODStats.EmplaceAt_GetRef(LOD, LOD);
1952   Записывает в LODStats.Sections значение RenderData.RenderSections.Num()
1953   Записывает в LODStats.bIsOptionalLOD значение RenderData.bIsLODOptional
1954   Записывает в LODStats.bIsAvailable значение RenderData.bStreamedDataInlined || RenderData.StreamingBulkData.DoesExist()
1955   Объявляет — FResourceSizeEx ResourceSize;
1956   Вызывает RenderData.GetResourceSizeEx(ResourceSize)
1957   Записывает в LODStats.TotalResourceSize значение ResourceSize.GetTotalMemoryBytes()
1958   Перебор — for (const auto& Section : RenderData.RenderSections)
1960     Если (Materials[Section.MaterialIndex].MaterialInterface)
1962       Вызывает LODStats.MaterialIndices.Add(Section.MaterialIndex)
1964     Обновляет LODStats.Triangles операцией += с Section.NumTriangles
1966   Операция — LOD++
```

<a id="sym-1322696"></a>

## USkinnedMeshComponent::GetMaterial

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1970 · function

```
UMaterialInterface * USkinnedMeshComponent::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат FSkinnedMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1970–1973

```
1972 Возвращает FSkinnedMeshComponentHelper::GetMaterial(*this, MaterialIndex)
```

<a id="sym-1322697"></a>

## USkinnedMeshComponent::GetMaterialIndex

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1975 · function

```
int32 USkinnedMeshComponent::GetMaterialIndex(FName MaterialSlotName) const
```

AST · строки 1975–1990

```
1977 Если (GetSkinnedAsset())
1979   Объявляет — const TArray<FSkeletalMaterial>& SkeletalMeshMaterials = GetSkinnedAsset()->GetMaterials();
1980   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SkeletalMeshMaterials.Num(); ++MaterialIndex)
1982     Объявляет — const FSkeletalMaterial &SkeletalMaterial = SkeletalMeshMaterials[MaterialIndex];
1983     Если (SkeletalMaterial.MaterialSlotName == MaterialSlotName)
1985       Возвращает MaterialIndex
1989 Возвращает INDEX_NONE
```

<a id="sym-1322698"></a>

## USkinnedMeshComponent::GetMaterialSlotNames

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 1992 · function

```
TArray<FName> USkinnedMeshComponent::GetMaterialSlotNames() const
```

AST · строки 1992–2005

```
1994 Объявляет — TArray<FName> MaterialNames;
1995 Если (GetSkinnedAsset())
1997   Объявляет — const TArray<FSkeletalMaterial>& SkeletalMeshMaterials = GetSkinnedAsset()->GetMaterials();
1998   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SkeletalMeshMaterials.Num(); ++MaterialIndex)
2000     Объявляет — const FSkeletalMaterial &SkeletalMaterial = SkeletalMeshMaterials[MaterialIndex];
2001     Вызывает MaterialNames.Add(SkeletalMaterial.MaterialSlotName)
2004 Возвращает MaterialNames
```

<a id="sym-1322699"></a>

## USkinnedMeshComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2007 · function

```
bool USkinnedMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

AST · строки 2007–2010

```
2009 Возвращает GetMaterialIndex(MaterialSlotName) >= 0
```

<a id="sym-1322700"></a>

## USkinnedMeshComponent::ShouldNaniteSkin

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2012 · function

```
bool USkinnedMeshComponent::ShouldNaniteSkin()
```

Возвращает результат FSkinnedMeshComponentHelper::ShouldNaniteSkin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2012–2015

```
2014 Возвращает FSkinnedMeshComponentHelper::ShouldNaniteSkin(*this)
```

<a id="sym-1322701"></a>

## USkinnedMeshComponent::ShouldCPUSkin

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2017 · function

```
bool USkinnedMeshComponent::ShouldCPUSkin() const
```

Возвращает результат GetCPUSkinningEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2017–2020

```
2019 Возвращает GetCPUSkinningEnabled()
```

<a id="sym-1322702"></a>

## USkinnedMeshComponent::GetCPUSkinningEnabled

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2022 · function

```
bool USkinnedMeshComponent::GetCPUSkinningEnabled() const
```

AST с фрагментами · строки 2022–2027

```
2024 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bCPUSkinning;
2026 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322703"></a>

## USkinnedMeshComponent::SetCPUSkinningEnabled

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2029 · function

```
void USkinnedMeshComponent::SetCPUSkinningEnabled(bool bEnable,bool bRecreateRenderStateImmediately)
```

AST · строки 2029–2074

```
2031 Вызывает checkSlow(IsInGameThread())
2032 Вызывает check(GetSkinnedAsset() && GetSkinnedAsset()->GetResourceForRendering())
2034 Если (GetCPUSkinningEnabled() == bEnable)
2036   Завершает вызов без значения
2039 Если (bEnable && IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh))
2041   Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "It is expensive to enable CPU skinning with LOD streaming on.")
2043   Объявляет — IRenderAssetStreamingManager& Manager = IStreamingManager::Get().GetRenderAssetStreamingManager();
2044   Вызывает Manager.BlockTillAllRequestsFinished()
2046   Объявляет — const bool bOriginalForcedFullyLoad = GetSkinnedAsset()->bForceMiplevelsToBeResident;
2047   Записывает в GetSkinnedAsset()->bForceMiplevelsToBeResident значение true
2048   Вызывает Manager.UpdateIndividualRenderAsset(GetSkinnedAsset())
2050   Вызывает GetSkinnedAsset()->WaitForPendingInitOrStreaming()
2052   Вызывает check(GetSkinnedAsset()->GetResourceForRendering()->CurrentFirstLODIdx <= GetSkinnedAsset()->GetDefaultMinLod())
2054   Вызывает GetSkinnedAsset()->UnlinkStreaming()
2055   Записывает в GetSkinnedAsset()->bForceMiplevelsToBeResident значение bOriginalForcedFullyLoad
2058 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bCPUSkinning = bEnable;
2060 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322704"></a>

## USkinnedMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2076 · function

```
bool USkinnedMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

AST · строки 2076–2085

```
2078 Если (GetSkinnedAsset() && GetSkinnedAsset()->IsMaterialUsed(MaterialIndex))
2080   Записывает в MaterialData.Material значение GetMaterial(MaterialIndex)
2081   Записывает в MaterialData.UVChannelData значение GetSkinnedAsset()->GetUVChannelData(MaterialIndex)
2082   Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
2084 Возвращает MaterialData.IsValid()
```

<a id="sym-1322705"></a>

## USkinnedMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2087 · function

```
void USkinnedMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 2087–2102

```
2089 Вызывает GetStreamingTextureInfoInner(LevelContext, nullptr, StreamingDistanceMultiplier, OutStreamingRenderAssets)
2091 Если (GetSkinnedAsset() && GetSkinnedAsset()->IsStreamable())
2093   Объявляет — const int32 LocalForcedLodModel = GetForceStreamedLOD();
2098   Объявляет — const float TexelFactor = LocalForcedLodModel >= 0 ? LocalForcedLodModel - GetSkinnedAsset()->GetLODNum() : Bounds.SphereRadius * 2.f;
2100   Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(GetSkinnedAsset(), Bounds, TexelFactor, PackedRelativeBox_Identity, false, false)
```

<a id="sym-1322706"></a>

## USkinnedMeshComponent::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2104 · function

```
void USkinnedMeshComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

AST · строки 2104–2117

```
2106 Если (!IsComponentTickEnabled())
2108   Вызывает check(RenderAsset == GetSkinnedAsset())
2110   Если (GetPredictedLODLevel() < FirstLodIndex)
2112     Вызывает SetPredictedLODLevel(FirstLodIndex)
2113     Записывает в bForceMeshObjectUpdate значение true
2114     Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1322707"></a>

## USkinnedMeshComponent::ShouldUpdateBoneVisibility

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2119 · function

```
bool USkinnedMeshComponent::ShouldUpdateBoneVisibility() const
```

AST · строки 2119–2123

```
2122 Возвращает !LeaderPoseComponent.IsValid()
```

<a id="sym-1322708"></a>

## USkinnedMeshComponent::RebuildVisibilityArray

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2124 · function

```
void USkinnedMeshComponent::RebuildVisibilityArray()
```

AST · строки 2124–2167

```
2128 Если ( ShouldUpdateBoneVisibility())
2138   Объявляет — TArray<uint8>& EditableBoneVisibilityStates = GetEditableBoneVisibilityStates();
2139   Если (EditableBoneVisibilityStates.Num() != GetSkinnedAsset()->GetRefSkeleton().GetNum())
2141     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "RebuildVisibilityArray() failed because EditableBoneVisibilityStates size: %d not equal to RefSkeleton bone count: %d.", EditableBoneVisibilityStates.Num(), GetSkinnedAsset()->GetRefSkeleton().GetNum())
2142     Завершает вызов без значения
2145   Цикл — for (int32 BoneId=0; BoneId < EditableBoneVisibilityStates.Num(); ++BoneId)
2147     Объявляет — uint8 VisState = EditableBoneVisibilityStates[BoneId];
2150     Если (VisState != BVS_ExplicitlyHidden)
2153       Объявляет — const int32 ParentIndex = GetSkinnedAsset()->GetRefSkeleton().GetParentIndex(BoneId);
2154       Если ((ParentIndex == -1) || (EditableBoneVisibilityStates[ParentIndex] == BVS_Visible))
2156         Записывает в EditableBoneVisibilityStates[BoneId] значение BVS_Visible
2158       Иначе
2160         Записывает в EditableBoneVisibilityStates[BoneId] значение BVS_HiddenByParent
2165   Записывает в bBoneVisibilityDirty значение true
```

<a id="sym-1322709"></a>

## USkinnedMeshComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2169 · function

```
FBoxSphereBounds USkinnedMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 2169–2176

```
2171 Вызывает SCOPE_CYCLE_COUNTER(STAT_CalcSkelMeshBounds)
2173 Возвращает bIncludeComponentLocationIntoBounds ? CalcMeshBound(FVector3f::ZeroVector, false, LocalToWorld) + FBoxSphereBounds(GetComponentLocation(), FVector(1.0f), 1.0f) : CalcMeshBound(FVector3f::ZeroVector, false, LocalToWorld)
```

<a id="sym-1322710"></a>

## USkinnedMeshComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2178 · function

```
void USkinnedMeshComponent::UpdateBounds()
```

AST · строки 2178–2208

```
2183 Вызывает NotifyIfSkinnedAssetChanged()
2185 Если (LastStreamerUpdateBoundsRadius < 0.f)
2187   Записывает в LastStreamerUpdateBoundsRadius значение float(Bounds.SphereRadius)
2190 Ветка препроцессора — #if WITH_EDITOR
2192   Если (GetSkinnedAsset() && GetSkinnedAsset()->IsCompiling())
2194     Завершает вызов без значения
2198 Вызывает Super::UpdateBounds()
2201 Если (GUpdateBoundsNotifyStreamingRadiusChangeRatio >= 0.f && FMath::Abs(float(Bounds.SphereRadius) - LastStreamerUpdateBoundsRadius) > GUpdateBoundsNotifyStreamingRadiusChangeRatio * FMath::Min(float(Bounds.SphereRadius), LastStreamerUpdateBoundsRadius) && GetForcedLOD() == 0)
2205   Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated_Concurrent(this)
2206   Записывает в LastStreamerUpdateBoundsRadius значение float(Bounds.SphereRadius)
```

<a id="sym-1322711"></a>

## USkinnedMeshComponent::GetPhysicsAsset

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2210 · function

```
class:UPhysicsAsset * USkinnedMeshComponent::GetPhysicsAsset() const
```

AST · строки 2210–2223

```
2212 Если (PhysicsAssetOverride)
2214   Возвращает PhysicsAssetOverride
2217 Если (GetSkinnedAsset() && GetSkinnedAsset()->GetPhysicsAsset())
2219   Возвращает GetSkinnedAsset()->GetPhysicsAsset()
2222 Возвращает nullptr
```

<a id="sym-1322712"></a>

## USkinnedMeshComponent::CalcMeshBound

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2225 · function

```
FBoxSphereBounds USkinnedMeshComponent::CalcMeshBound(const FVector3f & RootOffset,bool UsePhysicsAsset,const FTransform & LocalToWorld) const
```

AST с фрагментами · строки 2225–2304

```
2227 Объявляет — FBoxSphereBounds NewBounds;
2230 Объявляет — AActor* Owner = GetOwner();
2231 Объявляет — FVector DrawScale = LocalToWorld.GetScale3D();
2233 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
2234 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2235 Объявляет — UPhysicsAsset * const LeaderPhysicsAsset = (LeaderPoseComponentInst != nullptr)? LeaderPoseComponentInst->GetPhysicsAsset() : nullptr;
2238 Объявляет — const USkinnedAsset* SkinnedAssetConst = GetSkinnedAsset();
2239 Объявляет — const bool bCanUsePhysicsAsset = DrawScale.IsUniform() && (GetSkinnedAsset() != nullptr) // either space base exists or child component && ( (GetNumComponentSpaceTransforms() == SkinnedAssetConst->GetRefSkeleton().GetNum()) || (LeaderPhysicsAsset) );
2243 Объявляет — const bool bDetailModeAllowsRendering = (DetailMode <= GetCachedScalabilityCVars().DetailMode);
2244 Объявляет — const bool bIsVisible = ( bDetailModeAllowsRendering && (ShouldRender() || bCastHiddenShadow));
2246 Объявляет — const bool bHasPhysBodies = PhysicsAsset && PhysicsAsset->SkeletalBodySetups.Num();
2247 Объявляет — const bool bLeaderHasPhysBodies = LeaderPhysicsAsset && LeaderPhysicsAsset->SkeletalBodySetups.Num();
2250 Если ( (!bIsVisible || bComponentUseFixedSkelBounds) && GetSkinnedAsset())
2252   Объявляет — FBoxSphereBounds RootAdjustedBounds = SkinnedAssetConst->GetBounds();
2253   Обновляет RootAdjustedBounds.Origin операцией += с FVector(RootOffset)
2254   Записывает в NewBounds значение RootAdjustedBounds.TransformBy(LocalToWorld)
2256 Иначе
2256   Если (LeaderPoseComponentInst && LeaderPoseComponentInst->GetSkinnedAsset() && LeaderPoseComponentInst->bComponentUseFixedSkelBounds)
2258     Объявляет — FBoxSphereBounds RootAdjustedBounds = LeaderPoseComponentInst->GetSkinnedAsset()->GetBounds();
2259     Обновляет RootAdjustedBounds.Origin операцией += с FVector(RootOffset)
2260     Записывает в NewBounds значение RootAdjustedBounds.TransformBy(LocalToWorld)
2263   Иначе
2263     Если (LeaderPoseComponentInst && bCanUsePhysicsAsset && bUseBoundsFromLeaderPoseComponent)
2265       Записывает в NewBounds значение LeaderPoseComponentInst->CalcBounds(LocalToWorld)
2267 Ветка препроцессора — #if WITH_EDITOR
2269   Объявляет — else if(GetSkinnedAsset() && bHasPhysBodies && bCanUsePhysicsAsset && PhysicsAsset->CanCalculateValidAABB(this, LocalToWorld))
2271   Записывает в NewBounds значение FBoxSphereBounds(PhysicsAsset->CalcAABB(this, LocalToWorld))
2275 Объявляет — else if( bHasPhysBodies && bCanUsePhysicsAsset && UsePhysicsAsset )
2277 Записывает в NewBounds значение FBoxSphereBounds(PhysicsAsset->CalcAABB(this, LocalToWorld))
2280 Объявляет — else if(LeaderPoseComponentInst && bCanUsePhysicsAsset && bLeaderHasPhysBodies)
2282 Записывает в NewBounds значение FBoxSphereBounds(LeaderPhysicsAsset->CalcAABB(this, LocalToWorld))
2285 Вложенное определение — else if(GetSkinnedAsset())
2293 Операция — else { NewBounds = FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-1322713"></a>

## USkinnedMeshComponent::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2306 · function

```
void USkinnedMeshComponent::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

AST · строки 2306–2344

```
2308 Ветка препроцессора — #if WITH_EDITOR
2313   Если (IsCompiling())
2315     Записывает в OutBounds значение FBoxSphereBounds(ForceInitToZero)
2316     Завершает вызов без значения
2320 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
2322 Если (GetSkinnedAsset())
2325   Записывает в OutBounds значение GetSkinnedAsset()->GetBounds()
2327 Иначе
2327   Если (LeaderPoseComponentInst && LeaderPoseComponentInst->GetSkinnedAsset())
2329     Ветка препроцессора — #if WITH_EDITOR
2330       Если (LeaderPoseComponentInst->IsCompiling())
2332         Записывает в OutBounds значение FBoxSphereBounds(ForceInitToZero)
2333         Завершает вызов без значения
2337     Записывает в OutBounds значение LeaderPoseComponentInst->GetSkinnedAsset()->GetBounds()
2339   Иначе
2342     Записывает в OutBounds значение FBoxSphereBounds(ForceInitToZero)
```

<a id="sym-1322714"></a>

## USkinnedMeshComponent::AreBoneTransformsValid

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2346 · function

```
bool USkinnedMeshComponent::AreBoneTransformsValid() const
```

Возвращает результат IsRegistered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2346–2349

```
2348 Возвращает IsRegistered()
```

<a id="sym-1322715"></a>

## USkinnedMeshComponent::GetBoneMatrix

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2351 · function

```
FMatrix USkinnedMeshComponent::GetBoneMatrix(int32 BoneIdx) const
```

AST · строки 2351–2399

```
2353 Если (!AreBoneTransformsValid())
2357   Возвращает FMatrix::Identity
2361 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
2362 Если (LeaderPoseComponentInst)
2364   Если (BoneIdx < GetLeaderBoneMap().Num())
2366     Объявляет — int32 ParentBoneIndex = GetLeaderBoneMap()[BoneIdx];
2369     Если ( ParentBoneIndex != INDEX_NONE && ParentBoneIndex < LeaderPoseComponentInst->GetNumComponentSpaceTransforms())
2372       Возвращает LeaderPoseComponentInst->GetComponentSpaceTransforms()[ParentBoneIndex].ToMatrixWithScale() * GetComponentTransform().ToMatrixWithScale()
2374     Иначе
2376       Вызывает UE_LOGF(LogSkinnedMeshComp, Verbose, "GetBoneMatrix : ParentBoneIndex(%d:%ls) out of range of LeaderPoseComponent->SpaceBases for %ls(%ls)", BoneIdx, *GetNameSafe(LeaderPoseComponentInst->GetSkinnedAsset()), *GetNameSafe(GetSkinnedAsset()), *GetPathName())
2377       Возвращает FMatrix::Identity
2380   Иначе
2382     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetBoneMatrix : BoneIndex(%d) out of range of LeaderBoneMap for %ls (%ls)", BoneIdx, *this->GetFName().ToString(), GetSkinnedAsset() ? *GetSkinnedAsset()->GetFName().ToString() : TEXT("NULL") )
2383     Возвращает FMatrix::Identity
2386 Иначе
2388   Объявляет — const int32 NumTransforms = GetNumComponentSpaceTransforms();
2389   Если (BoneIdx >= 0 && BoneIdx < NumTransforms)
2391     Возвращает GetComponentSpaceTransforms()[BoneIdx].ToMatrixWithScale() * GetComponentTransform().ToMatrixWithScale()
2393   Иначе
2395     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetBoneMatrix : BoneIndex(%d) out of range of SpaceBases for %ls (%ls)", BoneIdx, *GetPathName(), GetSkinnedAsset() ? *GetSkinnedAsset()->GetFullName() : TEXT("NULL") )
2396     Возвращает FMatrix::Identity
```

<a id="sym-1322716"></a>

## USkinnedMeshComponent::GetBoneTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2401 · function

```
FTransform USkinnedMeshComponent::GetBoneTransform(int32 BoneIdx) const
```

AST · строки 2401–2411

```
2403 Если (!AreBoneTransformsValid())
2407   Возвращает FTransform::Identity
2410 Возвращает GetBoneTransform(BoneIdx, GetComponentTransform())
```

<a id="sym-1322717"></a>

## USkinnedMeshComponent::GetBoneTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2413 · function

```
FTransform USkinnedMeshComponent::GetBoneTransform(int32 BoneIdx,const FTransform & LocalToWorld) const
```

AST · строки 2413–2481

```
2416 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
2417 Если (LeaderPoseComponentInst)
2419   Если (!LeaderPoseComponentInst->AreBoneTransformsValid())
2423     Возвращает FTransform::Identity
2425   Если (BoneIdx >= 0 && BoneIdx < GetLeaderBoneMap().Num())
2427     Объявляет — const int32 LeaderBoneIndex = GetLeaderBoneMap()[BoneIdx];
2428     Объявляет — const int32 NumLeaderTransforms = LeaderPoseComponentInst->GetNumComponentSpaceTransforms();
2431     Если (LeaderBoneIndex >= 0 && LeaderBoneIndex < NumLeaderTransforms)
2433       Возвращает LeaderPoseComponentInst->GetComponentSpaceTransforms()[LeaderBoneIndex] * LocalToWorld
2435     Иначе
2438       Объявляет — FMissingLeaderBoneCacheEntry MissingBoneInfo;
2439       Объявляет — const FMissingLeaderBoneCacheEntry* MissingBoneInfoPtr = MissingLeaderBoneMap.Find(BoneIdx);
2440       Если (MissingBoneInfoPtr != nullptr)
2442         Объявляет — const int32 MissingLeaderBoneIndex = MissingBoneInfoPtr->CommonAncestorBoneIndex;
2443         Если (MissingLeaderBoneIndex >= 0 && MissingLeaderBoneIndex < NumLeaderTransforms)
2445           Возвращает MissingBoneInfoPtr->RelativeTransform * LeaderPoseComponentInst->GetComponentSpaceTransforms()[MissingBoneInfoPtr->CommonAncestorBoneIndex] * LocalToWorld
2449       Иначе
2449         Если (GetMissingLeaderBoneRelativeTransform(BoneIdx, MissingBoneInfo))
2451           Объявляет — const int32 MissingLeaderBoneIndex = MissingBoneInfo.CommonAncestorBoneIndex;
2452           Если (MissingLeaderBoneIndex >= 0 && MissingLeaderBoneIndex < NumLeaderTransforms)
2454             Возвращает MissingBoneInfo.RelativeTransform * LeaderPoseComponentInst->GetComponentSpaceTransforms()[MissingBoneInfo.CommonAncestorBoneIndex] * LocalToWorld
2458       Вызывает UE_LOGF(LogSkinnedMeshComp, Verbose, "GetBoneTransform : ParentBoneIndex(%d) out of range of LeaderPoseComponent->SpaceBases for %ls", BoneIdx, *this->GetFName().ToString() )
2459       Возвращает FTransform::Identity
2462   Иначе
2464     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetBoneTransform : BoneIndex(%d) out of range of LeaderBoneMap for %ls", BoneIdx, *this->GetFName().ToString() )
2465     Возвращает FTransform::Identity
2468 Иначе
2470   Объявляет — const int32 NumTransforms = GetNumComponentSpaceTransforms();
2471   Если (BoneIdx >= 0 && BoneIdx < NumTransforms)
2473     Возвращает GetComponentSpaceTransforms()[BoneIdx] * LocalToWorld
2475   Иначе
2477     Вызывает UE_LOGF(LogSkinnedMeshComp, Verbose, "GetBoneTransform : BoneIndex(%d) out of range of SpaceBases for %ls (%ls)", BoneIdx, *GetPathName(), GetSkinnedAsset() ? *GetSkinnedAsset()->GetFullName() : TEXT("NULL") )
2478     Возвращает FTransform::Identity
```

<a id="sym-1322718"></a>

## USkinnedMeshComponent::GetNumBones

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2483 · function

```
int32 USkinnedMeshComponent::GetNumBones() const
```

AST · строки 2483–2486

```
2485 Возвращает GetSkinnedAsset() ? GetSkinnedAsset()->GetRefSkeleton().GetNum() : 0
```

<a id="sym-1322719"></a>

## USkinnedMeshComponent::GetBoneIndex

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2488 · function

```
int32 USkinnedMeshComponent::GetBoneIndex(FName BoneName) const
```

AST · строки 2488–2497

```
2490 Объявляет — int32 BoneIndex = INDEX_NONE;
2491 Если ( BoneName != NAME_None && GetSkinnedAsset())
2493   Записывает в BoneIndex значение GetSkinnedAsset()->GetRefSkeleton().FindBoneIndex( BoneName )
2496 Возвращает BoneIndex
```

<a id="sym-1322720"></a>

## USkinnedMeshComponent::GetBoneName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2500 · function

```
FName USkinnedMeshComponent::GetBoneName(int32 BoneIndex) const
```

AST · строки 2500–2503

```
2502 Возвращает (GetSkinnedAsset() != nullptr && GetSkinnedAsset()->GetRefSkeleton().IsValidIndex(BoneIndex)) ? GetSkinnedAsset()->GetRefSkeleton().GetBoneName(BoneIndex) : NAME_None
```

<a id="sym-1322721"></a>

## USkinnedMeshComponent::GetParentBone

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2506 · function

```
FName USkinnedMeshComponent::GetParentBone(FName BoneName) const
```

AST · строки 2506–2516

```
2508 Объявляет — FName Result = NAME_None;
2510 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
2511 Если ((BoneIndex != INDEX_NONE) && (BoneIndex > 0))
2513   Записывает в Result значение GetSkinnedAsset()->GetRefSkeleton().GetBoneName(GetSkinnedAsset()->GetRefSkeleton().GetParentIndex(BoneIndex))
2515 Возвращает Result
```

<a id="sym-1322722"></a>

## USkinnedMeshComponent::GetDeltaTransformFromRefPose

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2518 · function

```
FTransform USkinnedMeshComponent::GetDeltaTransformFromRefPose(FName BoneName,FName BaseName) const
```

AST · строки 2518–2546

```
2520 Если (GetSkinnedAsset())
2522   Объявляет — const FReferenceSkeleton& RefSkeleton = GetSkinnedAsset()->GetRefSkeleton();
2523   Объявляет — const int32 BoneIndex = GetBoneIndex(BoneName);
2524   Если (BoneIndex != INDEX_NONE)
2526     Объявляет — FTransform CurrentTransform = GetBoneTransform(BoneIndex);
2527     Объявляет — FTransform ReferenceTransform = FAnimationRuntime::GetComponentSpaceTransformRefPose(RefSkeleton, BoneIndex);
2528     Если (BaseName == NAME_None)
2530       Записывает в BaseName значение GetParentBone(BoneName)
2533     Объявляет — const int32 BaseIndex = GetBoneIndex(BaseName);
2534     Если (BaseIndex != INDEX_NONE)
2536       Записывает в CurrentTransform значение CurrentTransform.GetRelativeTransform(GetBoneTransform(BaseIndex))
2537       Записывает в ReferenceTransform значение ReferenceTransform.GetRelativeTransform(FAnimationRuntime::GetComponentSpaceTransformRefPose(RefSkeleton, BaseIndex))
2541     Возвращает CurrentTransform.GetRelativeTransform(ReferenceTransform)
2545 Возвращает FTransform::Identity
```

<a id="sym-1322723"></a>

## USkinnedMeshComponent::GetTwistAndSwingAngleOfDeltaRotationFromRefPose

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2548 · function

```
bool USkinnedMeshComponent::GetTwistAndSwingAngleOfDeltaRotationFromRefPose(FName BoneName,float & OutTwistAngle,float & OutSwingAngle) const
```

AST · строки 2548–2589

```
2550 Объявляет — const FReferenceSkeleton& RefSkeleton = GetSkinnedAsset()->GetRefSkeleton();
2551 Объявляет — const int32 BoneIndex = GetBoneIndex(BoneName);
2552 Объявляет — const TArray<FTransform>& Transforms = GetComponentSpaceTransforms();
2555 Если (Transforms.Num() == 0)
2557   Записывает в OutTwistAngle значение OutSwingAngle = 0.f
2558   Возвращает false
2561 Если (BoneIndex != INDEX_NONE && ensureMsgf(BoneIndex < Transforms.Num(), TEXT("Invalid transform access in %s. Index=%d, Num=%d"), *GetPathName(), BoneIndex, Transforms.Num()))
2563   Объявляет — FTransform LocalTransform = GetComponentSpaceTransforms()[BoneIndex];
2564   Объявляет — FTransform ReferenceTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
2565   Объявляет — FName ParentName = GetParentBone(BoneName);
2566   Объявляет — int32 ParentIndex = INDEX_NONE;
2567   Если (ParentName != NAME_None)
2569     Записывает в ParentIndex значение GetBoneIndex(ParentName)
2572   Если (ParentIndex != INDEX_NONE)
2574     Записывает в LocalTransform значение LocalTransform.GetRelativeTransform(GetComponentSpaceTransforms()[ParentIndex])
2577   Объявляет — FQuat Swing, Twist;
2580   Объявляет — FVector TwistAxis = ReferenceTransform.GetRotation().Vector();
2581   Вызывает ensure(TwistAxis.IsNormalized())
2582   Вызывает LocalTransform.GetRotation().ToSwingTwist(TwistAxis, Swing, Twist)
2583   Записывает в OutTwistAngle значение FMath::RadiansToDegrees(Twist.GetAngle())
2584   Записывает в OutSwingAngle значение FMath::RadiansToDegrees(Swing.GetAngle())
2585   Возвращает true
2588 Возвращает false
```

<a id="sym-1322724"></a>

## USkinnedMeshComponent::IsSkinCacheAllowed

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2591 · function

```
bool USkinnedMeshComponent::IsSkinCacheAllowed(int32 LodIdx) const
```

AST · строки 2591–2595

```
2593 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetScene() ? GetScene()->GetFeatureLevel() : GMaxRHIFeatureLevel;
2594 Возвращает IsSkinCacheAllowed(LodIdx, FeatureLevel)
```

<a id="sym-1322725"></a>

## USkinnedMeshComponent::IsSkinCacheAllowed

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2597 · function

```
bool USkinnedMeshComponent::IsSkinCacheAllowed(int32 LodIdx,ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 2597–2646

```
2599 Если (!FGPUSkinCache::IsGPUSkinCacheEnabled(FeatureLevel))
2601   Возвращает false
2604 Если (GetMeshDeformerInstanceForLOD(LodIdx) != nullptr)
2608   Возвращает false
2611 Объявляет — const bool bGlobalDefault = GetSkinCacheDefaultBehavior() == ESkinCacheDefaultBehavior::Inclusive;
2613 Если (!GetSkinnedAsset())
2615   Возвращает bGlobalDefault
2618 Если (FSkeletalMeshRenderData* SkelMeshRenderData = GetSkinnedAsset()->GetResourceForRendering())
2620   Если (SkelMeshRenderData->bSupportRayTracing && FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(FeatureLevel) && IsRayTracingEnabled())
2622     Возвращает true
2626 Объявляет — FSkeletalMeshLODInfo* LodInfo = GetSkinnedAsset()->GetLODInfo(LodIdx);
2627 Если (!LodInfo)
2629   Возвращает bGlobalDefault
2632 Объявляет — bool bLodEnabled = LodInfo->SkinCacheUsage == ESkinCacheUsage::Auto ? bGlobalDefault : LodInfo->SkinCacheUsage == ESkinCacheUsage::Enabled;
2636 Если (!SkinCacheUsage.IsValidIndex(LodIdx))
2638   Возвращает bLodEnabled
2641 Объявляет — bool bComponentEnabled = SkinCacheUsage[LodIdx] == ESkinCacheUsage::Auto ? bLodEnabled : SkinCacheUsage[LodIdx] == ESkinCacheUsage::Enabled;
2645 Возвращает bComponentEnabled
```

<a id="sym-1322726"></a>

## USkinnedMeshComponent::HasMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2648 · function

```
bool USkinnedMeshComponent::HasMeshDeformer() const
```

AST · строки 2648–2651

```
2650 Возвращает GetActiveMeshDeformers().Deformers.Num() > 0
```

<a id="sym-1322727"></a>

## USkinnedMeshComponent::HasMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2653 · function

```
bool USkinnedMeshComponent::HasMeshDeformer(int32 LodIdx) const
```

AST · строки 2653–2666

```
2655 Если (!HasMeshDeformer())
2657   Возвращает false
2660 Объявляет — const FMeshDeformerSet& Set = GetActiveMeshDeformers();
2661 Если (!Set.DeformerIndexForLOD.IsValidIndex(LodIdx))
2663   Возвращает false
2665 Возвращает Set.DeformerIndexForLOD[LodIdx] != INDEX_NONE
```

<a id="sym-1322728"></a>

## USkinnedMeshComponent::GetBoneNames

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2668 · function

```
void USkinnedMeshComponent::GetBoneNames(TArray<FName> & BoneNames)
```

AST · строки 2668–2685

```
2670 Если (GetSkinnedAsset() == nullptr)
2673   Вызывает BoneNames.Empty()
2675 Иначе
2678   Вызывает BoneNames.Empty(GetSkinnedAsset()->GetRefSkeleton().GetNum())
2679   Вызывает BoneNames.AddUninitialized(GetSkinnedAsset()->GetRefSkeleton().GetNum())
2680   Цикл — for (int32 i = 0; i < GetSkinnedAsset()->GetRefSkeleton().GetNum(); i++)
2682     Записывает в BoneNames[i] значение GetSkinnedAsset()->GetRefSkeleton().GetBoneName(i)
```

<a id="sym-1322729"></a>

## USkinnedMeshComponent::BoneIsChildOf

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2688 · function

```
bool USkinnedMeshComponent::BoneIsChildOf(FName BoneName,FName ParentBoneName) const
```

AST · строки 2688–2712

```
2690 Объявляет — bool bResult = false;
2692 Если (GetSkinnedAsset())
2694   Объявляет — const int32 BoneIndex = GetSkinnedAsset()->GetRefSkeleton().FindBoneIndex(BoneName);
2695   Если (BoneIndex == INDEX_NONE)
2697     Вызывает UE_LOGF(LogSkinnedMeshComp, Log, "execBoneIsChildOf: BoneName '%ls' not found in SkeletalMesh '%ls'", *BoneName.ToString(), *GetSkinnedAsset()->GetName())
2698     Возвращает bResult
2701   Объявляет — const int32 ParentBoneIndex = GetSkinnedAsset()->GetRefSkeleton().FindBoneIndex(ParentBoneName);
2702   Если (ParentBoneIndex == INDEX_NONE)
2704     Вызывает UE_LOGF(LogSkinnedMeshComp, Log, "execBoneIsChildOf: ParentBoneName '%ls' not found in SkeletalMesh '%ls'", *ParentBoneName.ToString(), *GetSkinnedAsset()->GetName())
2705     Возвращает bResult
2708   Записывает в bResult значение GetSkinnedAsset()->GetRefSkeleton().BoneIsChildOf(BoneIndex, ParentBoneIndex)
2711 Возвращает bResult
```

<a id="sym-1322730"></a>

## USkinnedMeshComponent::GetRefPosePosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2715 · function

```
FVector USkinnedMeshComponent::GetRefPosePosition(int32 BoneIndex) const
```

AST · строки 2715–2725

```
2717 Если (GetSkinnedAsset() && (BoneIndex >= 0) && (BoneIndex < GetSkinnedAsset()->GetRefSkeleton().GetNum()))
2719   Возвращает GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose()[BoneIndex].GetTranslation()
2721 Иначе
2723   Возвращает FVector::ZeroVector
```

<a id="sym-1322731"></a>

## USkinnedMeshComponent::GetRefPoseTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2727 · function

```
FTransform USkinnedMeshComponent::GetRefPoseTransform(int32 BoneIndex) const
```

AST · строки 2727–2737

```
2729 Если (GetSkinnedAsset() && (BoneIndex >= 0) && (BoneIndex < GetSkinnedAsset()->GetRefSkeleton().GetNum()))
2731   Возвращает GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose()[BoneIndex]
2733 Иначе
2735   Возвращает FTransform::Identity
```

<a id="sym-1322732"></a>

## USkinnedMeshComponent::SetSkeletalMesh

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2739 · function

```
void USkinnedMeshComponent::SetSkeletalMesh(USkeletalMesh * NewMesh,bool bReinitPose)
```

Передаёт управление SetSkinnedAssetAndUpdate с аргументами NewMesh, bReinitPose. Сам вызов записан как отдельная инструкция.

AST · строки 2739–2742

```
2741 Вызывает SetSkinnedAssetAndUpdate(NewMesh, bReinitPose)
```

<a id="sym-1322733"></a>

## USkinnedMeshComponent::GetSkeletalMesh_DEPRECATED

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2744 · function

```
USkeletalMesh * USkinnedMeshComponent::GetSkeletalMesh_DEPRECATED() const
```

AST · строки 2744–2747

```
2746 Возвращает Cast<class USkeletalMesh>(GetSkinnedAsset())
```

<a id="sym-1322734"></a>

## USkinnedMeshComponent::SetSkeletalMesh_DEPRECATED

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2749 · function

```
void USkinnedMeshComponent::SetSkeletalMesh_DEPRECATED(USkeletalMesh * NewMesh)
```

AST · строки 2749–2752

```
2751 Вызывает SetSkinnedAssetAndUpdate(Cast<USkinnedAsset>(NewMesh))
```

<a id="sym-1322735"></a>

## USkinnedMeshComponent::SetSkinnedAssetAndUpdate

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2754 · function

```
void USkinnedMeshComponent::SetSkinnedAssetAndUpdate(USkinnedAsset * InSkinnedAsset,bool)
```

AST · строки 2754–2819

```
2759 Если (InSkinnedAsset == GetSkinnedAsset())
2762   Завершает вызов без значения
2767 Объявляет — FRenderStateRecreator RenderStateRecreator(this);
2771 Вызывает ClearAllSkinWeightProfiles()
2773 Вызывает SetSkinnedAsset(InSkinnedAsset)
2774 Вызывает NotifyIfSkinnedAssetChanged()
2775 Вызывает SetPredictedLODLevel(0)
2778 Цикл — for (auto Iter = FollowerPoseComponents.CreateIterator(); Iter; ++Iter)
2780   Объявляет — TWeakObjectPtr<USkinnedMeshComponent> Comp = (*Iter);
2781   Если (Comp.IsValid() == false)
2783     Вызывает FollowerPoseComponents.RemoveAt(Iter.GetIndex())
2784     Операция — --Iter
2786   Иначе
2788     Вызывает Comp->UpdateLeaderBoneMap()
2793 Если (IsRegistered() || IsPreRegistering())
2795   Вызывает AllocateTransformData()
2796   Вызывает UpdateLeaderBoneMap()
2797   Вызывает InvalidateCachedBounds()
2799   Вызывает ActiveMorphTargets.Empty()
2800   Вызывает MorphTargetWeights.Empty()
2801   Вызывает ExternalMorphWeightData.Empty()
2804 Вызывает PrecachePSOs()
2807 Вызывает CreateMeshDeformerInstances(GetActiveMeshDeformers())
2811 Вызывает RefreshExternalMorphTargetWeights()
2813 Если (IsRegistered() || IsPreRegistering())
2817   Вызывает UpdateLODStatus()
```

<a id="sym-1322736"></a>

## USkinnedMeshComponent::SetSkinnedAsset

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2821 · function

```
void USkinnedMeshComponent::SetSkinnedAsset(class USkinnedAsset * InSkinnedAsset)
```

AST с фрагментами · строки 2821–2827

```
2823 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkinnedAsset = InSkinnedAsset;
2825 Записывает в SkeletalMesh значение Cast<USkeletalMesh>(InSkinnedAsset)
2826 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322737"></a>

## USkinnedMeshComponent::GetSkinnedAsset

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2829 · function

```
USkinnedAsset * USkinnedMeshComponent::GetSkinnedAsset() const
```

AST с фрагментами · строки 2829–2842

```
2831 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS USkinnedAsset* CurrentSkinnedAsset = !SkeletalMesh ? SkinnedAsset : SkeletalMesh;
2833 Ветка препроцессора — #if WITH_EDITOR
2835   Если (KnownSkinnedAsset != CurrentSkinnedAsset)
2837     Вызывает OutdatedKnownSkinnedAssetDetected()
2840 Возвращает CurrentSkinnedAsset
2841 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322738"></a>

## USkinnedMeshComponent::GetActiveMeshDeformers

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2844 · function

```
FMeshDeformerSet USkinnedMeshComponent::GetActiveMeshDeformers() const
```

AST · строки 2844–2955

```
2846 Объявляет — const FSkeletalMeshRenderData* RenderData = GetSkeletalMeshRenderData();
2848 Если (!RenderData || !GetSkinnedAsset())
2852   Возвращает FMeshDeformerSet()
2855 Объявляет — UMeshDeformer* ActiveDeformer = nullptr;
2856 Если (bSetMeshDeformer)
2858   Записывает в ActiveDeformer значение MeshDeformer
2860 Иначе
2862   Записывает в ActiveDeformer значение GetSkinnedAsset()->GetDefaultMeshDeformer()
2865 Объявляет — const bool bIsDeformerRequestedByUser = ActiveDeformer != nullptr;
2869 Объявляет — EShaderPlatform ShaderPlatformToCheck = GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel];
2870 Если (GetScene())
2872   Записывает в ShaderPlatformToCheck значение GetScene()->GetShaderPlatform()
2875 Объявляет — const bool bIsDeformerRequiredForUBI = FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences(ShaderPlatformToCheck);
2877 Если (!bIsDeformerRequestedByUser)
2879   Объявляет — bool bShouldStillUseMeshDeformer = false;
2881   Если (bAlwaysUseMeshDeformer)
2883     Записывает в bShouldStillUseMeshDeformer значение true
2885   Иначе
2885     Если (bIsDeformerRequiredForUBI)
2887       Объявляет — bool bMeshUsesUBI = false;
2888       Перебор — for (const FSkeletalMeshLODRenderData& LODRenderData : RenderData->LODRenderData)
2890         Если (LODRenderData.IsDataReady() && LODRenderData.SkinWeightVertexBuffer.GetBoneInfluenceType() == UnlimitedBoneInfluence)
2893           Записывает в bMeshUsesUBI значение true
2894           Выходит из ближайшего цикла или switch — break;
2898       Если (bMeshUsesUBI)
2900         Записывает в bShouldStillUseMeshDeformer значение true
2904   Если (bShouldStillUseMeshDeformer)
2906     Объявляет — static IMeshDeformerProvider* MeshDeformerProvider = IMeshDeformerProvider::Get();
2908     Если (MeshDeformerProvider)
2910       Объявляет — IMeshDeformerProvider::FDefaultMeshDeformerSetup Setup;
2911       Записывает в Setup.bIsRequestingDeformer значение true
2913       Записывает в ActiveDeformer значение MeshDeformerProvider->GetDefaultMeshDeformer(Setup)
2914       Если (!ActiveDeformer)
2916         Вызывает UE_LOGF(LogSkinnedMeshComp, Error, "Failed to fetch default mesh deformer for a mesh that requires it: %ls. " "Ensure DefaultDeformer is set to a valid Deformer Graph asset in the project settings", *GetSkinnedAsset()->GetPathName())
2923 Если (!ActiveDeformer)
2925   Возвращает FMeshDeformerSet()
2929 Объявляет — FMeshDeformerSet Result;
2930 Вызывает Result.Deformers.Empty(1)
2931 Вызывает Result.Deformers.Add(ActiveDeformer)
2933 Объявляет — const int32 NumLODs = GetSkinnedAsset()->GetLODNum();
2934 Объявляет — const int32 MaxLOD = GetMeshDeformerMaxLOD();
2937 Вызывает Result.DeformerIndexForLOD.Empty(RenderData->LODRenderData.Num())
2938 Вызывает Result.DeformerIndexForLOD.AddUninitialized(RenderData->LODRenderData.Num())
2940 Цикл — for (int32 Index = 0; Index < RenderData->LODRenderData.Num(); Index++)
2942   Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[Index];
2943   Объявляет — const bool bRequiredForUBI = bIsDeformerRequiredForUBI && LODRenderData.SkinWeightVertexBuffer.GetBoneInfluenceType() == UnlimitedBoneInfluence;
2945   Объявляет — const bool bAllowedByMaxLOD = Index <= MaxLOD;
2947   Объявляет — const bool bAllowedByLODInfo = Index >= NumLODs || GetSkinnedAsset()->GetLODInfo(Index)->bAllowMeshDeformer;
2950   Объявляет — const bool bDeformerEnabledForThisLOD = bRequiredForUBI || ((bIsDeformerRequestedByUser || bAlwaysUseMeshDeformer) && bAllowedByMaxLOD && bAllowedByLODInfo);
2951   Записывает в Result.DeformerIndexForLOD[Index] значение bDeformerEnabledForThisLOD ? 0 : INDEX_NONE
2954 Возвращает Result
```

<a id="sym-1322739"></a>

## USkinnedMeshComponent::CreateMeshDeformerInstances

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2957 · function

```
void USkinnedMeshComponent::CreateMeshDeformerInstances(const FMeshDeformerSet & DeformerSet)
```

AST · строки 2957–2975

```
2959 Вызывает ReleaseMeshDeformerInstances()
2962 Вызывает check(DeformerSet.Deformers.Num() <= 1)
2963 Объявляет — UMeshDeformer* ActiveMeshDeformer = DeformerSet.Deformers.Num() > 0 ? DeformerSet.Deformers[0] : nullptr;
2965 Объявляет — UMeshDeformerInstance* MeshDeformerInstance = ActiveMeshDeformer ? ActiveMeshDeformer->CreateInstance(this, MeshDeformerInstanceSettings) : nullptr;
2967 Записывает в MeshDeformerInstances значение FMeshDeformerInstanceSet()
2968 Если (MeshDeformerInstance)
2970   Вызывает MeshDeformerInstances.DeformerInstances.Empty(1)
2971   Вызывает MeshDeformerInstances.DeformerInstances.Add(MeshDeformerInstance)
2973   Записывает в MeshDeformerInstances.InstanceIndexForLOD значение DeformerSet.DeformerIndexForLOD
```

<a id="sym-1322740"></a>

## USkinnedMeshComponent::ReleaseMeshDeformerInstances

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2977 · function

```
void USkinnedMeshComponent::ReleaseMeshDeformerInstances()
```

AST · строки 2977–2986

```
2979 Перебор — for (UMeshDeformerInstance* MeshDeformerInstance : MeshDeformerInstances.DeformerInstances)
2981   Если (MeshDeformerInstance != nullptr)
2983     Вызывает MeshDeformerInstance->ReleaseResources()
```

<a id="sym-1322741"></a>

## USkinnedMeshComponent::GetMeshDeformerInstance

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2988 · function

```
UMeshDeformerInstance * USkinnedMeshComponent::GetMeshDeformerInstance() const
```

AST · строки 2988–2991

```
2990 Возвращает MeshDeformerInstances.DeformerInstances.Num() > 0 ? MeshDeformerInstances.DeformerInstances[0]->GetInstanceForSourceDeformer() : nullptr
```

<a id="sym-1322742"></a>

## USkinnedMeshComponent::GetMeshDeformerInstanceSettings

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2993 · function

```
UMeshDeformerInstanceSettings * USkinnedMeshComponent::GetMeshDeformerInstanceSettings() const
```

AST · строки 2993–2996

```
2995 Возвращает MeshDeformerInstanceSettings
```

<a id="sym-1322743"></a>

## USkinnedMeshComponent::GetMeshDeformerInstanceForLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 2998 · function

```
UMeshDeformerInstance * USkinnedMeshComponent::GetMeshDeformerInstanceForLOD(int32 LODIndex) const
```

AST · строки 2998–3014

```
3000 Если (!MeshDeformerInstances.InstanceIndexForLOD.IsValidIndex(LODIndex))
3002   Возвращает nullptr
3005 Объявляет — const int8 InstanceIndex = MeshDeformerInstances.InstanceIndexForLOD[LODIndex];
3006 Если (InstanceIndex == INDEX_NONE)
3009   Возвращает nullptr
3012 Вызывает check(MeshDeformerInstances.DeformerInstances.IsValidIndex(InstanceIndex))
3013 Возвращает MeshDeformerInstances.DeformerInstances[InstanceIndex]
```

<a id="sym-1322744"></a>

## USkinnedMeshComponent::SetMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3016 · function

```
void USkinnedMeshComponent::SetMeshDeformer(bool bInSetMeshDeformer,UMeshDeformer * InMeshDeformer)
```

AST · строки 3016–3032

```
3018 Записывает в bSetMeshDeformer значение bInSetMeshDeformer
3019 Записывает в MeshDeformer значение InMeshDeformer
3021 Объявляет — const FMeshDeformerSet ActiveDeformers = GetActiveMeshDeformers();
3024 Вызывает check(ActiveDeformers.Deformers.Num() <= 1)
3025 Объявляет — UMeshDeformer* ActiveMeshDeformer = ActiveDeformers.Deformers.Num() > 0 ? ActiveDeformers.Deformers[0] : nullptr;
3027 Записывает в MeshDeformerInstanceSettings значение ActiveMeshDeformer ? ActiveMeshDeformer->CreateSettingsInstance(this) : nullptr
3029 Вызывает CreateMeshDeformerInstances(ActiveDeformers)
3031 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322745"></a>

## USkinnedMeshComponent::SetMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3034 · function

```
void USkinnedMeshComponent::SetMeshDeformer(UMeshDeformer * InMeshDeformer)
```

Передаёт управление SetMeshDeformer с аргументами true, InMeshDeformer. Сам вызов записан как отдельная инструкция.

AST · строки 3034–3037

```
3036 Вызывает SetMeshDeformer(true, InMeshDeformer)
```

<a id="sym-1322746"></a>

## USkinnedMeshComponent::UnsetMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3039 · function

```
void USkinnedMeshComponent::UnsetMeshDeformer()
```

Передаёт управление SetMeshDeformer с аргументами false, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 3039–3042

```
3041 Вызывает SetMeshDeformer(false, nullptr)
```

<a id="sym-1322747"></a>

## USkinnedMeshComponent::SetAlwaysUseMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3044 · function

```
void USkinnedMeshComponent::SetAlwaysUseMeshDeformer(bool bShouldAlwaysUseMeshDeformer)
```

AST · строки 3044–3049

```
3046 Записывает в bAlwaysUseMeshDeformer значение bShouldAlwaysUseMeshDeformer
3048 Вызывает SetMeshDeformer(bSetMeshDeformer, MeshDeformer)
```

<a id="sym-1322748"></a>

## USkinnedMeshComponent::GetAlwaysUseMeshDeformer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3051 · function

```
bool USkinnedMeshComponent::GetAlwaysUseMeshDeformer() const
```

AST · строки 3051–3054

```
3053 Возвращает bAlwaysUseMeshDeformer
```

<a id="sym-1322749"></a>

## USkinnedMeshComponent::GetMeshDeformerMaxLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3063 · function

```
int32 USkinnedMeshComponent::GetMeshDeformerMaxLOD() const
```

AST · строки 3063–3067

```
3065 Объявляет — int32 MaxLod = CVarMeshDeformerMaxLod.GetValueOnGameThread();
3066 Возвращает MaxLod >= 0 ? MaxLod : GetNumLODs() - 1
```

<a id="sym-1322750"></a>

## USkinnedMeshComponent::RequestReadbackRenderGeometry

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3070 · function

```
bool USkinnedMeshComponent::RequestReadbackRenderGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

AST · строки 3070–3088

```
3072 Если (!IsInGameThread())
3074   Возвращает false
3078 Если (!HasMeshDeformer())
3080   Возвращает false
3084 Вызывает GeometryReadbackRequests.Add(MoveTemp(InRequest))
3085 Вызывает MarkRenderDynamicDataDirty()
3087 Возвращает true
```

<a id="sym-1322751"></a>

## USkinnedMeshComponent::GetSkeletalMeshRenderData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3091 · function

```
FSkeletalMeshRenderData * USkinnedMeshComponent::GetSkeletalMeshRenderData() const
```

Возвращает результат FSkinnedMeshComponentHelper::GetSkeletalMeshRenderData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3091–3094

```
3093 Возвращает FSkinnedMeshComponentHelper::GetSkeletalMeshRenderData(*this)
```

<a id="sym-1322752"></a>

## USkinnedMeshComponent::GetUpdateClothSimulationData_AnyThread

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3096 · function

```
void USkinnedMeshComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutClothBlendWeight) const
```

AST · строки 3096–3101

```
3098 Вызывает OutClothSimulData.Reset()
3099 Записывает в OutLocalToWorld значение FMatrix::Identity
3100 Записывает в OutClothBlendWeight значение 0.f
```

<a id="sym-1322753"></a>

## USkinnedMeshComponent::AllocateTransformData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3103 · function

```
bool USkinnedMeshComponent::AllocateTransformData()
```

AST · строки 3103–3161

```
3105 Вызывает LLM_SCOPE_BYNAME(TEXT("SkeletalMesh/TransformData"))
3108 Если (GetSkinnedAsset() != nullptr && LeaderPoseComponent == nullptr )
3110   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetSkinnedAsset()->GetPackage(), ELLMTagSet::Assets)
3111   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UWorld::StaticClass(), ELLMTagSet::AssetClasses)
3112   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UWorld::StaticClass()->GetFName(), GetSkinnedAsset()->GetPackage()->GetFName())
3114   Объявляет — const int32 NumBones = GetSkinnedAsset()->GetRefSkeleton().GetNum();
3116   Если (GetNumComponentSpaceTransforms() != NumBones)
3118     Цикл — for (int32 BaseIndex = 0; BaseIndex < 2; ++BaseIndex)
3120       Вызывает ComponentSpaceTransformsArray[BaseIndex].Empty(NumBones)
3121       Вызывает ComponentSpaceTransformsArray[BaseIndex].AddUninitialized(NumBones)
3123       Цикл — for (int32 I = 0; I < NumBones; ++I)
3125         Вызывает ComponentSpaceTransformsArray[BaseIndex][I].SetIdentity()
3128       Вызывает BoneVisibilityStates[BaseIndex].Empty(NumBones)
3129       Если (NumBones)
3131         Вызывает BoneVisibilityStates[BaseIndex].AddUninitialized(NumBones)
3132         Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
3134           Записывает в BoneVisibilityStates[BaseIndex][BoneIndex] значение BVS_Visible
3141     Записывает в bHasValidBoneTransform значение false
3144     Если (!bDoubleBufferedComponentSpaceTransforms)
3146       Записывает в PreviousComponentSpaceTransformsArray значение ComponentSpaceTransformsArray[0]
3147       Записывает в PreviousBoneVisibilityStates значение BoneVisibilityStates[0]
3152   Возвращает true
3156 Вызывает ComponentSpaceTransformsArray[0].Empty()
3157 Вызывает ComponentSpaceTransformsArray[1].Empty()
3158 Вызывает PreviousComponentSpaceTransformsArray.Empty()
3160 Возвращает false
```

<a id="sym-1322754"></a>

## USkinnedMeshComponent::DeallocateTransformData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3163 · function

```
void USkinnedMeshComponent::DeallocateTransformData()
```

AST · строки 3163–3171

```
3165 Вызывает ComponentSpaceTransformsArray[0].Empty()
3166 Вызывает ComponentSpaceTransformsArray[1].Empty()
3167 Вызывает PreviousComponentSpaceTransformsArray.Empty()
3168 Вызывает BoneVisibilityStates[0].Empty()
3169 Вызывает BoneVisibilityStates[1].Empty()
3170 Вызывает PreviousBoneVisibilityStates.Empty()
```

<a id="sym-1322755"></a>

## USkinnedMeshComponent::SetPhysicsAsset

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3173 · function

```
void USkinnedMeshComponent::SetPhysicsAsset(class UPhysicsAsset * InPhysicsAsset,bool bForceReInit)
```

Выполняет присваивание PhysicsAssetOverride из InPhysicsAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3173–3176

```
3175 Записывает в PhysicsAssetOverride значение InPhysicsAsset
```

<a id="sym-1322756"></a>

## USkinnedMeshComponent::SetLeaderPoseComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3178 · function

```
void USkinnedMeshComponent::SetLeaderPoseComponent(class USkinnedMeshComponent * NewLeaderBoneComponent,bool bForceUpdate,bool bInFollowerShouldTickPose)
```

AST · строки 3178–3296

```
3181 Если (!bForceUpdate && NewLeaderBoneComponent == LeaderPoseComponent)
3183   Завершает вызов без значения
3186 Записывает в bFollowerShouldTickPose значение bInFollowerShouldTickPose
3188 Объявляет — USkinnedMeshComponent* OldLeaderPoseComponent = LeaderPoseComponent.Get();
3189 Объявляет — USkinnedMeshComponent* ValidNewLeaderPose = NewLeaderBoneComponent;
3192 Если (ValidNewLeaderPose)
3197   Объявляет — USkinnedMeshComponent* Iterator = ValidNewLeaderPose;
3198   Цикл с условием — while (Iterator->LeaderPoseComponent.IsValid())
3200     Записывает в ValidNewLeaderPose значение Iterator->LeaderPoseComponent.Get()
3201     Записывает в Iterator значение ValidNewLeaderPose
3204     Если (Iterator == this)
3206       Вызывает ensureAlwaysMsgf(false, TEXT("SetLeaderPoseComponent detected loop (the input Leader pose chain point to itself. (%s <- %s)). Aborting... "), *GetNameSafe(NewLeaderBoneComponent), *GetNameSafe(this))
3209       Записывает в ValidNewLeaderPose значение nullptr
3210       Выходит из ближайшего цикла или switch — break;
3215   Если (ValidNewLeaderPose)
3218     Вызывает UE_CLOGF(ValidNewLeaderPose == NewLeaderBoneComponent, LogSkinnedMeshComp, Verbose, "LeaderPoseComponent chain is detected (%ls). We re-route to top-most LeaderPoseComponent (%ls)", *GetNameSafe(ValidNewLeaderPose), *GetNameSafe(NewLeaderBoneComponent))
3225 Записывает в LeaderPoseComponent значение ValidNewLeaderPose
3226 Если (ValidNewLeaderPose)
3228   Объявляет — bool bAddNew = true;
3231   Цикл — for (auto Iter = ValidNewLeaderPose->FollowerPoseComponents.CreateIterator(); Iter; ++Iter)
3233     Объявляет — TWeakObjectPtr<USkinnedMeshComponent> Comp = (*Iter);
3234     Если (Comp.IsValid() == false)
3237       Вызывает ValidNewLeaderPose->FollowerPoseComponents.RemoveAt(Iter.GetIndex())
3238       Операция — --Iter
3241     Иначе
3241       Если (Comp.Get() == this)
3243         Записывает в bAddNew значение false
3247   Если (bAddNew)
3249     Вызывает ValidNewLeaderPose->AddFollowerPoseComponent(this)
3253   Вызывает PrimaryComponentTick.AddPrerequisite(ValidNewLeaderPose, ValidNewLeaderPose->PrimaryComponentTick)
3256 Если ((OldLeaderPoseComponent != nullptr) && (OldLeaderPoseComponent != ValidNewLeaderPose))
3258   Вызывает OldLeaderPoseComponent->RemoveFollowerPoseComponent(this)
3261   Если (GetAttachParent() != OldLeaderPoseComponent)
3264     Вызывает PrimaryComponentTick.RemovePrerequisite(OldLeaderPoseComponent, OldLeaderPoseComponent->PrimaryComponentTick)
3268 Вызывает AllocateTransformData()
3269 Вызывает RecreatePhysicsState()
3270 Вызывает UpdateLeaderBoneMap()
3273 Если (ValidNewLeaderPose)
3277   Если (FollowerPoseComponents.Num() > 0)
3279     Вызывает UE_LOGF(LogSkinnedMeshComp, Verbose, "LeaderPoseComponent chain is detected (%ls). We re-route all children to new LeaderPoseComponent (%ls)", *GetNameSafe(this), *GetNameSafe(ValidNewLeaderPose))
3284     Объявляет — const int32 NumFollowers = FollowerPoseComponents.Num();
3285     Цикл — for (int32 FollowerIndex = NumFollowers - 1; FollowerIndex >= 0; FollowerIndex--)
3287       Если (USkinnedMeshComponent* FollowerComp = FollowerPoseComponents[FollowerIndex].Get())
3289         Вызывает FollowerComp->SetLeaderPoseComponent(ValidNewLeaderPose)
3294   Вызывает UpdateFollowerComponent()
```

<a id="sym-1322757"></a>

## USkinnedMeshComponent::GetFollowerPoseComponents

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3298 · function

```
const TArray<TWeakObjectPtr<USkinnedMeshComponent>> & USkinnedMeshComponent::GetFollowerPoseComponents() const
```

Границы Ctags · строки 3298–3301

```
3300 Возвращает FollowerPoseComponents
```

<a id="sym-1322758"></a>

## USkinnedMeshComponent::AddFollowerPoseComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3303 · function

```
void USkinnedMeshComponent::AddFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

Передаёт управление FollowerPoseComponents.AddUnique с аргументами SkinnedMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 3303–3306

```
3305 Вызывает FollowerPoseComponents.AddUnique(SkinnedMeshComponent)
```

<a id="sym-1322759"></a>

## USkinnedMeshComponent::RemoveFollowerPoseComponent

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3308 · function

```
void USkinnedMeshComponent::RemoveFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

Передаёт управление FollowerPoseComponents.Remove с аргументами SkinnedMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 3308–3311

```
3310 Вызывает FollowerPoseComponents.Remove(SkinnedMeshComponent)
```

<a id="sym-1322760"></a>

## USkinnedMeshComponent::InvalidateCachedBounds

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3313 · function

```
void USkinnedMeshComponent::InvalidateCachedBounds()
```

AST · строки 3313–3339

```
3315 Записывает в bCachedLocalBoundsUpToDate значение false
3316 Записывает в bCachedWorldSpaceBoundsUpToDate значение false
3318 Перебор — for (const TWeakObjectPtr<USkinnedMeshComponent>& SkinnedMeshComp : FollowerPoseComponents)
3320   Если (USkinnedMeshComponent* SkinnedMeshCompPtr = SkinnedMeshComp.Get())
3322     Записывает в SkinnedMeshCompPtr->bCachedLocalBoundsUpToDate значение false
3323     Записывает в SkinnedMeshCompPtr->bCachedWorldSpaceBoundsUpToDate значение false
3328 Объявляет — const TArray<USceneComponent*>& AttachedComps = GetAttachChildren();
3329 Перебор — for (USceneComponent* ChildComp : AttachedComps)
3331   Если (USkinnedMeshComponent* SkinnedChild = Cast<USkinnedMeshComponent>(ChildComp))
3333     Если (SkinnedChild->bCachedLocalBoundsUpToDate)
3335       Вызывает SkinnedChild->InvalidateCachedBounds()
```

<a id="sym-1322761"></a>

## USkinnedMeshComponent::RefreshFollowerComponents

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3341 · function

```
void USkinnedMeshComponent::RefreshFollowerComponents()
```

AST · строки 3341–3354

```
3343 Перебор — for (const TWeakObjectPtr<USkinnedMeshComponent>& MeshComp : FollowerPoseComponents)
3345   Если (USkinnedMeshComponent* MeshCompPtr = MeshComp.Get())
3348     Вызывает MeshCompPtr->UpdateChildTransforms(EUpdateTransformFlags::OnlyUpdateIfUsingSocket)
3350     Вызывает MeshCompPtr->MarkRenderDynamicDataDirty()
3351     Вызывает MeshCompPtr->MarkRenderTransformDirty()
```

<a id="sym-1322762"></a>

## USkinnedMeshComponent::SetForceWireframe

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3356 · function

```
void USkinnedMeshComponent::SetForceWireframe(bool InForceWireframe)
```

AST · строки 3356–3363

```
3358 Если (bForceWireframe != InForceWireframe)
3360   Записывает в bForceWireframe значение InForceWireframe
3361   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322763"></a>

## USkinnedMeshComponent::GetDefaultOverlayMaterial

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3365 · function

```
UMaterialInterface * USkinnedMeshComponent::GetDefaultOverlayMaterial() const
```

AST · строки 3365–3372

```
3367 Если (GetSkinnedAsset())
3369   Возвращает GetSkinnedAsset()->GetOverlayMaterial()
3371 Возвращает nullptr
```

<a id="sym-1322764"></a>

## USkinnedMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3374 · function

```
float USkinnedMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance() const
```

AST · строки 3374–3381

```
3376 Если (GetSkinnedAsset())
3378   Возвращает GetSkinnedAsset()->GetOverlayMaterialMaxDrawDistance()
3380 Возвращает 0.f
```

<a id="sym-1322765"></a>

## USkinnedMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3383 · function

```
void USkinnedMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

Передаёт управление FSkinnedMeshComponentHelper::GetDefaultMaterialSlotsOverlayMaterial с аргументами *this, OutMaterialSlotOverlayMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 3383–3386

```
3385 Вызывает FSkinnedMeshComponentHelper::GetDefaultMaterialSlotsOverlayMaterial(*this, OutMaterialSlotOverlayMaterials)
```

<a id="sym-1322766"></a>

## USkinnedMeshComponent::SetSectionPreview

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3389 · function

```
void USkinnedMeshComponent::SetSectionPreview(int32 InSectionIndexPreview)
```

AST · строки 3389–3396

```
3391 Если (SectionIndexPreview != InSectionIndexPreview)
3393   Записывает в SectionIndexPreview значение InSectionIndexPreview
3394   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322767"></a>

## USkinnedMeshComponent::SetMaterialPreview

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3398 · function

```
void USkinnedMeshComponent::SetMaterialPreview(int32 InMaterialIndexPreview)
```

AST · строки 3398–3405

```
3400 Если (MaterialIndexPreview != InMaterialIndexPreview)
3402   Записывает в MaterialIndexPreview значение InMaterialIndexPreview
3403   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322768"></a>

## USkinnedMeshComponent::SetSelectedEditorSection

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3407 · function

```
void USkinnedMeshComponent::SetSelectedEditorSection(int32 InSelectedEditorSection)
```

AST · строки 3407–3414

```
3409 Если (SelectedEditorSection != InSelectedEditorSection)
3411   Записывает в SelectedEditorSection значение InSelectedEditorSection
3412   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322769"></a>

## USkinnedMeshComponent::SetSelectedEditorMaterial

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3416 · function

```
void USkinnedMeshComponent::SetSelectedEditorMaterial(int32 InSelectedEditorMaterial)
```

AST · строки 3416–3423

```
3418 Если (SelectedEditorMaterial != InSelectedEditorMaterial)
3420   Записывает в SelectedEditorMaterial значение InSelectedEditorMaterial
3421   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322770"></a>

## USkinnedMeshComponent::FindMorphTarget

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3427 · function

```
UMorphTarget * USkinnedMeshComponent::FindMorphTarget(FName MorphTargetName) const
```

AST · строки 3427–3435

```
3429 Если (GetSkinnedAsset() != nullptr )
3431   Возвращает GetSkinnedAsset()->FindMorphTarget(MorphTargetName)
3434 Возвращает nullptr
```

<a id="sym-1322771"></a>

## USkinnedMeshComponent::GetMissingLeaderBoneRelativeTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3437 · function

```
bool USkinnedMeshComponent::GetMissingLeaderBoneRelativeTransform(int32 InBoneIndex,FMissingLeaderBoneCacheEntry & OutInfo) const
```

AST · строки 3437–3468

```
3439 Объявляет — const FReferenceSkeleton& FollowerRefSkeleton = GetSkinnedAsset()->GetRefSkeleton();
3440 Вызывает check(FollowerRefSkeleton.IsValidIndex(InBoneIndex))
3441 Объявляет — const TArray<FTransform>& BoneSpaceRefPoseTransforms = FollowerRefSkeleton.GetRefBonePose();
3443 Записывает в OutInfo.CommonAncestorBoneIndex значение INDEX_NONE
3444 Записывает в OutInfo.RelativeTransform значение FTransform::Identity
3446 Объявляет — FTransform RelativeTransform = BoneSpaceRefPoseTransforms[InBoneIndex];
3450 Объявляет — int32 CommonAncestorBoneIndex = InBoneIndex;
3451 Цикл с условием — while(CommonAncestorBoneIndex != INDEX_NONE)
3453   Записывает в CommonAncestorBoneIndex значение FollowerRefSkeleton.GetParentIndex(CommonAncestorBoneIndex)
3454   Если (CommonAncestorBoneIndex != INDEX_NONE)
3456     Записывает в OutInfo.CommonAncestorBoneIndex значение GetLeaderBoneMap()[CommonAncestorBoneIndex]
3457     Если (OutInfo.CommonAncestorBoneIndex != INDEX_NONE)
3459       Записывает в OutInfo.RelativeTransform значение RelativeTransform
3460       Возвращает true
3463     Записывает в RelativeTransform значение RelativeTransform * BoneSpaceRefPoseTransforms[CommonAncestorBoneIndex]
3467 Возвращает false
```

<a id="sym-1322772"></a>

## USkinnedMeshComponent::UpdateLeaderBoneMap

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3470 · function

```
void USkinnedMeshComponent::UpdateLeaderBoneMap()
```

AST · строки 3470–3523

```
3472 Вызывает GetMutableLeaderBoneMap().Reset()
3473 Вызывает MissingLeaderBoneMap.Reset()
3475 Если (GetSkinnedAsset())
3477   Если (USkinnedMeshComponent* LeaderPoseComponentPtr = LeaderPoseComponent.Get())
3479     Если (USkinnedAsset* LeaderMesh = LeaderPoseComponentPtr->GetSkinnedAsset())
3481       Объявляет — const FReferenceSkeleton& FollowerRefSkeleton = GetSkinnedAsset()->GetRefSkeleton();
3482       Объявляет — const FReferenceSkeleton& LeaderRefSkeleton = LeaderMesh->GetRefSkeleton();
3484       Вызывает LeaderBoneMap.AddUninitialized(FollowerRefSkeleton.GetNum())
3485       Если (GetSkinnedAsset() == LeaderMesh)
3488         Цикл — for (int32 BoneIndex = 0; BoneIndex < LeaderBoneMap.Num(); BoneIndex++)
3490           Записывает в LeaderBoneMap[BoneIndex] значение BoneIndex
3493       Иначе
3495         Цикл — for (int32 BoneIndex = 0; BoneIndex < LeaderBoneMap.Num(); BoneIndex++)
3497           Объявляет — const FName BoneName = FollowerRefSkeleton.GetBoneName(BoneIndex);
3498           Записывает в LeaderBoneMap[BoneIndex] значение LeaderRefSkeleton.FindBoneIndex(BoneName)
3504         Перебор — for(USkeletalMeshSocket* Socket : GetSkinnedAsset()->GetActiveSocketList())
3506           Объявляет — int32 BoneIndex = FollowerRefSkeleton.FindBoneIndex(Socket->BoneName);
3507           Объявляет — int32 LeaderBoneIndex = LeaderRefSkeleton.FindBoneIndex(Socket->BoneName);
3508           Если (BoneIndex != INDEX_NONE && LeaderBoneIndex == INDEX_NONE)
3510             Объявляет — FMissingLeaderBoneCacheEntry MissingBoneInfo;
3511             Если (GetMissingLeaderBoneRelativeTransform(BoneIndex, MissingBoneInfo))
3513               Вызывает MissingLeaderBoneMap.Add(BoneIndex, MissingBoneInfo)
3522 Обновляет LeaderBoneMapCacheCount операцией += с 1
```

<a id="sym-1322773"></a>

## USkinnedMeshComponent::GetSocketTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3525 · function

```
FTransform USkinnedMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 3525–3589

```
3529 Объявляет — FTransform OutSocketTransform = GetComponentTransform();
3531 Если (InSocketName != NAME_None)
3533   Объявляет — int32 SocketBoneIndex;
3534   Объявляет — FTransform SocketLocalTransform;
3535   Объявляет — USkeletalMeshSocket const* const Socket = GetSocketInfoByName(InSocketName, SocketLocalTransform, SocketBoneIndex);
3537   Если (Socket)
3539     Если (TransformSpace == RTS_ParentBoneSpace)
3542       Возвращает SocketLocalTransform
3545     Если (SocketBoneIndex != INDEX_NONE)
3547       Объявляет — FTransform BoneTransform = GetBoneTransform(SocketBoneIndex);
3548       Записывает в OutSocketTransform значение SocketLocalTransform * BoneTransform
3551   Иначе
3553     Объявляет — int32 BoneIndex = GetBoneIndex(InSocketName);
3554     Если (BoneIndex != INDEX_NONE)
3556       Записывает в OutSocketTransform значение GetBoneTransform(BoneIndex)
3558       Если (TransformSpace == RTS_ParentBoneSpace)
3560         Объявляет — FName ParentBone = GetParentBone(InSocketName);
3561         Объявляет — int32 ParentIndex = GetBoneIndex(ParentBone);
3562         Если (ParentIndex != INDEX_NONE)
3564           Возвращает OutSocketTransform.GetRelativeTransform(GetBoneTransform(ParentIndex))
3566         Возвращает OutSocketTransform.GetRelativeTransform(GetComponentTransform())
3572 Выбор ветви — switch(TransformSpace)
3574   Ветка RTS_Actor
3576     Если ( AActor* Actor = GetOwner() )
3578       Возвращает OutSocketTransform.GetRelativeTransform( Actor->GetTransform() )
3580     Выходит из ближайшего цикла или switch — break;
3582   Ветка RTS_Component
3584     Возвращает OutSocketTransform.GetRelativeTransform( GetComponentTransform() )
3588 Возвращает OutSocketTransform
```

<a id="sym-1322774"></a>

## USkinnedMeshComponent::GetSocketInfoByName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3591 · function

```
class:USkeletalMeshSocket const * USkinnedMeshComponent::GetSocketInfoByName(FName InSocketName,FTransform & OutTransform,int32 & OutBoneIndex) const
```

AST · строки 3591–3618

```
3593 Объявляет — const FName* OverrideSocket = SocketOverrideLookup.Find(InSocketName);
3594 Объявляет — const FName OverrideSocketName = OverrideSocket ? *OverrideSocket : InSocketName;
3596 Объявляет — USkeletalMeshSocket const* Socket = nullptr;
3598 Если (GetSkinnedAsset())
3600   Объявляет — int32 SocketIndex;
3601   Записывает в Socket значение GetSkinnedAsset()->FindSocketInfo(OverrideSocketName, OutTransform, OutBoneIndex, SocketIndex)
3603 Иначе
3605   Если (OverrideSocket)
3607     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetSocketInfoByName(%ls -> override To %ls): No SkeletalMesh for Component(%ls) Actor(%ls)", *InSocketName.ToString(), *OverrideSocketName.ToString(), *GetName(), *GetFullNameSafe(GetOuter()))
3610   Иначе
3612     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetSocketInfoByName(%ls): No SkeletalMesh for Component(%ls) Actor(%ls)", *OverrideSocketName.ToString(), *GetName(), *GetFullNameSafe(GetOuter()))
3617 Возвращает Socket
```

<a id="sym-1322775"></a>

## USkinnedMeshComponent::GetSocketByName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3620 · function

```
class:USkeletalMeshSocket const * USkinnedMeshComponent::GetSocketByName(FName InSocketName) const
```

AST · строки 3620–3646

```
3622 Объявляет — const FName* OverrideSocket = SocketOverrideLookup.Find(InSocketName);
3623 Объявляет — const FName OverrideSocketName = OverrideSocket ? *OverrideSocket : InSocketName;
3625 Объявляет — USkeletalMeshSocket const* Socket = nullptr;
3627 Если (GetSkinnedAsset())
3629   Записывает в Socket значение GetSkinnedAsset()->FindSocket(OverrideSocketName)
3631 Иначе
3633   Если (OverrideSocket)
3635     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetSocketByName(%ls -> override To %ls): No SkeletalMesh for Component(%ls) Actor(%ls)", *InSocketName.ToString(), *OverrideSocketName.ToString(), *GetName(), *GetFullNameSafe(GetOuter()))
3638   Иначе
3640     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "GetSocketByName(%ls): No SkeletalMesh for Component(%ls) Actor(%ls)", *OverrideSocketName.ToString(), *GetName(), *GetFullNameSafe(GetOuter()))
3645 Возвращает Socket
```

<a id="sym-1322776"></a>

## USkinnedMeshComponent::AddSocketOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3648 · function

```
void USkinnedMeshComponent::AddSocketOverride(FName SourceSocketName,FName OverrideSocketName,bool bWarnHasOverrided)
```

AST · строки 3648–3666

```
3650 Если (FName* FoundName = SocketOverrideLookup.Find(SourceSocketName))
3652   Если (*FoundName != OverrideSocketName)
3654     Если (bWarnHasOverrided)
3656       Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "AddSocketOverride(%ls, %ls): Component(%ls) Actor(%ls) has already defined an override for socket(%ls), replacing %ls as override", *SourceSocketName.ToString(), *OverrideSocketName.ToString(), *GetName(), *GetNameSafe(GetOuter()), *SourceSocketName.ToString(), *(FoundName->ToString()))
3659     Записывает в *FoundName значение OverrideSocketName
3662 Иначе
3664   Вызывает SocketOverrideLookup.Add(SourceSocketName, OverrideSocketName)
```

<a id="sym-1322777"></a>

## USkinnedMeshComponent::RemoveSocketOverrides

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3668 · function

```
void USkinnedMeshComponent::RemoveSocketOverrides(FName SourceSocketName)
```

Передаёт управление SocketOverrideLookup.Remove с аргументами SourceSocketName. Сам вызов записан как отдельная инструкция.

AST · строки 3668–3671

```
3670 Вызывает SocketOverrideLookup.Remove(SourceSocketName)
```

<a id="sym-1322778"></a>

## USkinnedMeshComponent::RemoveAllSocketOverrides

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3673 · function

```
void USkinnedMeshComponent::RemoveAllSocketOverrides()
```

Передаёт управление SocketOverrideLookup.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3673–3676

```
3675 Вызывает SocketOverrideLookup.Reset()
```

<a id="sym-1322779"></a>

## USkinnedMeshComponent::OnChildAttached

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3678 · function

```
void USkinnedMeshComponent::OnChildAttached(USceneComponent * ChildComponent)
```

AST · строки 3678–3682

```
3680 Вызывает Super::OnChildAttached(ChildComponent)
3681 Вызывает UpdateCachedSocketAttachmentFlag()
```

<a id="sym-1322780"></a>

## USkinnedMeshComponent::OnChildDetached

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3684 · function

```
void USkinnedMeshComponent::OnChildDetached(USceneComponent * ChildComponent)
```

AST · строки 3684–3688

```
3686 Вызывает Super::OnChildDetached(ChildComponent)
3687 Вызывает UpdateCachedSocketAttachmentFlag()
```

<a id="sym-1322781"></a>

## USkinnedMeshComponent::UpdateCachedSocketAttachmentFlag

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3690 · function

```
void USkinnedMeshComponent::UpdateCachedSocketAttachmentFlag()
```

AST · строки 3690–3702

```
3693 Записывает в bHasSocketAttachments значение false
3694 Перебор — for (const USceneComponent* AttachedComponent : GetAttachChildren())
3696   Если (AttachedComponent && AttachedComponent->GetAttachSocketName() != NAME_None)
3698     Записывает в bHasSocketAttachments значение true
3699     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1322782"></a>

## USkinnedMeshComponent::HasAnyAttachedSockets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3704 · function

```
bool USkinnedMeshComponent::HasAnyAttachedSockets() const
```

AST · строки 3704–3707

```
3706 Возвращает bHasSocketAttachments
```

<a id="sym-1322783"></a>

## USkinnedMeshComponent::DoesSocketExist

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3709 · function

```
bool USkinnedMeshComponent::DoesSocketExist(FName InSocketName) const
```

AST · строки 3709–3712

```
3711 Возвращает (GetSocketBoneName(InSocketName) != NAME_None)
```

<a id="sym-1322784"></a>

## USkinnedMeshComponent::GetSocketBoneName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3714 · function

```
FName USkinnedMeshComponent::GetSocketBoneName(FName InSocketName) const
```

AST · строки 3714–3739

```
3716 Если (!GetSkinnedAsset())
3718   Возвращает NAME_None
3721 Объявляет — const FName* OverrideSocket = SocketOverrideLookup.Find(InSocketName);
3722 Объявляет — const FName OverrideSocketName = OverrideSocket ? *OverrideSocket : InSocketName;
3725 Объявляет — USkeletalMeshSocket const* TmpSocket = GetSkinnedAsset()->FindSocket(OverrideSocketName);
3726 Если ( TmpSocket )
3728   Возвращает TmpSocket->BoneName
3732 Если ( GetBoneIndex(OverrideSocketName) != INDEX_NONE )
3734   Возвращает OverrideSocketName
3738 Возвращает NAME_None
```

<a id="sym-1322785"></a>

## USkinnedMeshComponent::GetBoneQuaternion

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3742 · function

```
FQuat USkinnedMeshComponent::GetBoneQuaternion(FName BoneName,EBoneSpaces::Type Space) const
```

AST · строки 3742–3789

```
3744 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
3746 Если ( BoneIndex == INDEX_NONE )
3748   Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "USkinnedMeshComponent::execGetBoneQuaternion : Could not find bone: %ls", *BoneName.ToString())
3749   Возвращает FQuat::Identity
3752 Объявляет — FTransform BoneTransform;
3753 Если ( Space == EBoneSpaces::ComponentSpace )
3755   Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
3756   Если (LeaderPoseComponentInst)
3758     Если (BoneIndex < GetLeaderBoneMap().Num())
3760       Объявляет — int32 ParentBoneIndex = GetLeaderBoneMap()[BoneIndex];
3762       Если ( ParentBoneIndex != INDEX_NONE && ParentBoneIndex < LeaderPoseComponentInst->GetNumComponentSpaceTransforms())
3765         Записывает в BoneTransform значение LeaderPoseComponentInst->GetComponentSpaceTransforms()[ParentBoneIndex]
3767       Иначе
3769         Записывает в BoneTransform значение FTransform::Identity
3772     Иначе
3774       Записывает в BoneTransform значение FTransform::Identity
3777   Иначе
3779     Записывает в BoneTransform значение GetComponentSpaceTransforms()[BoneIndex]
3782 Иначе
3784   Записывает в BoneTransform значение GetBoneTransform(BoneIndex)
3787 Вызывает BoneTransform.RemoveScaling()
3788 Возвращает BoneTransform.GetRotation()
```

<a id="sym-1322786"></a>

## USkinnedMeshComponent::GetBoneLocation

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3792 · function

```
FVector USkinnedMeshComponent::GetBoneLocation(FName BoneName,EBoneSpaces::Type Space) const
```

AST · строки 3792–3836

```
3794 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
3795 Если ( BoneIndex == INDEX_NONE )
3797   Вызывает UE_LOGF(LogAnimation, Log, "USkinnedMeshComponent::GetBoneLocation (%ls %ls): Could not find bone: %ls", *GetFullName(), *GetDetailedInfo(), *BoneName.ToString() )
3798   Возвращает FVector::ZeroVector
3801 Выбор ветви — switch (Space)
3803   Ветка EBoneSpaces::ComponentSpace
3805     Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = LeaderPoseComponent.Get();
3806     Если (LeaderPoseComponentInst)
3808       Если (BoneIndex < GetLeaderBoneMap().Num())
3810         Объявляет — int32 ParentBoneIndex = GetLeaderBoneMap()[BoneIndex];
3812         Если ( ParentBoneIndex != INDEX_NONE && ParentBoneIndex < LeaderPoseComponentInst->GetNumComponentSpaceTransforms())
3815           Возвращает LeaderPoseComponentInst->GetComponentSpaceTransforms()[ParentBoneIndex].GetLocation()
3820       Возвращает FVector::ZeroVector
3822     Иначе
3824       Возвращает GetComponentSpaceTransforms()[BoneIndex].GetLocation()
3828   Ветка EBoneSpaces::WorldSpace
3830     Возвращает GetBoneMatrix(BoneIndex).GetOrigin()
3832   Ветка default
3833     Вызывает check(false)
3834     Возвращает FVector::ZeroVector
```

<a id="sym-1322787"></a>

## USkinnedMeshComponent::GetBoneAxis

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3839 · function

```
FVector USkinnedMeshComponent::GetBoneAxis(FName BoneName,EAxis::Type Axis) const
```

AST · строки 3839–3856

```
3841 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
3842 Если (BoneIndex == INDEX_NONE)
3844   Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "USkinnedMeshComponent::execGetBoneAxis : Could not find bone: %ls", *BoneName.ToString())
3845   Возвращает FVector::ZeroVector
3847 Иначе
3847   Если (Axis == EAxis::None)
3849     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "USkinnedMeshComponent::execGetBoneAxis: Invalid axis specified")
3850     Возвращает FVector::ZeroVector
3852   Иначе
3854     Возвращает GetBoneMatrix(BoneIndex).GetUnitAxis(Axis)
```

<a id="sym-1322788"></a>

## USkinnedMeshComponent::HasAnySockets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3858 · function

```
bool USkinnedMeshComponent::HasAnySockets() const
```

AST с фрагментами · строки 3858–3865

```
3860 Возвращает (GetSkinnedAsset() != nullptr) && ( #if WITH_EDITOR (GetSkinnedAsset()->GetActiveSocketList().Num() > 0) || #endif (GetSkinnedAsset()->GetRefSkeleton().GetNum() > 0))
```

<a id="sym-1322789"></a>

## USkinnedMeshComponent::QuerySupportedSockets

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3867 · function

```
void USkinnedMeshComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 3867–3889

```
3869 Если (GetSkinnedAsset() != nullptr)
3872   Объявляет — const TArray<USkeletalMeshSocket*> AllSockets = GetSkinnedAsset()->GetActiveSocketList();
3874   Цикл — for (int32 SocketIdx = 0; SocketIdx < AllSockets.Num(); ++SocketIdx)
3876     Если (USkeletalMeshSocket* Socket = AllSockets[SocketIdx])
3878       Операция — new (OutSockets) FComponentSocketDescription(Socket->SocketName, EComponentSocketType::Socket)
3883   Цикл — for (int32 BoneIdx = 0; BoneIdx < GetSkinnedAsset()->GetRefSkeleton().GetNum(); ++BoneIdx)
3885     Объявляет — const FName BoneName = GetSkinnedAsset()->GetRefSkeleton().GetBoneName(BoneIdx);
3886     Операция — new (OutSockets) FComponentSocketDescription(BoneName, EComponentSocketType::Bone)
```

<a id="sym-1322790"></a>

## USkinnedMeshComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3891 · function

```
bool USkinnedMeshComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps,bool bDoNotifies,const TOverlapArrayView * OverlapsAtEndLocation)
```

Возвращает результат USceneComponent::UpdateOverlapsImpl с аргументами PendingOverlaps, bDoNotifies, OverlapsAtEndLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3891–3896

```
3895 Возвращает USceneComponent::UpdateOverlapsImpl(PendingOverlaps, bDoNotifies, OverlapsAtEndLocation)
```

<a id="sym-1322791"></a>

## USkinnedMeshComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3899 · function

```
bool USkinnedMeshComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

AST · строки 3899–3920

```
3901 Если (OverrideMaterials.IsValidIndex(ElementIndex))
3903   Записывает в OutOwner значение this
3904   Записывает в OutPropertyPath значение FString::Printf(TEXT("%s[%d]"), GET_MEMBER_NAME_STRING_CHECKED(UMeshComponent, OverrideMaterials), ElementIndex)
3905   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(UMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials))))
3907     Записывает в OutProperty значение ArrayProperty->Inner
3909   Возвращает true
3911 Если (GetSkinnedAsset() && GetSkinnedAsset()->GetMaterials().IsValidIndex(ElementIndex))
3913   Записывает в OutOwner значение GetSkinnedAsset()
3914   Записывает в OutPropertyPath значение FString::Printf(TEXT("%s[%d].%s"), *USkeletalMesh::GetMaterialsMemberName().ToString(), ElementIndex, GET_MEMBER_NAME_STRING_CHECKED(FSkeletalMaterial, MaterialInterface))
3915   Записывает в OutProperty значение FSkeletalMaterial::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSkeletalMaterial, MaterialInterface))
3916   Возвращает true
3919 Возвращает false
```

<a id="sym-1322792"></a>

## USkinnedMeshComponent::TransformToBoneSpace

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3923 · function

```
void USkinnedMeshComponent::TransformToBoneSpace(FName BoneName,FVector InPosition,FRotator InRotation,FVector & OutPosition,FRotator & OutRotation) const
```

AST · строки 3923–3935

```
3925 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
3926 Если (BoneIndex != INDEX_NONE)
3928   Объявляет — FMatrix BoneToWorldTM = GetBoneMatrix(BoneIndex);
3929   Объявляет — FMatrix WorldTM = FRotationTranslationMatrix(InRotation, InPosition);
3930   Объявляет — FMatrix LocalTM = WorldTM * BoneToWorldTM.Inverse();
3932   Записывает в OutPosition значение LocalTM.GetOrigin()
3933   Записывает в OutRotation значение LocalTM.Rotator()
```

<a id="sym-1322793"></a>

## USkinnedMeshComponent::TransformFromBoneSpace

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3938 · function

```
void USkinnedMeshComponent::TransformFromBoneSpace(FName BoneName,FVector InPosition,FRotator InRotation,FVector & OutPosition,FRotator & OutRotation)
```

AST · строки 3938–3951

```
3940 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
3941 Если (BoneIndex != INDEX_NONE)
3943   Объявляет — FMatrix BoneToWorldTM = GetBoneMatrix(BoneIndex);
3945   Объявляет — FMatrix LocalTM = FRotationTranslationMatrix(InRotation, InPosition);
3946   Объявляет — FMatrix WorldTM = LocalTM * BoneToWorldTM;
3948   Записывает в OutPosition значение WorldTM.GetOrigin()
3949   Записывает в OutRotation значение WorldTM.Rotator()
```

<a id="sym-1322794"></a>

## USkinnedMeshComponent::FindClosestBone

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 3955 · function

```
FName USkinnedMeshComponent::FindClosestBone(FVector TestLocation,FVector * BoneLocation,float IgnoreScale,bool bRequirePhysicsAsset) const
```

AST · строки 3955–4027

```
3957 Если (GetSkinnedAsset() == nullptr)
3959   Если (BoneLocation != nullptr)
3961     Записывает в *BoneLocation значение FVector::ZeroVector
3963   Возвращает NAME_None
3965 Иначе
3968   Объявляет — const UPhysicsAsset* PhysAsset = GetPhysicsAsset();
3969   Если (bRequirePhysicsAsset && !PhysAsset)
3971     Если (BoneLocation != nullptr)
3973       Записывает в *BoneLocation значение FVector::ZeroVector
3975     Возвращает NAME_None
3979   Записывает в TestLocation значение GetComponentTransform().InverseTransformPosition(TestLocation)
3981   Объявляет — float IgnoreScaleSquared = FMath::Square(IgnoreScale);
3982   Объявляет — float BestDistSquared = UE_BIG_NUMBER;
3983   Объявляет — int32 BestIndex = -1;
3985   Объявляет — const USkinnedMeshComponent* BaseComponent = LeaderPoseComponent.IsValid() ? LeaderPoseComponent.Get() : this;
3986   Объявляет — const TArray<FTransform>& CompSpaceTransforms = BaseComponent->GetComponentSpaceTransforms();
3988   Цикл — for (int32 i = 0; i < BaseComponent->GetNumComponentSpaceTransforms(); i++)
3991     Объявляет — bool bPassPACheck = !bRequirePhysicsAsset;
3992     Если (bRequirePhysicsAsset)
3994       Объявляет — FName BoneName = GetSkinnedAsset()->GetRefSkeleton().GetBoneName(i);
3995       Записывает в bPassPACheck значение (PhysAsset->BodySetupIndexMap.Find(BoneName) != nullptr)
3998     Если (bPassPACheck && (IgnoreScale < 0.f || CompSpaceTransforms[i].GetScaledAxis(EAxis::X).SizeSquared() > IgnoreScaleSquared))
4000       Объявляет — float DistSquared = (TestLocation - CompSpaceTransforms[i].GetLocation()).SizeSquared();
4001       Если (DistSquared < BestDistSquared)
4003         Записывает в BestIndex значение i
4004         Записывает в BestDistSquared значение DistSquared
4009   Если (BestIndex == -1)
4011     Если (BoneLocation != nullptr)
4013       Записывает в *BoneLocation значение FVector::ZeroVector
4015     Возвращает NAME_None
4017   Иначе
4020     Если (BoneLocation != nullptr)
4022       Записывает в *BoneLocation значение (CompSpaceTransforms[BestIndex] * GetComponentTransform()).GetLocation()
4024     Возвращает GetSkinnedAsset()->GetRefSkeleton().GetBoneName(BestIndex)
```

<a id="sym-1322795"></a>

## USkinnedMeshComponent::FindClosestBone_K2

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4029 · function

```
FName USkinnedMeshComponent::FindClosestBone_K2(FVector TestLocation,FVector & BoneLocation,float IgnoreScale,bool bRequirePhysicsAsset) const
```

AST · строки 4029–4033

```
4031 Записывает в BoneLocation значение FVector::ZeroVector
4032 Возвращает FindClosestBone(TestLocation, &BoneLocation, IgnoreScale, bRequirePhysicsAsset)
```

<a id="sym-1322796"></a>

## USkinnedMeshComponent::ShowMaterialSection

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4035 · function

```
void USkinnedMeshComponent::ShowMaterialSection(int32 MaterialID,int32 SectionIndex,bool bShow,int32 LODIndex)
```

AST · строки 4035–4083

```
4037 Если (!GetSkinnedAsset())
4040   Завершает вызов без значения
4043 Вызывает InitLODInfos()
4044 Если (LODInfo.IsValidIndex(LODIndex))
4046   Объявляет — const FSkeletalMeshLODInfo& SkelLODInfo = *GetSkinnedAsset()->GetLODInfo(LODIndex);
4047   Объявляет — FSkelMeshComponentLODInfo& SkelCompLODInfo = LODInfo[LODIndex];
4048   Объявляет — TArray<bool>& HiddenMaterials = SkelCompLODInfo.HiddenMaterials;
4051   Если ( HiddenMaterials.Num() != GetSkinnedAsset()->GetMaterials().Num() )
4054     Вызывает HiddenMaterials.Empty(GetSkinnedAsset()->GetMaterials().Num())
4055     Вызывает HiddenMaterials.AddZeroed(GetSkinnedAsset()->GetMaterials().Num())
4058   Объявляет — int32 UseMaterialIndex = MaterialID;
4059   Если (SkelLODInfo.LODMaterialMap.IsValidIndex(SectionIndex) && SkelLODInfo.LODMaterialMap[SectionIndex] != INDEX_NONE)
4061     Записывает в UseMaterialIndex значение SkelLODInfo.LODMaterialMap[SectionIndex]
4062     Записывает в UseMaterialIndex значение FMath::Clamp( UseMaterialIndex, 0, HiddenMaterials.Num() )
4065   Если (HiddenMaterials.IsValidIndex(UseMaterialIndex))
4067     Записывает в HiddenMaterials[UseMaterialIndex] значение !bShow
4070   Если ( MeshObject )
4073     Объявляет — FSkeletalMeshObject* InMeshObject = MeshObject;
4074     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateHiddenSectionCommand)( [InMeshObject, HiddenMaterials, LODIndex](FRHICommandListImmediate& RHICmdList) { InMeshObject->SetHiddenMaterials(LODIndex, HiddenMaterials); })
4081   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322797"></a>

## USkinnedMeshComponent::ShowMaterialSection::__anonfb259e790302

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4076 · function

```
USkinnedMeshComponent::ShowMaterialSection::__anonfb259e790302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4076–4078

```
4075 Захват лямбды — [InMeshObject, HiddenMaterials, LODIndex]
4077 Вызывает InMeshObject->SetHiddenMaterials(LODIndex, HiddenMaterials)
```

<a id="sym-1322798"></a>

## USkinnedMeshComponent::ShowAllMaterialSections

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4085 · function

```
void USkinnedMeshComponent::ShowAllMaterialSections(int32 LODIndex)
```

AST · строки 4085–4114

```
4087 Вызывает InitLODInfos()
4088 Если (LODInfo.IsValidIndex(LODIndex))
4090   Объявляет — FSkelMeshComponentLODInfo& SkelCompLODInfo = LODInfo[LODIndex];
4091   Объявляет — TArray<bool>& HiddenMaterials = SkelCompLODInfo.HiddenMaterials;
4094   Если (HiddenMaterials.Num() > 0)
4096     Цикл — for (int32 MatIdx = 0; MatIdx < HiddenMaterials.Num(); MatIdx++)
4098       Записывает в HiddenMaterials[MatIdx] значение false
4101     Если (MeshObject)
4104       Объявляет — FSkeletalMeshObject* InMeshObject = MeshObject;
4105       Вызывает ENQUEUE_RENDER_COMMAND(FUpdateHiddenSectionCommand)( [InMeshObject, HiddenMaterials, LODIndex](FRHICommandListImmediate& RHICmdList) { InMeshObject->SetHiddenMaterials(LODIndex, HiddenMaterials); })
4111     Вызывает MarkRenderStateDirty()
```

<a id="sym-1322799"></a>

## USkinnedMeshComponent::ShowAllMaterialSections::__anonfb259e790402

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4107 · function

```
USkinnedMeshComponent::ShowAllMaterialSections::__anonfb259e790402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4107–4109

```
4106 Захват лямбды — [InMeshObject, HiddenMaterials, LODIndex]
4108 Вызывает InMeshObject->SetHiddenMaterials(LODIndex, HiddenMaterials)
```

<a id="sym-1322800"></a>

## USkinnedMeshComponent::IsMaterialSectionShown

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4116 · function

```
bool USkinnedMeshComponent::IsMaterialSectionShown(int32 MaterialID,int32 LODIndex)
```

AST · строки 4116–4129

```
4118 Объявляет — bool bHidden = false;
4119 Если (LODInfo.IsValidIndex(LODIndex))
4121   Объявляет — FSkelMeshComponentLODInfo& SkelCompLODInfo = LODInfo[LODIndex];
4122   Объявляет — TArray<bool>& HiddenMaterials = SkelCompLODInfo.HiddenMaterials;
4123   Если (HiddenMaterials.IsValidIndex(MaterialID))
4125     Записывает в bHidden значение HiddenMaterials[MaterialID]
4128 Возвращает !bHidden
```

<a id="sym-1322801"></a>

## USkinnedMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4132 · function

```
void USkinnedMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FSkinnedMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 4132–4135

```
4134 Вызывает FSkinnedMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-1322802"></a>

## USkinnedMeshComponent::GetSkinWeightBuffer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4137 · function

```
FSkinWeightVertexBuffer * USkinnedMeshComponent::GetSkinWeightBuffer(int32 LODIndex) const
```

AST · строки 4137–4167

```
4139 Объявляет — FSkinWeightVertexBuffer* WeightBuffer = nullptr;
4141 Если (GetSkinnedAsset() && GetSkinnedAsset()->GetResourceForRendering() && GetSkinnedAsset()->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex) )
4145   Объявляет — FSkeletalMeshLODRenderData& LODData = GetSkinnedAsset()->GetResourceForRendering()->LODRenderData[LODIndex];
4148   Если (LODInfo.IsValidIndex(LODIndex) && LODInfo[LODIndex].OverrideSkinWeights && LODInfo[LODIndex].OverrideSkinWeights->GetNumVertices() == LODData.GetNumVertices())
4152     Записывает в WeightBuffer значение LODInfo[LODIndex].OverrideSkinWeights
4154   Иначе
4154     Если (LODInfo.IsValidIndex(LODIndex) && LODInfo[LODIndex].OverrideProfileSkinWeights && LODInfo[LODIndex].OverrideProfileSkinWeights->GetNumVertices() == LODData.GetNumVertices())
4158       Записывает в WeightBuffer значение LODInfo[LODIndex].OverrideProfileSkinWeights
4160     Иначе
4162       Записывает в WeightBuffer значение LODData.GetSkinWeightVertexBuffer()
4166 Возвращает WeightBuffer
```

<a id="sym-1322803"></a>

## USkinnedMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4169 · function

```
FVector3f USkinnedMeshComponent::GetSkinnedVertexPosition(USkinnedMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,FSkinWeightVertexBuffer & SkinWeightBuffer)
```

AST · строки 4169–4181

```
4171 Объявляет — FVector SkinnedPos(0, 0, 0);
4173 Объявляет — int32 SectionIndex;
4174 Объявляет — int32 VertIndex;
4175 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndex)
4177 Вызывает check(SectionIndex < LODData.RenderSections.Num())
4178 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
4180 Возвращает GetTypedSkinnedVertexPosition<false>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, VertIndex)
```

<a id="sym-1322804"></a>

## USkinnedMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4183 · function

```
FVector3f USkinnedMeshComponent::GetSkinnedVertexPosition(USkinnedMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals)
```

AST · строки 4183–4195

```
4185 Объявляет — FVector SkinnedPos(0, 0, 0);
4187 Объявляет — int32 SectionIndex;
4188 Объявляет — int32 VertIndex;
4189 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndex)
4191 Вызывает check(SectionIndex < LODData.RenderSections.Num())
4192 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
4194 Возвращает GetTypedSkinnedVertexPosition<false>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, VertIndex, CachedRefToLocals)
```

<a id="sym-1322805"></a>

## USkinnedMeshComponent::SetRefPoseOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4197 · function

```
void USkinnedMeshComponent::SetRefPoseOverride(const TArray<FTransform> & NewRefPoseTransforms)
```

AST · строки 4197–4269

```
4199 Если (!GetSkinnedAsset())
4201   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "SetRefPoseOverride (%ls) : Not valid without SkeletalMesh assigned.", *GetName())
4202   Завершает вызов без значения
4205 Объявляет — const int32 NumRealBones = GetSkinnedAsset()->GetRefSkeleton().GetRawBoneNum();
4207 Если (NumRealBones != NewRefPoseTransforms.Num())
4209   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "SetRefPoseOverride (%ls) : Expected %d transforms, got %d.", *GetSkinnedAsset()->GetName(), NumRealBones, NewRefPoseTransforms.Num())
4210   Завершает вызов без значения
4215 Записывает в RefPoseOverride значение MakeShared<FSkelMeshRefPoseOverride>()
4217 Объявляет — const int32 NumBones = GetSkinnedAsset()->GetRefSkeleton().GetNum();
4220 Вызывает RefPoseOverride->RefBonePoses.Reserve(NumBones)
4221 Записывает в RefPoseOverride->RefBonePoses значение NewRefPoseTransforms
4224 Если (NumBones > NumRealBones)
4226   Вызывает RefPoseOverride->RefBonePoses.SetNumUninitialized(NumBones)
4227   Объявляет — const TArray<FTransform>& RefPose = GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose();
4228   Вызывает FMemory::Memcpy(&RefPoseOverride->RefBonePoses[NumRealBones], &RefPose[NumRealBones], sizeof(FTransform) * (NumBones - NumRealBones))
4232 Вызывает RefPoseOverride->RefBasesInvMatrix.AddUninitialized(NumRealBones)
4235 Объявляет — TArray<FMatrix44f> CachedComposedRefPoseMatrices;
4236 Вызывает CachedComposedRefPoseMatrices.AddUninitialized(NumRealBones)
4239 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumRealBones; BoneIndex++)
4241   Объявляет — FTransform BoneTransform = RefPoseOverride->RefBonePoses[BoneIndex];
4243   Вызывает BoneTransform.NormalizeRotation()
4246   Записывает в CachedComposedRefPoseMatrices[BoneIndex] значение FMatrix44f(BoneTransform.ToMatrixWithScale())
4249   Если (BoneIndex > 0)
4251     Объявляет — int32 ParentIndex = GetSkinnedAsset()->GetRefSkeleton().GetRawParentIndex(BoneIndex);
4252     Записывает в CachedComposedRefPoseMatrices[BoneIndex] значение CachedComposedRefPoseMatrices[BoneIndex] * CachedComposedRefPoseMatrices[ParentIndex]
4256   Объявляет — FVector3f XAxis, YAxis, ZAxis;
4257   Вызывает CachedComposedRefPoseMatrices[BoneIndex].GetScaledAxes(XAxis, YAxis, ZAxis)
4258   Если (XAxis.IsNearlyZero(UE_SMALL_NUMBER) && YAxis.IsNearlyZero(UE_SMALL_NUMBER) && ZAxis.IsNearlyZero(UE_SMALL_NUMBER))
4263     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Reference Pose for asset %ls for joint (%ls) includes NIL matrix. Zero scale isn't allowed on ref pose. ", *GetSkinnedAsset()->GetPathName(), *GetSkinnedAsset()->GetRefSkeleton().GetBoneName(BoneIndex).ToString())
4267   Записывает в RefPoseOverride->RefBasesInvMatrix[BoneIndex] значение CachedComposedRefPoseMatrices[BoneIndex].Inverse()
```

<a id="sym-1322806"></a>

## USkinnedMeshComponent::ClearRefPoseOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4271 · function

```
void USkinnedMeshComponent::ClearRefPoseOverride()
```

AST · строки 4271–4278

```
4274 Если (RefPoseOverride)
4276   Записывает в RefPoseOverride значение nullptr
```

<a id="sym-1322807"></a>

## USkinnedMeshComponent::CacheRefToLocalMatrices

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4280 · function

```
void USkinnedMeshComponent::CacheRefToLocalMatrices(TArray<FMatrix44f> & OutRefToLocal) const
```

AST · строки 4280–4302

```
4282 Объявляет — const USkinnedMeshComponent* BaseComponent = GetBaseComponent();
4283 Вызывает OutRefToLocal.SetNumUninitialized(GetSkinnedAsset()->GetRefBasesInvMatrix().Num())
4284 Объявляет — const TArray<FTransform>& CompSpaceTransforms = BaseComponent->GetComponentSpaceTransforms();
4285 Если (CompSpaceTransforms.Num())
4287   Вызывает check(CompSpaceTransforms.Num() >= OutRefToLocal.Num())
4289   Цикл — for (int32 MatrixIdx = 0; MatrixIdx < OutRefToLocal.Num(); ++MatrixIdx)
4291     Записывает в OutRefToLocal[MatrixIdx] значение GetSkinnedAsset()->GetRefBasesInvMatrix()[MatrixIdx] * FMatrix44f(CompSpaceTransforms[MatrixIdx].ToMatrixWithScale())
4294 Иначе
4297   Цикл — for (int32 MatrixIdx = 0; MatrixIdx < OutRefToLocal.Num(); ++MatrixIdx)
4299     Записывает в OutRefToLocal[MatrixIdx] значение GetSkinnedAsset()->GetRefBasesInvMatrix()[MatrixIdx]
```

<a id="sym-1322808"></a>

## USkinnedMeshComponent::GetCurrentRefToLocalMatrices

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4304 · function

```
void USkinnedMeshComponent::GetCurrentRefToLocalMatrices(TArray<FMatrix44f> & OutRefToLocals,int32 InLodIdx,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices) const
```

AST · строки 4304–4326

```
4306 Если (const USkinnedAsset* const Asset = GetSkinnedAsset())
4308   Объявляет — const FSkeletalMeshRenderData* const RenderData = Asset->GetResourceForRendering();
4310   Если (ensureMsgf(RenderData->LODRenderData.IsValidIndex(InLodIdx), TEXT("GetCurrentRefToLocalMatrices (SkelMesh :%s) input LODIndex (%d) doesn't match with render data size (%d)."), *Asset->GetPathName(), InLodIdx, RenderData->LODRenderData.Num()))
4314     Вызывает UpdateRefToLocalMatrices(OutRefToLocals, FSkinnedMeshSceneProxyDynamicData(this), GetSkinnedAsset(), RenderData, InLodIdx, ExtraRequiredBoneIndices)
4316   Иначе
4318     Объявляет — const FReferenceSkeleton& RefSkeleton = Asset->GetRefSkeleton();
4319     Вызывает OutRefToLocals.AddUninitialized(RefSkeleton.GetNum())
4320     Цикл — for (int32 Index = 0; Index < OutRefToLocals.Num(); ++Index)
4322       Записывает в OutRefToLocals[Index] значение FMatrix44f::Identity
```

<a id="sym-1322809"></a>

## USkinnedMeshComponent::ComputeSkinnedPositions

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4328 · function

```
void USkinnedMeshComponent::ComputeSkinnedPositions(USkinnedMeshComponent * Component,TArray<FVector3f> & OutPositions,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

AST · строки 4328–4354

```
4330 Вызывает OutPositions.Empty()
4333 Если (!Component || !Component->GetSkinnedAsset())
4335   Завершает вызов без значения
4337 Вызывает OutPositions.AddUninitialized(LODData.GetNumVertices())
4340 Цикл — for (int32 SectionIdx = 0; SectionIdx < LODData.RenderSections.Num(); ++SectionIdx)
4342   Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIdx];
4345   Объявляет — const uint32 SoftOffset = Section.BaseVertexIndex;
4346   Объявляет — const uint32 NumSoftVerts = Section.NumVertices;
4347   Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
4349     Объявляет — FVector3f SkinnedPosition = GetTypedSkinnedVertexPosition<true>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, SoftIdx, CachedRefToLocals);
4350     Записывает в OutPositions[SoftOffset + SoftIdx] значение SkinnedPosition
```

<a id="sym-1322810"></a>

## USkinnedMeshComponent::GetVertexColor

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4356 · function

```
FColor USkinnedMeshComponent::GetVertexColor(int32 VertexIndex) const
```

AST · строки 4356–4392

```
4359 Объявляет — FColor FallbackColor = FColor(255, 255, 255, 255);
4360 Если (!GetSkinnedAsset() || !MeshObject)
4362   Возвращает FallbackColor
4366 Если (LODInfo.Num() > 0 && LODInfo[0].OverrideVertexColors != nullptr && LODInfo[0].OverrideVertexColors->IsInitialized() && VertexIndex < (int32)LODInfo[0].OverrideVertexColors->GetNumVertices() )
4371   Возвращает LODInfo[0].OverrideVertexColors->VertexColor(VertexIndex)
4374 Объявляет — FSkeletalMeshLODRenderData& LODData = MeshObject->GetSkeletalMeshRenderData().LODRenderData[0];
4376 Если (!LODData.StaticVertexBuffers.ColorVertexBuffer.IsInitialized())
4378   Возвращает FallbackColor
4382 Объявляет — int32 SectionIndex;
4383 Объявляет — int32 VertIndex;
4384 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndex)
4386 Вызывает check(SectionIndex < LODData.RenderSections.Num())
4387 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
4389 Объявляет — int32 VertexBase = Section.BaseVertexIndex;
4391 Возвращает LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexBase + VertIndex)
```

<a id="sym-1322811"></a>

## USkinnedMeshComponent::GetVertexUV

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4394 · function

```
FVector2D USkinnedMeshComponent::GetVertexUV(int32 VertexIndex,uint32 UVChannel) const
```

AST · строки 4394–4422

```
4397 Объявляет — FVector2D FallbackUV = FVector2D::ZeroVector;
4398 Если (!GetSkinnedAsset() || !MeshObject)
4400   Возвращает FallbackUV
4403 Объявляет — FSkeletalMeshLODRenderData& LODData = MeshObject->GetSkeletalMeshRenderData().LODRenderData[0];
4405 Если (!LODData.StaticVertexBuffers.StaticMeshVertexBuffer.IsInitialized())
4407   Возвращает FallbackUV
4411 Объявляет — int32 SectionIndex;
4412 Объявляет — int32 VertIndex;
4413 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndex)
4415 Вызывает check(SectionIndex < LODData.RenderSections.Num())
4416 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
4418 Объявляет — int32 VertexBase = Section.BaseVertexIndex;
4419 Объявляет — uint32 ClampedUVChannel = FMath::Min(UVChannel, LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords());
4421 Возвращает FVector2D(LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexBase + VertIndex, ClampedUVChannel))
```

<a id="sym-1322812"></a>

## USkinnedMeshComponent::HideBone

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4424 · function

```
void USkinnedMeshComponent::HideBone(int32 BoneIndex,EPhysBodyOp PhysBodyOption)
```

AST · строки 4424–4433

```
4426 Объявляет — TArray<uint8>& EditableBoneVisibilityStates = GetEditableBoneVisibilityStates();
4427 Если (ShouldUpdateBoneVisibility() && BoneIndex < EditableBoneVisibilityStates.Num())
4429   Вызывает checkSlow ( BoneIndex != INDEX_NONE )
4430   Записывает в EditableBoneVisibilityStates[ BoneIndex ] значение BVS_ExplicitlyHidden
4431   Вызывает RebuildVisibilityArray()
```

<a id="sym-1322813"></a>

## USkinnedMeshComponent::UnHideBone

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4436 · function

```
void USkinnedMeshComponent::UnHideBone(int32 BoneIndex)
```

AST · строки 4436–4448

```
4438 Объявляет — TArray<uint8>& EditableBoneVisibilityStates = GetEditableBoneVisibilityStates();
4439 Если (ShouldUpdateBoneVisibility() && BoneIndex < EditableBoneVisibilityStates.Num())
4441   Вызывает checkSlow ( BoneIndex != INDEX_NONE )
4445   Записывает в EditableBoneVisibilityStates[ BoneIndex ] значение BVS_Visible
4446   Вызывает RebuildVisibilityArray()
```

<a id="sym-1322814"></a>

## USkinnedMeshComponent::IsBoneHidden

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4451 · function

```
bool USkinnedMeshComponent::IsBoneHidden(int32 BoneIndex) const
```

AST · строки 4451–4467

```
4453 Объявляет — const TArray<uint8>& EditableBoneVisibilityStates = GetEditableBoneVisibilityStates();
4454 Если (ShouldUpdateBoneVisibility() && BoneIndex < EditableBoneVisibilityStates.Num())
4456   Если ( BoneIndex != INDEX_NONE )
4458     Возвращает EditableBoneVisibilityStates[ BoneIndex ] != BVS_Visible
4461 Иначе
4461   Если (USkinnedMeshComponent* LeaderPoseComponentPtr = LeaderPoseComponent.Get())
4463     Возвращает LeaderPoseComponentPtr->IsBoneHidden( BoneIndex )
4466 Возвращает false
```

<a id="sym-1322815"></a>

## USkinnedMeshComponent::IsBoneHiddenByName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4470 · function

```
bool USkinnedMeshComponent::IsBoneHiddenByName(FName BoneName)
```

AST · строки 4470–4480

```
4473 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
4474 Если (BoneIndex != INDEX_NONE)
4476   Возвращает IsBoneHidden(BoneIndex)
4479 Возвращает false
```

<a id="sym-1322816"></a>

## USkinnedMeshComponent::HideBoneByName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4482 · function

```
void USkinnedMeshComponent::HideBoneByName(FName BoneName,EPhysBodyOp PhysBodyOption)
```

AST · строки 4482–4490

```
4485 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
4486 Если ( BoneIndex != INDEX_NONE )
4488   Вызывает HideBone(BoneIndex, PhysBodyOption)
```

<a id="sym-1322817"></a>

## USkinnedMeshComponent::UnHideBoneByName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4493 · function

```
void USkinnedMeshComponent::UnHideBoneByName(FName BoneName)
```

AST · строки 4493–4500

```
4495 Объявляет — int32 BoneIndex = GetBoneIndex(BoneName);
4496 Если ( BoneIndex != INDEX_NONE )
4498   Вызывает UnHideBone(BoneIndex)
```

<a id="sym-1322818"></a>

## USkinnedMeshComponent::SetForcedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4502 · function

```
void USkinnedMeshComponent::SetForcedLOD(int32 InNewForcedLOD)
```

AST · строки 4502–4506

```
4504 Вызывает SetForceStreamedLOD(InNewForcedLOD - 1)
4505 Вызывает SetForceRenderedLOD(InNewForcedLOD - 1)
```

<a id="sym-1322819"></a>

## USkinnedMeshComponent::GetForcedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4508 · function

```
int32 USkinnedMeshComponent::GetForcedLOD() const
```

AST с фрагментами · строки 4508–4518

```
4510 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
4511 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4512   Возвращает GSkeletalMeshForceLOD < 0 ? ForcedLodModel : GSkeletalMeshForceLOD + 1
4513   Ветка препроцессора — #else
4514     Возвращает ForcedLodModel
4517 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322820"></a>

## USkinnedMeshComponent::GetNumLODs

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4520 · function

```
int32 USkinnedMeshComponent::GetNumLODs() const
```

Возвращает результат FSkinnedMeshComponentHelper::GetNumLODs с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4520–4523

```
4522 Возвращает FSkinnedMeshComponentHelper::GetNumLODs(*this)
```

<a id="sym-1322821"></a>

## USkinnedMeshComponent::SetMinLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4525 · function

```
void USkinnedMeshComponent::SetMinLOD(int32 InNewMinLOD)
```

AST · строки 4525–4529

```
4527 Записывает в MinLodModel значение GetValidMinLOD(InNewMinLOD)
4528 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322822"></a>

## USkinnedMeshComponent::OverrideMinLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4531 · function

```
void USkinnedMeshComponent::OverrideMinLOD(int32 InNewMinLOD)
```

AST · строки 4531–4536

```
4533 Записывает в MinLodModel значение GetValidMinLOD(InNewMinLOD)
4534 Записывает в bOverrideMinLod значение true
4535 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322823"></a>

## USkinnedMeshComponent::ComputeMinLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4538 · function

```
int32 USkinnedMeshComponent::ComputeMinLOD() const
```

Возвращает результат FSkinnedMeshComponentHelper::ComputeMinLOD с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4538–4541

```
4540 Возвращает FSkinnedMeshComponentHelper::ComputeMinLOD(*this)
```

<a id="sym-1322824"></a>

## USkinnedMeshComponent::GetValidMinLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4543 · function

```
int32 USkinnedMeshComponent::GetValidMinLOD(const int32 InMinLODIndex) const
```

Возвращает результат FSkinnedMeshComponentHelper::GetValidMinLOD с аргументами *this, InMinLODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4543–4546

```
4545 Возвращает FSkinnedMeshComponentHelper::GetValidMinLOD(*this, InMinLODIndex)
```

<a id="sym-1322825"></a>

## USkinnedMeshComponent::GetLODBias

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4549 · function

```
int32 USkinnedMeshComponent::GetLODBias() const
```

AST · строки 4549–4552

```
4551 Возвращает GSkeletalMeshLODBias
```

<a id="sym-1322826"></a>

## USkinnedMeshComponent::SetCastCapsuleDirectShadow

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4555 · function

```
void USkinnedMeshComponent::SetCastCapsuleDirectShadow(bool bNewValue)
```

AST · строки 4555–4562

```
4557 Если (bNewValue != bCastCapsuleDirectShadow)
4559   Записывает в bCastCapsuleDirectShadow значение bNewValue
4560   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322827"></a>

## USkinnedMeshComponent::SetCastCapsuleIndirectShadow

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4564 · function

```
void USkinnedMeshComponent::SetCastCapsuleIndirectShadow(bool bNewValue)
```

AST · строки 4564–4571

```
4566 Если (bNewValue != bCastCapsuleIndirectShadow)
4568   Записывает в bCastCapsuleIndirectShadow значение bNewValue
4569   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322828"></a>

## USkinnedMeshComponent::SetCapsuleIndirectShadowMinVisibility

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4573 · function

```
void USkinnedMeshComponent::SetCapsuleIndirectShadowMinVisibility(float NewValue)
```

AST · строки 4573–4580

```
4575 Если (NewValue != CapsuleIndirectShadowMinVisibility)
4577   Записывает в CapsuleIndirectShadowMinVisibility значение NewValue
4578   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322829"></a>

## USkinnedMeshComponent::SetEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4582 · function

```
void USkinnedMeshComponent::SetEvaluateWorldPositionOffset(bool bNewValue)
```

AST · строки 4582–4593

```
4584 Если (bEvaluateWorldPositionOffset != bNewValue)
4586   Записывает в bEvaluateWorldPositionOffset значение bNewValue
4587   Если (GetSkinnedAsset() && GetScene() && SceneProxy)
4589     Вызывает SceneProxy->SetEvaluateWorldPositionOffset_GameThread(bNewValue)
4590     Вызывает MarkRenderTransformDirty()
```

<a id="sym-1322830"></a>

## USkinnedMeshComponent::SetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4595 · function

```
void USkinnedMeshComponent::SetWorldPositionOffsetDisableDistance(int32 NewValue)
```

AST · строки 4595–4606

```
4597 Если (WorldPositionOffsetDisableDistance != NewValue)
4599   Записывает в WorldPositionOffsetDisableDistance значение NewValue
4600   Если (GetSkinnedAsset() && GetScene() && SceneProxy)
4602     Вызывает SceneProxy->SetWorldPositionOffsetDisableDistance_GameThread(NewValue)
4603     Вызывает MarkRenderTransformDirty()
```

<a id="sym-1322831"></a>

## USkinnedMeshComponent::SetForceDisableNanite

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4608 · function

```
void USkinnedMeshComponent::SetForceDisableNanite(bool bInForceDisableNanite)
```

AST · строки 4608–4621

```
4610 Если (bForceDisableNanite == bInForceDisableNanite)
4612   Завершает вызов без значения
4614 Записывает в bForceDisableNanite значение bInForceDisableNanite
4617 Если (SceneProxy != nullptr && SceneProxy->IsNaniteMesh() != ShouldNaniteSkin())
4619   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322832"></a>

## USkinnedMeshComponent::GetDesiredSyncLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4624 · function

```
int32 USkinnedMeshComponent::GetDesiredSyncLOD() const
```

AST · строки 4624–4637

```
4626 Если (GetSkinnedAsset() && MeshObject)
4628   Ветка препроцессора — #if WITH_EDITOR
4629     Объявляет — const int32 LODBias = GetLODBias();
4630     Ветка препроцессора — #else
4631       Объявляет — const int32 LODBias = GSkeletalMeshLODBias;
4633   Возвращает MeshObject->MinDesiredLODLevel + LODBias
4636 Возвращает INDEX_NONE
```

<a id="sym-1322833"></a>

## USkinnedMeshComponent::GetBestAvailableLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4639 · function

```
int32 USkinnedMeshComponent::GetBestAvailableLOD() const
```

AST · строки 4639–4654

```
4641 Если (GetSkinnedAsset() && MeshObject)
4643   Объявляет — const FSkeletalMeshRenderData& RenderData = MeshObject->GetSkeletalMeshRenderData();
4647   Объявляет — const int32 BestAvailableLOD = FMath::Max<int32>(RenderData.PendingFirstLODIdx, RenderData.CurrentFirstLODIdx);
4648   Вызывает check(BestAvailableLOD >= 0)
4650   Возвращает BestAvailableLOD
4653 Возвращает INDEX_NONE
```

<a id="sym-1322834"></a>

## USkinnedMeshComponent::SetForceStreamedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4656 · function

```
void USkinnedMeshComponent::SetForceStreamedLOD(int32 LODIndex)
```

AST · строки 4656–4665

```
4658 Объявляет — const int32 OldValue = ForceStreamedLodModel;
4660 Записывает в ForceStreamedLodModel значение FMath::Clamp(LODIndex + 1, 0, GetNumLODs())
4661 Если (OldValue != ForceStreamedLodModel)
4663   Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
```

<a id="sym-1322835"></a>

## USkinnedMeshComponent::SetForceRenderedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4667 · function

```
void USkinnedMeshComponent::SetForceRenderedLOD(int32 LODIndex)
```

AST с фрагментами · строки 4667–4673

```
4669 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Need to add 1 here, because LODIndex is 0-based but ForcedLodModel is 1-based ForcedLodModel = FMath::Clamp(LODIndex + 1, 0, GetNumLODs());
4672 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322836"></a>

## USkinnedMeshComponent::GetForceRenderedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4675 · function

```
int32 USkinnedMeshComponent::GetForceRenderedLOD() const
```

AST · строки 4675–4680

```
4679 Возвращает GetForcedLOD() - 1
```

<a id="sym-1322837"></a>

## USkinnedMeshComponent::GetNumSyncLODs

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4682 · function

```
int32 USkinnedMeshComponent::GetNumSyncLODs() const
```

Возвращает результат GetNumLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4682–4685

```
4684 Возвращает GetNumLODs()
```

<a id="sym-1322838"></a>

## USkinnedMeshComponent::GetForceStreamedLOD

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4687 · function

```
int32 USkinnedMeshComponent::GetForceStreamedLOD() const
```

AST · строки 4687–4692

```
4691 Возвращает ForceStreamedLodModel - 1
```

<a id="sym-1322839"></a>

## USkinnedMeshComponent::UpdateLODStatus

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4694 · function

```
bool USkinnedMeshComponent::UpdateLODStatus()
```

Возвращает результат UpdateLODStatus_Internal с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4694–4697

```
4696 Возвращает UpdateLODStatus_Internal(INDEX_NONE)
```

<a id="sym-1322840"></a>

## USkinnedMeshComponent::UpdateLODStatus_Internal

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4699 · function

```
bool USkinnedMeshComponent::UpdateLODStatus_Internal(int32 InLeaderPoseComponentPredictedLODLevel,bool bRequestedByLeaderPoseComponent)
```

AST с фрагментами · строки 4699–4856

```
4704 Если (LeaderPoseComponent.IsValid() && !bIgnoreLeaderPoseComponentLOD && !bRequestedByLeaderPoseComponent)
4706   Возвращает false
4712 Объявляет — const int32 OldPredictedLODLevel = GetPredictedLODLevel();
4713 Объявляет — int32 NewPredictedLODLevel = OldPredictedLODLevel;
4715 Если (CVarSkinnedMeshSyncStreamingLODClamp.GetValueOnAnyThread() != 0)
4718   Если (bSyncAttachParentLOD && GetAttachParent() && GetAttachParent()->IsA<USkinnedMeshComponent>())
4720     Объявляет — const USkinnedMeshComponent* ParentComponent = Cast<USkinnedMeshComponent>(GetAttachParent());
4721     Записывает в MaxFirstLODIdxInAttachmentTree значение ParentComponent->MaxFirstLODIdxInAttachmentTree
4723   Иначе
4725     Записывает в MaxFirstLODIdxInAttachmentTree значение ComputeMaxFirstLODIdxInAttachmentTree()
4728 Иначе
4730   Записывает в MaxFirstLODIdxInAttachmentTree значение 0
4733 Если (GetSkinnedAsset() != nullptr)
4735   Ветка препроцессора — #if WITH_EDITOR
4736     Объявляет — const int32 LODBias = GetLODBias();
4737     Ветка препроцессора — #else
4738       Объявляет — const int32 LODBias = GSkeletalMeshLODBias;
4741   Объявляет — const int32 MinLodIndex = ComputeMinLOD();
4742   Объявляет — const int32 MaxLODIndex = FMath::Max(GetNumLODs() - 1, MinLodIndex);
4744   Если (MeshObject)
4746     Записывает в MaxDistanceFactor значение MeshObject->MaxDistanceFactor
4750   Объявляет — const int32 LocalForcedLodModel = GetForcedLOD();
4751   Если (LocalForcedLodModel > 0)
4753     Записывает в NewPredictedLODLevel значение FMath::Clamp(LocalForcedLodModel - 1, MinLodIndex, MaxLODIndex)
4755   Иначе
4758     Если (InLeaderPoseComponentPredictedLODLevel != INDEX_NONE && !bIgnoreLeaderPoseComponentLOD)
4760       Записывает в NewPredictedLODLevel значение FMath::Clamp(InLeaderPoseComponentPredictedLODLevel, 0, MaxLODIndex)
4762     Иначе
4762       Если (bSyncAttachParentLOD && GetAttachParent() && GetAttachParent()->IsA(USkinnedMeshComponent::StaticClass()))
4764         Объявляет — const USkinnedMeshComponent* ParentComponent = CastChecked<USkinnedMeshComponent>(GetAttachParent());
4765         Записывает в NewPredictedLODLevel значение FMath::Min(FMath::Max(ParentComponent->GetPredictedLODLevel(), (int32)MaxFirstLODIdxInAttachmentTree), MaxLODIndex)
4767       Иначе
4767         Если (MeshObject)
4769           Записывает в NewPredictedLODLevel значение FMath::Clamp(MeshObject->MinDesiredLODLevel + LODBias, 0, MaxLODIndex)
4772         Иначе
4774           Записывает в NewPredictedLODLevel значение FMath::Clamp(OldPredictedLODLevel, MinLodIndex, MaxLODIndex)
4778     Если ((MinLodIndex > 0))
4780       Если (MinLodIndex <= MaxLODIndex)
4782         Записывает в NewPredictedLODLevel значение FMath::Clamp(NewPredictedLODLevel, MinLodIndex, MaxLODIndex)
4784       Иначе
4786         Записывает в NewPredictedLODLevel значение MaxLODIndex
4791   Если (GetSkinnedAsset()->IsStreamable() && MeshObject)
4796     Объявляет — const FSkeletalMeshRenderData& RenderData = MeshObject->GetSkeletalMeshRenderData();
4797     Записывает в NewPredictedLODLevel значение FMath::Max<int32>(NewPredictedLODLevel, RenderData.PendingFirstLODIdx)
4798     Записывает в NewPredictedLODLevel значение FMath::Max<int32>(NewPredictedLODLevel, RenderData.CurrentFirstLODIdx)
4801   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4802     Если (CVarAnimVisualizeLODs.GetValueOnAnyThread() != 0)
4805       Если (GetSkinnedAsset() && MeshObject && bRecentlyRendered)
4807         Объявляет — const bool bHasValidSyncAttachParent = bSyncAttachParentLOD && GetAttachParent() && GetAttachParent()->IsA(USkinnedMeshComponent::StaticClass());
4808         Если (!bHasValidSyncAttachParent)
4810           Объявляет — const float ScreenSize = FMath::Sqrt(MeshObject->MaxDistanceFactor) * 2.f;
4811           Объявляет — FString DebugString = FString::Printf(TEXT("PredictedLODLevel(%d)\nMinDesiredLODLevel(%d) ForcedLodModel(%d) MinLodIndex(%d) LODBias(%d)\nMaxDistanceFactor(%f) ScreenSize(%f)"), GetPredictedLODLevel(), MeshObject->MinDesiredLODLevel, LocalForcedLodModel, MinLodIndex, LODBias, MeshObject->MaxDistanceFactor, ScreenSize);
4815           Вызывает UpdateVisualizeLODString(DebugString)
4817           Объявляет — FColor DrawColor = FColor::White;
4818           Выбор ветви — switch (GetPredictedLODLevel())
4820             Ветка 0
4820               Записывает в DrawColor значение FColor::White
4820               Выходит из ближайшего цикла или switch — break;
4821             Ветка 1
4821               Записывает в DrawColor значение FColor::Green
4821               Выходит из ближайшего цикла или switch — break;
4822             Ветка 2
4822               Записывает в DrawColor значение FColor::Yellow
4822               Выходит из ближайшего цикла или switch — break;
4823             Ветка 3
4823               Записывает в DrawColor значение FColor::Red
4823               Выходит из ближайшего цикла или switch — break;
4824             Ветка default
4825               Записывает в DrawColor значение FColor::Purple
4825               Выходит из ближайшего цикла или switch — break;
4828           Вызывает DrawDebugString(GetWorld(), Bounds.Origin, DebugString, nullptr, DrawColor, 0.f, true, 1.2f)
4834 Иначе
4836   Записывает в NewPredictedLODLevel значение 0
4840 Объявляет — bool bLODChanged = (NewPredictedLODLevel != OldPredictedLODLevel);
4841 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PredictedLODLevel = NewPredictedLODLevel;
4843 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4855 Возвращает bLODChanged
```

<a id="sym-1322841"></a>

## USkinnedMeshComponent::ComputeMaxFirstLODIdxInAttachmentTree

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4858 · function

```
uint8 USkinnedMeshComponent::ComputeMaxFirstLODIdxInAttachmentTree() const
```

AST · строки 4858–4881

```
4860 Объявляет — const TArray<TObjectPtr<USceneComponent>>& LocalAttachChildren = GetAttachChildren();
4861 Объявляет — uint8 Result = 0;
4863 Перебор — for (const TObjectPtr<USceneComponent>& AttachChild : LocalAttachChildren)
4865   Объявляет — const USkinnedMeshComponent* AttachSkinnedMeshComponent = Cast<USkinnedMeshComponent>(AttachChild);
4866   Если (AttachSkinnedMeshComponent && AttachSkinnedMeshComponent->bSyncAttachParentLOD)
4868     Объявляет — const uint8 ChildResult = AttachSkinnedMeshComponent->ComputeMaxFirstLODIdxInAttachmentTree();
4869     Записывает в Result значение FMath::Max(Result, ChildResult)
4873 Если (GetSkinnedAsset() && GetSkinnedAsset()->IsStreamable() && MeshObject)
4875   Объявляет — const FSkeletalMeshRenderData& RenderData = MeshObject->GetSkeletalMeshRenderData();
4876   Записывает в Result значение FMath::Max(Result, RenderData.PendingFirstLODIdx)
4877   Записывает в Result значение FMath::Max(Result, RenderData.CurrentFirstLODIdx)
4880 Возвращает Result
```

<a id="sym-1322842"></a>

## USkinnedMeshComponent::FinalizeBoneTransform

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4883 · function

```
void USkinnedMeshComponent::FinalizeBoneTransform()
```

AST · строки 4883–4898

```
4885 Вызывает FlipEditableSpaceBases()
4887 Записывает в bHasValidBoneTransform значение true
4889 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
4890   Если (TransformHandle.IsValid())
4892     Объявляет — FTransformDynamicState Ds;
4893     Вызывает Ds.SetBoneTransforms(GetComponentSpaceTransforms())
4894     Вызывает const_cast<FTransformHandle&>(TransformHandle).Update(Ds)
```

<a id="sym-1322843"></a>

## USkinnedMeshComponent::FlipEditableSpaceBases

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4900 · function

```
void USkinnedMeshComponent::FlipEditableSpaceBases()
```

AST · строки 4900–4949

```
4902 Если (bNeedToFlipSpaceBaseBuffers)
4904   Записывает в bNeedToFlipSpaceBaseBuffers значение false
4906   Если (bDoubleBufferedComponentSpaceTransforms)
4908     Записывает в CurrentReadComponentTransforms значение CurrentEditableComponentTransforms
4909     Записывает в CurrentEditableComponentTransforms значение 1 - CurrentEditableComponentTransforms
4912     Если (!bHasValidBoneTransform)
4914       Записывает в GetEditableComponentSpaceTransforms() значение GetComponentSpaceTransforms()
4915       Записывает в GetEditableBoneVisibilityStates() значение GetBoneVisibilityStates()
4916       Записывает в bBoneVisibilityDirty значение false
4919     Иначе
4919       Если (bBoneVisibilityDirty)
4921         Записывает в GetEditableBoneVisibilityStates() значение GetBoneVisibilityStates()
4922         Записывает в bBoneVisibilityDirty значение false
4925   Иначе
4928     Если (bHasValidBoneTransform)
4930       Записывает в PreviousComponentSpaceTransformsArray значение GetComponentSpaceTransforms()
4931       Записывает в PreviousBoneVisibilityStates значение GetBoneVisibilityStates()
4934     Записывает в CurrentReadComponentTransforms значение CurrentEditableComponentTransforms = 0
4937     Если (!bHasValidBoneTransform)
4939       Записывает в PreviousComponentSpaceTransformsArray значение GetComponentSpaceTransforms()
4940       Записывает в PreviousBoneVisibilityStates значение GetBoneVisibilityStates()
4944   Вызывает BoneTransformUpdateMethodQueue.Add(EBoneTransformUpdateMethod::AnimationUpdate)
4947   Вызывает UpdateBoneTransformRevisionNumber()
```

<a id="sym-1322844"></a>

## USkinnedMeshComponent::SetComponentSpaceTransformsDoubleBuffering

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4951 · function

```
void USkinnedMeshComponent::SetComponentSpaceTransformsDoubleBuffering(bool bInDoubleBufferedComponentSpaceTransforms)
```

AST · строки 4951–4963

```
4953 Записывает в bDoubleBufferedComponentSpaceTransforms значение bInDoubleBufferedComponentSpaceTransforms
4955 Если (bDoubleBufferedComponentSpaceTransforms)
4957   Записывает в CurrentEditableComponentTransforms значение 1 - CurrentReadComponentTransforms
4959 Иначе
4961   Записывает в CurrentEditableComponentTransforms значение CurrentReadComponentTransforms = 0
```

<a id="sym-1322845"></a>

## USkinnedMeshComponent::GetCPUSkinnedVertices

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4965 · function

```
void USkinnedMeshComponent::GetCPUSkinnedVertices(TArray<FFinalSkinVertex> & OutVertices,int32 InLODIndex) const
```

AST · строки 4965–4996

```
4969 Объявляет — USkinnedMeshComponent* MutableThis = const_cast<USkinnedMeshComponent*>(this);
4971 Объявляет — USkinnedMeshComponent* PoseComponent = MutableThis->LeaderPoseComponent.Get() ? MutableThis->LeaderPoseComponent.Get() : MutableThis;
4973 Объявляет — int32 CachedForcedLOD = PoseComponent->GetForcedLOD();
4974 Вызывает PoseComponent->SetForcedLOD(InLODIndex + 1)
4975 Вызывает PoseComponent->UpdateLODStatus()
4976 Вызывает PoseComponent->RefreshBoneTransforms(nullptr)
4979 Объявляет — const bool bCachedRenderStatic = bRenderStatic;
4980 Записывает в MutableThis->bRenderStatic значение false
4983 Объявляет — const bool bCachedCPUSkinning = GetCPUSkinningEnabled();
4984 Объявляет — constexpr bool bRecreateRenderStateImmediately = true;
4985 Вызывает MutableThis->SetCPUSkinningEnabled(true, bRecreateRenderStateImmediately)
4987 Вызывает check(MeshObject)
4988 Вызывает check(MeshObject->IsCPUSkinned())
4990 Вызывает GetCPUSkinnedCachedFinalVertices(OutVertices)
4993 Вызывает PoseComponent->SetForcedLOD(CachedForcedLOD)
4994 Записывает в MutableThis->bRenderStatic значение bCachedRenderStatic
4995 Вызывает MutableThis->SetCPUSkinningEnabled(bCachedCPUSkinning, bRecreateRenderStateImmediately)
```

<a id="sym-1322846"></a>

## USkinnedMeshComponent::GetCPUSkinnedCachedFinalVertices

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 4998 · function

```
void USkinnedMeshComponent::GetCPUSkinnedCachedFinalVertices(TArray<FFinalSkinVertex> & OutVertices) const
```

AST · строки 4998–5005

```
5000 Если (MeshObject && MeshObject->IsCPUSkinned())
5003   Записывает в OutVertices значение static_cast<FSkeletalMeshObjectCPUSkin*>(MeshObject)->GetCachedFinalVertices()
```

<a id="sym-1322847"></a>

## USkinnedMeshComponent::GetNaniteResources

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5007 · function

```
const Nanite::FResources * USkinnedMeshComponent::GetNaniteResources() const
```

Возвращает результат FSkinnedMeshComponentHelper::GetNaniteResources с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5007–5010

```
5009 Возвращает FSkinnedMeshComponentHelper::GetNaniteResources(*this)
```

<a id="sym-1322848"></a>

## USkinnedMeshComponent::HasValidNaniteData

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5012 · function

```
bool USkinnedMeshComponent::HasValidNaniteData() const
```

Возвращает результат FSkinnedMeshComponentHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5012–5015

```
5014 Возвращает FSkinnedMeshComponentHelper::HasValidNaniteData(*this)
```

<a id="sym-1322849"></a>

## USkinnedMeshComponent::ReleaseResources

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5017 · function

```
void USkinnedMeshComponent::ReleaseResources()
```

AST · строки 5017–5026

```
5019 Цикл — for (int32 LODIndex = 0; LODIndex < LODInfo.Num(); LODIndex++)
5021   Вызывает LODInfo[LODIndex].BeginReleaseOverrideVertexColors()
5022   Вызывает LODInfo[LODIndex].BeginReleaseOverrideSkinWeights()
5025 Вызывает DetachFence.BeginFence()
```

<a id="sym-1322850"></a>

## USkinnedMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5028 · function

```
void USkinnedMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

AST · строки 5028–5039

```
5030 Если (GetSkinnedAsset())
5032   Если (LODIdx < 0)
5034     Записывает в LODIdx значение GetSkinnedAsset()->GetMinLodIdx(true)
5036   Вызывает GetSkinnedAsset()->RegisterMipLevelChangeCallback(GetPrimitiveComponentInterface(), LODIdx, TimeoutSecs, bOnStreamIn, MoveTemp(Callback))
5037   Записывает в bMipLevelCallbackRegistered значение true
```

<a id="sym-1322851"></a>

## USkinnedMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5041 · function

```
void USkinnedMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

AST · строки 5041–5048

```
5043 Если (GetSkinnedAsset())
5045   Вызывает GetSkinnedAsset()->RegisterMipLevelChangeCallback(GetPrimitiveComponentInterface(), TimeoutStartSecs, MoveTemp(CallbackStreamingStart), TimeoutDoneSecs, MoveTemp(CallbackStreamingDone))
5046   Записывает в bMipLevelCallbackRegistered значение true
```

<a id="sym-1322852"></a>

## USkinnedMeshComponent::PrestreamMeshLODs

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5050 · function

```
bool USkinnedMeshComponent::PrestreamMeshLODs(float Seconds)
```

AST · строки 5050–5060

```
5052 Если (USkinnedAsset* Asset = GetSkinnedAsset())
5054   Объявляет — static IConsoleVariable* CVarAllowFastForceResident = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.AllowFastForceResident"));
5055   Записывает в Asset->bIgnoreStreamingMipBias значение CVarAllowFastForceResident && CVarAllowFastForceResident->GetInt()
5056   Вызывает Asset->SetForceMipLevelsToBeResident(Seconds)
5057   Возвращает IStreamingManager::Get().GetRenderAssetStreamingManager().FastForceFullyResident(Asset)
5059 Возвращает false
```

<a id="sym-1322853"></a>

## USkinnedMeshComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5062 · function

```
void USkinnedMeshComponent::BeginDestroy()
```

AST · строки 5062–5105

```
5064 Если (GetSkinnedAsset() && bMipLevelCallbackRegistered)
5066   Вызывает GetSkinnedAsset()->RemoveMipLevelChangeCallback(this)
5067   Записывает в bMipLevelCallbackRegistered значение false
5070 Вызывает Super::BeginDestroy()
5071 Вызывает ReleaseResources()
5073 Ветка препроцессора — #if WITH_EDITOR
5075   Вызывает FObjectCacheEventSink::NotifySkinnedMeshChanged_Concurrent(GetSkinnedMeshComponentInterface())
5078 Если (bSkinWeightProfilePending)
5080   Записывает в bSkinWeightProfilePending значение false
5081   Если (FSkinWeightProfileManager * Manager = FSkinWeightProfileManager::Get(GetWorld()))
5083     Вызывает Manager->CancelSkinWeightProfileRequest(this)
5088 Если (RefPoseOverride)
5090   Записывает в RefPoseOverride значение nullptr
5097 Объявляет — const int32 NumFollowerComponents = FollowerPoseComponents.Num();
5098 Цикл — for(int32 FollowerIndex = NumFollowerComponents - 1; FollowerIndex >= 0; --FollowerIndex)
5100   Если (USkinnedMeshComponent* Follower = FollowerPoseComponents[FollowerIndex].Get())
5102     Вызывает Follower->SetLeaderPoseComponent(nullptr)
```

<a id="sym-1322854"></a>

## FSkelMeshComponentLODInfo::FSkelMeshComponentLODInfo

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5109 · function

```
FSkelMeshComponentLODInfo::FSkelMeshComponentLODInfo()
```

AST · строки 5109–5111

```
5110 Пустое тело функции.
```

<a id="sym-1322855"></a>

## FSkelMeshComponentLODInfo::~FSkelMeshComponentLODInfo

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5113 · function

```
FSkelMeshComponentLODInfo::~FSkelMeshComponentLODInfo()
```

AST · строки 5113–5117

```
5115 Вызывает CleanUpOverrideVertexColors()
5116 Вызывает CleanUpOverrideSkinWeights()
```

<a id="sym-1322856"></a>

## FSkelMeshComponentLODInfo::SetActiveSkinWeightProfileStack

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5119 · function

```
void FSkelMeshComponentLODInfo::SetActiveSkinWeightProfileStack(const FSkinWeightProfileStack & InProfileStack)
```

Выполняет присваивание ProfileStackRequest из InProfileStack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5119–5122

```
5121 Записывает в ProfileStackRequest значение InProfileStack
```

<a id="sym-1322857"></a>

## FSkelMeshComponentLODInfo::GetActiveSkinWeightProfileStack

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5124 · function

```
bool FSkelMeshComponentLODInfo::GetActiveSkinWeightProfileStack(FSkinWeightProfileStack & OutProfileStack) const
```

AST · строки 5124–5128

```
5126 Записывает в OutProfileStack значение ProfileStackRequest
5127 Возвращает !ProfileStackRequest.IsEmpty()
```

<a id="sym-1322858"></a>

## FSkelMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5131 · function

```
void FSkelMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock()
```

AST · строки 5131–5142

```
5133 Если (OverrideVertexColors)
5136   Вызывает BeginReleaseResource(OverrideVertexColors, &UE::RenderCommandPipe::SkeletalMesh)
5138   Вызывает FlushRenderingCommands()
5140   Вызывает CleanUpOverrideVertexColors()
```

<a id="sym-1322859"></a>

## FSkelMeshComponentLODInfo::BeginReleaseOverrideVertexColors

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5144 · function

```
bool FSkelMeshComponentLODInfo::BeginReleaseOverrideVertexColors()
```

AST · строки 5144–5154

```
5146 Если (OverrideVertexColors)
5149   Вызывает BeginReleaseResource(OverrideVertexColors, &UE::RenderCommandPipe::SkeletalMesh)
5150   Возвращает true
5153 Возвращает false
```

<a id="sym-1322860"></a>

## FSkelMeshComponentLODInfo::EndReleaseOverrideVertexColors

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5156 · function

```
void FSkelMeshComponentLODInfo::EndReleaseOverrideVertexColors()
```

Передаёт управление CleanUpOverrideVertexColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5156–5159

```
5158 Вызывает CleanUpOverrideVertexColors()
```

<a id="sym-1322861"></a>

## FSkelMeshComponentLODInfo::CleanUpOverrideVertexColors

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5161 · function

```
void FSkelMeshComponentLODInfo::CleanUpOverrideVertexColors()
```

AST · строки 5161–5168

```
5163 Если (OverrideVertexColors)
5165   Операция — delete OverrideVertexColors
5166   Записывает в OverrideVertexColors значение nullptr
```

<a id="sym-1322862"></a>

## FSkelMeshComponentLODInfo::ReleaseOverrideSkinWeightsAndBlock

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5170 · function

```
void FSkelMeshComponentLODInfo::ReleaseOverrideSkinWeightsAndBlock()
```

AST · строки 5170–5181

```
5172 Если (OverrideSkinWeights)
5175   Вызывает OverrideSkinWeights->BeginReleaseResources()
5177   Вызывает FlushRenderingCommands()
5179   Вызывает CleanUpOverrideSkinWeights()
```

<a id="sym-1322863"></a>

## FSkelMeshComponentLODInfo::BeginReleaseOverrideSkinWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5183 · function

```
bool FSkelMeshComponentLODInfo::BeginReleaseOverrideSkinWeights()
```

AST · строки 5183–5193

```
5185 Если (OverrideSkinWeights)
5188   Вызывает OverrideSkinWeights->BeginReleaseResources()
5189   Возвращает true
5192 Возвращает false
```

<a id="sym-1322864"></a>

## FSkelMeshComponentLODInfo::EndReleaseOverrideSkinWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5195 · function

```
void FSkelMeshComponentLODInfo::EndReleaseOverrideSkinWeights()
```

Передаёт управление CleanUpOverrideSkinWeights без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5195–5198

```
5197 Вызывает CleanUpOverrideSkinWeights()
```

<a id="sym-1322865"></a>

## FSkelMeshComponentLODInfo::CleanUpOverrideSkinWeights

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5200 · function

```
void FSkelMeshComponentLODInfo::CleanUpOverrideSkinWeights()
```

AST · строки 5200–5212

```
5202 Если (OverrideSkinWeights)
5204   Операция — delete OverrideSkinWeights
5205   Записывает в OverrideSkinWeights значение nullptr
5208 Если (OverrideProfileSkinWeights)
5210   Записывает в OverrideProfileSkinWeights значение nullptr
```

<a id="sym-1322866"></a>

## USkinnedMeshComponent::SetVertexColorOverride_LinearColor

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5216 · function

```
void USkinnedMeshComponent::SetVertexColorOverride_LinearColor(int32 LODIndex,const TArray<FLinearColor> & VertexColors)
```

AST · строки 5216–5229

```
5218 Объявляет — TArray<FColor> Colors;
5219 Если (VertexColors.Num() > 0)
5221   Вызывает Colors.SetNum(VertexColors.Num())
5223   Цикл — for (int32 ColorIdx = 0; ColorIdx < VertexColors.Num(); ColorIdx++)
5225     Записывает в Colors[ColorIdx] значение VertexColors[ColorIdx].ToFColor(false)
5228 Вызывает SetVertexColorOverride(LODIndex, Colors)
```

<a id="sym-1322867"></a>

## USkinnedMeshComponent::SetVertexColorOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5232 · function

```
void USkinnedMeshComponent::SetVertexColorOverride(int32 LODIndex,const TArray<FColor> & VertexColors)
```

AST · строки 5232–5294

```
5234 Вызывает LLM_SCOPE_BYNAME(TEXT("SkeletalMesh/VertexColorOverride"))
5236 Вызывает InitLODInfos()
5238 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
5241 Если (SkelMeshRenderData != nullptr && LODInfo.IsValidIndex(LODIndex) && SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
5243   Вызывает ensure(LODInfo.Num() == SkelMeshRenderData->LODRenderData.Num())
5245   Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5246   Если (Info.OverrideVertexColors != nullptr)
5248     Вызывает Info.ReleaseOverrideVertexColorsAndBlock()
5251   Объявляет — const TArray<FColor>* UseColors;
5252   Объявляет — TArray<FColor> ResizedColors;
5254   Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
5255   Объявляет — const int32 ExpectedNumVerts = LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
5258   Если (VertexColors.Num() == ExpectedNumVerts)
5260     Записывает в UseColors значение &VertexColors
5263   Иначе
5266     Вызывает ResizedColors.AddUninitialized(ExpectedNumVerts)
5269     Объявляет — int32 VertCount = 0;
5270     Цикл с условием — while (VertCount < ExpectedNumVerts)
5272       Если (VertCount < VertexColors.Num())
5274         Записывает в ResizedColors[VertCount] значение VertexColors[VertCount]
5276       Иначе
5278         Записывает в ResizedColors[VertCount] значение FColor::White
5281       Операция — VertCount++
5284     Записывает в UseColors значение &ResizedColors
5287   Записывает в Info.OverrideVertexColors значение new FColorVertexBuffer
5288   Вызывает Info.OverrideVertexColors->InitFromColorArray(*UseColors)
5290   Вызывает BeginInitResource(Info.OverrideVertexColors, &UE::RenderCommandPipe::SkeletalMesh)
5292   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322868"></a>

## USkinnedMeshComponent::ClearVertexColorOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5296 · function

```
void USkinnedMeshComponent::ClearVertexColorOverride(int32 LODIndex)
```

AST · строки 5296–5308

```
5299 Если (LODInfo.IsValidIndex(LODIndex))
5301   Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5302   Если (Info.OverrideVertexColors != nullptr)
5304     Вызывает Info.ReleaseOverrideVertexColorsAndBlock()
5305     Вызывает MarkRenderStateDirty()
```

<a id="sym-1322869"></a>

## CreateSectionSkinWeightsArray

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5314 · function

```
void CreateSectionSkinWeightsArray(const TArray<FSkelMeshSkinWeightInfo> & InSourceWeights,int32 StartIndex,int32 NumVerts,const TMap<int32,int32> & SkelToSectionBoneMap,TArray<FSkinWeightInfo> & OutGPUWeights,TArray<int32> & OutInvalidBones)
```

AST · строки 5314–5385

```
5322 Вызывает OutGPUWeights.AddUninitialized(NumVerts)
5324 Объявляет — TArray<int32> InvalidBones;
5326 Объявляет — bool bWeightUnderrun = false;
5328 Цикл — for(int VertIndex = StartIndex; VertIndex < StartIndex + NumVerts; VertIndex++)
5330   Объявляет — FSkinWeightInfo& TargetWeight = OutGPUWeights[VertIndex];
5332   Если (VertIndex < InSourceWeights.Num())
5334     Объявляет — const FSkelMeshSkinWeightInfo& SrcWeight = InSourceWeights[VertIndex];
5337     Цикл — for (int32 InfIndex = 0; InfIndex < MAX_TOTAL_INFLUENCES; InfIndex++)
5340       Записывает в TargetWeight.InfluenceBones[InfIndex] значение 0
5341       Записывает в TargetWeight.InfluenceWeights[InfIndex] значение 0
5345       Объявляет — const uint16 InfWeight = (SrcWeight.Weights[InfIndex] << 8) | SrcWeight.Weights[InfIndex];
5346       Если (InfWeight > 0)
5348         Объявляет — const int32 SkelBoneIndex = SrcWeight.Bones[InfIndex];
5349         Объявляет — const int32* SectionBoneIndexPtr = SkelToSectionBoneMap.Find(SkelBoneIndex);
5352         Если (SectionBoneIndexPtr)
5354           Записывает в TargetWeight.InfluenceBones[InfIndex] значение *SectionBoneIndexPtr
5355           Записывает в TargetWeight.InfluenceWeights[InfIndex] значение InfWeight
5358         Иначе
5360           Вызывает OutInvalidBones.AddUnique(SkelBoneIndex)
5366   Иначе
5368     Записывает в bWeightUnderrun значение true
5370     Записывает в TargetWeight.InfluenceBones[0] значение 0
5371     Записывает в TargetWeight.InfluenceWeights[0] значение UE::AnimationCore::MaxRawBoneWeight
5373     Цикл — for (int32 InfIndex = 1; InfIndex < MAX_TOTAL_INFLUENCES; InfIndex++)
5375       Записывает в TargetWeight.InfluenceBones[InfIndex] значение 0
5376       Записывает в TargetWeight.InfluenceWeights[InfIndex] значение 0
5381 Если (bWeightUnderrun)
5383   Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "SetSkinWeightOverride: Too few weights specified.")
```

<a id="sym-1322870"></a>

## CreateSkinWeightsArray

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5387 · function

```
void CreateSkinWeightsArray(const TArray<FSkelMeshSkinWeightInfo> & InSourceWeights,FSkeletalMeshLODRenderData & LODData,TArray<FSkinWeightInfo> & OutGPUWeights,const FReferenceSkeleton & RefSkel)
```

AST · строки 5387–5425

```
5394 Объявляет — int32 BaseVertIndex = 0;
5395 Цикл — for (int32 SectionIdx = 0; SectionIdx < LODData.RenderSections.Num(); SectionIdx++)
5397   Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIdx];
5398   Объявляет — const int32 NumVertsInSection = Section.NumVertices;
5401   Объявляет — TMap<int32, int32> SkelToSectionBoneMap;
5402   Цикл — for (int32 i = 0; i < Section.BoneMap.Num(); i++)
5404     Вызывает SkelToSectionBoneMap.Add(Section.BoneMap[i], i)
5408   Объявляет — TArray<int32> InvalidBones;
5409   Вызывает CreateSectionSkinWeightsArray(InSourceWeights, BaseVertIndex, NumVertsInSection, SkelToSectionBoneMap, OutGPUWeights, InvalidBones)
5412   Если (InvalidBones.Num() > 0)
5414     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "SetSkinWeightOverride: Invalid bones index specified for section %d:", SectionIdx)
5416     Перебор — for (int32 BoneIndex : InvalidBones)
5418       Объявляет — FName BoneName = RefSkel.GetBoneName(BoneIndex);
5419       Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "SetSkinWeightOverride: %d %ls", BoneIndex, *BoneName.ToString())
5423   Обновляет BaseVertIndex операцией += с NumVertsInSection
```

<a id="sym-1322871"></a>

## USkinnedMeshComponent::SetSkinWeightOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5428 · function

```
void USkinnedMeshComponent::SetSkinWeightOverride(int32 LODIndex,const TArray<FSkelMeshSkinWeightInfo> & SkinWeights)
```

AST · строки 5428–5486

```
5430 Вызывает LLM_SCOPE_BYNAME(TEXT("SkeletalMesh/SkinWeightOverride"))
5432 Вызывает InitLODInfos()
5434 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
5437 Если (SkelMeshRenderData != nullptr && LODInfo.IsValidIndex(LODIndex) && SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
5439   Вызывает ensure(LODInfo.Num() == SkelMeshRenderData->LODRenderData.Num())
5441   Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5442   Если (Info.OverrideSkinWeights != nullptr)
5444     Вызывает Info.ReleaseOverrideSkinWeightsAndBlock()
5447   Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
5448   Объявляет — const int32 ExpectedNumVerts = LODData.GetNumVertices();
5451   Если (SkinWeights.Num() >= ExpectedNumVerts)
5453     Если (SkinWeights.Num() > ExpectedNumVerts)
5455       Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "SetSkinWeightOverride: Too many weights - expected %d, got %d - truncating", ExpectedNumVerts, SkinWeights.Num())
5458     Объявляет — uint32 NumBoneInfluences = LODData.GetVertexBufferMaxBoneInfluences();
5459     Объявляет — bool bUse16BitBoneIndex = LODData.DoesVertexBufferUse16BitBoneIndex();
5462     Записывает в Info.OverrideSkinWeights значение new FSkinWeightVertexBuffer
5463     Вызывает Info.OverrideSkinWeights->SetNeedsCPUAccess(true)
5464     Вызывает Info.OverrideSkinWeights->SetMaxBoneInfluences(NumBoneInfluences)
5465     Вызывает Info.OverrideSkinWeights->SetUse16BitBoneIndex(bUse16BitBoneIndex)
5467     Объявляет — const USkinnedAsset* Mesh = GetSkinnedAsset();
5468     Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
5469       Объявляет — const FName OwnerName(USkinnedAsset::GetLODPathName(Mesh, LODIndex));
5470       Вызывает Info.OverrideSkinWeights->SetOwnerName(OwnerName)
5473     Объявляет — const FReferenceSkeleton& RefSkel = Mesh->GetRefSkeleton();
5474     Объявляет — TArray<FSkinWeightInfo> GPUWeights;
5475     Вызывает CreateSkinWeightsArray(SkinWeights, LODData, GPUWeights, RefSkel)
5476     Записывает в *(Info.OverrideSkinWeights) значение GPUWeights
5477     Вызывает Info.OverrideSkinWeights->BeginInitResources()
5479     Вызывает MarkRenderStateDirty()
5481   Иначе
5483     Вызывает UE_LOGF(LogSkinnedMeshComp, Warning, "SetSkinWeightOverride: Not enough weights - expected %d, got %d - aborting.", ExpectedNumVerts, SkinWeights.Num())
```

<a id="sym-1322872"></a>

## USkinnedMeshComponent::ClearSkinWeightOverride

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5488 · function

```
void USkinnedMeshComponent::ClearSkinWeightOverride(int32 LODIndex)
```

AST · строки 5488–5502

```
5490 Вызывает SCOPED_NAMED_EVENT(USkinnedMeshComponent_ClearSkinWeightOverride, FColor::Yellow)
5493 Если (LODInfo.IsValidIndex(LODIndex))
5495   Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5496   Если (Info.OverrideSkinWeights != nullptr)
5498     Вызывает Info.ReleaseOverrideSkinWeightsAndBlock()
5499     Вызывает MarkRenderStateDirty()
```

<a id="sym-1322873"></a>

## USkinnedMeshComponent::SetSkinWeightProfile

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5505 · function

```
bool USkinnedMeshComponent::SetSkinWeightProfile(FName InProfileName,ESkinWeightProfileLayer InLayer)
```

AST · строки 5505–5513

```
5510 Объявляет — FSkinWeightProfileStack ProfileStack{CurrentSkinWeightProfileLayers};
5511 Записывает в ProfileStack[static_cast<int32>(InLayer)] значение InProfileName
5512 Возвращает SetSkinWeightProfileStack(ProfileStack)
```

<a id="sym-1322874"></a>

## USkinnedMeshComponent::ClearSkinWeightProfile

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5515 · function

```
void USkinnedMeshComponent::ClearSkinWeightProfile(ESkinWeightProfileLayer InLayer)
```

AST · строки 5515–5522

```
5519 Объявляет — FSkinWeightProfileStack ProfileStack{CurrentSkinWeightProfileLayers};
5520 Записывает в ProfileStack[static_cast<int32>(InLayer)] значение NAME_None
5521 Вызывает SetSkinWeightProfileStack(ProfileStack)
```

<a id="sym-1322875"></a>

## USkinnedMeshComponent::ClearAllSkinWeightProfiles

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5525 · function

```
void USkinnedMeshComponent::ClearAllSkinWeightProfiles()
```

AST · строки 5525–5528

```
5527 Вызывает SetSkinWeightProfileStack(FSkinWeightProfileStack())
```

<a id="sym-1322876"></a>

## USkinnedMeshComponent::UnloadSkinWeightProfile

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5531 · function

```
void USkinnedMeshComponent::UnloadSkinWeightProfile(FName InProfileName)
```

AST · строки 5531–5577

```
5533 Ветка препроцессора — #if 0
5534   Если (FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData())
5536     Если (LODInfo.Num())
5538       Объявляет — bool bCleared = false;
5539       Цикл — for (int32 LODIndex = 0; LODIndex < LODInfo.Num(); ++LODIndex)
5542         Объявляет — FSkeletalMeshLODRenderData& RenderData = SkelMeshRenderData->LODRenderData[LODIndex];
5543         Вызывает RenderData.SkinWeightProfilesData.ReleaseBuffer(InProfileName)
5546         Если (CurrentSkinWeightProfileName == InProfileName)
5548           Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5549           Записывает в Info.OverrideProfileSkinWeights значение nullptr
5550           Записывает в bCleared значение true
5554       Если (bCleared)
5556         Вызывает UpdateSkinWeightOverrideBuffer()
5560     Если (bSkinWeightProfilePending)
5562       Если (FSkinWeightProfileManager * Manager = FSkinWeightProfileManager::Get(GetWorld()))
5564         Вызывает Manager->CancelSkinWeightProfileRequest(this)
5567       Записывает в bSkinWeightProfilePending значение false
5571   Если (CurrentSkinWeightProfileName == InProfileName)
5573     Записывает в bSkinWeightProfileSet значение false
5574     Записывает в CurrentSkinWeightProfileName значение NAME_None
```

<a id="sym-1322877"></a>

## USkinnedMeshComponent::IsUsingSkinWeightProfile

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5579 · function

```
bool USkinnedMeshComponent::IsUsingSkinWeightProfile() const
```

AST · строки 5579–5600

```
5581 Если (bSkinWeightProfileSet)
5583   Возвращает true
5586 Если (USkinnedAsset* Asset = GetSkinnedAsset())
5588   Если (Asset->IsCompiling())
5590     Возвращает false
5593   Если (const FSkinWeightProfilesData* ProfileData = Asset->GetSkinWeightProfilesData(GetPredictedLODLevel()))
5595     Возвращает ProfileData->IsDefaultOverridden() || ProfileData->IsStaticOverridden()
5599 Возвращает false
```

<a id="sym-1322878"></a>

## USkinnedMeshComponent::GetCurrentSkinWeightProfileName

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5602 · function

```
FName USkinnedMeshComponent::GetCurrentSkinWeightProfileName(ESkinWeightProfileLayer InLayer) const
```

AST · строки 5602–5608

```
5606 Объявляет — const int32 LayerIndex = static_cast<int32>(InLayer);
5607 Возвращает GetCurrentSkinWeightProfileLayerNames()[LayerIndex]
```

<a id="sym-1322879"></a>

## USkinnedMeshComponent::GetCurrentSkinWeightProfileLayerNames

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5610 · function

```
TArray<FName> USkinnedMeshComponent::GetCurrentSkinWeightProfileLayerNames() const
```

AST · строки 5610–5643

```
5612 Объявляет — FSkinWeightProfileStack ProfileStack;
5613 Если (bSkinWeightProfileSet)
5615   Записывает в ProfileStack значение FSkinWeightProfileStack{CurrentSkinWeightProfileLayers}
5618 Объявляет — TArray<FName> ProfileNames;
5619 Вызывает ProfileNames.SetNum(FSkinWeightProfileStack::MaxLayerCount)
5621 Если (USkinnedAsset* Asset = GetSkinnedAsset())
5623   Если (Asset->IsCompiling())
5626     Возвращает ProfileNames
5629   Если (const FSkinWeightProfilesData* ProfileData = Asset->GetSkinWeightProfilesData(GetPredictedLODLevel()))
5631     Если ( ProfileData->IsDefaultOverridden() || ProfileData->IsStaticOverridden())
5633       Записывает в ProfileStack значение ProfileData->GetDefaultProfileStack()
5638 Цикл — for (int32 LayerIndex = 0; LayerIndex < FSkinWeightProfileStack::MaxLayerCount; ++LayerIndex)
5640   Записывает в ProfileNames[LayerIndex] значение ProfileStack[LayerIndex]
5642 Возвращает ProfileNames
```

<a id="sym-1322880"></a>

## USkinnedMeshComponent::IsSkinWeightProfileManagementOnRenderThread

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5645 · function

```
bool USkinnedMeshComponent::IsSkinWeightProfileManagementOnRenderThread() const
```

AST · строки 5645–5648

```
5647 Возвращает bSkinWeightProfileOnRenderThread || IsSkinnedMeshSkinWeightProfilesOnRenderThread()
```

<a id="sym-1322881"></a>

## USkinnedMeshComponent::UpdateSkinWeightOverrideBuffer

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5650 · function

```
void USkinnedMeshComponent::UpdateSkinWeightOverrideBuffer()
```

AST · строки 5650–5661

```
5653 Записывает в bForceMeshObjectUpdate значение true
5654 Вызывает MarkRenderStateDirty()
5657 Если (MeshObject)
5659   Вызывает MeshObject->UpdateSkinWeightBuffer(this)
```

<a id="sym-1322882"></a>

## USkinnedMeshComponent::SetSkinWeightProfileStack

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5663 · function

```
bool USkinnedMeshComponent::SetSkinWeightProfileStack(const FSkinWeightProfileStack & InProfileStack)
```

AST с фрагментами · строки 5663–5854

```
5666 Объявляет — FSkinWeightProfileStack NormalizedProfileStack(InProfileStack.Normalized());
5669 Если (NormalizedProfileStack == FSkinWeightProfileStack{CurrentSkinWeightProfileLayers}.Normalized())
5671   Возвращает true
5674 Объявляет — bool bChanged = false;
5676 Если (FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData())
5678   Если (IsSkinWeightProfileManagementOnRenderThread())
5680     Вызывает InitLODInfos()
5682     Объявляет — const int32 LODStartIndex = FMath::Max(0, GSkinWeightProfilesAllowedFromLOD + 1);
5683     Цикл — for (int32 LODIndex = LODStartIndex; LODIndex < LODInfo.Num(); ++LODIndex)
5685       Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5686       Объявляет — FSkeletalMeshLODRenderData& LODRenderData = SkelMeshRenderData->LODRenderData[LODIndex];
5688       Объявляет — FSkinWeightProfileStack ActiveProfileStack;
5689       Вызывает Info.GetActiveSkinWeightProfileStack(ActiveProfileStack)
5690       Если (ActiveProfileStack != NormalizedProfileStack)
5692         Вызывает Info.SetActiveSkinWeightProfileStack(NormalizedProfileStack)
5693         Записывает в bChanged значение true
5697     Если (NormalizedProfileStack.IsEmpty() && bChanged)
5701       Вызывает UpdateSkinWeightOverrideBuffer()
5703     Иначе
5703       Если (bChanged)
5705         Записывает в bSkinWeightProfilePending значение true
5708   Иначе
5710     Если (NormalizedProfileStack.IsEmpty())
5712       Если (bSkinWeightProfileSet)
5714         Объявляет — bool bCleared = false;
5716         Вызывает InitLODInfos()
5718         Цикл — for (int32 LODIndex = 0; LODIndex < LODInfo.Num(); ++LODIndex)
5720           Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5721           Обновляет bCleared операцией |= с (Info.OverrideProfileSkinWeights != nullptr)
5722           Записывает в Info.OverrideProfileSkinWeights значение nullptr
5725         Если (bCleared)
5727           Вызывает UpdateSkinWeightOverrideBuffer()
5732       Если (bSkinWeightProfilePending)
5734         Если (FSkinWeightProfileManager* Manager = FSkinWeightProfileManager::Get(GetWorld()))
5736           Вызывает Manager->CancelSkinWeightProfileRequest(this)
5740       Записывает в bChanged значение true
5742     Иначе
5745       Объявляет — bool bHaveExistingBuffer = false;
5747       Вызывает InitLODInfos()
5748       Цикл — for (int32 LODIndex = 0; LODIndex < LODInfo.Num(); ++LODIndex)
5751         Если (LODIndex > GSkinWeightProfilesAllowedFromLOD)
5753           Объявляет — FSkeletalMeshLODRenderData& RenderData = SkelMeshRenderData->LODRenderData[LODIndex];
5756           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(RenderData.RenderDataMutex);
5758           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (int32 LayerIndex = 0;
5760           Операция — LayerIndex < FSkinWeightProfileStack::MaxLayerCount
5760           Фрагмент с неоднозначным синтаксисом — ++LayerIndex)
5762           Обновляет bChanged операцией |= с RenderData.SkinWeightProfilesData.ContainsProfile(NormalizedProfileStack[LayerIndex])
5766           Объявляет — FSkinWeightVertexBuffer* Buffer = RenderData.SkinWeightProfilesData.GetOverrideBuffer(NormalizedProfileStack);
5768           Объявляет — FSkelMeshComponentLODInfo& Info = LODInfo[LODIndex];
5769           Записывает в Info.OverrideProfileSkinWeights значение Buffer
5771           Записывает в bHaveExistingBuffer значение (Buffer != nullptr)
5776       Если (bChanged)
5778         Если (bHaveExistingBuffer)
5780           Вызывает UpdateSkinWeightOverrideBuffer()
5781           Записывает в bSkinWeightProfileSet значение true
5783         Иначе
5785           Объявляет — TWeakObjectPtr<USkinnedMeshComponent> WeakComponent = this;
5787           Объявляет — FRequestFinished Callback = [WeakComponent](TWeakObjectPtr<USkeletalMesh> WeakMesh, FSkinWeightProfileStack ProfileStack) { // Ensure that the request objects are still valid if (WeakMesh.IsValid() && WeakComponent.IsValid()) { USkinnedMeshComponent* Component = WeakComponent.Get(); Component->InitLODInfos(); Component->bSkinWeightProfilePending = false; Component->bSkinWeightProfileSet = true; if (FSkeletalMeshRenderData * RenderData = WeakMesh->GetResourceForRendering()) { const int32 NumLODs = RenderData->LODRenderData.Num(); for (int32 Index = 0; Index < NumLODs; ++Index) { FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[Index]; PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(LODRenderData.RenderDataMutex); PRAGMA_ENABLE_DEPRECATION_WARNINGS FSkinWeightProfilesData& SkinweightData = LODRenderData.SkinWeightProfilesData; // Check whether or not setting a profile is allow for this LOD index if (Index > GSkinWeightProfilesAllowedFromLOD) { // Retrieve this profile's skin weight buffer FSkinWeightVertexBuffer* Buffer = SkinweightData.GetOverrideBuffer(ProfileStack); FSkelMeshComponentLODInfo& Info = Component->LODInfo[Index]; Info.OverrideProfileSkinWeights = Buffer; } } Component->UpdateSkinWeightOverrideBuffer(); } } };
5827           Если (FSkinWeightProfileManager* Manager = FSkinWeightProfileManager::Get(GetWorld()))
5829             Если (bSkinWeightProfilePending)
5831               Вызывает Manager->CancelSkinWeightProfileRequest(this)
5834             Вызывает Manager->RequestSkinWeightProfileStack(NormalizedProfileStack, GetSkinnedAsset(), this, Callback)
5835             Записывает в bSkinWeightProfilePending значение true
5843 Если (NormalizedProfileStack.IsEmpty())
5845   Записывает в bSkinWeightProfileBufferOverridePending значение false
5846   Записывает в bSkinWeightProfilePending значение false
5847   Записывает в bSkinWeightProfileSet значение false
5851 Вызывает NormalizedProfileStack.CopyIntoArray(CurrentSkinWeightProfileLayers)
5853 Возвращает bChanged
```

<a id="sym-1322883"></a>

## USkinnedMeshComponent::SetSkinWeightProfileStack::__anonfb259e790502

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5788 · function

```
USkinnedMeshComponent::SetSkinWeightProfileStack::__anonfb259e790502(TWeakObjectPtr<USkeletalMesh> WeakMesh, FSkinWeightProfileStack ProfileStack)
```

Лямбда AST с фрагментами · строки 5788–5824

```
5787 Захват лямбды — [WeakComponent]
5790 Если (WeakMesh.IsValid() && WeakComponent.IsValid())
5792   Объявляет — USkinnedMeshComponent* Component = WeakComponent.Get();
5793   Вызывает Component->InitLODInfos()
5795   Записывает в Component->bSkinWeightProfilePending значение false
5796   Записывает в Component->bSkinWeightProfileSet значение true
5798   Если (FSkeletalMeshRenderData * RenderData = WeakMesh->GetResourceForRendering())
5800     Объявляет — const int32 NumLODs = RenderData->LODRenderData.Num();
5801     Цикл — for (int32 Index = 0; Index < NumLODs; ++Index)
5803       Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[Index];
5805       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(LODRenderData.RenderDataMutex);
5807       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FSkinWeightProfilesData
5809       Записывает в & SkinweightData значение LODRenderData.SkinWeightProfilesData
5812       Если (Index > GSkinWeightProfilesAllowedFromLOD)
5815         Объявляет — FSkinWeightVertexBuffer* Buffer = SkinweightData.GetOverrideBuffer(ProfileStack);
5816         Объявляет — FSkelMeshComponentLODInfo& Info = Component->LODInfo[Index];
5817         Записывает в Info.OverrideProfileSkinWeights значение Buffer
5821     Вызывает Component->UpdateSkinWeightOverrideBuffer()
```

<a id="sym-1322884"></a>

## USkinnedMeshComponent::ReleaseUpdateRateParams

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5856 · function

```
void USkinnedMeshComponent::ReleaseUpdateRateParams()
```

AST · строки 5856–5860

```
5858 Вызывает FAnimUpdateRateManager::CleanupUpdateRateParametersRef(this)
5859 Записывает в AnimUpdateRateParams значение nullptr
```

<a id="sym-1322885"></a>

## USkinnedMeshComponent::RefreshUpdateRateParams

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5862 · function

```
void USkinnedMeshComponent::RefreshUpdateRateParams()
```

AST · строки 5862–5870

```
5864 Если (AnimUpdateRateParams)
5866   Вызывает ReleaseUpdateRateParams()
5869 Записывает в AnimUpdateRateParams значение FAnimUpdateRateManager::GetUpdateRateParameters(this)
```

<a id="sym-1322886"></a>

## USkinnedMeshComponent::SetRenderStatic

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5872 · function

```
void USkinnedMeshComponent::SetRenderStatic(bool bNewValue)
```

AST · строки 5872–5880

```
5874 Если (bRenderStatic != bNewValue)
5876   Записывает в bRenderStatic значение bNewValue
5877   Вызывает PrecachePSOs()
5878   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322887"></a>

## USkinnedMeshComponent::IsCompiling

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5884 · function

```
bool USkinnedMeshComponent::IsCompiling() const
```

AST · строки 5884–5887

```
5886 Возвращает GetSkinnedAsset() && GetSkinnedAsset()->IsCompiling()
```

<a id="sym-1322888"></a>

## USkinnedMeshComponent::BindWorldDelegates

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5889 · function

```
void USkinnedMeshComponent::BindWorldDelegates()
```

Передаёт управление FWorldDelegates::OnPostWorldCreation.AddStatic с аргументами &HandlePostWorldCreation. Сам вызов записан как отдельная инструкция.

AST · строки 5889–5892

```
5891 Вызывает FWorldDelegates::OnPostWorldCreation.AddStatic(&HandlePostWorldCreation)
```

<a id="sym-1322889"></a>

## USkinnedMeshComponent::HandlePostWorldCreation

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5894 · function

```
void USkinnedMeshComponent::HandlePostWorldCreation(UWorld * InWorld)
```

AST · строки 5894–5898

```
5896 Объявляет — TWeakObjectPtr<UWorld> WeakWorld = InWorld;
5897 Вызывает InWorld->AddOnFeatureLevelChangedHandler(FOnFeatureLevelChanged::FDelegate::CreateStatic(&HandleFeatureLevelChanged, WeakWorld))
```

<a id="sym-1322890"></a>

## USkinnedMeshComponent::HandleFeatureLevelChanged

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5900 · function

```
void USkinnedMeshComponent::HandleFeatureLevelChanged(ERHIFeatureLevel::Type InFeatureLevel,TWeakObjectPtr<UWorld> InWorld)
```

AST · строки 5900–5915

```
5902 Если (UWorld* World = InWorld.Get())
5904   Цикл — for(TObjectIterator<USkinnedMeshComponent> It; It; ++It)
5906     Если (USkinnedMeshComponent* Component = *It)
5908       Если (Component->GetWorld() == World)
5910         Записывает в Component->CachedSceneFeatureLevel значение InFeatureLevel
```

<a id="sym-1322891"></a>

## USkinnedMeshComponent::MergeInBoneIndexArrays

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5920 · function

```
void USkinnedMeshComponent::MergeInBoneIndexArrays(TArray<FBoneIndexType> & BaseArray,const TArray<FBoneIndexType> & InsertArray)
```

AST · строки 5920–5970

```
5923 Объявляет — int32 BaseBonePos = 0;
5924 Объявляет — int32 InsertBonePos = 0;
5927 Цикл с условием — while (InsertBonePos < InsertArray.Num())
5930   Объявляет — FBoneIndexType InsertBoneIndex = InsertArray[InsertBonePos];
5933   Если (BaseBonePos == BaseArray.Num())
5935     Вызывает BaseArray.Add(InsertBoneIndex)
5936     Операция — BaseBonePos++
5937     Операция — InsertBonePos++
5940   Иначе
5943     Вызывает check(BaseBonePos == 0 || BaseArray[BaseBonePos - 1] < BaseArray[BaseBonePos])
5946     Объявляет — FBoneIndexType BaseBoneIndex = BaseArray[BaseBonePos];
5949     Если (BaseBoneIndex < InsertBoneIndex)
5951       Операция — BaseBonePos++
5954     Иначе
5954       Если (BaseBoneIndex == InsertBoneIndex)
5956         Операция — BaseBonePos++
5957         Операция — InsertBonePos++
5960       Иначе
5962         Вызывает BaseArray.InsertUninitialized(BaseBonePos)
5963         Записывает в BaseArray[BaseBonePos] значение InsertBoneIndex
5965         Операция — BaseBonePos++
5966         Операция — InsertBonePos++
```

<a id="sym-1322892"></a>

## USkinnedMeshComponent::GetPhysicsRequiredBones

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 5972 · function

```
void USkinnedMeshComponent::GetPhysicsRequiredBones(const USkinnedAsset * SkinnedAsset,const UPhysicsAsset * PhysicsAsset,TArray<FBoneIndexType> & OutRequiredBones)
```

AST · строки 5972–5999

```
5974 Вызывает check(SkinnedAsset != nullptr)
5975 Вызывает check(PhysicsAsset != nullptr)
5979 Объявляет — TArray<FBoneIndexType> PhysAssetBones;
5980 Вызывает PhysAssetBones.Reserve(PhysicsAsset->SkeletalBodySetups.Num())
5981 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
5983   Если (!ensure(PhysicsAsset->SkeletalBodySetups[i]))
5985     Переходит к следующей итерации — continue;
5987   Объявляет — const int32 PhysBoneIndex = SkinnedAsset->GetRefSkeleton().FindBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
5988   Если (PhysBoneIndex != INDEX_NONE)
5990     Вызывает PhysAssetBones.Add(PhysBoneIndex)
5995 Вызывает PhysAssetBones.Sort()
5998 Вызывает MergeInBoneIndexArrays(OutRequiredBones, PhysAssetBones)
```

<a id="sym-1322893"></a>

## USkinnedMeshComponent::GetSocketRequiredBones

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6001 · function

```
void USkinnedMeshComponent::GetSocketRequiredBones(const USkinnedAsset * SkinnedAsset,TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & NeededBonesForFillComponentSpaceTransforms)
```

AST · строки 6001–6029

```
6003 Вызывает check(SkinnedAsset != nullptr)
6005 Объявляет — TArray<FBoneIndexType> ForceAnimatedSocketBones;
6006 Объявляет — const TArray<USkeletalMeshSocket*> ActiveSocketList = SkinnedAsset->GetActiveSocketList();
6007 Вызывает ForceAnimatedSocketBones.Reserve(ActiveSocketList.Num())
6008 Перебор — for (const USkeletalMeshSocket* Socket : ActiveSocketList)
6010   Объявляет — const int32 BoneIndex = SkinnedAsset->GetRefSkeleton().FindBoneIndex(Socket->BoneName);
6011   Если (BoneIndex != INDEX_NONE)
6013     Если (Socket->bForceAlwaysAnimated)
6015       Вызывает ForceAnimatedSocketBones.AddUnique(BoneIndex)
6017     Иначе
6019       Вызывает NeededBonesForFillComponentSpaceTransforms.AddUnique(BoneIndex)
6025 Вызывает ForceAnimatedSocketBones.Sort()
6028 Вызывает MergeInBoneIndexArrays(OutRequiredBones, ForceAnimatedSocketBones)
```

<a id="sym-1322894"></a>

## USkinnedMeshComponent::NotifyIfSkinnedAssetChanged

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6031 · function

```
void USkinnedMeshComponent::NotifyIfSkinnedAssetChanged()
```

AST с фрагментами · строки 6031–6043

```
6033 Ветка препроцессора — #if WITH_EDITOR
6034   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS USkinnedAsset* CurrentSkinnedAsset = !SkeletalMesh ? SkinnedAsset : SkeletalMesh;
6036   Если (KnownSkinnedAsset != CurrentSkinnedAsset)
6038     Записывает в KnownSkinnedAsset значение CurrentSkinnedAsset
6039     Вызывает FObjectCacheEventSink::NotifySkinnedMeshChanged_Concurrent(GetSkinnedMeshComponentInterface())
6041   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1322895"></a>

## USkinnedMeshComponent::OutdatedKnownSkinnedAssetDetected

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6046 · function

```
void USkinnedMeshComponent::OutdatedKnownSkinnedAssetDetected() const
```

AST с фрагментами · строки 6046–6063

```
6048 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS USkinnedAsset* CurrentSkinnedAsset = !SkeletalMesh ? SkinnedAsset : SkeletalMesh;
6050 Вызывает ensureMsgf( KnownSkinnedAsset == CurrentSkinnedAsset, TEXT("SkinnedAsset property overwritten for component %s without a call to NotifyIfSkinnedAssetChanged(). KnownSkinnedAsset (%p) != SkinnedAsset (%p - %s)"), *GetFullName(), KnownSkinnedAsset, CurrentSkinnedAsset, CurrentSkinnedAsset ? *CurrentSkinnedAsset->GetFullName() : TEXT("nullptr") )
6058 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // This is a last resort, call the notification now USkinnedMeshComponent* MutableThis = const_cast<USkinnedMeshComponent*>(this);
6062 Вызывает MutableThis->NotifyIfSkinnedAssetChanged()
```

<a id="sym-1322896"></a>

## FAnimUpdateRateParameters::SetTrailMode

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6066 · function

```
void FAnimUpdateRateParameters::SetTrailMode(float DeltaTime,uint8 UpdateRateShift,int32 NewUpdateRate,int32 NewEvaluationRate,bool bNewInterpSkippedFrames)
```

AST · строки 6066–6117

```
6068 Записывает в OptimizeMode значение TrailMode
6069 Записывает в ThisTickDelta значение DeltaTime
6071 Записывает в UpdateRate значение FMath::Max(NewUpdateRate, 1)
6074 Записывает в EvaluationRate значение FMath::Max((NewEvaluationRate / UpdateRate) * UpdateRate, 1)
6075 Записывает в bInterpolateSkippedFrames значение (FAnimUpdateRateManager::CVarURODisableInterpolation.GetValueOnAnyThread() == 0) && ((bNewInterpSkippedFrames && (EvaluationRate < MaxEvalRateForInterpolation)) || (FAnimUpdateRateManager::CVarForceInterpolation.GetValueOnAnyThread() == 1))
6079 Объявляет — const uint32 Counter = (GFrameCounter + UpdateRateShift) % MAX_uint32;
6081 Записывает в bSkipUpdate значение ((Counter % UpdateRate) > 0)
6082 Записывает в bSkipEvaluation значение ((Counter % EvaluationRate) > 0)
6087 Записывает в SkippedUpdateFrames значение bSkipUpdate ? ++SkippedUpdateFrames : 0
6088 Записывает в SkippedEvalFrames значение bSkipEvaluation ? ++SkippedEvalFrames : 0
6091 Если ((SkippedUpdateFrames >= UpdateRate) || (SkippedEvalFrames >= EvaluationRate))
6093   Записывает в bSkipUpdate значение false
6094   Записывает в bSkipEvaluation значение false
6095   Записывает в SkippedUpdateFrames значение 0
6096   Записывает в SkippedEvalFrames значение 0
6101 Вызывает check((bSkipEvaluation && bSkipUpdate) || (bSkipEvaluation && !bSkipUpdate) || (!bSkipEvaluation && !bSkipUpdate))
6103 Записывает в AdditionalTime значение 0.f
6105 Если (bSkipUpdate)
6107   Обновляет TickedPoseOffestTime операцией -= с DeltaTime
6109 Иначе
6111   Если (TickedPoseOffestTime < 0.f)
6113     Записывает в AdditionalTime значение -TickedPoseOffestTime
6114     Записывает в TickedPoseOffestTime значение 0.f
```

<a id="sym-1322897"></a>

## FAnimUpdateRateParameters::SetLookAheadMode

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6119 · function

```
void FAnimUpdateRateParameters::SetLookAheadMode(float DeltaTime,uint8 UpdateRateShift,float LookAheadAmount)
```

AST · строки 6119–6152

```
6121 Объявляет — float OriginalTickedPoseOffestTime = TickedPoseOffestTime;
6122 Если (OptimizeMode == TrailMode)
6124   Записывает в TickedPoseOffestTime значение 0.f
6126 Записывает в OptimizeMode значение LookAheadMode
6127 Записывает в ThisTickDelta значение DeltaTime
6129 Записывает в bInterpolateSkippedFrames значение true
6131 Обновляет TickedPoseOffestTime операцией -= с DeltaTime
6133 Если (TickedPoseOffestTime < 0.f)
6135   Записывает в LookAheadAmount значение FMath::Max(TickedPoseOffestTime*-1.f, LookAheadAmount)
6136   Записывает в AdditionalTime значение LookAheadAmount
6137   Обновляет TickedPoseOffestTime операцией += с LookAheadAmount
6139   Объявляет — bool bValid = (TickedPoseOffestTime >= 0.f);
6140   Если (!bValid)
6142     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("TPO Time: %.3f | Orig TPO Time: %.3f | DT: %.3f | LookAheadAmount: %.3f\n"), TickedPoseOffestTime, OriginalTickedPoseOffestTime, DeltaTime, LookAheadAmount)
6144   Вызывает check(bValid)
6145   Записывает в bSkipUpdate значение bSkipEvaluation = false
6147 Иначе
6149   Записывает в AdditionalTime значение 0.f
6150   Записывает в bSkipUpdate значение bSkipEvaluation = true
```

<a id="sym-1322898"></a>

## FAnimUpdateRateParameters::GetInterpolationAlpha

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6154 · function

```
float FAnimUpdateRateParameters::GetInterpolationAlpha() const
```

AST · строки 6154–6168

```
6156 Если (OptimizeMode == TrailMode)
6158   Объявляет — const float FramesToNextEval = EvaluationRate - SkippedEvalFrames;
6159   Возвращает (EvaluationRate > 1.f) ? FMath::Clamp(1.0f / FramesToNextEval, 0.0f, 1.0f) : 1.f
6162 Иначе
6162   Если (OptimizeMode == LookAheadMode)
6164     Возвращает FMath::Clamp(ThisTickDelta / (TickedPoseOffestTime + ThisTickDelta), 0.f, 1.f)
6166 Вызывает check(false)
6167 Возвращает 0.f
```

<a id="sym-1322899"></a>

## FAnimUpdateRateParameters::GetRootMotionInterp

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6170 · function

```
float FAnimUpdateRateParameters::GetRootMotionInterp() const
```

AST · строки 6170–6177

```
6172 Если (OptimizeMode == LookAheadMode)
6174   Возвращает FMath::Clamp(ThisTickDelta / (TickedPoseOffestTime + ThisTickDelta), 0.f, 1.f)
6176 Возвращает 1.f
```

<a id="sym-1322900"></a>

## GetTypedSkinnedTangentBasis

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6180 · function

```
void GetTypedSkinnedTangentBasis(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FStaticMeshVertexBuffers & StaticVertexBuffers,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST с фрагментами · строки 6180–6221

```
6192 Записывает в OutTangentX значение FVector3f::ZeroVector
6193 Записывает в OutTangentY значение FVector3f::ZeroVector
6194 Записывает в OutTangentZ значение FVector3f::ZeroVector
6196 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = SkinnedComp->LeaderPoseComponent.Get();
6197 Объявляет — const USkinnedMeshComponent* BaseComponent = LeaderPoseComponentInst ? LeaderPoseComponentInst : SkinnedComp;
6200 Объявляет — const int32 BufferVertIndex = Section.GetVertexBufferIndex() + VertIndex;
6201 Объявляет — const int32 MaxBoneInfluences = SkinWeightVertexBuffer.GetMaxBoneInfluences();
6203 Объявляет — const FVector3f VertexTangentX = StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(BufferVertIndex);
6204 Объявляет — const FVector3f VertexTangentY = StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentY(BufferVertIndex);
6205 Объявляет — const FVector3f VertexTangentZ = StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(BufferVertIndex);
6207 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
6209   Цикл — for (int32 InfluenceIndex = MAX_INFLUENCES - 1; InfluenceIndex >= MAX_INFLUENCES - MaxBoneInfluences; InfluenceIndex--) #else
6211     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++)
6211       Операция — 
6214 Объявляет — const int32 MeshBoneIndex = Section.BoneMap[SkinWeightVertexBuffer.GetBoneIndex(BufferVertIndex, InfluenceIndex)];
6215 Объявляет — const float Weight = (float)SkinWeightVertexBuffer.GetBoneWeight(BufferVertIndex, InfluenceIndex) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
6216 Объявляет — const FMatrix44f& RefToLocal = RefToLocals[MeshBoneIndex];
6217 Обновляет OutTangentX операцией += с RefToLocal.TransformVector(VertexTangentX) * Weight
6218 Обновляет OutTangentY операцией += с RefToLocal.TransformVector(VertexTangentY) * Weight
6219 Обновляет OutTangentZ операцией += с RefToLocal.TransformVector(VertexTangentZ) * Weight
```

<a id="sym-1322901"></a>

## GetTypedSkinnedVertexPosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6225 · function

```
FVector3f GetTypedSkinnedVertexPosition(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FPositionVertexBuffer & PositionVertexBuffer,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals)
```

AST с фрагментами · строки 6225–6286

```
6234 Объявляет — FVector3f SkinnedPos(0, 0, 0);
6236 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = SkinnedComp->LeaderPoseComponent.Get();
6237 Объявляет — const USkinnedMeshComponent* BaseComponent = LeaderPoseComponentInst ? LeaderPoseComponentInst : SkinnedComp;
6240 Объявляет — int32 BufferVertIndex = Section.GetVertexBufferIndex() + VertIndex;
6241 Объявляет — int32 MaxBoneInfluences = SkinWeightVertexBuffer.GetMaxBoneInfluences();
6243 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
6245   Цикл — for (int32 InfluenceIndex = MAX_INFLUENCES - 1; InfluenceIndex >= MAX_INFLUENCES - MaxBoneInfluences; InfluenceIndex--) #else
6247     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++) #endif
6250       Объявляет — const int32 BoneMapIndex = SkinWeightVertexBuffer.GetBoneIndex(BufferVertIndex, InfluenceIndex);
6251       Если (!ensureMsgf(Section.BoneMap.IsValidIndex(BoneMapIndex), TEXT("%s has attempted to access a BoneMap of size %i with an invalid index of %i in GetTypedSkinnedVertexPosition()"), *SkinnedComp->GetSkinnedAsset()->GetFullName(), Section.BoneMap.Num(), BoneMapIndex))
6253         Переходит к следующей итерации — continue;
6256       Объявляет — const int32 MeshBoneIndex = Section.BoneMap[BoneMapIndex];
6257       Объявляет — int32 TransformBoneIndex = MeshBoneIndex;
6259       Если (LeaderPoseComponentInst)
6261         Объявляет — const TArray<int32>& LeaderBoneMap = SkinnedComp->GetLeaderBoneMap();
6262         Вызывает check(LeaderBoneMap.Num() == SkinnedComp->GetSkinnedAsset()->GetRefSkeleton().GetNum())
6263         Записывает в TransformBoneIndex значение LeaderBoneMap[MeshBoneIndex]
6266       Объявляет — const float Weight = (float)SkinWeightVertexBuffer.GetBoneWeight(BufferVertIndex, InfluenceIndex) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
6268       Если (bCachedMatrices)
6270         Если (ensureMsgf(RefToLocals.IsValidIndex(MeshBoneIndex), TEXT("%s has attempted to access a RefToLocals of size %i with an invalid index of %i in GetTypedSkinnedVertexPosition()"), *SkinnedComp->GetSkinnedAsset()->GetFullName(), RefToLocals.Num(), MeshBoneIndex))
6272           Объявляет — const FMatrix44f& RefToLocal = RefToLocals[MeshBoneIndex];
6273           Обновляет SkinnedPos операцией += с RefToLocal.TransformPosition(PositionVertexBuffer.VertexPosition(BufferVertIndex)) * Weight
6276       Иначе
6278         Объявляет — const FMatrix44f BoneTransformMatrix = (TransformBoneIndex != INDEX_NONE) ? (FMatrix44f)BaseComponent->GetComponentSpaceTransforms()[TransformBoneIndex].ToMatrixWithScale() : FMatrix44f::Identity;
6279         Объявляет — const FMatrix44f RefToLocal = SkinnedComp->GetSkinnedAsset()->GetRefBasesInvMatrix()[MeshBoneIndex] * BoneTransformMatrix;
6280         Обновляет SkinnedPos операцией += с RefToLocal.TransformPosition(PositionVertexBuffer.VertexPosition(BufferVertIndex)) * Weight
6285   Возвращает SkinnedPos
```

<a id="sym-1322902"></a>

## GetTypedSkinnedVertexPosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6290 · prototype

```
FVector3f GetTypedSkinnedVertexPosition(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FPositionVertexBuffer & PositionVertexBuffer,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322901)

<a id="sym-1322903"></a>

## GetTypedSkinnedVertexPosition

Source/Runtime/Engine/Private/Components/SkinnedMeshComponent.cpp, строка 6293 · prototype

```
FVector3f GetTypedSkinnedVertexPosition(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FPositionVertexBuffer & PositionVertexBuffer,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322901)

<a id="sym-1322904"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 38 · function

```
DEFINE_LOG_CATEGORY(LogSkyAtmosphereComponent)
```

Границы Ctags · строки 38–89

```
82 Объявляет — FOverrideAtmosphericLight Override;
83 Цикл — for (uint32 I=0; I!=NUM_ATMOSPHERE_LIGHTS; ++I)
85   Обновляет Override.EnabledMask операцией |= с uint8(Enabled[I]) << I
86   Записывает в Override.Direction[I] значение Direction[I]
88 Возвращает Override
```

<a id="sym-1322905"></a>

## USkyAtmosphereComponent::USkyAtmosphereComponent

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 91 · function

```
USkyAtmosphereComponent::USkyAtmosphereComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 91–147

```
92 Инициализирует — : Super(ObjectInitializer) , SkyAtmosphereSceneProxy(nullptr)
96 Объявляет — const float EarthBottomRadius = 6360.0f;
97 Объявляет — const float EarthTopRadius = 6420.0f;
98 Объявляет — const float EarthRayleighScaleHeight = 8.0f;
99 Объявляет — const float EarthMieScaleHeight = 1.2f;
102 Записывает в TransformMode значение ESkyAtmosphereTransformMode::PlanetTopAtAbsoluteWorldOrigin
103 Записывает в BottomRadius значение EarthBottomRadius
104 Записывает в AtmosphereHeight значение EarthTopRadius - EarthBottomRadius
105 Записывает в GroundAlbedo значение FColor(170, 170, 170)
108 Объявляет — const FLinearColor RayleightScatteringRaw = FLinearColor(0.005802f, 0.013558f, 0.033100f);
109 Записывает в RayleighScattering значение RayleightScatteringRaw * (1.0f / RayleightScatteringRaw.B)
110 Записывает в RayleighScatteringScale значение RayleightScatteringRaw.B
111 Записывает в RayleighExponentialDistribution значение EarthRayleighScaleHeight
113 Записывает в MieScattering значение FColor::White
114 Записывает в MieScatteringScale значение 0.003996f
115 Записывает в MieAbsorption значение FColor::White
116 Записывает в MieAbsorptionScale значение 0.000444f
117 Записывает в MieAnisotropy значение 0.8f
118 Записывает в MieExponentialDistribution значение EarthMieScaleHeight
121 Объявляет — const FLinearColor OtherAbsorptionRaw = FLinearColor(0.000650f, 0.001881f, 0.000085f);
122 Записывает в OtherAbsorptionScale значение OtherAbsorptionRaw.G
123 Записывает в OtherAbsorption значение OtherAbsorptionRaw * (1.0f / OtherAbsorptionRaw.G)
124 Записывает в OtherTentDistribution.TipAltitude значение 25.0f
125 Записывает в OtherTentDistribution.TipValue значение 1.0f
126 Записывает в OtherTentDistribution.Width значение 15.0f
128 Записывает в SkyLuminanceFactor значение FLinearColor(FLinearColor::White)
129 Записывает в SkyAndAerialPerspectiveLuminanceFactor значение FLinearColor(FLinearColor::White)
130 Записывает в MultiScatteringFactor значение 1.0f
131 Записывает в AerialPespectiveViewDistanceScale значение 1.0f
132 Записывает в HeightFogContribution значение 1.0f
133 Записывает в TransmittanceMinLightElevationAngle значение -90.0f
134 Записывает в AerialPerspectiveStartDepth значение 0.1f
136 Записывает в TraceSampleCountScale значение 1.0f
138 Записывает в bHoldout значение false
139 Записывает в bRenderInMainPass значение true
141 Вызывает memset(OverrideAtmosphericLight, 0, sizeof(OverrideAtmosphericLight))
143 Если (!IsTemplate())
145   Вызывает ValidateStaticLightingGUIDs()
```

<a id="sym-1322906"></a>

## USkyAtmosphereComponent::~USkyAtmosphereComponent

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 149 · function

```
USkyAtmosphereComponent::~USkyAtmosphereComponent()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1322907"></a>

## SkyAtmosphereComponentStaticLightingBuilt

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 153 · function

```
bool SkyAtmosphereComponentStaticLightingBuilt(const USkyAtmosphereComponent * Component)
```

AST · строки 153–187

```
155 Объявляет — AActor* Owner = Component->GetOwner();
156 Объявляет — UMapBuildDataRegistry* Registry = nullptr;
157 Если (Owner)
159   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
160   Если (OwnerLevel && OwnerLevel->OwningWorld)
162     Объявляет — ULevel* ActiveLightingScenario = OwnerLevel->OwningWorld->GetActiveLightingScenario();
163     Если (ActiveLightingScenario && ActiveLightingScenario->MapBuildData)
165       Записывает в Registry значение ActiveLightingScenario->MapBuildData
167     Иначе
167       Если (OwnerLevel->MapBuildData)
169         Записывает в Registry значение OwnerLevel->MapBuildData
174 Объявляет — const FSkyAtmosphereMapBuildData* SkyAtmosphereFogBuildData = Registry ? Registry->GetSkyAtmosphereBuildData(Component->GetStaticLightingBuiltGuid()) : nullptr;
175 Объявляет — UWorld* World = Component->GetWorld();
176 Если (World)
178   Объявляет — class FSceneInterface* Scene = Component->GetWorld()->Scene;
181   Объявляет — const bool StaticLightingDependsOnAtmosphere = Scene->HasSkyLightRequiringLightingBuild() || Scene->HasAtmosphereLightRequiringLightingBuild();
183   Возвращает (SkyAtmosphereFogBuildData != nullptr && StaticLightingDependsOnAtmosphere) || !StaticLightingDependsOnAtmosphere
186 Возвращает true
```

<a id="sym-1322908"></a>

## USkyAtmosphereComponent::SendRenderTransformCommand

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 189 · function

```
void USkyAtmosphereComponent::SendRenderTransformCommand()
```

AST · строки 189–202

```
191 Если (SkyAtmosphereSceneProxy)
193   Объявляет — FTransform ComponentTransform = GetComponentTransform();
194   Объявляет — uint8 TrsfMode = uint8(TransformMode);
195   Объявляет — FSkyAtmosphereSceneProxy* SceneProxy = SkyAtmosphereSceneProxy;
196   Вызывает ENQUEUE_RENDER_COMMAND(FUpdateSkyAtmosphereSceneProxyTransformCommand)( [SceneProxy, ComponentTransform, TrsfMode](FRHICommandList& RHICmdList) { SceneProxy->UpdateTransform(ComponentTransform, TrsfMode); })
```

<a id="sym-1322909"></a>

## USkyAtmosphereComponent::SendRenderTransformCommand::__anon2eacb1af0102

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 198 · function

```
USkyAtmosphereComponent::SendRenderTransformCommand::__anon2eacb1af0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [SceneProxy, ComponentTransform, TrsfMode]
199 Вызывает SceneProxy->UpdateTransform(ComponentTransform, TrsfMode)
```

<a id="sym-1322910"></a>

## USkyAtmosphereComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 204 · function

```
void USkyAtmosphereComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST с фрагментами · строки 204–242

```
206 Вызывает Super::CreateRenderState_Concurrent(Context)
209 Объявляет — bool bHidden = false;
210 Ветка препроцессора — #if WITH_EDITORONLY_DATA
211   Записывает в bHidden значение GetOwner() ? GetOwner()->bHiddenEdLevel : false
213 Если (!ShouldComponentAddToScene())
215   Записывает в bHidden значение true
218 Если (GetVisibleFlag() && !bHidden && ShouldComponentAddToScene() && ShouldRender() && IsRegistered() && (GetOuter() == NULL || !GetOuter()->HasAnyFlags(RF_ClassDefaultObject)))
221   Объявляет — bool bBuilt = SkyAtmosphereComponentStaticLightingBuilt(this);
222   Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
223     Если (UseSkyAtmosphereStateStream)
225       Объявляет — FSkyAtmosphereDynamicState Ds;
226       Операция — #define USKYATMOSPHERE_VARIABLE(Type, Owner, Dot, Prefix, Name) Ds.Set##Owner##Name(Owner Dot Prefix##Name);
227       Операция — USKYATMOSPHERE_VARIABLES
228       Операция — #undef USKYATMOSPHERE_VARIABLE
229       Вызывает Ds.SetBuilt(bBuilt)
230       Вызывает Ds.SetComponentTransform(GetComponentTransform())
231       Вызывает Ds.SetOverrideAtmosphericLight(ConvertAtmosphericLightOverride(OverrideAtmosphericLight, OverrideAtmosphericLightDirection))
232       Записывает в Handle значение GetWorld()->GetStateStream<ISkyAtmosphereStateStream>().Game_CreateInstance({}, Ds)
233       Завершает вызов без значения
238   Записывает в SkyAtmosphereSceneProxy значение new FSkyAtmosphereSceneProxy(this)
239   Вызывает GetWorld()->Scene->AddSkyAtmosphere(SkyAtmosphereSceneProxy, bBuilt)
```

<a id="sym-1322911"></a>

## USkyAtmosphereComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 244 · function

```
void USkyAtmosphereComponent::SendRenderTransform_Concurrent()
```

AST · строки 244–248

```
246 Вызывает Super::SendRenderTransform_Concurrent()
247 Вызывает SendRenderTransformCommand()
```

<a id="sym-1322912"></a>

## USkyAtmosphereComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 250 · function

```
void USkyAtmosphereComponent::DestroyRenderState_Concurrent()
```

AST · строки 250–271

```
252 Вызывает Super::DestroyRenderState_Concurrent()
254 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
255   Записывает в Handle значение {}
258 Если (SkyAtmosphereSceneProxy)
260   Вызывает GetWorld()->Scene->RemoveSkyAtmosphere(SkyAtmosphereSceneProxy)
262   Объявляет — FSkyAtmosphereSceneProxy* SceneProxy = SkyAtmosphereSceneProxy;
263   Вызывает ENQUEUE_RENDER_COMMAND(FDestroySkyAtmosphereSceneProxyCommand)( [SceneProxy](FRHICommandList& RHICmdList) { delete SceneProxy; })
269   Записывает в SkyAtmosphereSceneProxy значение nullptr
```

<a id="sym-1322913"></a>

## USkyAtmosphereComponent::DestroyRenderState_Concurrent::__anon2eacb1af0202

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 265 · function

```
USkyAtmosphereComponent::DestroyRenderState_Concurrent::__anon2eacb1af0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [SceneProxy]
266 Операция — delete SceneProxy
```

<a id="sym-1322914"></a>

## USkyAtmosphereComponent::ValidateStaticLightingGUIDs

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 273 · function

```
void USkyAtmosphereComponent::ValidateStaticLightingGUIDs()
```

AST · строки 273–280

```
276 Если (!bStaticLightingBuiltGUID.IsValid())
278   Вызывает UpdateStaticLightingGUIDs()
```

<a id="sym-1322915"></a>

## USkyAtmosphereComponent::UpdateStaticLightingGUIDs

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 282 · function

```
void USkyAtmosphereComponent::UpdateStaticLightingGUIDs()
```

AST · строки 282–285

```
284 Записывает в bStaticLightingBuiltGUID значение FGuid::NewGuid()
```

<a id="sym-1322916"></a>

## USkyAtmosphereComponent::SetDummyStaticLightingGUIDs

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 287 · function

```
void USkyAtmosphereComponent::SetDummyStaticLightingGUIDs()
```

AST · строки 287–291

```
290 Записывает в bStaticLightingBuiltGUID значение FGuid(1, 0, 0, 0)
```

<a id="sym-1322917"></a>

## USkyAtmosphereComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 295 · function

```
void USkyAtmosphereComponent::CheckForErrors()
```

AST · строки 295–330

```
297 Объявляет — AActor* Owner = GetOwner();
298 Если (Owner && GetVisibleFlag())
300   Объявляет — UWorld* ThisWorld = Owner->GetWorld();
301   Объявляет — bool bMultipleFound = false;
303   Если (ThisWorld)
305     Цикл — for (TObjectIterator<USkyAtmosphereComponent> ComponentIt; ComponentIt; ++ComponentIt)
307       Объявляет — USkyAtmosphereComponent* Component = *ComponentIt;
309       Если (Component != this && IsValid(Component) && Component->GetVisibleFlag() && Component->GetOwner() && ThisWorld->ContainsActor(Component->GetOwner()) && IsValid(Component->GetOwner()))
316         Записывает в bMultipleFound значение true
317         Выходит из ближайшего цикла или switch — break;
322   Если (bMultipleFound)
324     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_MultipleSkyAtmosphere", "Multiple sky atmosphere are active, only one can be enabled per world."))) ->AddToken(FMapErrorToken::Create(FMapErrors::MultipleSkyAtmospheres))
```

<a id="sym-1322918"></a>

## USkyAtmosphereComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 332 · function

```
void USkyAtmosphereComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 332–361

```
334 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
337 Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property);
338 Если (CategoryName == FName("Planet") || CategoryName == FName("Atmosphere") || CategoryName == FName("Atmosphere - Rayleigh") || CategoryName == FName("Atmosphere - Mie") || CategoryName == FName("Atmosphere - Absorption") || CategoryName == FName("Art direction"))
345   Если (SkyAtmosphereComponentStaticLightingBuilt(this))
348     Вызывает UpdateStaticLightingGUIDs()
351   Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, TransformMode))
353     Вызывает SendRenderTransformCommand()
356   Ветка препроцессора — #if WITH_EDITOR
357     Вызывает FStaticLightingSystemInterface::OnSkyAtmosphereModified.Broadcast()
```

<a id="sym-1322919"></a>

## USkyAtmosphereComponent::Serialize

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 365 · function

```
void USkyAtmosphereComponent::Serialize(FArchive & Ar)
```

AST · строки 365–379

```
367 Вызывает Super::Serialize(Ar)
369 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
372 Если ( (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::RemovedAtmosphericFog && Ar.IsLoading() && bIsAtmosphericFog) //Loading an AtmosphereFog component into a SkyAtmosphere component || (Ar.IsSaving() && bIsAtmosphericFog) // Saving an AtmosphereFog component as a SkyAtmosphere component || !bIsAtmosphericFog)
377   Операция — Ar << bStaticLightingBuiltGUID
```

<a id="sym-1322920"></a>

## USkyAtmosphereComponent::OverrideAtmosphereLightDirection

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 381 · function

```
void USkyAtmosphereComponent::OverrideAtmosphereLightDirection(int32 AtmosphereLightIndex,const FVector & LightDirection)
```

AST · строки 381–401

```
383 Вызывает check(AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
384 Если (AreDynamicDataChangesAllowed() && SkyAtmosphereSceneProxy && (!OverrideAtmosphericLight[AtmosphereLightIndex] || OverrideAtmosphericLightDirection[AtmosphereLightIndex]!=LightDirection))
387   Записывает в OverrideAtmosphericLight[AtmosphereLightIndex] значение true
388   Записывает в OverrideAtmosphericLightDirection[AtmosphereLightIndex] значение LightDirection
390   Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
391     Если (UseSkyAtmosphereStateStream)
393       Объявляет — FSkyAtmosphereDynamicState Ds;
394       Вызывает Ds.SetOverrideAtmosphericLight(ConvertAtmosphericLightOverride(OverrideAtmosphericLight, OverrideAtmosphericLightDirection))
395       Вызывает Handle.Update(Ds)
396       Завершает вызов без значения
399   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322921"></a>

## USkyAtmosphereComponent::IsAtmosphereLightDirectionOverriden

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 403 · function

```
bool USkyAtmosphereComponent::IsAtmosphereLightDirectionOverriden(int32 AtmosphereLightIndex)
```

AST · строки 403–411

```
405 Вызывает check(AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
406 Если (AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
408   Возвращает OverrideAtmosphericLight[AtmosphereLightIndex]
410 Возвращает false
```

<a id="sym-1322922"></a>

## USkyAtmosphereComponent::GetOverridenAtmosphereLightDirection

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 413 · function

```
FVector USkyAtmosphereComponent::GetOverridenAtmosphereLightDirection(int32 AtmosphereLightIndex)
```

AST · строки 413–421

```
415 Вызывает check(AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
416 Если (AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
418   Возвращает OverrideAtmosphericLightDirection[AtmosphereLightIndex]
420 Возвращает FVector::ZeroVector
```

<a id="sym-1322923"></a>

## USkyAtmosphereComponent::ResetAtmosphereLightDirectionOverride

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 423 · function

```
void USkyAtmosphereComponent::ResetAtmosphereLightDirectionOverride(int32 AtmosphereLightIndex)
```

AST · строки 423–431

```
425 Вызывает check(AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
426 Если (AtmosphereLightIndex >= 0 && AtmosphereLightIndex < NUM_ATMOSPHERE_LIGHTS)
428   Записывает в OverrideAtmosphericLight[AtmosphereLightIndex] значение false
429   Записывает в OverrideAtmosphericLightDirection[AtmosphereLightIndex] значение FVector::ZeroVector
```

<a id="sym-1322924"></a>

## USkyAtmosphereComponent::GetOverrideLightStatus

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 433 · function

```
void USkyAtmosphereComponent::GetOverrideLightStatus(bool * OutOverrideAtmosphericLight,FVector * OutOverrideAtmosphericLightDirection) const
```

AST · строки 433–437

```
435 Вызывает memcpy(OutOverrideAtmosphericLight, OverrideAtmosphericLight, sizeof(OverrideAtmosphericLight))
436 Вызывает memcpy(OutOverrideAtmosphericLightDirection, OverrideAtmosphericLightDirection, sizeof(OverrideAtmosphericLightDirection))
```

<a id="sym-1322925"></a>

## USkyAtmosphereComponent::SetPositionToMatchDeprecatedAtmosphericFog

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 439 · function

```
void USkyAtmosphereComponent::SetPositionToMatchDeprecatedAtmosphericFog()
```

AST · строки 439–443

```
441 Записывает в TransformMode значение ESkyAtmosphereTransformMode::PlanetTopAtComponentTransform
442 Вызывает SetWorldLocation(FVector(0.0f, 0.0f, -100000.0f))
```

<a id="sym-1322926"></a>

## SkyAtmosphereGetClamped

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 445 · function

```
FLinearColor SkyAtmosphereGetClamped(FLinearColor Value)
```

Возвращает результат Value.GetClamped с аргументами 0.0f, 1e38f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает Value.GetClamped(0.0f, 1e38f)
```

<a id="sym-1322927"></a>

## SkyAtmosphereGetClamped

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 446 · function

```
T SkyAtmosphereGetClamped(T Value)
```

AST · строки 446–446

```
446 Возвращает Value
```

<a id="sym-1322928"></a>

## USkyAtmosphereComponent::SetHoldout

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 475 · function

```
USKYATMOSPHERE_VARIABLES_WITH_SETFUNCTION void USkyAtmosphereComponent::SetHoldout(bool bNewHoldout)
```

AST · строки 475–491

```
477 Если (bHoldout != bNewHoldout)
479   Записывает в bHoldout значение bNewHoldout
480   Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
481     Если (UseSkyAtmosphereStateStream)
483       Объявляет — FSkyAtmosphereDynamicState Ds;
484       Вызывает Ds.SetHoldout(bNewHoldout)
485       Вызывает Handle.Update(Ds)
486       Завершает вызов без значения
489   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322929"></a>

## USkyAtmosphereComponent::SetRenderInMainPass

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 493 · function

```
void USkyAtmosphereComponent::SetRenderInMainPass(bool bValue)
```

AST · строки 493–509

```
495 Если (bRenderInMainPass != bValue)
497   Записывает в bRenderInMainPass значение bValue
498   Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
499     Если (UseSkyAtmosphereStateStream)
501       Объявляет — FSkyAtmosphereDynamicState Ds;
502       Вызывает Ds.SetRenderInMainPass(bValue)
503       Вызывает Handle.Update(Ds)
504       Завершает вызов без значения
507   Вызывает MarkRenderStateDirty()
```

<a id="sym-1322930"></a>

## USkyAtmosphereComponent::GetAtmosphereTransmitanceOnGroundAtPlanetTop

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 511 · function

```
FLinearColor USkyAtmosphereComponent::GetAtmosphereTransmitanceOnGroundAtPlanetTop(UDirectionalLightComponent * DirectionalLight)
```

AST · строки 511–520

```
513 Если (DirectionalLight != nullptr)
515   Объявляет — FAtmosphereSetup AtmosphereSetup(*this);
516   Объявляет — const FLinearColor TransmittanceAtDirLight = AtmosphereSetup.GetTransmittanceAtGroundLevel(-DirectionalLight->GetDirection());
517   Возвращает TransmittanceAtDirLight
519 Возвращает FLinearColor::White
```

<a id="sym-1322931"></a>

## USkyAtmosphereComponent::GetAtmosphericLightToMatchIlluminanceOnGround

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 522 · function

```
float USkyAtmosphereComponent::GetAtmosphericLightToMatchIlluminanceOnGround(FVector LightDirection,float IlluminanceOnGround)
```

AST · строки 522–528

```
524 Объявляет — FAtmosphereSetup AtmosphereSetup(*this);
525 Объявляет — const FLinearColor TransmittanceAtDirLight = AtmosphereSetup.GetTransmittanceAtGroundLevel(LightDirection);
526 Объявляет — const float OuterSpaceIlluminance = IlluminanceOnGround / FMath::Max(UE_SMALL_NUMBER, UE::Color::FColorSpace::GetWorking().GetLuminance(TransmittanceAtDirLight));
527 Возвращает OuterSpaceIlluminance
```

<a id="sym-1322932"></a>

## ASkyAtmosphere::ASkyAtmosphere

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 538 · function

```
ASkyAtmosphere::ASkyAtmosphere(const FObjectInitializer & ObjectInitializer)
```

AST · строки 538–589

```
539 Инициализирует — : Super(ObjectInitializer)
541 Записывает в SkyAtmosphereComponent значение CreateDefaultSubobject<USkyAtmosphereComponent>(TEXT("SkyAtmosphereComponent"))
542 Записывает в RootComponent значение SkyAtmosphereComponent
544 Ветка препроцессора — #if WITH_EDITORONLY_DATA
545   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent"))
547   Если (!IsRunningCommandlet())
550     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SkyAtmosphereTextureObject; FName ID_SkyAtmosphere; FText NAME_SkyAtmosphere; FConstructorStatics() : SkyAtmosphereTextureObject(TEXT("/Engine/EditorResources/S_SkyAtmosphere")) , ID_SkyAtmosphere(TEXT("Fog")) , NAME_SkyAtmosphere(NSLOCTEXT("SpriteCategory", "Fog", "Fog")) { } }
562     Объявляет — static FConstructorStatics ConstructorStatics;
564     Если (GetSpriteComponent())
566       Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.SkyAtmosphereTextureObject.Get()
567       Вызывает GetSpriteComponent()->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
568       Записывает в GetSpriteComponent()->SpriteInfo.Category значение ConstructorStatics.ID_SkyAtmosphere
569       Записывает в GetSpriteComponent()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_SkyAtmosphere
570       Вызывает GetSpriteComponent()->SetupAttachment(SkyAtmosphereComponent)
573     Если (ArrowComponent)
575       Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
577       Записывает в ArrowComponent->bTreatAsASprite значение true
578       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_SkyAtmosphere
579       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_SkyAtmosphere
580       Вызывает ArrowComponent->SetupAttachment(SkyAtmosphereComponent)
581       Записывает в ArrowComponent->bLightAttachment значение true
582       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
587 Записывает в PrimaryActorTick.bCanEverTick значение false
588 Вызывает SetHidden(false)
```

<a id="sym-1322933"></a>

## ASkyAtmosphere::ASkyAtmosphere::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 555 · function

```
ASkyAtmosphere::ASkyAtmosphere::FConstructorStatics::FConstructorStatics()
```

AST · строки 555–560

```
556 Инициализирует — : SkyAtmosphereTextureObject(TEXT("/Engine/EditorResources/S_SkyAtmosphere")) , ID_SkyAtmosphere(TEXT("Fog")) , NAME_SkyAtmosphere(NSLOCTEXT("SpriteCategory", "Fog", "Fog"))
559 Пустое тело функции.
```

<a id="sym-1322934"></a>

## FSkyAtmosphereSceneProxy::FSkyAtmosphereSceneProxy

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 599 · function

```
FSkyAtmosphereSceneProxy::FSkyAtmosphereSceneProxy(const USkyAtmosphereComponent * InComponent)
```

AST · строки 599–614

```
600 Инициализирует — : bStaticLightingBuilt(false) , RenderSceneInfo(nullptr) , AtmosphereSetup(*InComponent) , bHoldout(InComponent->bHoldout > 0) , bRenderInMainPass(InComponent->bRenderInMainPass > 0)
606 Записывает в SkyLuminanceFactor значение InComponent->SkyLuminanceFactor
607 Записывает в SkyAndAerialPerspectiveLuminanceFactor значение InComponent->SkyAndAerialPerspectiveLuminanceFactor
608 Записывает в AerialPespectiveViewDistanceScale значение InComponent->AerialPespectiveViewDistanceScale
609 Записывает в HeightFogContribution значение InComponent->HeightFogContribution
610 Записывает в AerialPerspectiveStartDepthKm значение InComponent->AerialPerspectiveStartDepth
611 Записывает в TraceSampleCountScale значение InComponent->TraceSampleCountScale
613 Вызывает InComponent->GetOverrideLightStatus(OverrideAtmosphericLight, OverrideAtmosphericLightDirection)
```

<a id="sym-1322935"></a>

## FSkyAtmosphereSceneProxy::FSkyAtmosphereSceneProxy

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 616 · function

```
FSkyAtmosphereSceneProxy::FSkyAtmosphereSceneProxy(const FSkyAtmosphereDynamicState & Ds)
```

AST · строки 616–636

```
617 Инициализирует — : bStaticLightingBuilt(false) , RenderSceneInfo(nullptr) , AtmosphereSetup(Ds) , bHoldout(Ds.bHoldout > 0) , bRenderInMainPass(Ds.bRenderInMainPass > 0)
623 Записывает в SkyLuminanceFactor значение Ds.SkyLuminanceFactor
624 Записывает в SkyAndAerialPerspectiveLuminanceFactor значение Ds.SkyAndAerialPerspectiveLuminanceFactor
625 Записывает в AerialPespectiveViewDistanceScale значение Ds.AerialPespectiveViewDistanceScale
626 Записывает в HeightFogContribution значение Ds.HeightFogContribution
627 Записывает в AerialPerspectiveStartDepthKm значение Ds.AerialPerspectiveStartDepth
628 Записывает в TraceSampleCountScale значение Ds.TraceSampleCountScale
630 Объявляет — const FOverrideAtmosphericLight& Overrides = Ds.OverrideAtmosphericLight;
631 Цикл — for (uint32 I=0; I!=NUM_ATMOSPHERE_LIGHTS; ++I)
633   Записывает в OverrideAtmosphericLight[I] значение (Overrides.EnabledMask & (1 << I)) != 0
634   Записывает в OverrideAtmosphericLightDirection[I] значение Overrides.Direction[I]
```

<a id="sym-1322936"></a>

## FSkyAtmosphereSceneProxy::~FSkyAtmosphereSceneProxy

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 638 · function

```
FSkyAtmosphereSceneProxy::~FSkyAtmosphereSceneProxy()
```

AST · строки 638–640

```
639 Пустое тело функции.
```

<a id="sym-1322937"></a>

## FSkyAtmosphereSceneProxy::GetAtmosphereLightDirection

Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строка 642 · function

```
FVector FSkyAtmosphereSceneProxy::GetAtmosphereLightDirection(int32 AtmosphereLightIndex,const FVector & DefaultDirection) const
```

AST · строки 642–649

```
644 Если (OverrideAtmosphericLight[AtmosphereLightIndex])
646   Возвращает OverrideAtmosphericLightDirection[AtmosphereLightIndex]
648 Возвращает DefaultDirection
```

<a id="sym-1322938"></a>

## OnUpdateSkylights

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 45 · function

```
void OnUpdateSkylights(UWorld * InWorld)
```

AST · строки 45–56

```
47 Цикл — for (TObjectIterator<USkyLightComponent> It; It; ++It)
49   Объявляет — USkyLightComponent* SkylightComponent = *It;
50   Если (InWorld->ContainsActor(SkylightComponent->GetOwner()) && IsValid(SkylightComponent))
52     Вызывает SkylightComponent->SetCaptureIsDirty()
55 Вызывает USkyLightComponent::UpdateSkyCaptureContents(InWorld)
```

<a id="sym-1322939"></a>

## SkipStaticSkyLightCapture

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 58 · function

```
bool SkipStaticSkyLightCapture(USkyLightComponent & SkyLight)
```

AST · строки 58–69

```
68 Возвращает SkyLight.HasStaticLighting() && !IsRayTracingEnabled() && !DoesProjectSupportDistanceFields()
```

<a id="sym-1322940"></a>

## OnChangeSkylightRealTimeReflectionCapture

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 100 · function

```
void OnChangeSkylightRealTimeReflectionCapture(IConsoleVariable * Var)
```

AST · строки 100–121

```
102 Если (!GIsRHIInitialized)
104   Завершает вызов без значения
109 Цикл — for (TObjectIterator<USkyLightComponent> It; It; ++It)
111   Объявляет — USkyLightComponent* SkylightComponent = *It;
112   Если (IsValid(SkylightComponent))
114     Вызывает SkylightComponent->SetCaptureIsDirty()
120 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1322941"></a>

## FSkyTextureCubeResource::InitRHI

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 141 · function

```
void FSkyTextureCubeResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 141–164

```
143 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5 || GSupportsRenderTargetFormat_PF_FloatRGBA)
145   Вызывает checkf(FMath::IsPowerOfTwo(Size), TEXT("Size of SkyTextureCube must be a power of two; size is %d"), Size)
147   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::CreateCube(TEXT("SkyTextureCube"), Size, Format) .SetNumMips(NumMips);
151   Записывает в TextureCubeRHI значение RHICmdList.CreateTexture(Desc)
152   Записывает в TextureRHI значение TextureCubeRHI
155   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp );
162   Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1322942"></a>

## FSkyTextureCubeResource::Release

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 166 · function

```
void FSkyTextureCubeResource::Release()
```

AST · строки 166–176

```
168 Вызывает check( IsInGameThread() )
169 Вызывает checkSlow(NumRefs > 0)
170 Если (--NumRefs == 0)
172   Вызывает BeginReleaseResource(this)
174   Вызывает BeginCleanup(this)
```

<a id="sym-1322943"></a>

## UWorld::InvalidateAllSkyCaptures

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 178 · function

```
void UWorld::InvalidateAllSkyCaptures()
```

AST · строки 178–190

```
180 Цикл — for (TObjectIterator<USkyLightComponent> It; It; ++It)
182   Объявляет — USkyLightComponent* CaptureComponent = *It;
184   Если (ContainsActor(CaptureComponent->GetOwner()) && IsValid(CaptureComponent))
187     Вызывает CaptureComponent->SetCaptureIsDirty()
```

<a id="sym-1322944"></a>

## UWorld::UpdateAllSkyCaptures

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 192 · function

```
void UWorld::UpdateAllSkyCaptures()
```

AST · строки 192–196

```
194 Вызывает InvalidateAllSkyCaptures()
195 Вызывает USkyLightComponent::UpdateSkyCaptureContents(this)
```

<a id="sym-1322945"></a>

## FSkyLightSceneProxy::Initialize

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 198 · function

```
void FSkyLightSceneProxy::Initialize(float InBlendFraction,const FSHVectorRGB3 * InIrradianceEnvironmentMap,const FSHVectorRGB3 * BlendDestinationIrradianceEnvironmentMap,const float * InAverageBrightness,const float * BlendDestinationAverageBrightness,const FLinearColor * InSpecifiedCubemapColorScale)
```

AST · строки 198–229

```
206 Записывает в SpecifiedCubemapColorScale значение *InSpecifiedCubemapColorScale
207 Записывает в BlendFraction значение FMath::Clamp(InBlendFraction, 0.0f, 1.0f)
208 Если (BlendFraction > 0 && BlendDestinationProcessedTexture != NULL)
210   Если (BlendFraction < 1)
212     Записывает в IrradianceEnvironmentMap значение (*InIrradianceEnvironmentMap) * (1 - BlendFraction) + (*BlendDestinationIrradianceEnvironmentMap) * BlendFraction
213     Записывает в AverageBrightness значение *InAverageBrightness * (1 - BlendFraction) + (*BlendDestinationAverageBrightness) * BlendFraction
215   Иначе
218     Записывает в IrradianceEnvironmentMap значение *BlendDestinationIrradianceEnvironmentMap
219     Записывает в AverageBrightness значение *BlendDestinationAverageBrightness
222 Иначе
225   Записывает в IrradianceEnvironmentMap значение *InIrradianceEnvironmentMap
226   Записывает в AverageBrightness значение *InAverageBrightness
227   Записывает в BlendFraction значение 0
```

<a id="sym-1322946"></a>

## FSkyLightSceneProxy::GetEffectiveLightColor

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 231 · function

```
FLinearColor FSkyLightSceneProxy::GetEffectiveLightColor() const
```

AST · строки 231–234

```
233 Возвращает LightColor * GSkylightIntensityMultiplier * SpecifiedCubemapColorScale
```

<a id="sym-1322947"></a>

## FSkyLightSceneProxy::FSkyLightSceneProxy

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 236 · function

```
FSkyLightSceneProxy::FSkyLightSceneProxy(const USkyLightComponent * InLightComponent)
```

AST · строки 236–292

```
237 Инициализирует — : LightComponent(InLightComponent) , ProcessedTexture(InLightComponent->ProcessedSkyTexture) , SkyDistanceThreshold(InLightComponent->SkyDistanceThreshold) , BlendDestinationProcessedTexture(InLightComponent->BlendDestinationProcessedSkyTexture) , bCastShadows(InLightComponent->CastShadows) , bWantsStaticShadowing(InLightComponent->Mobility == EComponentMobility::Stationary) , bHasStaticLighting(InLightComponent->HasStaticLighting()) , bCastVolumetricShadow(InLightComponent->bCastVolumetricShadow) , CastRayTracedShadow(InLightComponent->CastRaytracedShadow) , bAffectReflection(InLightComponent->bAffectReflection) , bAffectGlobalIllumination(InLightComponent->bAffectGlobalIllumination) , bTransmission(InLightComponent->bTransmission) , OcclusionCombineMode(InLightComponent->OcclusionCombineMode) , IndirectLightingIntensity(InLightComponent->IndirectLightingIntensity) , VolumetricScatteringIntensity(FMath::Max(InLightComponent->VolumetricScatteringIntensity, 0.0f)) , OcclusionMaxDistance(InLightComponent->OcclusionMaxDistance) , Contrast(InLightComponent->Contrast) , OcclusionExponent(FMath::Clamp(InLightComponent->OcclusionExponent, .1f, 10.0f)) , MinOcclusion(FMath::Clamp(InLightComponent->MinOcclusion, 0.0f, 1.0f)) , OcclusionTint(InLightComponent->OcclusionTint) , bCloudAmbientOcclusion(InLightComponent->bCloudAmbientOcclusion) , CloudAmbientOcclusionExtent(InLightComponent->CloudAmbientOcclusionExtent) , CloudAmbientOcclusionStrength(InLightComponent->CloudAmbientOcclusionStrength) , CloudAmbientOcclusionMapResolutionScale(InLightComponent->CloudAmbientOcclusionMapResolutionScale) , CloudAmbientOcclusionApertureScale(InLightComponent->CloudAmbientOcclusionApertureScale) , SamplesPerPixel(InLightComponent->SamplesPerPixel) , bRealTimeCaptureEnabled(InLightComponent->IsRealTimeCaptureEnabled()) , CapturePosition(InLightComponent->GetComponentTransform().GetLocation()) , CaptureCubeMapResolution(InLightComponent->CubemapResolution) , LowerHemisphereColor(InLightComponent->LowerHemisphereColor) , bLowerHemisphereIsSolidColor(InLightComponent->bLowerHemisphereIsBlack) #if WITH_EDITOR , SecondsToNextIncompleteCapture(0.0f) , bCubemapSkyLightWaitingForCubeMapTexture(false) , bCaptureSkyLightWaitingForShaders(false) , bCaptureSkyLightWaitingForMeshesOrTextures(false) #endif , LightColor(FLinearColor(InLightComponent->LightColor) * InLightComponent->Intensity) , bMovable(InLightComponent->IsMovable())
277 Объявляет — const FSHVectorRGB3* InIrradianceEnvironmentMap = &InLightComponent->IrradianceEnvironmentMap;
278 Объявляет — const FSHVectorRGB3* BlendDestinationIrradianceEnvironmentMap = &InLightComponent->BlendDestinationIrradianceEnvironmentMap;
279 Объявляет — const float* InAverageBrightness = &InLightComponent->AverageBrightness;
280 Объявляет — const float* BlendDestinationAverageBrightness = &InLightComponent->BlendDestinationAverageBrightness;
281 Объявляет — float InBlendFraction = InLightComponent->BlendFraction;
282 Объявляет — const FLinearColor* InSpecifiedCubemapColorScale = &InLightComponent->SpecifiedCubemapColorScale;
283 Объявляет — FSkyLightSceneProxy* LightSceneProxy = this;
284 Вызывает ENQUEUE_RENDER_COMMAND(FInitSkyProxy)( [InIrradianceEnvironmentMap, BlendDestinationIrradianceEnvironmentMap, InAverageBrightness, BlendDestinationAverageBrightness, InBlendFraction, LightSceneProxy, InSpecifiedCubemapColorScale] (FRHICommandListBase&) { // Only access the irradiance maps on the RT, even though they belong to the USkyLightComponent, // Because FScene::UpdateSkyCaptureContents does not block the RT so the writes could still be in flight LightSceneProxy->Initialize(InBlendFraction, InIrradianceEnvironmentMap, BlendDestinationIrradianceEnvironmentMap, InAverageBrightness, BlendDestinationAverageBrightness, InSpecifiedCubemapColorScale); })
```

<a id="sym-1322948"></a>

## FSkyLightSceneProxy::FSkyLightSceneProxy::__anone476e9af0102

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 287 · function

```
FSkyLightSceneProxy::FSkyLightSceneProxy::__anone476e9af0102(FRHICommandListBase&)
```

Лямбда AST · строки 287–291

```
285 Захват лямбды — [InIrradianceEnvironmentMap, BlendDestinationIrradianceEnvironmentMap, InAverageBrightness, BlendDestinationAverageBrightness, InBlendFraction, LightSceneProxy, InSpecifiedCubemapColorScale]
290 Вызывает LightSceneProxy->Initialize(InBlendFraction, InIrradianceEnvironmentMap, BlendDestinationIrradianceEnvironmentMap, InAverageBrightness, BlendDestinationAverageBrightness, InSpecifiedCubemapColorScale)
```

<a id="sym-1322949"></a>

## USkyLightComponent::USkyLightComponent

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 294 · function

```
USkyLightComponent::USkyLightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 294–342

```
295 Инициализирует — : Super(ObjectInitializer)
297 Ветка препроцессора — #if WITH_EDITORONLY_DATA
298   Если (!IsRunningCommandlet())
300     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> StaticTexture(TEXT("/Engine/EditorResources/LightIcons/SkyLight"));
301     Записывает в StaticEditorTexture значение StaticTexture.Object
302     Записывает в StaticEditorTextureScale значение 1.0f
303     Записывает в DynamicEditorTexture значение StaticTexture.Object
304     Записывает в DynamicEditorTextureScale значение 1.0f
308 Записывает в Brightness_DEPRECATED значение 1
309 Записывает в Intensity значение 1
310 Записывает в IndirectLightingIntensity значение 1.0f
311 Записывает в SkyDistanceThreshold значение 150000
312 Записывает в Mobility значение EComponentMobility::Stationary
313 Записывает в bLowerHemisphereIsBlack значение true
314 Записывает в bSavedConstructionScriptValuesValid значение true
315 Записывает в bHasEverCaptured значение false
316 Записывает в OcclusionMaxDistance значение 1000
317 Записывает в MinOcclusion значение 0
318 Записывает в OcclusionExponent значение 1
319 Записывает в OcclusionTint значение FColor::Black
320 Записывает в CubemapResolution значение 128
321 Записывает в LowerHemisphereColor значение FLinearColor::Black
322 Записывает в AverageBrightness значение 1.0f
323 Записывает в BlendDestinationAverageBrightness значение 1.0f
324 Записывает в SpecifiedCubemapColorScale значение FLinearColor::White
325 Записывает в bCastVolumetricShadow значение true
326 Записывает в CastRaytracedShadow значение ECastRayTracedShadow::UseProjectSetting
327 Записывает в bCastRaytracedShadow_DEPRECATED значение false
328 Записывает в bAffectReflection значение true
329 Записывает в bAffectGlobalIllumination значение true
330 Записывает в SamplesPerPixel значение 4
331 Записывает в bRealTimeCapture значение false
332 Записывает в bCloudAmbientOcclusion значение 0
333 Записывает в CloudAmbientOcclusionExtent значение 150.0f
334 Записывает в CloudAmbientOcclusionStrength значение 1.0f
335 Записывает в CloudAmbientOcclusionMapResolutionScale значение 1.0f
336 Записывает в CloudAmbientOcclusionApertureScale значение 0.05f
338 Ветка препроцессора — #if WITH_EDITOR
339   Записывает в CaptureStatus значение ESkyLightCaptureStatus::SLCS_Uninitialized
340   Записывает в SecondsSinceLastCapture значение 0.0f
```

<a id="sym-1322950"></a>

## USkyLightComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 344 · function

```
FSkyLightSceneProxy * USkyLightComponent::CreateSceneProxy() const
```

AST · строки 344–352

```
346 Если (ProcessedSkyTexture || IsRealTimeCaptureEnabled())
348   Возвращает new FSkyLightSceneProxy(this)
351 Возвращает NULL
```

<a id="sym-1322951"></a>

## USkyLightComponent::SetCaptureIsDirty

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 354 · function

```
void USkyLightComponent::SetCaptureIsDirty()
```

AST · строки 354–369

```
356 Если (GetVisibleFlag() && bAffectsWorld && !SkipStaticSkyLightCapture(*this))
358   Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
360   Ветка препроцессора — #if WITH_EDITOR
361     Записывает в this->CaptureStatus значение ESkyLightCaptureStatus::SLCS_Uninitialized
364   Вызывает SkyCapturesToUpdate.AddUnique(this)
367   Записывает в bSavedConstructionScriptValuesValid значение false
```

<a id="sym-1322952"></a>

## USkyLightComponent::SanitizeCubemapSize

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 371 · function

```
void USkyLightComponent::SanitizeCubemapSize()
```

AST · строки 371–415

```
373 Объявляет — const int32 MinCubemapResolution = 8;
374 Объявляет — const int32 MaxCubemapResolution = GSkylightCubemapMaxResolution > 0 ? FMath::Clamp(uint32(GSkylightCubemapMaxResolution), uint32(MinCubemapResolution), GetMaxCubeTextureDimension()) : GetMaxCubeTextureDimension();
376 Записывает в CubemapResolution значение FMath::Clamp(int32(FMath::RoundUpToPowerOfTwo(CubemapResolution)), MinCubemapResolution, MaxCubemapResolution)
378 Ветка препроцессора — #if WITH_EDITOR
379   Если (FApp::CanEverRender() && !FApp::IsUnattended())
381     Объявляет — SIZE_T TexMemRequired = CalcTextureSize(CubemapResolution, CubemapResolution, SKYLIGHT_CUBEMAP_FORMAT, FMath::CeilLogTwo(CubemapResolution) + 1) * CubeFace_MAX;
383     Объявляет — FTextureMemoryStats TextureMemStats;
384     Вызывает RHIGetTextureMemoryStats(TextureMemStats)
386     Объявляет — int64 DeviceWorkingMemory = TextureMemStats.GetTotalDeviceWorkingMemory();
388     Если (DeviceWorkingMemory > 0 && TexMemRequired > SIZE_T(DeviceWorkingMemory / 4))
390       Объявляет — FNumberFormattingOptions FmtOpts = FNumberFormattingOptions() .SetUseGrouping(false) .SetMaximumFractionalDigits(2) .SetMinimumFractionalDigits(0) .SetRoundingMode(HalfFromZero);
396       Объявляет — EAppReturnType::Type Response = FPlatformMisc::MessageBoxExt( EAppMsgType::YesNo, *FText::Format( LOCTEXT("MemAllocWarning_Message_SkylightCubemap", "A resolution of {0} will require {1} of video memory. Are you sure?"), FText::AsNumber(CubemapResolution, &FmtOpts), FText::AsMemory(TexMemRequired, &FmtOpts) ).ToString(), *LOCTEXT("MemAllocWarning_Title_SkylightCubemap", "Memory Allocation Warning").ToString() );
406       Если (Response == EAppReturnType::No)
408         Записывает в CubemapResolution значение PreEditCubemapResolution
412     Записывает в PreEditCubemapResolution значение CubemapResolution
```

<a id="sym-1322953"></a>

## USkyLightComponent::SetBlendDestinationCaptureIsDirty

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 417 · function

```
void USkyLightComponent::SetBlendDestinationCaptureIsDirty()
```

AST · строки 417–426

```
419 Если (GetVisibleFlag() && bAffectsWorld && BlendDestinationCubemap)
421   Вызывает SkyCapturesToUpdateBlendDestinations.AddUnique(this)
424   Записывает в bSavedConstructionScriptValuesValid значение false
```

<a id="sym-1322954"></a>

## USkyLightComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 432 · function

```
void USkyLightComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 432–449

```
434 Вызывает Super::CreateRenderState_Concurrent(Context)
436 Объявляет — const bool bIsValid = SourceType != SLS_SpecifiedCubemap || Cubemap != NULL || IsRealTimeCaptureEnabled();
438 Если (bAffectsWorld && bIsValid && ShouldComponentAddToScene() && ShouldRender())
441   Записывает в SceneProxy значение CreateSceneProxy()
443   Если (SceneProxy)
446     Вызывает GetWorld()->Scene->SetSkyLight(SceneProxy)
```

<a id="sym-1322955"></a>

## USkyLightComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 451 · function

```
void USkyLightComponent::PostInitProperties()
```

AST · строки 451–463

```
454 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
458   Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
459   Вызывает SkyCapturesToUpdate.AddUnique(this)
462 Вызывает Super::PostInitProperties()
```

<a id="sym-1322956"></a>

## USkyLightComponent::PostLoad

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 465 · function

```
void USkyLightComponent::PostLoad()
```

AST · строки 465–480

```
467 Вызывает Super::PostLoad()
469 Вызывает SanitizeCubemapSize()
471 Если (!GIsCookerLoadingPackage)
474   Если (!GetVisibleFlag() || HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || SkipStaticSkyLightCapture(*this))
476     Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
477     Вызывает SkyCapturesToUpdate.Remove(this)
```

<a id="sym-1322957"></a>

## USkyLightComponent::UpdateLimitedRenderingStateFast

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 486 · function

```
void USkyLightComponent::UpdateLimitedRenderingStateFast()
```

AST · строки 486–504

```
488 Если (SceneProxy)
490   Объявляет — FSkyLightSceneProxy* LightSceneProxy = SceneProxy;
491   Объявляет — FLinearColor InLightColor = FLinearColor(LightColor) * Intensity;
492   Объявляет — float InIndirectLightingIntensity = IndirectLightingIntensity;
493   Объявляет — float InVolumetricScatteringIntensity = VolumetricScatteringIntensity;
494   Объявляет — FLinearColor InLowerHemisphereColor = LowerHemisphereColor;
495   Вызывает ENQUEUE_RENDER_COMMAND(FFastUpdateSkyLightCommand)( [LightSceneProxy, InLightColor, InIndirectLightingIntensity, InVolumetricScatteringIntensity, InLowerHemisphereColor] (FRHICommandListBase&) { LightSceneProxy->SetLightColor(InLightColor); LightSceneProxy->IndirectLightingIntensity = InIndirectLightingIntensity; LightSceneProxy->VolumetricScatteringIntensity = InVolumetricScatteringIntensity; LightSceneProxy->LowerHemisphereColor = InLowerHemisphereColor; })
```

<a id="sym-1322958"></a>

## USkyLightComponent::UpdateLimitedRenderingStateFast::__anone476e9af0202

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 497 · function

```
USkyLightComponent::UpdateLimitedRenderingStateFast::__anone476e9af0202(FRHICommandListBase&)
```

Лямбда AST · строки 497–502

```
496 Захват лямбды — [LightSceneProxy, InLightColor, InIndirectLightingIntensity, InVolumetricScatteringIntensity, InLowerHemisphereColor]
498 Вызывает LightSceneProxy->SetLightColor(InLightColor)
499 Записывает в LightSceneProxy->IndirectLightingIntensity значение InIndirectLightingIntensity
500 Записывает в LightSceneProxy->VolumetricScatteringIntensity значение InVolumetricScatteringIntensity
501 Записывает в LightSceneProxy->LowerHemisphereColor значение InLowerHemisphereColor
```

<a id="sym-1322959"></a>

## USkyLightComponent::UpdateOcclusionRenderingStateFast

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 506 · function

```
void USkyLightComponent::UpdateOcclusionRenderingStateFast()
```

AST · строки 506–525

```
508 Если (SceneProxy && IsOcclusionSupported())
510   Объявляет — FSkyLightSceneProxy* InLightSceneProxy = SceneProxy;
511   Объявляет — float InContrast = Contrast;
512   Объявляет — float InOcclusionExponent = OcclusionExponent;
513   Объявляет — float InMinOcclusion = MinOcclusion;
514   Объявляет — FColor InOcclusionTint = OcclusionTint;
515   Вызывает ENQUEUE_RENDER_COMMAND(FFastUpdateSkyLightOcclusionCommand)( [InLightSceneProxy, InContrast, InOcclusionExponent, InMinOcclusion, InOcclusionTint] (FRHICommandListBase&) { InLightSceneProxy->Contrast = InContrast; InLightSceneProxy->OcclusionExponent = InOcclusionExponent; InLightSceneProxy->MinOcclusion = InMinOcclusion; InLightSceneProxy->OcclusionTint = InOcclusionTint; })
```

<a id="sym-1322960"></a>

## USkyLightComponent::UpdateOcclusionRenderingStateFast::__anone476e9af0302

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 517 · function

```
USkyLightComponent::UpdateOcclusionRenderingStateFast::__anone476e9af0302(FRHICommandListBase&)
```

Лямбда AST · строки 517–522

```
516 Захват лямбды — [InLightSceneProxy, InContrast, InOcclusionExponent, InMinOcclusion, InOcclusionTint]
518 Записывает в InLightSceneProxy->Contrast значение InContrast
519 Записывает в InLightSceneProxy->OcclusionExponent значение InOcclusionExponent
520 Записывает в InLightSceneProxy->MinOcclusion значение InMinOcclusion
521 Записывает в InLightSceneProxy->OcclusionTint значение InOcclusionTint
```

<a id="sym-1322961"></a>

## USkyLightComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 527 · function

```
void USkyLightComponent::DestroyRenderState_Concurrent()
```

AST · строки 527–544

```
529 Вызывает Super::DestroyRenderState_Concurrent()
531 Если (SceneProxy)
533   Вызывает GetWorld()->Scene->DisableSkyLight(SceneProxy)
535   Объявляет — FSkyLightSceneProxy* LightSceneProxy = SceneProxy;
536   Вызывает ENQUEUE_RENDER_COMMAND(FDestroySkyLightCommand)( [LightSceneProxy] (FRHICommandListBase&) { delete LightSceneProxy; })
542   Записывает в SceneProxy значение nullptr
```

<a id="sym-1322962"></a>

## USkyLightComponent::DestroyRenderState_Concurrent::__anone476e9af0402

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 538 · function

```
USkyLightComponent::DestroyRenderState_Concurrent::__anone476e9af0402(FRHICommandListBase&)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [LightSceneProxy]
539 Операция — delete LightSceneProxy
```

<a id="sym-1322963"></a>

## USkyLightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 546 · function

```
void USkyLightComponent::SendRenderTransform_Concurrent()
```

AST · строки 546–561

```
548 Если (SceneProxy)
550   Объявляет — FSkyLightSceneProxy* InLightSceneProxy = SceneProxy;
551   Объявляет — FVector Position = GetComponentTransform().GetLocation();
553   Вызывает ENQUEUE_RENDER_COMMAND(UpdateSkyLightCapturePosition)( [InLightSceneProxy, Position] (FRHICommandListBase&) { InLightSceneProxy->CapturePosition = Position; })
560 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1322964"></a>

## USkyLightComponent::SendRenderTransform_Concurrent::__anone476e9af0502

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 555 · function

```
USkyLightComponent::SendRenderTransform_Concurrent::__anone476e9af0502(FRHICommandListBase&)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [InLightSceneProxy, Position]
556 Записывает в InLightSceneProxy->CapturePosition значение Position
```

<a id="sym-1322965"></a>

## USkyLightComponent::PreEditChange

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 564 · function

```
void USkyLightComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 564–568

```
566 Вызывает Super::PreEditChange(PropertyAboutToChange)
567 Записывает в PreEditCubemapResolution значение CubemapResolution
```

<a id="sym-1322966"></a>

## USkyLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 570 · function

```
void USkyLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 570–579

```
572 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USkyLightComponent, CubemapResolution))
575   Вызывает SanitizeCubemapSize()
577 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
578 Вызывает SetCaptureIsDirty()
```

<a id="sym-1322967"></a>

## USkyLightComponent::CanEditChange

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 581 · function

```
bool USkyLightComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 581–631

```
583 Если (InProperty)
585   Объявляет — FString PropertyName = InProperty->GetName();
587   Если (FCString::Strcmp(*PropertyName, TEXT("Cubemap")) == 0 || FCString::Strcmp(*PropertyName, TEXT("SourceCubemapAngle")) == 0)
590     Возвращает SourceType == SLS_SpecifiedCubemap
593   Если (FCString::Strcmp(*PropertyName, TEXT("LowerHemisphereColor")) == 0)
595     Возвращает bLowerHemisphereIsBlack
598   Если (FCString::Strcmp(*PropertyName, TEXT("bRealTimeCapture")) == 0)
600     Возвращает Mobility == EComponentMobility::Movable || Mobility == EComponentMobility::Stationary
602   Если (FCString::Strcmp(*PropertyName, TEXT("SourceType")) == 0)
604     Возвращает !IsRealTimeCaptureEnabled()
607   Если (FCString::Strcmp(*PropertyName, TEXT("CloudAmbientOcclusionExtent")) == 0 || FCString::Strcmp(*PropertyName, TEXT("CloudAmbientOcclusionMapResolutionScale")) == 0 || FCString::Strcmp(*PropertyName, TEXT("CloudAmbientOcclusionStrength")) == 0 || FCString::Strcmp(*PropertyName, TEXT("CloudAmbientOcclusionApertureScale")) == 0)
612     Возвращает bCloudAmbientOcclusion
615   Если (FCString::Strcmp(*PropertyName, TEXT("Contrast")) == 0 || FCString::Strcmp(*PropertyName, TEXT("OcclusionMaxDistance")) == 0 || FCString::Strcmp(*PropertyName, TEXT("MinOcclusion")) == 0 || FCString::Strcmp(*PropertyName, TEXT("OcclusionTint")) == 0)
620     Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GenerateMeshDistanceFields"));
621     Возвращает Mobility == EComponentMobility::Movable && CastShadows && CVar->GetValueOnGameThread() != 0
624   Если (FCString::Strcmp(*PropertyName, TEXT("CastRaytracedShadow")) == 0)
626     Возвращает IsRayTracingEnabled()
630 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1322968"></a>

## USkyLightComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 633 · function

```
void USkyLightComponent::CheckForErrors()
```

AST · строки 633–670

```
635 Объявляет — AActor* Owner = GetOwner();
637 Если (Owner && GetVisibleFlag() && bAffectsWorld)
639   Объявляет — UWorld* ThisWorld = Owner->GetWorld();
640   Объявляет — bool bMultipleFound = false;
642   Если (ThisWorld)
644     Цикл — for (TObjectIterator<USkyLightComponent> ComponentIt; ComponentIt; ++ComponentIt)
646       Объявляет — USkyLightComponent* Component = *ComponentIt;
648       Если (Component != this && IsValid(Component) && Component->GetVisibleFlag() && Component->bAffectsWorld && Component->GetOwner() && ThisWorld->ContainsActor(Component->GetOwner()) && IsValid(Component->GetOwner()))
656         Записывает в bMultipleFound значение true
657         Выходит из ближайшего цикла или switch — break;
662   Если (bMultipleFound)
664     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_MultipleSkyLights", "Multiple sky lights are active, only one can be enabled per world." ))) ->AddToken(FMapErrorToken::Create(FMapErrors::MultipleSkyLights))
```

<a id="sym-1322969"></a>

## USkyLightComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 674 · function

```
void USkyLightComponent::BeginDestroy()
```

AST · строки 674–691

```
678 Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
679 Вызывает SkyCapturesToUpdate.Remove(this)
682 Вызывает SkyCapturesToUpdateBlendDestinations.Remove(this)
685 Записывает в ProcessedSkyTexture значение NULL
688 Вызывает ReleaseResourcesFence.BeginFence()
690 Вызывает Super::BeginDestroy()
```

<a id="sym-1322970"></a>

## USkyLightComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 693 · function

```
bool USkyLightComponent::IsReadyForFinishDestroy()
```

AST · строки 693–697

```
696 Возвращает Super::IsReadyForFinishDestroy() && ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-1322971"></a>

## USkyLightComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 699 · function

```
TStructOnScope<FActorComponentInstanceData> USkyLightComponent::GetComponentInstanceData() const
```

AST · строки 699–713

```
701 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData = MakeStructOnScope<FActorComponentInstanceData, FPrecomputedSkyLightInstanceData>(this);
702 Объявляет — FPrecomputedSkyLightInstanceData* SkyLightInstanceData = InstanceData.Cast<FPrecomputedSkyLightInstanceData>();
703 Записывает в SkyLightInstanceData->OriginalLightGuid значение OriginalLightGuid
704 Записывает в SkyLightInstanceData->LightGuid значение LightGuid
705 Записывает в SkyLightInstanceData->ProcessedSkyTexture значение ProcessedSkyTexture
708 Вызывает IrradianceMapFence.Wait()
709 Записывает в SkyLightInstanceData->IrradianceEnvironmentMap значение IrradianceEnvironmentMap
710 Записывает в SkyLightInstanceData->AverageBrightness значение AverageBrightness
712 Возвращает InstanceData
```

<a id="sym-1322972"></a>

## USkyLightComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 715 · function

```
void USkyLightComponent::ApplyComponentInstanceData(FPrecomputedSkyLightInstanceData * LightMapData)
```

AST · строки 715–733

```
717 Вызывает check(LightMapData)
719 Записывает в OriginalLightGuid значение (HasStaticShadowing() ? LightMapData->OriginalLightGuid : FGuid())
720 Записывает в LightGuid значение (HasStaticShadowing() ? LightMapData->LightGuid : FGuid())
721 Записывает в ProcessedSkyTexture значение LightMapData->ProcessedSkyTexture
722 Записывает в IrradianceEnvironmentMap значение LightMapData->IrradianceEnvironmentMap
723 Записывает в AverageBrightness значение LightMapData->AverageBrightness
725 Если (ProcessedSkyTexture && bSavedConstructionScriptValuesValid)
728   Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
729   Вызывает SkyCapturesToUpdate.Remove(this)
732 Вызывает MarkRenderStateDirty()
```

<a id="sym-1322973"></a>

## USkyLightComponent::UpdateSkyCaptureContentsArray

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 735 · function

```
void USkyLightComponent::UpdateSkyCaptureContentsArray(UWorld * WorldToUpdate,TArray<USkyLightComponent * > & ComponentArray,bool bOperateOnBlendSource)
```

AST с фрагментами · строки 735–908

```
737 Объявляет — const bool bIsCompilingShaders = GShaderCompilingManager != nullptr && GShaderCompilingManager->IsCompiling();
738 Объявляет — bool bSceneIsAsyncCompiling = false;
739 Ветка препроцессора — #if WITH_EDITOR
740   Записывает в bSceneIsAsyncCompiling значение FTextureCompilingManager::Get().GetNumRemainingTextures() > 0 || FStaticMeshCompilingManager::Get().GetNumRemainingMeshes() > 0
744 Цикл — for (int32 CaptureIndex = ComponentArray.Num() - 1; CaptureIndex >= 0; CaptureIndex--)
746   Объявляет — USkyLightComponent* CaptureComponent = ComponentArray[CaptureIndex];
747   Объявляет — AActor* Owner = CaptureComponent->GetOwner();
749   Если (CaptureComponent->GetWorld() != WorldToUpdate)
751     Переходит к следующей итерации — continue;
755   Записывает в CaptureComponent->SpecifiedCubemapColorScale значение FLinearColor::White
758   Объявляет — bool bIsCubemapCompiling = false;
759   Ветка препроцессора — #if WITH_EDITOR
760     Записывает в bIsCubemapCompiling значение CaptureComponent->SourceType == SLS_SpecifiedCubemap && CaptureComponent->Cubemap && CaptureComponent->Cubemap->IsDefaultTexture()
765     Если (bIsCubemapCompiling)
768       Вызывает FTextureCompilingManager::Get().RequestPriorityChange(CaptureComponent->Cubemap, EQueuedWorkPriority::Highest)
771     Объявляет — const float SecondsBetweenIncompleteCaptures = 5.0f;
772     Объявляет — const bool bCubemapSkyLightWaitingForCubemapAsset = CaptureComponent->SourceType == SLS_SpecifiedCubemap && bIsCubemapCompiling;
773     Объявляет — const bool bCaptureSkyLightWaitingCompiledShader = CaptureComponent->SourceType == SLS_CapturedScene && bIsCompilingShaders;
774     Объявляет — const bool bCaptureSkyLightWaitingForMeshOrTexAssets= CaptureComponent->SourceType == SLS_CapturedScene && bSceneIsAsyncCompiling;
777   Если ((!Owner || !Owner->GetLevel() || Owner->GetLevel()->bIsVisible) // Only process sky capture requests once async texture and shader compiling completes, otherwise we will capture the scene with temporary shaders/textures && ( #if WITH_EDITOR CaptureComponent->CaptureStatus == ESkyLightCaptureStatus::SLCS_Uninitialized || (CaptureComponent->CaptureStatus == ESkyLightCaptureStatus::SLCS_CapturedButIncomplete && CaptureComponent->SecondsSinceLastCapture > SecondsBetweenIncompleteCaptures) || #endif ((!bSceneIsAsyncCompiling) && (!bIsCompilingShaders)) || ((CaptureComponent->SourceType == SLS_SpecifiedCubemap) && (!bIsCubemapCompiling))) )
792     Если (CaptureComponent->SourceType != SLS_SpecifiedCubemap || CaptureComponent->Cubemap)
794       Ветка препроцессора — #if WITH_EDITOR
795         Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.Broadcast(CaptureComponent)
798       Если (bOperateOnBlendSource)
800         Вызывает ensure(!CaptureComponent->ProcessedSkyTexture || CaptureComponent->ProcessedSkyTexture->GetSizeX() == CaptureComponent->ProcessedSkyTexture->GetSizeY())
803         Если (!CaptureComponent->ProcessedSkyTexture || CaptureComponent->ProcessedSkyTexture->GetSizeX() != CaptureComponent->CubemapResolution)
805           Записывает в CaptureComponent->ProcessedSkyTexture значение new FSkyTextureCubeResource()
806           Вызывает CaptureComponent->ProcessedSkyTexture->SetupParameters(CaptureComponent->CubemapResolution, FMath::CeilLogTwo(CaptureComponent->CubemapResolution) + 1, SKYLIGHT_CUBEMAP_FORMAT)
807           Вызывает BeginInitResource(CaptureComponent->ProcessedSkyTexture)
808           Вызывает CaptureComponent->MarkRenderStateDirty()
811         Вызывает WorldToUpdate->Scene->UpdateSkyCaptureContents(CaptureComponent, CaptureComponent->bCaptureEmissiveOnly, CaptureComponent->Cubemap, CaptureComponent->ProcessedSkyTexture, CaptureComponent->AverageBrightness, CaptureComponent->IrradianceEnvironmentMap, NULL, &CaptureComponent->SpecifiedCubemapColorScale)
813       Иначе
815         Вызывает ensure(!CaptureComponent->BlendDestinationProcessedSkyTexture || CaptureComponent->BlendDestinationProcessedSkyTexture->GetSizeX() == CaptureComponent->BlendDestinationProcessedSkyTexture->GetSizeY())
818         Если (!CaptureComponent->BlendDestinationProcessedSkyTexture || CaptureComponent->BlendDestinationProcessedSkyTexture->GetSizeX() != CaptureComponent->CubemapResolution)
820           Записывает в CaptureComponent->BlendDestinationProcessedSkyTexture значение new FSkyTextureCubeResource()
821           Вызывает CaptureComponent->BlendDestinationProcessedSkyTexture->SetupParameters(CaptureComponent->CubemapResolution, FMath::CeilLogTwo(CaptureComponent->CubemapResolution) + 1, SKYLIGHT_CUBEMAP_FORMAT)
822           Вызывает BeginInitResource(CaptureComponent->BlendDestinationProcessedSkyTexture)
823           Вызывает CaptureComponent->MarkRenderStateDirty()
826         Вызывает WorldToUpdate->Scene->UpdateSkyCaptureContents(CaptureComponent, CaptureComponent->bCaptureEmissiveOnly, CaptureComponent->BlendDestinationCubemap, CaptureComponent->BlendDestinationProcessedSkyTexture, CaptureComponent->BlendDestinationAverageBrightness, CaptureComponent->BlendDestinationIrradianceEnvironmentMap, NULL, &CaptureComponent->SpecifiedCubemapColorScale)
829       Вызывает CaptureComponent->IrradianceMapFence.BeginFence()
830       Записывает в CaptureComponent->bHasEverCaptured значение true
831       Вызывает CaptureComponent->MarkRenderStateDirty()
833       Ветка препроцессора — #if WITH_EDITOR
834         Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.Broadcast(CaptureComponent)
838     Ветка препроцессора — #if WITH_EDITOR
839       Объявляет — const bool bCaptureIsComplete = !bCubemapSkyLightWaitingForCubemapAsset && !bCaptureSkyLightWaitingCompiledShader && !bCaptureSkyLightWaitingForMeshOrTexAssets;
840       Выбор ветви — switch (CaptureComponent->CaptureStatus)
842         Ветка ESkyLightCaptureStatus::SLCS_Uninitialized
844           Записывает в CaptureComponent->SecondsSinceLastCapture значение 0.0f
846           Если (bCaptureIsComplete)
849             Записывает в CaptureComponent->CaptureStatus значение ESkyLightCaptureStatus::SLCS_CapturedAndComplete
850             Вызывает ComponentArray.RemoveAt(CaptureIndex)
852           Иначе
854             Записывает в CaptureComponent->CaptureStatus значение ESkyLightCaptureStatus::SLCS_CapturedButIncomplete
856           Выходит из ближайшего цикла или switch — break;
858         Ветка ESkyLightCaptureStatus::SLCS_CapturedButIncomplete
860           Если (bCaptureIsComplete)
863             Вызывает ComponentArray.RemoveAt(CaptureIndex)
864             Записывает в CaptureComponent->CaptureStatus значение ESkyLightCaptureStatus::SLCS_CapturedAndComplete
866           Иначе
866             Если (CaptureComponent->SecondsSinceLastCapture > SecondsBetweenIncompleteCaptures)
869               Записывает в CaptureComponent->SecondsSinceLastCapture значение 0.0f
871           Выходит из ближайшего цикла или switch — break;
873         Ветка ESkyLightCaptureStatus::SLCS_CapturedAndComplete
876           Вызывает ComponentArray.RemoveAt(CaptureIndex)
877           Записывает в CaptureComponent->SecondsSinceLastCapture значение 0.0f
878           Выходит из ближайшего цикла или switch — break;
880         Ветка default
882           Вызывает check(false)
883           Выходит из ближайшего цикла или switch — break;
886       Ветка препроцессора — #else
887         Вызывает ComponentArray.RemoveAt(CaptureIndex)
891   Ветка препроцессора — #if WITH_EDITOR
892     Обновляет CaptureComponent->SecondsSinceLastCapture операцией += с CaptureComponent->CaptureStatus == ESkyLightCaptureStatus::SLCS_CapturedButIncomplete ? WorldToUpdate->DeltaTimeSeconds : 0.0f
894     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateSkyLightProxyStatusForcedCapture)( [CaptureComponent, SecondsBetweenIncompleteCaptures, bCubemapSkyLightWaitingForCubemapAsset, bCaptureSkyLightWaitingCompiledShader, bCaptureSkyLightWaitingForMeshOrTexAssets] (FRHICommandListBase&) { FSkyLightSceneProxy* SkyLightSceneProxy = CaptureComponent->SceneProxy; if (SkyLightSceneProxy) { SkyLightSceneProxy->SecondsToNextIncompleteCapture = FMath::Max(0.0f, SecondsBetweenIncompleteCaptures - CaptureComponent->SecondsSinceLastCapture); SkyLightSceneProxy->bCubemapSkyLightWaitingForCubeMapTexture = bCubemapSkyLightWaitingForCubemapAsset; SkyLightSceneProxy->bCaptureSkyLightWaitingForShaders = bCaptureSkyLightWaitingCompiledShader; SkyLightSceneProxy->bCaptureSkyLightWaitingForMeshesOrTextures = bCaptureSkyLightWaitingForMeshOrTexAssets; } })
```

<a id="sym-1322974"></a>

## USkyLightComponent::UpdateSkyCaptureContentsArray::__anone476e9af0602

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 896 · function

```
USkyLightComponent::UpdateSkyCaptureContentsArray::__anone476e9af0602(FRHICommandListBase&)
```

Лямбда AST · строки 896–905

```
895 Захват лямбды — [CaptureComponent, SecondsBetweenIncompleteCaptures, bCubemapSkyLightWaitingForCubemapAsset, bCaptureSkyLightWaitingCompiledShader, bCaptureSkyLightWaitingForMeshOrTexAssets]
897 Объявляет — FSkyLightSceneProxy* SkyLightSceneProxy = CaptureComponent->SceneProxy;
898 Если (SkyLightSceneProxy)
900   Записывает в SkyLightSceneProxy->SecondsToNextIncompleteCapture значение FMath::Max(0.0f, SecondsBetweenIncompleteCaptures - CaptureComponent->SecondsSinceLastCapture)
901   Записывает в SkyLightSceneProxy->bCubemapSkyLightWaitingForCubeMapTexture значение bCubemapSkyLightWaitingForCubemapAsset
902   Записывает в SkyLightSceneProxy->bCaptureSkyLightWaitingForShaders значение bCaptureSkyLightWaitingCompiledShader
903   Записывает в SkyLightSceneProxy->bCaptureSkyLightWaitingForMeshesOrTextures значение bCaptureSkyLightWaitingForMeshOrTexAssets
```

<a id="sym-1322975"></a>

## USkyLightComponent::HasSkyCapturesToUpdate

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 910 · function

```
bool USkyLightComponent::HasSkyCapturesToUpdate()
```

AST · строки 910–918

```
912 Если (GUpdateSkylightsEveryFrame || !SkyCapturesToUpdateBlendDestinations.IsEmpty())
914   Возвращает true
916 Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
917 Возвращает !SkyCapturesToUpdate.IsEmpty()
```

<a id="sym-1322976"></a>

## USkyLightComponent::UpdateSkyCaptureContents

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 920 · function

```
void USkyLightComponent::UpdateSkyCaptureContents(UWorld * WorldToUpdate)
```

AST · строки 920–953

```
922 Если (WorldToUpdate && WorldToUpdate->Scene)
924   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkylightCaptures)
926   Если (GUpdateSkylightsEveryFrame)
928     Цикл — for (TObjectIterator<USkyLightComponent> It; It; ++It)
930       Объявляет — USkyLightComponent* SkylightComponent = *It;
931       Если (WorldToUpdate->ContainsActor(SkylightComponent->GetOwner()) && IsValid(SkylightComponent))
933         Вызывает SkylightComponent->SetCaptureIsDirty()
939   Объявляет — UE::TScopeLock Lock(SkyCapturesToUpdateLock);
940   Если (SkyCapturesToUpdate.Num() > 0)
943     Вызывает SkyCapturesToUpdate.RemoveAll([WorldToUpdate](const USkyLightComponent* CaptureComponent) { return CaptureComponent->GetWorld() == WorldToUpdate && CaptureComponent->IsRealTimeCaptureEnabled(); })
944     Вызывает UpdateSkyCaptureContentsArray(WorldToUpdate, SkyCapturesToUpdate, true)
948   Если (SkyCapturesToUpdateBlendDestinations.Num() > 0)
950     Вызывает UpdateSkyCaptureContentsArray(WorldToUpdate, SkyCapturesToUpdateBlendDestinations, false)
```

<a id="sym-1322977"></a>

## USkyLightComponent::UpdateSkyCaptureContents::__anone476e9af0702

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 943 · function

```
USkyLightComponent::UpdateSkyCaptureContents::__anone476e9af0702(const USkyLightComponent* CaptureComponent)
```

Лямбда AST · строки 943–943

```
943 Захват лямбды — [WorldToUpdate]
943 Возвращает CaptureComponent->GetWorld() == WorldToUpdate && CaptureComponent->IsRealTimeCaptureEnabled()
```

<a id="sym-1322978"></a>

## USkyLightComponent::CaptureEmissiveRadianceEnvironmentCubeMap

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 955 · function

```
void USkyLightComponent::CaptureEmissiveRadianceEnvironmentCubeMap(FSHVectorRGB3 & OutIrradianceMap,TArray<FFloat16Color> & OutRadianceMap) const
```

AST · строки 955–968

```
957 Записывает в OutIrradianceMap значение FSHVectorRGB3()
958 Если (GetScene() && (SourceType != SLS_SpecifiedCubemap || Cubemap))
960   Объявляет — float UnusedAverageBrightness = 1.0f;
961   Объявляет — FLinearColor* UnusedSpecifiedCubemapColorScale = nullptr;
964   Вызывает GetScene()->UpdateSkyCaptureContents(this, true, Cubemap, NULL, UnusedAverageBrightness, OutIrradianceMap, &OutRadianceMap, UnusedSpecifiedCubemapColorScale)
966   Вызывает FlushRenderingCommands()
```

<a id="sym-1322979"></a>

## USkyLightComponent::SetIntensity

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 971 · function

```
void USkyLightComponent::SetIntensity(float NewIntensity)
```

AST · строки 971–980

```
974 Если (AreDynamicDataChangesAllowed() && Intensity != NewIntensity)
977   Записывает в Intensity значение NewIntensity
978   Вызывает UpdateLimitedRenderingStateFast()
```

<a id="sym-1322980"></a>

## USkyLightComponent::SetIndirectLightingIntensity

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 982 · function

```
void USkyLightComponent::SetIndirectLightingIntensity(float NewIntensity)
```

AST · строки 982–991

```
985 Если (AreDynamicDataChangesAllowed() && IndirectLightingIntensity != NewIntensity)
988   Записывает в IndirectLightingIntensity значение NewIntensity
989   Вызывает UpdateLimitedRenderingStateFast()
```

<a id="sym-1322981"></a>

## USkyLightComponent::SetVolumetricScatteringIntensity

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 993 · function

```
void USkyLightComponent::SetVolumetricScatteringIntensity(float NewIntensity)
```

AST · строки 993–1002

```
996 Если (AreDynamicDataChangesAllowed() && VolumetricScatteringIntensity != NewIntensity)
999   Записывает в VolumetricScatteringIntensity значение NewIntensity
1000   Вызывает UpdateLimitedRenderingStateFast()
```

<a id="sym-1322982"></a>

## USkyLightComponent::SetLightColor

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1005 · function

```
void USkyLightComponent::SetLightColor(FLinearColor NewLightColor)
```

AST · строки 1005–1016

```
1007 Объявляет — FColor NewColor(NewLightColor.ToFColor(true));
1010 Если (AreDynamicDataChangesAllowed() && LightColor != NewColor)
1013   Записывает в LightColor значение NewColor
1014   Вызывает UpdateLimitedRenderingStateFast()
```

<a id="sym-1322983"></a>

## USkyLightComponent::SetCubemap

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1018 · function

```
void USkyLightComponent::SetCubemap(UTextureCube * NewCubemap)
```

AST · строки 1018–1029

```
1021 Если (AreDynamicDataChangesAllowed() && Cubemap != NewCubemap)
1024   Записывает в Cubemap значение NewCubemap
1025   Вызывает MarkRenderStateDirty()
1027   Вызывает SetCaptureIsDirty()
```

<a id="sym-1322984"></a>

## USkyLightComponent::SetSourceCubemapAngle

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1031 · function

```
void USkyLightComponent::SetSourceCubemapAngle(float NewValue)
```

AST · строки 1031–1042

```
1034 Если (AreDynamicDataChangesAllowed() && SourceCubemapAngle != NewValue)
1037   Записывает в SourceCubemapAngle значение NewValue
1038   Вызывает MarkRenderStateDirty()
1040   Вызывает SetCaptureIsDirty()
```

<a id="sym-1322985"></a>

## USkyLightComponent::SetCubemapBlend

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1044 · function

```
void USkyLightComponent::SetCubemapBlend(UTextureCube * SourceCubemap,UTextureCube * DestinationCubemap,float InBlendFraction)
```

AST · строки 1044–1084

```
1046 Если (AreDynamicDataChangesAllowed() && (Cubemap != SourceCubemap || BlendDestinationCubemap != DestinationCubemap || BlendFraction != InBlendFraction) && SourceType == SLS_SpecifiedCubemap)
1050   Если (Cubemap != SourceCubemap)
1052     Записывает в Cubemap значение SourceCubemap
1053     Вызывает SetCaptureIsDirty()
1056   Если (BlendDestinationCubemap != DestinationCubemap)
1058     Записывает в BlendDestinationCubemap значение DestinationCubemap
1059     Вызывает SetBlendDestinationCaptureIsDirty()
1062   Если (BlendFraction != InBlendFraction)
1064     Записывает в BlendFraction значение InBlendFraction
1066     Если (SceneProxy)
1068       Объявляет — const FSHVectorRGB3* InIrradianceEnvironmentMap = &IrradianceEnvironmentMap;
1069       Объявляет — const FSHVectorRGB3* InBlendDestinationIrradianceEnvironmentMap = &BlendDestinationIrradianceEnvironmentMap;
1070       Объявляет — const float* InAverageBrightness = &AverageBrightness;
1071       Объявляет — const float* InBlendDestinationAverageBrightness = &BlendDestinationAverageBrightness;
1072       Объявляет — FSkyLightSceneProxy* LightSceneProxy = SceneProxy;
1073       Объявляет — const FLinearColor* InSpecifiedCubemapColorScale = &SpecifiedCubemapColorScale;
1074       Вызывает ENQUEUE_RENDER_COMMAND(FUpdateSkyProxy)( [InIrradianceEnvironmentMap, InBlendDestinationIrradianceEnvironmentMap, InAverageBrightness, InBlendDestinationAverageBrightness, InBlendFraction, LightSceneProxy, InSpecifiedCubemapColorScale] (FRHICommandListBase&) { // Only access the irradiance maps on the RT, even though they belong to the USkyLightComponent, // Because FScene::UpdateSkyCaptureContents does not block the RT so the writes could still be in flight LightSceneProxy->Initialize(InBlendFraction, InIrradianceEnvironmentMap, InBlendDestinationIrradianceEnvironmentMap, InAverageBrightness, InBlendDestinationAverageBrightness, InSpecifiedCubemapColorScale); })
```

<a id="sym-1322986"></a>

## USkyLightComponent::SetCubemapBlend::__anone476e9af0802

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1076 · function

```
USkyLightComponent::SetCubemapBlend::__anone476e9af0802(FRHICommandListBase&)
```

Лямбда AST · строки 1076–1080

```
1075 Захват лямбды — [InIrradianceEnvironmentMap, InBlendDestinationIrradianceEnvironmentMap, InAverageBrightness, InBlendDestinationAverageBrightness, InBlendFraction, LightSceneProxy, InSpecifiedCubemapColorScale]
1079 Вызывает LightSceneProxy->Initialize(InBlendFraction, InIrradianceEnvironmentMap, InBlendDestinationIrradianceEnvironmentMap, InAverageBrightness, InBlendDestinationAverageBrightness, InSpecifiedCubemapColorScale)
```

<a id="sym-1322987"></a>

## USkyLightComponent::SetLowerHemisphereColor

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1086 · function

```
void USkyLightComponent::SetLowerHemisphereColor(const FLinearColor & InLowerHemisphereColor)
```

AST · строки 1086–1095

```
1089 Если (AreDynamicDataChangesAllowed() && LowerHemisphereColor != InLowerHemisphereColor)
1092   Записывает в LowerHemisphereColor значение InLowerHemisphereColor
1093   Вызывает UpdateLimitedRenderingStateFast()
```

<a id="sym-1322988"></a>

## USkyLightComponent::SetOcclusionTint

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1097 · function

```
void USkyLightComponent::SetOcclusionTint(const FColor & InTint)
```

AST · строки 1097–1106

```
1100 Если (AreDynamicDataChangesAllowed() && OcclusionTint != InTint)
1103   Записывает в OcclusionTint значение InTint
1104   Вызывает UpdateOcclusionRenderingStateFast()
```

<a id="sym-1322989"></a>

## USkyLightComponent::SetOcclusionContrast

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1108 · function

```
void USkyLightComponent::SetOcclusionContrast(float InOcclusionContrast)
```

AST · строки 1108–1116

```
1110 Если (AreDynamicDataChangesAllowed() && Contrast != InOcclusionContrast)
1113   Записывает в Contrast значение InOcclusionContrast
1114   Вызывает UpdateOcclusionRenderingStateFast()
```

<a id="sym-1322990"></a>

## USkyLightComponent::SetOcclusionExponent

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1118 · function

```
void USkyLightComponent::SetOcclusionExponent(float InOcclusionExponent)
```

AST · строки 1118–1126

```
1120 Если (AreDynamicDataChangesAllowed() && OcclusionExponent != InOcclusionExponent)
1123   Записывает в OcclusionExponent значение InOcclusionExponent
1124   Вызывает UpdateOcclusionRenderingStateFast()
```

<a id="sym-1322991"></a>

## USkyLightComponent::SetMinOcclusion

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1128 · function

```
void USkyLightComponent::SetMinOcclusion(float InMinOcclusion)
```

AST · строки 1128–1137

```
1131 Если (AreDynamicDataChangesAllowed() && MinOcclusion != InMinOcclusion)
1134   Записывает в MinOcclusion значение InMinOcclusion
1135   Вызывает UpdateOcclusionRenderingStateFast()
```

<a id="sym-1322992"></a>

## USkyLightComponent::SetRealTimeCapture

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1139 · function

```
void USkyLightComponent::SetRealTimeCapture(bool bInRealTimeCapture)
```

AST · строки 1139–1146

```
1141 Если (AreDynamicDataChangesAllowed() && bInRealTimeCapture != bRealTimeCapture)
1144   Вызывает SetRealTimeCaptureEnabled(bInRealTimeCapture)
```

<a id="sym-1322993"></a>

## USkyLightComponent::IsOcclusionSupported

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1148 · function

```
bool USkyLightComponent::IsOcclusionSupported() const
```

AST · строки 1148–1157

```
1150 Объявляет — FSceneInterface* LocalScene = GetScene();
1151 Если (LocalScene && LocalScene->GetFeatureLevel() <= ERHIFeatureLevel::ES3_1)
1154   Возвращает false
1156 Возвращает true
```

<a id="sym-1322994"></a>

## USkyLightComponent::IsRealTimeCaptureEnabled

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1159 · function

```
bool USkyLightComponent::IsRealTimeCaptureEnabled() const
```

AST · строки 1159–1162

```
1161 Возвращает bRealTimeCapture && (Mobility == EComponentMobility::Movable || Mobility == EComponentMobility::Stationary) && GSkylightRealTimeReflectionCapture > 0
```

<a id="sym-1322995"></a>

## USkyLightComponent::SetRealTimeCaptureEnabled

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1164 · function

```
void USkyLightComponent::SetRealTimeCaptureEnabled(bool bNewRealTimeCaptureEnabled)
```

AST · строки 1164–1169

```
1166 Записывает в bRealTimeCapture значение bNewRealTimeCaptureEnabled
1167 Вызывает MarkRenderStateDirty()
1168 Вызывает SetCaptureIsDirty()
```

<a id="sym-1322996"></a>

## USkyLightComponent::OnVisibilityChanged

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1171 · function

```
void USkyLightComponent::OnVisibilityChanged()
```

AST · строки 1171–1181

```
1173 Вызывает Super::OnVisibilityChanged()
1175 Если (GetVisibleFlag() && !bHasEverCaptured)
1178   Вызывает SetCaptureIsDirty()
1179   Вызывает SetBlendDestinationCaptureIsDirty()
```

<a id="sym-1322997"></a>

## USkyLightComponent::RecaptureSky

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1183 · function

```
void USkyLightComponent::RecaptureSky()
```

Передаёт управление SetCaptureIsDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1183–1186

```
1185 Вызывает SetCaptureIsDirty()
```

<a id="sym-1322998"></a>

## USkyLightComponent::Serialize

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1188 · function

```
void USkyLightComponent::Serialize(FArchive & Ar)
```

AST · строки 1188–1206

```
1190 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
1191 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1193 Вызывает Super::Serialize(Ar)
1196 Если (Ar.UEVer() >= VER_UE4_SKYLIGHT_MOBILE_IRRADIANCE_MAP && !(Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::SkyLightRemoveMobileIrradianceMap))
1198   Объявляет — FSHVectorRGB3 DummyIrradianceEnvironmentMap;
1199   Операция — Ar << DummyIrradianceEnvironmentMap
1202 Если (Ar.IsLoading() && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RayTracedShadowsType))
1204   Записывает в CastRaytracedShadow значение bCastRaytracedShadow_DEPRECATED == 0 ? ECastRayTracedShadow::Disabled : ECastRayTracedShadow::Enabled
```

<a id="sym-1322999"></a>

## ASkyLight::ASkyLight

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1210 · function

```
ASkyLight::ASkyLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1210–1223

```
1211 Инициализирует — : Super(ObjectInitializer)
1213 Записывает в LightComponent значение CreateDefaultSubobject<USkyLightComponent>(TEXT("SkyLightComponent0"))
1214 Записывает в RootComponent значение LightComponent
1215 Вызывает SetHidden(false)
1216 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1218   Если (GetSpriteComponent())
1220     Записывает в GetSpriteComponent()->Sprite значение nullptr
```

<a id="sym-1323000"></a>

## ASkyLight::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1225 · function

```
void ASkyLight::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1225–1230

```
1227 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
1229 Вызывает DOREPLIFETIME( ASkyLight, bEnabled )
```

