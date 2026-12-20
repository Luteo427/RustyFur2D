# Записи 126001–127000

[По модулям](README.md) · [Предыдущий том](symbols-0126.md) · [Следующий том](symbols-0128.md)

<a id="sym-126001"></a>

## UCompositeLayerSceneCapture::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 94 · function

```
void UCompositeLayerSceneCapture::PreEditUndo()
```

AST · строки 94–99

```
96 Вызывает Super::PreEditUndo()
98 Вызывает RestorePrimitiveVisibilityState()
```

<a id="sym-126002"></a>

## UCompositeLayerSceneCapture::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 101 · function

```
void UCompositeLayerSceneCapture::PostEditUndo()
```

AST · строки 101–112

```
103 Вызывает Super::PostEditUndo()
109 Вызывает SetActorsInternal(MoveTemp(Actors))
111 Вызывает SetCustomRenderPass(bCustomRenderPass)
```

<a id="sym-126003"></a>

## UCompositeLayerSceneCapture::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 114 · function

```
void UCompositeLayerSceneCapture::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 114–130

```
116 Вызывает Super::PostTransacted(TransactionEvent)
118 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution)))
125   Если (UCompositeSceneCapture2DComponent* CaptureComponent = GetSceneCaptureComponent())
127     Вызывает FCompositeRenderTargetPool::Get().ReleaseAssigneeTargets(CaptureComponent)
```

<a id="sym-126004"></a>

## UCompositeLayerSceneCapture::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 133 · function

```
void UCompositeLayerSceneCapture::OnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 133–150

```
135 Если (SpawnableBindings.TickResolveStale(Actors, InWorld, GetUniqueID()))
137   Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
145 Объявляет — USceneCaptureComponent2D* SceneCaptureComponent = GetSceneCaptureComponent();
146 Если (IsValid(SceneCaptureComponent))
148   Вызывает UpdateSceneCaptureComponents(*SceneCaptureComponent, Actors)
```

<a id="sym-126005"></a>

## UCompositeLayerSceneCapture::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 152 · function

```
bool UCompositeLayerSceneCapture::GetIsActive() const
```

AST · строки 152–158

```
154 Возвращает Super::GetIsActive() && IsValid(GetTypedOuter<ACompositeActor>()) && IsValid(GetSceneCaptureComponent()) && !Actors.IsEmpty()
```

<a id="sym-126006"></a>

## UCompositeLayerSceneCapture::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 160 · function

```
FCompositeCorePassProxy * UCompositeLayerSceneCapture::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 160–186

```
162 Объявляет — using namespace UE::CompositeCore;
164 Объявляет — USceneCaptureComponent2D* CaptureComponent = GetSceneCaptureComponent();
166 Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(CaptureComponent, CaptureComponent->TextureTarget, RenderTargetResolution)
168 Объявляет — FResourceMetadata Metadata = {};
169 Записывает в Metadata.bInvertedAlpha значение true
170 Записывает в Metadata.bDistorted значение CaptureComponent->ShowFlags.LensDistortion
171 Записывает в Metadata.DebugName значение TEXT("CompositeSceneCaptureTex")
173 Объявляет — const ResourceId TexId = InContext.FindOrCreateExternalTexture(CaptureComponent->TextureTarget, Metadata);
175 Объявляет — FPassInputDecl PassInput;
176 Вызывает PassInput.Set<FPassExternalResourceDesc>({ TexId })
178 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
180 Объявляет — FPassInputDeclArray Inputs;
181 Вызывает Inputs.SetNum(FixedNumLayerInputs)
182 Записывает в Inputs[0] значение PassInput
183 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
185 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("SceneCapture"), ELensDistortionHandling::Disabled)
```

<a id="sym-126007"></a>

## UCompositeLayerSceneCapture::GetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 188 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositeLayerSceneCapture::GetActors() const
```

AST · строки 188–191

```
190 Возвращает Actors
```

<a id="sym-126008"></a>

## UCompositeLayerSceneCapture::SetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 193 · function

```
void UCompositeLayerSceneCapture::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 193–198

```
195 Вызывает SpawnableBindings.CachePreEditState(Actors)
196 Вызывает SetActorsInternal(MoveTemp(InActors))
197 Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
```

<a id="sym-126009"></a>

## UCompositeLayerSceneCapture::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 200 · function

```
void UCompositeLayerSceneCapture::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 200–216

```
202 Вызывает RestorePrimitiveVisibilityState()
204 Записывает в Actors значение MoveTemp(InActors)
206 Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
208 Объявляет — USceneCaptureComponent2D* SceneCaptureComponent = GetSceneCaptureComponent();
209 Если (IsValid(SceneCaptureComponent))
212   Вызывает SceneCaptureComponent->ShowOnlyActors.Empty()
214   Вызывает UpdateSceneCaptureComponents(*SceneCaptureComponent, Actors)
```

<a id="sym-126010"></a>

## UCompositeLayerSceneCapture::IsCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 218 · function

```
bool UCompositeLayerSceneCapture::IsCustomRenderPass() const
```

AST · строки 218–221

```
220 Возвращает bCustomRenderPass
```

<a id="sym-126011"></a>

## UCompositeLayerSceneCapture::SetCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 223 · function

```
void UCompositeLayerSceneCapture::SetCustomRenderPass(bool bInIsFastRenderPass)
```

AST · строки 223–241

```
225 Записывает в bCustomRenderPass значение bInIsFastRenderPass
227 Объявляет — UCompositeSceneCapture2DComponent* SceneCaptureComponent = GetSceneCaptureComponent();
228 Если (IsValid(SceneCaptureComponent))
230   Если (bCustomRenderPass)
232     Записывает в SceneCaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_SceneColorHDR
233     Записывает в SceneCaptureComponent->bRenderInMainRenderer значение true
235   Иначе
237     Записывает в SceneCaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_FinalColorHDR
238     Записывает в SceneCaptureComponent->bRenderInMainRenderer значение false
```

<a id="sym-126012"></a>

## UCompositeLayerSceneCapture::IsVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 243 · function

```
bool UCompositeLayerSceneCapture::IsVisibleInSceneCaptureOnly() const
```

AST · строки 243–246

```
245 Возвращает bVisibleInSceneCaptureOnly
```

<a id="sym-126013"></a>

## UCompositeLayerSceneCapture::SetVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 248 · function

```
void UCompositeLayerSceneCapture::SetVisibleInSceneCaptureOnly(bool bInVisible)
```

AST · строки 248–253

```
250 Записывает в bVisibleInSceneCaptureOnly значение bInVisible
252 Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
```

<a id="sym-126014"></a>

## UCompositeLayerSceneCapture::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 255 · function

```
void UCompositeLayerSceneCapture::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

AST · строки 255–259

```
257 Записывает в RenderTargetResolution.X значение FMath::Max(InRenderTargetResolution.X, 1)
258 Записывает в RenderTargetResolution.Y значение FMath::Max(InRenderTargetResolution.Y, 1)
```

<a id="sym-126015"></a>

## UCompositeLayerSceneCapture::GetSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 261 · function

```
UCompositeSceneCapture2DComponent * UCompositeLayerSceneCapture::GetSceneCaptureComponent() const
```

AST · строки 261–270

```
263 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
264 Если (IsValid(CompositeActor))
266   Возвращает CompositeActor->FindOrCreateSceneCapture<UCompositeSceneCapture2DComponent>(this)
269 Возвращает nullptr
```

<a id="sym-126016"></a>

## UCompositeLayerSceneCapture::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 272 · function

```
void UCompositeLayerSceneCapture::UpdatePrimitiveVisibilityState(bool bInVisibleInSceneCaptureOnly) const
```

AST · строки 272–291

```
274 Перебор — for (const TSoftObjectPtr<AActor>& SoftActor : Actors)
276   Если (const AActor* Actor = SoftActor.Get())
278     Перебор — for (UActorComponent* Component : Actor->GetComponents())
280       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
282         Если (PrimitiveComponent->bVisibleInSceneCaptureOnly != bInVisibleInSceneCaptureOnly)
284           Вызывает PrimitiveComponent->Modify()
285           Вызывает PrimitiveComponent->SetVisibleInSceneCaptureOnly(bInVisibleInSceneCaptureOnly)
```

<a id="sym-126017"></a>

## UCompositeLayerSceneCapture::RestorePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 293 · function

```
void UCompositeLayerSceneCapture::RestorePrimitiveVisibilityState() const
```

AST · строки 293–299

```
296 Объявляет — UPrimitiveComponent* CDO = UPrimitiveComponent::StaticClass()->GetDefaultObject<UPrimitiveComponent>();
298 Вызывает UpdatePrimitiveVisibilityState(CDO->bVisibleInSceneCaptureOnly)
```

<a id="sym-126018"></a>

## UCompositeLayerShadowReflection::UCompositeLayerShadowReflection

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 14 · function

```
UCompositeLayerShadowReflection::UCompositeLayerShadowReflection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–25

```
15 Инициализирует — : Super(ObjectInitializer) , RenderTargetResolution{ 960, 540 }
18 Записывает в Operation значение ECompositeCoreMergeOp::Multiply
20 Если (!HasAnyFlags(RF_ClassDefaultObject))
22   Объявляет — constexpr bool bEnabled = true;
23   Вызывает RegisterEndOfFrameUpdate(bEnabled)
```

<a id="sym-126019"></a>

## UCompositeLayerShadowReflection::~UCompositeLayerShadowReflection

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UCompositeLayerShadowReflection::~UCompositeLayerShadowReflection()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126020"></a>

## UCompositeLayerShadowReflection::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 31 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCompositeLayerShadowReflection::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 31–40

```
34 Если (LastOwner != nullptr)
36   Вызывает LastOwner->DestroySceneCaptures(this)
39 Вызывает SetHiddenPrimitiveState(false)
```

<a id="sym-126021"></a>

## UCompositeLayerShadowReflection::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 42 · function

```
void UCompositeLayerShadowReflection::PostLoad()
```

AST · строки 42–50

```
44 Вызывает Super::PostLoad()
46 Если (GetIsEnabled() && !Actors.IsEmpty())
48   Вызывает SetHiddenPrimitiveState(true)
```

<a id="sym-126022"></a>

## UCompositeLayerShadowReflection::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 52 · function

```
void UCompositeLayerShadowReflection::BeginDestroy()
```

AST · строки 52–57

```
54 Вызывает Super::BeginDestroy()
56 Вызывает OnRemoved(GetTypedOuter<ACompositeActor>())
```

<a id="sym-126023"></a>

## UCompositeLayerShadowReflection::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 60 · function

```
void UCompositeLayerShadowReflection::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 60–77

```
62 Вызывает Super::PreEditChange(PropertyAboutToChange)
64 Если (!PropertyAboutToChange)
66   Завершает вызов без значения
69 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
71 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
74   Вызывает SetHiddenPrimitiveState(false)
75   Вызывает SpawnableBindings.CachePreEditState(Actors)
```

<a id="sym-126024"></a>

## UCompositeLayerShadowReflection::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 79 · function

```
void UCompositeLayerShadowReflection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 79–94

```
81 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
83 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
85 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
87   Вызывает SetActorsInternal(MoveTemp(Actors))
88   Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
90 Иначе
90   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution))
92     Вызывает SetRenderTargetResolution(RenderTargetResolution)
```

<a id="sym-126025"></a>

## UCompositeLayerShadowReflection::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 96 · function

```
void UCompositeLayerShadowReflection::PreEditUndo()
```

AST · строки 96–102

```
98 Вызывает Super::PreEditUndo()
101 Вызывает SetHiddenPrimitiveState(false)
```

<a id="sym-126026"></a>

## UCompositeLayerShadowReflection::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 104 · function

```
void UCompositeLayerShadowReflection::PostEditUndo()
```

AST · строки 104–113

```
106 Вызывает Super::PostEditUndo()
112 Вызывает SetActorsInternal(MoveTemp(Actors))
```

<a id="sym-126027"></a>

## UCompositeLayerShadowReflection::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 115 · function

```
void UCompositeLayerShadowReflection::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 115–134

```
117 Вызывает Super::PostTransacted(TransactionEvent)
119 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution)))
126   Перебор — for (const TWeakObjectPtr<UCompositeShadowReflectionCatcherComponent>& CaptureWeak : CachedSceneCaptures)
128     Если (UCompositeShadowReflectionCatcherComponent* Capture = CaptureWeak.Get())
130       Вызывает FCompositeRenderTargetPool::Get().ReleaseAssigneeTargets(Capture)
```

<a id="sym-126028"></a>

## UCompositeLayerShadowReflection::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 137 · function

```
void UCompositeLayerShadowReflection::OnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 137–167

```
141 Если (SpawnableBindings.TickResolveStale(Actors, InWorld, GetUniqueID()))
143   Вызывает SetHiddenPrimitiveState(true)
151 Если (CachedSceneCaptures[1].IsValid())
153   Вызывает UpdateSceneCaptureComponents(*CachedSceneCaptures[1], Actors)
160 Если (!Actors.IsEmpty())
162   Объявляет — constexpr bool bSceneCaptureHidden = true;
163   Объявляет — constexpr bool bConditionOnVisibility = true;
165   Вызывает UpdatePrimitiveVisibilityState(bSceneCaptureHidden, bSceneCaptureHidden, bSceneCaptureHidden, bConditionOnVisibility)
```

<a id="sym-126029"></a>

## UCompositeLayerShadowReflection::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 169 · function

```
bool UCompositeLayerShadowReflection::GetIsActive() const
```

AST · строки 169–174

```
171 Возвращает Super::GetIsActive() && IsValid(GetTypedOuter<ACompositeActor>()) && !Actors.IsEmpty()
```

<a id="sym-126030"></a>

## UCompositeLayerShadowReflection::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 176 · function

```
FCompositeCorePassProxy * UCompositeLayerShadowReflection::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 176–233

```
178 Объявляет — using namespace UE::CompositeCore;
180 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
181 Если (IsValid(CompositeActor))
183   Записывает в CachedSceneCaptures значение FindOrCreateSceneCapturePair(*CompositeActor)
187 Если (!ensure(CachedSceneCaptures[0].IsValid() && CachedSceneCaptures[1].IsValid()))
189   Возвращает nullptr
192 Объявляет — FMergePassProxy* DivisionProxy = nullptr;
195 Объявляет — FPassInputDeclArray Inputs;
196 Вызывает Inputs.SetNum(2)
198 Объявляет — static const TCHAR* DebugNames[] = { TEXT("CompositeShadowReflectionCGTex"), TEXT("CompositeShadowReflectionNoCGTex"), };
204 Цикл — for (int32 Index = 0; Index < 2; ++Index)
206   Объявляет — UCompositeShadowReflectionCatcherComponent* Component = CachedSceneCaptures[Index].Get();
207   Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(Component, Component->TextureTarget, RenderTargetResolution)
209   Объявляет — FResourceMetadata Metadata = {};
210   Записывает в Metadata.bInvertedAlpha значение true
211   Записывает в Metadata.bDistorted значение Component->ShowFlags.LensDistortion
212   Записывает в Metadata.DebugName значение DebugNames[Index]
213   Объявляет — const ResourceId TexId = InContext.FindOrCreateExternalTexture(Component->TextureTarget, Metadata);
215   Вызывает Inputs[Index].Set<FPassExternalResourceDesc>({ TexId })
218 Записывает в DivisionProxy значение InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), ECompositeCoreMergeOp::Divide, TEXT("ShadowRefl Div"), ELensDistortionHandling::Disabled)
219 Записывает в DivisionProxy->bLuminanceOnly значение bLuminanceOnly
222 Объявляет — FPassInputDecl PassInput;
223 Вызывает PassInput.Set<const FCompositeCorePassProxy*>(DivisionProxy)
225 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
227 Объявляет — FPassInputDeclArray Inputs;
228 Вызывает Inputs.SetNum(FixedNumLayerInputs)
229 Записывает в Inputs[0] значение PassInput
230 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
232 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("ShadowRefl Mul"))
```

<a id="sym-126031"></a>

## UCompositeLayerShadowReflection::GetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 235 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositeLayerShadowReflection::GetActors() const
```

AST · строки 235–238

```
237 Возвращает Actors
```

<a id="sym-126032"></a>

## UCompositeLayerShadowReflection::SetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 240 · function

```
void UCompositeLayerShadowReflection::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 240–245

```
242 Вызывает SpawnableBindings.CachePreEditState(Actors)
243 Вызывает SetActorsInternal(MoveTemp(InActors))
244 Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
```

<a id="sym-126033"></a>

## UCompositeLayerShadowReflection::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 247 · function

```
void UCompositeLayerShadowReflection::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 247–280

```
250 Вызывает SetHiddenPrimitiveState(false)
252 Записывает в Actors значение MoveTemp(InActors)
254 Если (GetIsEnabled() && !Actors.IsEmpty())
256   Вызывает SetHiddenPrimitiveState(true)
259 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
260 Если (!IsValid(CompositeActor))
262   Завершает вызов без значения
265 Если (!CachedSceneCaptures[0].IsValid() || !CachedSceneCaptures[1].IsValid())
267   Записывает в CachedSceneCaptures значение FindOrCreateSceneCapturePair(*CompositeActor)
271 Если (!ensure(CachedSceneCaptures[0].IsValid() && CachedSceneCaptures[1].IsValid()))
273   Завершает вызов без значения
277 Вызывает CachedSceneCaptures[1]->HiddenActors.Empty()
279 Вызывает UpdateSceneCaptureComponents(*CachedSceneCaptures[1], Actors)
```

<a id="sym-126034"></a>

## UCompositeLayerShadowReflection::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 282 · function

```
void UCompositeLayerShadowReflection::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

AST · строки 282–286

```
284 Записывает в RenderTargetResolution.X значение FMath::Max(InRenderTargetResolution.X, 1)
285 Записывает в RenderTargetResolution.Y значение FMath::Max(InRenderTargetResolution.Y, 1)
```

<a id="sym-126035"></a>

## UCompositeLayerShadowReflection::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 288 · function

```
void UCompositeLayerShadowReflection::SetIsEnabled(bool bInEnabled)
```

AST · строки 288–293

```
290 Вызывает Super::SetIsEnabled(bInEnabled)
292 Вызывает SetHiddenPrimitiveState(bInEnabled && !Actors.IsEmpty())
```

<a id="sym-126036"></a>

## UCompositeLayerShadowReflection::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 295 · function

```
void UCompositeLayerShadowReflection::UpdatePrimitiveVisibilityState(bool bInHiddenInSceneCapture,bool bInAffectIndirectLightingWhileHidden,bool bInCastHiddenShadow,bool bConditionOnVisibility) const
```

AST · строки 295–354

```
301 Перебор — for (const TSoftObjectPtr<AActor>& Actor : Actors)
303   Если (!Actor.IsValid())
305     Переходит к следующей итерации — continue;
308   Перебор — for (UActorComponent* Component : Actor->GetComponents())
310     Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
312     Если (!PrimitiveComponent)
314       Переходит к следующей итерации — continue;
317     Объявляет — bool bUpdatedComponent = false;
318     Объявляет — bool bEffectiveIndirectLighting = bInAffectIndirectLightingWhileHidden;
319     Объявляет — bool bEffectiveCastHiddenShadow = bInCastHiddenShadow;
322     Если (bConditionOnVisibility)
324       Объявляет — const bool bShouldRender = PrimitiveComponent->ShouldRender();
326       Обновляет bEffectiveIndirectLighting операцией &= с bShouldRender
327       Обновляет bEffectiveCastHiddenShadow операцией &= с bShouldRender
330     Если (PrimitiveComponent->bHiddenInSceneCapture != bInHiddenInSceneCapture)
332       Вызывает PrimitiveComponent->SetHiddenInSceneCapture(bInHiddenInSceneCapture)
333       Записывает в bUpdatedComponent значение true
336     Если (PrimitiveComponent->bAffectIndirectLightingWhileHidden != bEffectiveIndirectLighting)
338       Вызывает PrimitiveComponent->SetAffectIndirectLightingWhileHidden(bEffectiveIndirectLighting)
339       Записывает в bUpdatedComponent значение true
342     Если (PrimitiveComponent->bCastHiddenShadow != bEffectiveCastHiddenShadow)
344       Вызывает PrimitiveComponent->SetCastHiddenShadow(bEffectiveCastHiddenShadow)
345       Записывает в bUpdatedComponent значение true
348     Если (bUpdatedComponent)
350       Вызывает PrimitiveComponent->Modify()
```

<a id="sym-126037"></a>

## UCompositeLayerShadowReflection::SetHiddenPrimitiveState

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 356 · function

```
void UCompositeLayerShadowReflection::SetHiddenPrimitiveState(bool bInHiddenInSceneCapture) const
```

AST · строки 356–395

```
359 Объявляет — const TCHAR* MegaLightsSceenTracesName = TEXT("r.MegaLights.ScreenTraces");
360 Объявляет — const TCHAR* LumenShortRangeAOHWRTName = TEXT("r.Lumen.ScreenProbeGather.ShortRangeAO.HardwareRayTracing");
362 Объявляет — static TSet<const UCompositeLayerShadowReflection*> ActiveHiddenStateLayers;
364 Если (bInHiddenInSceneCapture)
366   Объявляет — constexpr bool bSceneCaptureHidden = true;
367   Объявляет — constexpr bool bConditionOnVisibility = true;
369   Вызывает UpdatePrimitiveVisibilityState(bSceneCaptureHidden, bSceneCaptureHidden, bSceneCaptureHidden, bConditionOnVisibility)
371   Если (ActiveHiddenStateLayers.IsEmpty())
373     Вызывает FCompositeCVarOverrideManager::Get().Override(MegaLightsSceenTracesName, 0)
374     Вызывает FCompositeCVarOverrideManager::Get().Override(LumenShortRangeAOHWRTName, 1)
377   Вызывает ActiveHiddenStateLayers.Add(this)
379 Иначе
382   Объявляет — UPrimitiveComponent* CDO = UPrimitiveComponent::StaticClass()->GetDefaultObject<UPrimitiveComponent>();
383   Объявляет — constexpr bool bConditionOnVisibility = false;
385   Вызывает UpdatePrimitiveVisibilityState(CDO->bHiddenInSceneCapture, CDO->bAffectIndirectLightingWhileHidden, CDO->bCastHiddenShadow, bConditionOnVisibility)
387   Объявляет — const int32 NumRemoved = ActiveHiddenStateLayers.Remove(this);
389   Если (NumRemoved > 0 && ActiveHiddenStateLayers.IsEmpty())
391     Вызывает FCompositeCVarOverrideManager::Get().Restore(MegaLightsSceenTracesName)
392     Вызывает FCompositeCVarOverrideManager::Get().Restore(LumenShortRangeAOHWRTName)
```

<a id="sym-126038"></a>

## UCompositeLayerShadowReflection::FindOrCreateSceneCapturePair

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerShadowReflection.cpp, строка 397 · function

```
TStaticArray<TWeakObjectPtr<UCompositeShadowReflectionCatcherComponent>,2> UCompositeLayerShadowReflection::FindOrCreateSceneCapturePair(ACompositeActor & InOuter) const
```

AST · строки 397–403

```
399 Возвращает { InOuter.FindOrCreateSceneCapture<UCompositeShadowReflectionCatcherComponent>(this, 0, FName("ShadowReflectionCatcher_CG")), InOuter.FindOrCreateSceneCapture<UCompositeShadowReflectionCatcherComponent>(this, 1, FName("ShadowReflectionCatcher_NoCG")) }
```

<a id="sym-126039"></a>

## FCompositeSingleLightShadowShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 20 · prototype

```
FCompositeSingleLightShadowShader::DECLARE_GLOBAL_SHADER(FCompositeSingleLightShadowShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126040"></a>

## FCompositeSingleLightShadowShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 21 · prototype

```
FCompositeSingleLightShadowShader::SHADER_USE_PARAMETER_STRUCT(FCompositeSingleLightShadowShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126041"></a>

## UE::CompositeCore::FCompositeSingleLightShadowProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 52 · prototype

```
UE::CompositeCore::FCompositeSingleLightShadowProxy::IMPLEMENT_COMPOSITE_PASS(FCompositeSingleLightShadowProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126042"></a>

## UE::CompositeCore::FCompositeSingleLightShadowProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 56 · function

```
FPassTexture UE::CompositeCore::FCompositeSingleLightShadowProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 56–118

```
58 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeSingleLightShadow, "Composite.SingleLayerShadow")
60 Вызывает check(ValidateInputs(Inputs))
62 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
63 Объявляет — const FScreenPassTexture& SceneDepth = Inputs[0].Texture;
64 Объявляет — const FScreenPassTexture& ShadowMap = Inputs[1].Texture;
65 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
67 Если (!Output.IsValid())
70   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, SceneDepth.Texture->Desc, TEXT("CompositeSingleLayerShadow"))
74 Объявляет — const FIntPoint Resolution = FIntPoint(SceneDepth.ViewRect.Size().X, SceneDepth.ViewRect.Size().Y);
75 Объявляет — FVector4f SceneDepthPositionScaleBias = FSceneView::GetScreenPositionScaleBias(Resolution, FIntRect(FIntPoint::ZeroValue, Resolution));
78 Объявляет — FMatrix44f SceneDepthScreenToWorld = FMatrix44f( InView.ViewMatrices.GetScreenToClipMatrix() * InView.ViewMatrices.GetViewToClipNoAA().Inverse() * InView.ViewMatrices.GetViewToWorld() );
85 Объявляет — const FIntVector ShadowMapSize = ShadowMap.Texture->Desc.GetSize();
87 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
88 Объявляет — FScreenPassTextureViewport Viewport = FScreenPassTextureViewport(Output);
90 Объявляет — FCompositeSingleLightShadowShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositeSingleLightShadowShader::FParameters>();
91 Записывает в Parameters->SceneDepthTex значение SceneDepth.Texture
92 Записывает в Parameters->SceneDepthSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
93 Записывает в Parameters->ShadowDepthTexture значение ShadowMap.Texture
94 Записывает в Parameters->ShadowDepthTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
95 Записывает в Parameters->SceneDepthPositionScaleBias значение SceneDepthPositionScaleBias
96 Записывает в Parameters->SceneDepthScreenToWorld значение SceneDepthScreenToWorld
97 Записывает в Parameters->ShadowInvDeviceZToWorldZ значение ShadowInvDeviceZToWorldZ
98 Записывает в Parameters->ShadowMatrix значение ShadowMatrix
99 Записывает в Parameters->ShadowBufferSize значение FVector4f((float)ShadowMapSize.X, (float)ShadowMapSize.Y, FMath::SafeDivide(1.0f, (float)ShadowMapSize.X), FMath::SafeDivide(1.0f, (float)ShadowMapSize.Y))
100 Записывает в Parameters->ShadowStrengthBias значение ShadowStrengthBias
101 Записывает в Parameters->LightWorldDirection значение LightWorldDirection
103 Записывает в Parameters->bIsPerspectiveProjection значение InView.IsPerspectiveProjection()
104 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
106 Объявляет — TShaderMapRef<FCompositeSingleLightShadowShader> PixelShader(GlobalShaderMap);
107 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("Composite.SingleLayerShadow (%dx%d)", Viewport.Extent.X, Viewport.Extent.Y), InView, Viewport, Viewport, PixelShader, Parameters )
117 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126043"></a>

## UCompositeLayerSingleLightShadow::UCompositeLayerSingleLightShadow

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 128 · function

```
UCompositeLayerSingleLightShadow::UCompositeLayerSingleLightShadow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 128–143

```
129 Инициализирует — : Super(ObjectInitializer) , bAutomaticBounds{ true } , OrthographicWidth{ DEFAULT_ORTHOWIDTH } , ShadowMapResolution{ 2048 } , ShadowStrength{ 0.5f } , RenderTargetResolution{ FCompositeRenderTargetPool::DefaultSize }
136 Записывает в Operation значение ECompositeCoreMergeOp::Multiply
138 Если (!HasAnyFlags(RF_ClassDefaultObject))
140   Объявляет — constexpr bool bEnabled = true;
141   Вызывает RegisterEndOfFrameUpdate(bEnabled)
```

<a id="sym-126044"></a>

## UCompositeLayerSingleLightShadow::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 145 · function

```
void UCompositeLayerSingleLightShadow::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 145–152

```
148 Если (LastOwner != nullptr)
150   Вызывает LastOwner->DestroySceneCaptures(this)
```

<a id="sym-126045"></a>

## UCompositeLayerSingleLightShadow::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 154 · function

```
void UCompositeLayerSingleLightShadow::BeginDestroy()
```

AST · строки 154–159

```
156 Вызывает Super::BeginDestroy()
158 Вызывает OnRemoved(GetTypedOuter<ACompositeActor>())
```

<a id="sym-126046"></a>

## UCompositeLayerSingleLightShadow::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 161 · function

```
void UCompositeLayerSingleLightShadow::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

AST · строки 161–165

```
163 Записывает в RenderTargetResolution.X значение FMath::Max(InRenderTargetResolution.X, 1)
164 Записывает в RenderTargetResolution.Y значение FMath::Max(InRenderTargetResolution.Y, 1)
```

<a id="sym-126047"></a>

## UCompositeLayerSingleLightShadow::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 168 · function

```
void UCompositeLayerSingleLightShadow::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 168–183

```
170 Вызывает Super::PreEditChange(PropertyAboutToChange)
172 Если (!PropertyAboutToChange)
174   Завершает вызов без значения
177 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
179 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ShadowCastingActors))
181   Вызывает SpawnableBindings.CachePreEditState(ShadowCastingActors)
```

<a id="sym-126048"></a>

## UCompositeLayerSingleLightShadow::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 185 · function

```
void UCompositeLayerSingleLightShadow::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 185–200

```
187 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
189 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
191 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ShadowCastingActors))
193   Вызывает SetShadowCastingActorsInternal(MoveTemp(ShadowCastingActors))
194   Вызывает SpawnableBindings.SyncOnPropertyChange(ShadowCastingActors, GetWorld())
196 Иначе
196   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution))
198     Вызывает SetRenderTargetResolution(RenderTargetResolution)
```

<a id="sym-126049"></a>

## UCompositeLayerSingleLightShadow::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 202 · function

```
void UCompositeLayerSingleLightShadow::PostEditUndo()
```

AST · строки 202–212

```
204 Вызывает Super::PostEditUndo()
211 Вызывает SetShadowCastingActorsInternal(MoveTemp(ShadowCastingActors))
```

<a id="sym-126050"></a>

## UCompositeLayerSingleLightShadow::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 214 · function

```
void UCompositeLayerSingleLightShadow::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 214–230

```
216 Вызывает Super::PostTransacted(TransactionEvent)
218 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution)))
225   Если (UCompositeSceneCapture2DComponent* Capture = CachedSceneDepthCapture.Get())
227     Вызывает FCompositeRenderTargetPool::Get().ReleaseAssigneeTargets(Capture)
```

<a id="sym-126051"></a>

## UCompositeLayerSingleLightShadow::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 233 · function

```
void UCompositeLayerSingleLightShadow::OnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 233–251

```
235 Вызывает SpawnableBindings.TickResolveStale(ShadowCastingActors, InWorld, GetUniqueID())
242 Если (CachedShadowMapCapture.IsValid())
244   Вызывает UpdateSceneCaptureComponents(*CachedShadowMapCapture, ShadowCastingActors)
247 Если (CachedSceneDepthCapture.IsValid())
249   Вызывает UpdateSceneCaptureComponents(*CachedSceneDepthCapture, ShadowCastingActors)
```

<a id="sym-126052"></a>

## UCompositeLayerSingleLightShadow::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 253 · function

```
bool UCompositeLayerSingleLightShadow::GetIsActive() const
```

AST · строки 253–260

```
255 Возвращает Super::GetIsActive() && IsValid(GetTypedOuter<ACompositeActor>()) && IsValid(Light) && ShadowStrength > 0.0f && !ShadowCastingActors.IsEmpty()
```

<a id="sym-126053"></a>

## UCompositeLayerSingleLightShadow::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 262 · function

```
FCompositeCorePassProxy * UCompositeLayerSingleLightShadow::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 262–375

```
264 Объявляет — using namespace UE::CompositeCore;
266 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
267 Если (!IsValid(CompositeActor))
269   Возвращает nullptr
272 Если (!CachedShadowMapCapture.IsValid())
274   Записывает в CachedShadowMapCapture значение FindOrCreateShadowMapCapture(*CompositeActor)
277 Если (!CachedSceneDepthCapture.IsValid())
279   Записывает в CachedSceneDepthCapture значение FindOrCreateSceneDepthCapture(*CompositeActor)
283 Если (!CachedShadowMapCapture.IsValid() || !CachedSceneDepthCapture.IsValid())
285   Возвращает nullptr
290 Если (bAutomaticBounds)
292   Объявляет — FBox ShadowCastingBoundingBox = FBox(EForceInit::ForceInitToZero);
294   Перебор — for (const TSoftObjectPtr<AActor>& ShadowCastingActor : ShadowCastingActors)
296     Объявляет — const AActor* Actor = ShadowCastingActor.Get();
297     Если (IsValid(Actor))
299       Обновляет ShadowCastingBoundingBox операцией += с Actor->GetComponentsBoundingBox()
304   Объявляет — const FQuat LightRotation = Light->GetTransform().GetRotation();
305   Объявляет — const FVector LightDirection = LightRotation.RotateVector(FVector(1, 0, 0)).GetSafeNormal();
306   Объявляет — const FVector Up = FVector::UpVector;
307   Объявляет — const FVector Location = ShadowCastingBoundingBox.GetCenter() - 2.0 * LightDirection * ShadowCastingBoundingBox.GetSize().GetMax();
309   Объявляет — const float CosTheta = FMath::Abs(FVector::DotProduct(LightDirection, FVector::UpVector));
311   Вызывает CachedShadowMapCapture->SetWorldTransform(FTransform(LightRotation, Location))
313   Если (CosTheta < UE_KINDA_SMALL_NUMBER)
315     Записывает в CachedShadowMapCapture->OrthoWidth значение FMath::Max(DEFAULT_ORTHOWIDTH, ShadowCastingBoundingBox.GetSize().GetMax() * 10.0f)
317   Иначе
319     Объявляет — const float Theta = FMath::Acos(FMath::Clamp(CosTheta, -1.0f, 1.0f));
320     Объявляет — const float BoxHeight = ShadowCastingBoundingBox.GetSize().Z;
321     Объявляет — const float ShadowLength = BoxHeight * FMath::Tan(Theta);
322     Объявляет — constexpr float ShadowLengthMargin = 2.0f;
323     Объявляет — constexpr float MinOrthoWidth = 1.f;
325     Записывает в CachedShadowMapCapture->OrthoWidth значение FMath::Max(MinOrthoWidth, ShadowLengthMargin * ShadowLength)
328 Иначе
330   Записывает в CachedShadowMapCapture->OrthoWidth значение OrthographicWidth
331   Вызывает CachedShadowMapCapture->SetWorldTransform(Light->GetTransform())
335 Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(CachedShadowMapCapture.Get(), CachedShadowMapCapture->TextureTarget, FIntPoint(ShadowMapResolution, ShadowMapResolution), RTF_R32f)
336 Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(CachedSceneDepthCapture.Get(), CachedSceneDepthCapture->TextureTarget, RenderTargetResolution, RTF_R32f)
340 Объявляет — FCompositeCorePassProxy* InputProxy;
344 Объявляет — const ResourceId SceneDepthId = InContext.FindOrCreateExternalTexture(CachedSceneDepthCapture->TextureTarget, { .DebugName = TEXT("CompositSceneDepthTex") });
347 Объявляет — const ResourceId ShadowMapId = InContext.FindOrCreateExternalTexture(CachedShadowMapCapture->TextureTarget, { .DebugName = TEXT("CompositeShadowMapTex") });
350 Объявляет — FPassInputDeclArray PassInputs;
351 Вызывает PassInputs.SetNum(2)
352 Вызывает PassInputs[0].Set<FPassExternalResourceDesc>({ SceneDepthId })
353 Вызывает PassInputs[1].Set<FPassExternalResourceDesc>({ ShadowMapId })
355 Объявляет — FCompositeSingleLightShadowProxy* ShadowProxy = InFrameAllocator.Create<FCompositeSingleLightShadowProxy>(PassInputs);
356 Записывает в ShadowProxy->ShadowStrengthBias значение FVector4f(ShadowStrength, 0.0f, 0.0f, 0.0f)
357 Вызывает GetShadowMatrices(*CachedShadowMapCapture, ShadowProxy->ShadowMatrix, ShadowProxy->ShadowInvDeviceZToWorldZ)
358 Записывает в ShadowProxy->LightWorldDirection значение FVector3f(CachedShadowMapCapture->GetComponentTransform().TransformVector(FVector(1, 0, 0)))
361 Записывает в InputProxy значение ShadowProxy
364 Объявляет — FPassInputDecl PassInput;
365 Вызывает PassInput.Set<const FCompositeCorePassProxy*>(InputProxy)
367 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
369 Объявляет — FPassInputDeclArray Inputs;
370 Вызывает Inputs.SetNum(FixedNumLayerInputs)
371 Записывает в Inputs[0] значение PassInput
372 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
374 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("SingleLightShadowCatcher"))
```

<a id="sym-126054"></a>

## UCompositeLayerSingleLightShadow::GetShadowCastingActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 377 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositeLayerSingleLightShadow::GetShadowCastingActors() const
```

AST · строки 377–380

```
379 Возвращает ShadowCastingActors
```

<a id="sym-126055"></a>

## UCompositeLayerSingleLightShadow::SetShadowCastingActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 382 · function

```
void UCompositeLayerSingleLightShadow::SetShadowCastingActors(TArray<TSoftObjectPtr<AActor>> InShadowCaster)
```

AST · строки 382–387

```
384 Вызывает SpawnableBindings.CachePreEditState(ShadowCastingActors)
385 Вызывает SetShadowCastingActorsInternal(MoveTemp(InShadowCaster))
386 Вызывает SpawnableBindings.SyncOnPropertyChange(ShadowCastingActors, GetWorld())
```

<a id="sym-126056"></a>

## UCompositeLayerSingleLightShadow::SetShadowCastingActorsInternal

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 389 · function

```
void UCompositeLayerSingleLightShadow::SetShadowCastingActorsInternal(TArray<TSoftObjectPtr<AActor>> InShadowCasters)
```

AST · строки 389–421

```
391 Записывает в ShadowCastingActors значение MoveTemp(InShadowCasters)
393 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
394 Если (!IsValid(CompositeActor))
396   Завершает вызов без значения
399 Если (!CachedShadowMapCapture.IsValid())
401   Записывает в CachedShadowMapCapture значение FindOrCreateShadowMapCapture(*CompositeActor)
404 Если (!CachedSceneDepthCapture.IsValid())
406   Записывает в CachedSceneDepthCapture значение FindOrCreateSceneDepthCapture(*CompositeActor)
409 Если (CachedShadowMapCapture.IsValid())
411   Вызывает UpdateSceneCaptureComponents(*CachedShadowMapCapture, ShadowCastingActors)
414 Если (CachedSceneDepthCapture.IsValid())
417   Вызывает CachedSceneDepthCapture->HiddenActors.Empty()
419   Вызывает UpdateSceneCaptureComponents(*CachedSceneDepthCapture, ShadowCastingActors)
```

<a id="sym-126057"></a>

## UCompositeLayerSingleLightShadow::FindOrCreateSceneDepthCapture

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 423 · function

```
UCompositeSceneCapture2DComponent * UCompositeLayerSingleLightShadow::FindOrCreateSceneDepthCapture(ACompositeActor & InOuter) const
```

AST · строки 423–436

```
425 Объявляет — UCompositeSceneCapture2DComponent* SceneDepthCapture = InOuter.FindOrCreateSceneCapture<UCompositeSceneCapture2DComponent>(this, 1, FName("SceneDepthCapture"));
427 Если (ensure(IsValid(SceneDepthCapture)))
429   Записывает в SceneDepthCapture->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_RenderScenePrimitives
430   Записывает в SceneDepthCapture->CaptureSource значение SCS_SceneDepth
431   Записывает в SceneDepthCapture->bRenderInMainRenderer значение true
432   Записывает в SceneDepthCapture->bIgnoreScreenPercentage значение true
435 Возвращает SceneDepthCapture
```

<a id="sym-126058"></a>

## UCompositeLayerSingleLightShadow::FindOrCreateShadowMapCapture

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 438 · function

```
UCompositeSceneCapture2DComponent * UCompositeLayerSingleLightShadow::FindOrCreateShadowMapCapture(ACompositeActor & InOuter) const
```

AST · строки 438–456

```
440 Объявляет — UCompositeSceneCapture2DComponent* ShadowMapCapture = InOuter.FindOrCreateSceneCapture<UCompositeSceneCapture2DComponent>(this, 0, FName("ShadowMapCapture"));
442 Если (ensure(IsValid(ShadowMapCapture)))
444   Записывает в ShadowMapCapture->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
445   Записывает в ShadowMapCapture->CaptureSource значение SCS_SceneDepth
446   Записывает в ShadowMapCapture->bRenderInMainRenderer значение true
447   Записывает в ShadowMapCapture->bMainViewFamily значение false
448   Записывает в ShadowMapCapture->bMainViewResolution значение false
449   Записывает в ShadowMapCapture->bMainViewCamera значение false
450   Записывает в ShadowMapCapture->bInheritMainViewCameraPostProcessSettings значение false
451   Записывает в ShadowMapCapture->bUseRayTracingIfEnabled значение false
452   Записывает в ShadowMapCapture->ProjectionType значение ECameraProjectionMode::Orthographic
455 Возвращает ShadowMapCapture
```

<a id="sym-126059"></a>

## UCompositeLayerSingleLightShadow::GetShadowMatrices

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSingleLightShadow.cpp, строка 458 · function

```
void UCompositeLayerSingleLightShadow::GetShadowMatrices(UCompositeSceneCapture2DComponent & ShadowMapCapture,FMatrix44f & OutShadowMatrix,FVector4f & OutShadowInvDeviceZToWorldZ) const
```

AST · строки 458–499

```
460 Объявляет — FMinimalViewInfo ViewInfo;
461 Вызывает ShadowMapCapture.GetCameraView(GetWorld()->DeltaTimeSeconds, ViewInfo)
464 Записывает в ViewInfo.OrthoNearClipPlane значение 0
465 Записывает в ViewInfo.OrthoFarClipPlane значение UE_FLOAT_HUGE_DISTANCE / 4.0f
467 Объявляет — FMatrix ViewRotationMatrix = FInverseRotationMatrix(ViewInfo.Rotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
473 Объявляет — FVector LocalViewOrigin = ViewInfo.Location;
474 Если (!ViewRotationMatrix.GetOrigin().IsNearlyZero(0.0f))
476   Обновляет LocalViewOrigin операцией += с ViewRotationMatrix.InverseTransformPosition(FVector::ZeroVector)
477   Записывает в ViewRotationMatrix значение ViewRotationMatrix.RemoveTranslation()
479 Объявляет — const FMatrix ShadowViewMatrix = FTranslationMatrix(-LocalViewOrigin) * ViewRotationMatrix;
480 Объявляет — const FMatrix ShadowProjectionMatrix = AdjustProjectionMatrixForRHI(ViewInfo.CalculateProjectionMatrix());
483 Объявляет — float MaxSubjectDepth = 1.0f;
484 Объявляет — float InvMaxSubjectDepth = 1.0f / MaxSubjectDepth;
485 Объявляет — const float ShadowResolutionFractionX = 0.5f;
486 Объявляет — const float ShadowResolutionFractionY = 0.5f;
489 Объявляет — const FMatrix WorldToShadowMatrix = ShadowViewMatrix * ShadowProjectionMatrix * FMatrix( FPlane(ShadowResolutionFractionX, 0, 0, 0), FPlane(0, -ShadowResolutionFractionY, 0, 0), FPlane(0, 0, InvMaxSubjectDepth, 0), FPlane(ShadowResolutionFractionX, ShadowResolutionFractionY, 0, 1) );
497 Записывает в OutShadowMatrix значение FMatrix44f(WorldToShadowMatrix)
498 Записывает в OutShadowInvDeviceZToWorldZ значение CreateInvDeviceZToWorldZTransform(ShadowProjectionMatrix)
```

<a id="sym-126060"></a>

## FCompositeTraversalContext::FindOrCreateExternalTexture

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 7 · function

```
UE::CompositeCore::ResourceId FCompositeTraversalContext::FindOrCreateExternalTexture(TWeakObjectPtr<UTexture> InTexture,UE::CompositeCore::FResourceMetadata InMetadata)
```

AST · строки 7–23

```
9 Объявляет — int32 TextureIndex = ExternalTextures.IndexOfByPredicate([&InTexture, &InMetadata](const UE::CompositeCore::FExternalTexture& InExternalTexture) { return (InExternalTexture.Texture.Get() == InTexture.Get()) && (InExternalTexture.Metadata == InMetadata); } );
15 Если (TextureIndex == INDEX_NONE)
17   Вызывает ExternalTextures.Add(UE::CompositeCore::FExternalTexture{ MoveTemp(InTexture), MoveTemp(InMetadata) })
19   Записывает в TextureIndex значение ExternalTextures.Num() - 1
22 Возвращает UE::CompositeCore::MakeExternalResourceId(TextureIndex)
```

<a id="sym-126061"></a>

## FCompositeTraversalContext::FindOrCreateExternalTexture::__anon5e261ed30102

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 10 · function

```
FCompositeTraversalContext::FindOrCreateExternalTexture::__anon5e261ed30102(const UE::CompositeCore::FExternalTexture& InExternalTexture)
```

Лямбда AST · строки 10–12

```
9 Захват лямбды — [&InTexture, &InMetadata]
11 Возвращает (InExternalTexture.Texture.Get() == InTexture.Get()) && (InExternalTexture.Metadata == InMetadata)
```

<a id="sym-126062"></a>

## FCompositeTraversalContext::GetExternalTextures

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 25 · function

```
const TArray<UE::CompositeCore::FExternalTexture> & FCompositeTraversalContext::GetExternalTextures() const
```

Границы Ctags · строки 25–28

```
27 Возвращает ExternalTextures
```

<a id="sym-126063"></a>

## UCompositePassBase::UCompositePassBase

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 30 · function

```
UCompositePassBase::UCompositePassBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–42

```
31 Инициализирует — : Super(ObjectInitializer)
34 Если (!HasAnyFlags(RF_ClassDefaultObject))
36   Вызывает SetFlags(RF_Transactional)
39 Ветка препроцессора — #if WITH_EDITOR
40   Записывает в DisplayName значение GetClass()->GetDisplayNameText().ToString()
```

<a id="sym-126064"></a>

## UCompositePassBase::~UCompositePassBase

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 44 · prototype

```
UCompositePassBase::~UCompositePassBase()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126065"></a>

## UCompositePassBase::GetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 46 · function

```
bool UCompositePassBase::GetIsEnabled() const
```

AST · строки 46–49

```
48 Возвращает bIsEnabled
```

<a id="sym-126066"></a>

## UCompositePassBase::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 51 · function

```
void UCompositePassBase::SetIsEnabled(bool bInEnabled)
```

Выполняет присваивание bIsEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в bIsEnabled значение bInEnabled
```

<a id="sym-126067"></a>

## UCompositePassBase::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBase.cpp, строка 57 · function

```
bool UCompositePassBase::CanEditChange(const FProperty * InProperty) const
```

Возвращает результат Super::CanEditChange с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-126068"></a>

## FCompositePassBlurShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 15 · prototype

```
FCompositePassBlurShader::DECLARE_GLOBAL_SHADER(FCompositePassBlurShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126069"></a>

## FCompositePassBlurShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 16 · prototype

```
FCompositePassBlurShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassBlurShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126070"></a>

## UE::Composite::Private::FCompositePassBlurProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 37 · function

```
FPassTexture UE::Composite::Private::FCompositePassBlurProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 37–103

```
39 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeBlur, "Composite.Blur")
41 Вызывает check(ValidateInputs(Inputs))
43 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
44 Объявляет — const FScreenPassTexture& InputTexture = Inputs[0].Texture;
45 Объявляет — FScreenPassRenderTarget IntermediateOutput = CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, InputTexture.Texture->Desc, TEXT("CompositePassBlurIntermediate"));
46 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
48 Если (!Output.IsValid())
50   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, InputTexture.Texture->Desc, TEXT("CompositePassBlurOutput"))
53 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
55 Объявляет — FCompositePassBlurShader::FPermutationDomain PermutationVector;
56 Вызывает PermutationVector.Set<FCompositePassBlurShader::FAlphaOnlyDim>(bAlphaOnly)
59 Объявляет — FCompositePassBlurShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassBlurShader::FParameters>();
60 Записывает в Parameters->Input значение GetScreenPassTextureInput(InputTexture, TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI())
61 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(IntermediateOutput), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(InputTexture), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
64 Записывает в Parameters->Dir значение FVector2f(0, 1)
65 Записывает в Parameters->Radius значение Radius.Y
66 Записывает в Parameters->bInvertedAlpha значение static_cast<uint32>(Metadata.bInvertedAlpha)
67 Записывает в Parameters->RenderTargets[0] значение IntermediateOutput.GetRenderTargetBinding()
69 Объявляет — TShaderMapRef<FCompositePassBlurShader> PixelShader(GlobalShaderMap, PermutationVector);
70 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Blur.Vertical (%dx%d)", IntermediateOutput.ViewRect.Width(), IntermediateOutput.ViewRect.Height()), PixelShader, Parameters, IntermediateOutput.ViewRect )
81 Объявляет — FCompositePassBlurShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassBlurShader::FParameters>();
82 Записывает в Parameters->Input значение GetScreenPassTextureInput(IntermediateOutput, TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI())
83 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(IntermediateOutput), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
86 Записывает в Parameters->Dir значение FVector2f(1, 0)
87 Записывает в Parameters->Radius значение Radius.X
88 Записывает в Parameters->bInvertedAlpha значение static_cast<uint32>(Metadata.bInvertedAlpha)
89 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
91 Объявляет — TShaderMapRef<FCompositePassBlurShader> PixelShader(GlobalShaderMap, PermutationVector);
92 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Blur.Horizontal (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
102 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126071"></a>

## UCompositePassBlur::UCompositePassBlur

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 106 · function

```
UCompositePassBlur::UCompositePassBlur(const FObjectInitializer & ObjectInitializer)
```

AST · строки 106–112

```
107 Инициализирует — : Super(ObjectInitializer) , Method(ECompositePassBlurMethod::Gaussian) , RadiusXY(1, 1) , bAlphaOnly(false)
111 Пустое тело функции.
```

<a id="sym-126072"></a>

## UCompositePassBlur::~UCompositePassBlur

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 114 · prototype

```
UCompositePassBlur::~UCompositePassBlur()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126073"></a>

## UCompositePassBlur::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 116 · function

```
void UCompositePassBlur::PostLoad()
```

AST с фрагментами · строки 116–129

```
118 Вызывает Super::PostLoad()
120 Ветка препроцессора — #if WITH_EDITORONLY_DATA
121   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Radius_DEPRECATED > 0)
124   Записывает в RadiusXY значение FIntPoint(Radius_DEPRECATED, Radius_DEPRECATED)
125   Записывает в Radius_DEPRECATED значение 0
127   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-126074"></a>

## UCompositePassBlur::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 131 · function

```
bool UCompositePassBlur::GetIsActive() const
```

AST · строки 131–134

```
133 Возвращает Super::GetIsActive() && (RadiusXY.X > 1 || RadiusXY.Y > 1)
```

<a id="sym-126075"></a>

## UCompositePassBlur::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassBlur.cpp, строка 136 · function

```
FCompositeCorePassProxy * UCompositePassBlur::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 136–145

```
138 Объявляет — using namespace UE::Composite::Private;
140 Объявляет — FCompositePassBlurProxy* Proxy = InFrameAllocator.Create<FCompositePassBlurProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
141 Записывает в Proxy->Radius значение RadiusXY
142 Записывает в Proxy->bAlphaOnly значение bAlphaOnly
144 Возвращает Proxy
```

<a id="sym-126076"></a>

## FCompositePassColorGradingShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 24 · prototype

```
FCompositePassColorGradingShader::DECLARE_GLOBAL_SHADER(FCompositePassColorGradingShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126077"></a>

## FCompositePassColorGradingShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 25 · prototype

```
FCompositePassColorGradingShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassColorGradingShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126078"></a>

## FCompositePassColorGradingShader::SHADER_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 28 · function

```
FParameters, FCompositePassColorGradingShader::SHADER_PARAMETER_STRUCT(FScreenPassTextureInput,Input)
```

Границы Ctags · строки 28–56

```
48 Объявляет — FColorGradingPerRangeParameters Output;
49 Записывает в Output.Saturation значение FVector4f(InParams.Saturation)
50 Записывает в Output.Contrast значение FVector4f(InParams.Contrast)
51 Записывает в Output.Gamma значение FVector4f(InParams.Gamma)
52 Записывает в Output.Gain значение FVector4f(InParams.Gain)
53 Записывает в Output.Offset значение FVector4f(InParams.Offset)
55 Возвращает Output
```

<a id="sym-126079"></a>

## UE::Composite::Private::FColorGradingCompositePassProxy::FColorGradingCompositePassProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 62 · function

```
UE::Composite::Private::FColorGradingCompositePassProxy::FColorGradingCompositePassProxy(CompositeCore::FPassInputDeclArray InPassDeclaredInputs)
```

AST · строки 62–65

```
63 Инициализирует — : FCompositeCorePassProxy(MoveTemp(InPassDeclaredInputs))
64 Пустое тело функции.
```

<a id="sym-126080"></a>

## UE::Composite::Private::FColorGradingCompositePassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 67 · function

```
CompositeCore::FPassTexture UE::Composite::Private::FColorGradingCompositePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const CompositeCore::FPassInputArray & Inputs,const CompositeCore::FPassContext & PassContext) const
```

AST · строки 67–116

```
69 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeColorGrading, "Composite.ColorGrading")
71 Вызывает check(ValidateInputs(Inputs))
73 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
74 Объявляет — const FScreenPassTexture& Input = Inputs[0].Texture;
75 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
78 Если (!Output.IsValid())
80   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("ColorGradingCompositePass"))
83 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
84 Объявляет — FCompositePassColorGradingShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassColorGradingShader::FParameters>();
85 Объявляет — FRHISamplerState* InputSampler = Metadata.GetSamplerState();
86 Записывает в Parameters->Input значение GetScreenPassTextureInput(Input, InputSampler)
87 Записывает в Parameters->WorkingColorSpace значение GDefaultWorkingColorSpaceUniformBuffer.GetUniformBufferRef()
88 Записывает в Parameters->Global значение FCompositePassColorGradingShader::ToParameters(ColorGradingSettings.Global)
89 Записывает в Parameters->Shadows значение FCompositePassColorGradingShader::ToParameters(ColorGradingSettings.Shadows)
90 Записывает в Parameters->Midtones значение FCompositePassColorGradingShader::ToParameters(ColorGradingSettings.Midtones)
91 Записывает в Parameters->Highlights значение FCompositePassColorGradingShader::ToParameters(ColorGradingSettings.Highlights)
92 Записывает в Parameters->bInputIsPremultiplied значение bInputIsPremultiplied
93 Записывает в Parameters->bInvertedAlpha значение static_cast<uint32>(Metadata.bInvertedAlpha)
94 Записывает в Parameters->ShadowsMax значение ColorGradingSettings.ShadowsMax
95 Записывает в Parameters->HighlightsMin значение ColorGradingSettings.HighlightsMin
96 Записывает в Parameters->HighlightsMax значение ColorGradingSettings.HighlightsMax
97 Записывает в Parameters->bIsTemperatureWhiteBalance значение (TemperatureSettings.TemperatureType == ETemperatureMethod::TEMP_WhiteBalance)
98 Записывает в Parameters->WhiteTemp значение TemperatureSettings.WhiteTemp
99 Записывает в Parameters->WhiteTint значение TemperatureSettings.WhiteTint
100 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Input), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
103 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
105 Объявляет — TShaderMapRef<FCompositePassColorGradingShader> PixelShader(GlobalShaderMap);
106 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.ColorGrading (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
115 Возвращает CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126081"></a>

## UCompositePassColorGrading::UCompositePassColorGrading

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 119 · function

```
UCompositePassColorGrading::UCompositePassColorGrading(const FObjectInitializer & ObjectInitializer)
```

AST · строки 119–125

```
120 Инициализирует — : Super(ObjectInitializer) , bInputIsPremultiplied{true} , TemperatureSettings{} , ColorGradingSettings{}
124 Пустое тело функции.
```

<a id="sym-126082"></a>

## UCompositePassColorGrading::~UCompositePassColorGrading

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 127 · prototype

```
UCompositePassColorGrading::~UCompositePassColorGrading()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126083"></a>

## UCompositePassColorGrading::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorGrading.cpp, строка 129 · function

```
FCompositeCorePassProxy * UCompositePassColorGrading::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 129–139

```
131 Объявляет — using namespace UE::Composite::Private;
133 Объявляет — FColorGradingCompositePassProxy* Proxy = InFrameAllocator.Create<FColorGradingCompositePassProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
134 Записывает в Proxy->TemperatureSettings значение TemperatureSettings
135 Записывает в Proxy->ColorGradingSettings значение ColorGradingSettings
136 Записывает в Proxy->bInputIsPremultiplied значение bInputIsPremultiplied
138 Возвращает Proxy
```

<a id="sym-126084"></a>

## FCompositePassDenoiseShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 24 · prototype

```
FCompositePassDenoiseShader::DECLARE_GLOBAL_SHADER(FCompositePassDenoiseShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126085"></a>

## FCompositePassDenoiseShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 25 · prototype

```
FCompositePassDenoiseShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassDenoiseShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126086"></a>

## FCompositePassDenoiseShader::SHADER_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 28 · function

```
FParameters, FCompositePassDenoiseShader::SHADER_PARAMETER_STRUCT(FScreenPassTextureInput,Input)
```

Границы Ctags · строки 28–37

```
34 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), ThreadGroupSize)
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-126087"></a>

## FCompositePassColorKeyerShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 44 · prototype

```
FCompositePassColorKeyerShader::DECLARE_GLOBAL_SHADER(FCompositePassColorKeyerShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126088"></a>

## FCompositePassColorKeyerShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 45 · prototype

```
FCompositePassColorKeyerShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassColorKeyerShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126089"></a>

## AddColorKeyerDenoisePass

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 73 · function

```
FScreenPassTexture AddColorKeyerDenoisePass(FRDGBuilder & GraphBuilder,const FScreenPassTexture & Input,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 73–99

```
75 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeDenoise, "Composite.Denoise")
77 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
78 Объявляет — const FIntPoint TextureSize = Input.ViewRect.Size();
80 Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D(TextureSize, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_UAV | TexCreate_ShaderResource);
81 Объявляет — FScreenPassRenderTarget Output = FScreenPassRenderTarget(GraphBuilder.CreateTexture(OutputDesc, TEXT("CompositeTextureDenoised")), FIntRect(FIntPoint::ZeroValue, TextureSize), ERenderTargetLoadAction::ENoAction);
83 Объявляет — FCompositePassDenoiseShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositePassDenoiseShader::FParameters>();
85 Записывает в PassParameters->Input значение GetScreenPassTextureInput(Input, TStaticSamplerState<SF_Point>::GetRHI())
86 Записывает в PassParameters->RWOutputTexture значение GraphBuilder.CreateUAV(Output.Texture)
88 Объявляет — TShaderMapRef<FCompositePassDenoiseShader> ComputeShader(GlobalShaderMap);
89 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Composite.Denoise (%dx%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, FCompositePassDenoiseShader::ThreadGroupSize) )
98 Возвращает Output
```

<a id="sym-126090"></a>

## UE::Composite::Private::FCompositePassColorKeyerProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 105 · function

```
FPassTexture UE::Composite::Private::FCompositePassColorKeyerProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 105–191

```
107 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeColorKeyer, "Composite.ColorKeyer")
109 Вызывает check(ValidateInputs(Inputs))
111 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
112 Объявляет — FScreenPassTexture Input = Inputs[0].Texture;
113 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
115 Если (DenoiseMethod != ECompositeDenoiseMethod::None)
117   Записывает в Input значение AddColorKeyerDenoisePass(GraphBuilder, Input, InView.GetFeatureLevel())
121 Если (!Output.IsValid())
123   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("ColorKeyerCompositePass"))
126 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
127 Объявляет — const FIntPoint OutputSize = Output.ViewRect.Size();
129 Объявляет — FRHISamplerState* InputSampler = Metadata.GetSamplerState();
131 Объявляет — FCompositePassColorKeyerShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositePassColorKeyerShader::FParameters>();
132 Записывает в PassParameters->Input значение GetScreenPassTextureInput(Input, InputSampler)
133 Записывает в PassParameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(Output))
134 Записывает в PassParameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Input), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
137 Записывает в PassParameters->KeyColor значение FVector3f(KeyColor)
138 Записывает в PassParameters->Params0 значение Params0
139 Записывает в PassParameters->Params1 значение Params1
140 Записывает в PassParameters->KeyerMode значение static_cast<uint32>(KeyerMode)
141 Записывает в PassParameters->bDisplaySpaceLuminance значение static_cast<uint32>(bDisplaySpaceLuminance)
142 Записывает в PassParameters->ScreenType значение static_cast<uint32>(ScreenType)
143 Записывает в PassParameters->Visualization значение static_cast<uint32>(Visualization)
144 Записывает в PassParameters->bPreserveVignetteAfterKey значение static_cast<uint32>(bPreserveVignetteAfterKey)
145 Записывает в PassParameters->bInvertAlpha значение static_cast<uint32>(bInvertAlpha)
146 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
148 Объявляет — FRDGTextureRef CleanPlateResource = nullptr;
149 Записывает в PassParameters->CleanPlate.Texture значение GSystemTextures.GetBlackDummy(GraphBuilder)
151 Записывает в PassParameters->CleanPlate.Sampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
153 Объявляет — TStrongObjectPtr<UTexture> CleanPlateTexturePtr = CleanPlateWeakPtr.Pin();
154 Если (CleanPlateTexturePtr.IsValid())
156   Объявляет — const FTextureResource* TextureResource = CleanPlateTexturePtr->GetResource();
157   Если (TextureResource != nullptr)
159     Объявляет — FRHITexture* TextureRHI = TextureResource->GetTexture2DRHI();
160     Если (TextureRHI != nullptr)
162       Записывает в CleanPlateResource значение GraphBuilder.RegisterExternalTexture(CreateRenderTarget(TextureRHI, TEXT("CompositeCleanPlateTexture")))
163       Вызывает GraphBuilder.UseInternalAccessMode(CleanPlateResource)
165       Записывает в PassParameters->CleanPlate.Texture значение CleanPlateResource
170 Объявляет — FCompositePassColorKeyerShader::FPermutationDomain PermutationVector;
171 Вызывает PermutationVector.Set<FCompositePassColorKeyerShader::FUseCleanPlate>(CleanPlateResource != nullptr)
172 Вызывает PermutationVector.Set<FCompositePassColorKeyerShader::FDespillOnly>(bDespillOnly)
173 Вызывает PermutationVector.Set<FCompositePassColorKeyerShader::FUseChromaShift>(!FMath::IsNearlyZero(Params1.W))
175 Объявляет — TShaderMapRef<FCompositePassColorKeyerShader> PixelShader(GlobalShaderMap, PermutationVector);
176 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.ColorKeyer (%dx%d)", OutputSize.X, OutputSize.Y), PixelShader, PassParameters, Output.ViewRect )
185 Если (CleanPlateResource != nullptr)
187   Вызывает GraphBuilder.UseExternalAccessMode(CleanPlateResource, ERHIAccess::SRVMask)
190 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126091"></a>

## UCompositePassColorKeyer::UCompositePassColorKeyer

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 194 · function

```
UCompositePassColorKeyer::UCompositePassColorKeyer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 194–212

```
195 Инициализирует — : Super(ObjectInitializer) , ScreenType(ECompositeColorKeyerScreenType::Green) , KeyColor(FLinearColor::Green) , CleanPlate(nullptr) , RedWeight(0.5f) , GreenWeight(0.5f) , BlueWeight(0.5f) , AlphaThreshold(0.0f, 1.0f) , DespillStrength(0.0f) , DevignetteStrength(0.0f) , bPreserveVignetteAfterKey(true) , DenoiseMethod(ECompositeDenoiseMethod::None) , ChromaShift(0.0f) , Visualization(ECompositeColorKeyerVisualization::Key) , bDespillOnly(false) , bInvertAlpha(false)
211 Пустое тело функции.
```

<a id="sym-126092"></a>

## UCompositePassColorKeyer::~UCompositePassColorKeyer

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 214 · prototype

```
UCompositePassColorKeyer::~UCompositePassColorKeyer()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126093"></a>

## UCompositePassColorKeyer::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 216 · function

```
FCompositeCorePassProxy * UCompositePassColorKeyer::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 216–237

```
218 Объявляет — using namespace UE::Composite::Private;
220 Объявляет — FCompositePassColorKeyerProxy* Proxy = InFrameAllocator.Create<FCompositePassColorKeyerProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
221 Записывает в Proxy->KeyColor значение KeyColor
222 Записывает в Proxy->Params0 значение FVector4f(RedWeight, GreenWeight, BlueWeight, DespillStrength)
223 Записывает в Proxy->Params1 значение FVector4f(AlphaThreshold.X, AlphaThreshold.Y, DevignetteStrength, ChromaShift)
224 Записывает в Proxy->ScreenType значение ScreenType
225 Записывает в Proxy->bPreserveVignetteAfterKey значение bPreserveVignetteAfterKey
226 Записывает в Proxy->DenoiseMethod значение DenoiseMethod
227 Записывает в Proxy->bDespillOnly значение bDespillOnly
228 Записывает в Proxy->bInvertAlpha значение bInvertAlpha
229 Записывает в Proxy->Visualization значение Visualization
231 Если (KeyerSource == ECompositeKeyerSource::CleanPlate)
233   Записывает в Proxy->CleanPlateWeakPtr значение CleanPlate
236 Возвращает Proxy
```

<a id="sym-126094"></a>

## UCompositePassColorKeyer::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 239 · function

```
void UCompositePassColorKeyer::PostLoad()
```

AST · строки 239–253

```
241 Вызывает Super::PostLoad()
243 Ветка препроцессора — #if WITH_EDITORONLY_DATA
245   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CompositePassKeyerSource)
247     Если (CleanPlate != nullptr)
249       Записывает в KeyerSource значение ECompositeKeyerSource::CleanPlate
```

<a id="sym-126095"></a>

## UCompositePassColorKeyer::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 256 · function

```
void UCompositePassColorKeyer::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 256–288

```
258 Вызывает Super::PreEditChange(PropertyThatWillChange)
260 Если (!PropertyThatWillChange)
262   Завершает вызов без значения
265 Объявляет — const FName PropertyName = PropertyThatWillChange->GetFName();
266 Объявляет — const bool bIsBooleanProperty = CastField<const FBoolProperty>(PropertyThatWillChange) != nullptr;
268 Если (PropertyName != GET_MEMBER_NAME_CHECKED(ThisClass, bIsEnabled) && PropertyName != GET_MEMBER_NAME_CHECKED(ThisClass, ScreenType) && PropertyName != GET_MEMBER_NAME_CHECKED(ThisClass, KeyColor) && PropertyName != GET_MEMBER_NAME_CHECKED(ThisClass, CleanPlate) && !bIsBooleanProperty )
285   Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
286   Записывает в bEditorThrottleDisabled значение true
```

<a id="sym-126096"></a>

## UCompositePassColorKeyer::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 290 · function

```
void UCompositePassColorKeyer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 290–319

```
292 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
294 Если (bEditorThrottleDisabled && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
296   Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
297   Записывает в bEditorThrottleDisabled значение false
300 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, ScreenType))
302   Выбор ветви — switch (ScreenType)
304     Ветка ECompositeColorKeyerScreenType::Red
305       Записывает в KeyColor значение FLinearColor::Red
306       Выходит из ближайшего цикла или switch — break;
307     Ветка ECompositeColorKeyerScreenType::Green
308       Записывает в KeyColor значение FLinearColor::Green
309       Выходит из ближайшего цикла или switch — break;
310     Ветка ECompositeColorKeyerScreenType::Blue
311       Записывает в KeyColor значение FLinearColor::Blue
312       Выходит из ближайшего цикла или switch — break;
314     Ветка default
315       Вызывает checkNoEntry()
316       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-126097"></a>

## UCompositePassLumaKeyer::UCompositePassLumaKeyer

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 322 · function

```
UCompositePassLumaKeyer::UCompositePassLumaKeyer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 322–330

```
323 Инициализирует — : Super(ObjectInitializer) , LumaRange(0.0f, 1.0f) , Visualization(ECompositeColorKeyerVisualization::Key) , bInvertAlpha(false) , bDisplaySpaceLuminance(true) , DenoiseMethod(ECompositeDenoiseMethod::None)
329 Пустое тело функции.
```

<a id="sym-126098"></a>

## UCompositePassLumaKeyer::~UCompositePassLumaKeyer

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 332 · prototype

```
UCompositePassLumaKeyer::~UCompositePassLumaKeyer()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126099"></a>

## UCompositePassLumaKeyer::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassColorKeyer.cpp, строка 334 · function

```
FCompositeCorePassProxy * UCompositePassLumaKeyer::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 334–348

```
336 Объявляет — using namespace UE::Composite::Private;
338 Объявляет — FCompositePassColorKeyerProxy* Proxy = InFrameAllocator.Create<FCompositePassColorKeyerProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
339 Записывает в Proxy->KeyerMode значение ECompositeColorKeyerMode::Luma
340 Записывает в Proxy->DenoiseMethod значение DenoiseMethod
341 Записывает в Proxy->bInvertAlpha значение bInvertAlpha
342 Записывает в Proxy->Visualization значение Visualization
344 Записывает в Proxy->Params1 значение FVector4f(LumaRange.X, LumaRange.Y, 0.0f, 0.0f)
345 Записывает в Proxy->bDisplaySpaceLuminance значение bDisplaySpaceLuminance
347 Возвращает Proxy
```

<a id="sym-126100"></a>

## FCompositePassDilationShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 15 · prototype

```
FCompositePassDilationShader::DECLARE_GLOBAL_SHADER(FCompositePassDilationShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126101"></a>

## FCompositePassDilationShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 16 · prototype

```
FCompositePassDilationShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassDilationShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126102"></a>

## FCompositePassDilationShader::SHADER_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 32 · function

```
FParameters, FCompositePassDilationShader::SHADER_PARAMETER_STRUCT(FScreenPassTextureInput,Input)
```

Границы Ctags · строки 32–47

```
44 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), ThreadGroupSize)
46 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-126103"></a>

## FCompositePassDilationShader::ShouldCompilePermutation

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 49 · function

```
bool FCompositePassDilationShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 49–60

```
54 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
55 Если (PermutationVector.Get<FDilationChannelsMode>() == 0 && !PermutationVector.Get<FDilationUseThreshold>())
57   Возвращает false
59 Возвращает FGlobalShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-126104"></a>

## UE::Composite::Private::FCompositePassDilationProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 70 · function

```
FPassTexture UE::Composite::Private::FCompositePassDilationProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 70–199

```
72 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeDilation, "Composite.Dilation")
74 Вызывает check(ValidateInputs(Inputs))
75 Вызывает check(AbsSize >= 1)
77 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
78 Объявляет — const FScreenPassTexture& InputTexture = Inputs[0].Texture;
80 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
82 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
83 Если (Output.IsValid())
85   Если (!ensureMsgf(!!(Output.Texture->Desc.Flags & TexCreate_UAV), TEXT("CompositePassDilation: OverrideOutput texture '%s' was not created with TexCreate_UAV; ignoring override and allocating an internal output instead."), Output.Texture->Name))
87     Записывает в Output значение {}
89   Иначе
89     Если (!ensureMsgf(Output.ViewRect.Size() == InputTexture.ViewRect.Size(), TEXT("CompositePassDilation: OverrideOutput viewport (%dx%d) does not match input viewport (%dx%d); ignoring override and allocating an internal output instead."), Output.ViewRect.Size().X, Output.ViewRect.Size().Y, InputTexture.ViewRect.Size().X, InputTexture.ViewRect.Size().Y))
91       Записывает в Output значение {}
94 Если (!Output.IsValid())
96   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, InputTexture.ViewRect, InputTexture.Texture->Desc, TEXT("CompositeDilationOutput"))
102 Объявляет — const FIntPoint TextureSize = InputTexture.ViewRect.Size();
103 Вызывает checkf(Output.ViewRect.Size() == TextureSize, TEXT("CompositePassDilation: Input viewport (%dx%d) and Output viewport (%dx%d) must be the same size."), TextureSize.X, TextureSize.Y, Output.ViewRect.Size().X, Output.ViewRect.Size().Y)
107 Объявляет — const FRDGTextureDesc PingPongDesc = FRDGTextureDesc::Create2D(TextureSize, Output.Texture->Desc.Format, FClearValueBinding::Black, TexCreate_UAV | TexCreate_ShaderResource);
108 Объявляет — FRDGTextureRef PingPong[2] = { GraphBuilder.CreateTexture(PingPongDesc, TEXT("CompositeDilationPingPong0")), GraphBuilder.CreateTexture(PingPongDesc, TEXT("CompositeDilationPingPong1")) };
120 Объявляет — const FRDGTextureDesc FinalComputeDesc = FRDGTextureDesc::Create2D(TextureSize, Output.Texture->Desc.Format, FClearValueBinding::Black, TexCreate_UAV | TexCreate_ShaderResource);
121 Объявляет — FRDGTextureRef FinalComputeTexture = GraphBuilder.CreateTexture(FinalComputeDesc, TEXT("CompositeDilationFinalCS"));
126 Объявляет — const bool bGeneralPermutation = !bUseThreshold || ((ChannelMask & 0x7u) != 0u);
132 Объявляет — int32 Iteration = 0;
133 Цикл — for (int32 Pixel = 0; Pixel < AbsSize; Pixel += 2, ++Iteration)
135   Объявляет — const int32 StepSize = FMath::Min(AbsSize - Pixel, 2);
138   Объявляет — FScreenPassTexture ReadTexture;
139   Если (Iteration == 0)
141     Записывает в ReadTexture значение InputTexture
143   Иначе
145     Объявляет — const int32 ReadIndex = (Iteration - 1) % 2;
146     Записывает в ReadTexture значение FScreenPassTexture(PingPong[ReadIndex], FIntRect(FIntPoint::ZeroValue, TextureSize))
150   Объявляет — const bool bFinalIteration = (Pixel + StepSize >= AbsSize);
151   Объявляет — FRDGTextureRef WriteTexture;
152   Объявляет — FScreenPassTextureViewportParameters OutputViewportParams;
153   Если (bFinalIteration)
155     Записывает в WriteTexture значение FinalComputeTexture
157   Иначе
159     Объявляет — const int32 WriteIndex = Iteration % 2;
160     Записывает в WriteTexture значение PingPong[WriteIndex]
162   Записывает в OutputViewportParams значение GetScreenPassTextureViewportParameters( FScreenPassTextureViewport(FScreenPassTexture(WriteTexture, FIntRect(FIntPoint::ZeroValue, TextureSize))))
165   Объявляет — FCompositePassDilationShader::FPermutationDomain PermutationVector;
166   Вызывает PermutationVector.Set<FCompositePassDilationShader::FDilationSize>(StepSize)
167   Вызывает PermutationVector.Set<FCompositePassDilationShader::FErode>(bErode)
168   Вызывает PermutationVector.Set<FCompositePassDilationShader::FDilationChannelsMode>(bGeneralPermutation ? 1 : 0)
169   Вызывает PermutationVector.Set<FCompositePassDilationShader::FDilationUseThreshold>(bUseThreshold)
170   Объявляет — TShaderMapRef<FCompositePassDilationShader> ComputeShader(GlobalShaderMap, PermutationVector);
172   Объявляет — FCompositePassDilationShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositePassDilationShader::FParameters>();
173   Записывает в PassParameters->Input значение GetScreenPassTextureInput(ReadTexture, TStaticSamplerState<SF_Point>::GetRHI())
174   Записывает в PassParameters->Output значение OutputViewportParams
175   Записывает в PassParameters->RWOutputTexture значение GraphBuilder.CreateUAV(WriteTexture)
176   Записывает в PassParameters->bInvertedAlpha значение static_cast<uint32>(Metadata.bInvertedAlpha)
177   Записывает в PassParameters->bOpacifyOutput значение 0
178   Записывает в PassParameters->AlphaThreshold значение Threshold
179   Записывает в PassParameters->ChannelMask значение ChannelMask
180   Записывает в PassParameters->bCarryRGBWithAlpha значение bCarryRGBWithAlpha ? 1u : 0u
182   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Composite.Dilation %s (%dx%d) [pix:%d/%d step:%d]", bErode ? TEXT("Erode") : TEXT("Dilate"), TextureSize.X, TextureSize.Y, Pixel, AbsSize, StepSize), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, FCompositePassDilationShader::ThreadGroupSize) )
196 Вызывает AddCopyTexturePass(GraphBuilder, FinalComputeTexture, Output.Texture)
198 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126105"></a>

## UCompositePassDilation::UCompositePassDilation

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 203 · function

```
UCompositePassDilation::UCompositePassDilation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 203–206

```
204 Инициализирует — : Super(ObjectInitializer)
205 Пустое тело функции.
```

<a id="sym-126106"></a>

## UCompositePassDilation::~UCompositePassDilation

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 208 · prototype

```
UCompositePassDilation::~UCompositePassDilation()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126107"></a>

## UCompositePassDilation::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 210 · function

```
bool UCompositePassDilation::GetIsActive() const
```

AST · строки 210–213

```
212 Возвращает Super::GetIsActive() && Size != 0 && Channels != 0
```

<a id="sym-126108"></a>

## UCompositePassDilation::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDilation.cpp, строка 215 · function

```
FCompositeCorePassProxy * UCompositePassDilation::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 215–228

```
217 Объявляет — using namespace UE::Composite::Private;
219 Объявляет — FCompositePassDilationProxy* Proxy = InFrameAllocator.Create<FCompositePassDilationProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
220 Записывает в Proxy->AbsSize значение FMath::Max(1, FMath::Abs(Size))
221 Записывает в Proxy->bErode значение (Size < 0)
222 Записывает в Proxy->ChannelMask значение static_cast<uint32>(Channels)
223 Записывает в Proxy->bUseThreshold значение bUseThreshold
224 Записывает в Proxy->Threshold значение Threshold
225 Записывает в Proxy->bCarryRGBWithAlpha значение bCarryRGBWithAlpha
227 Возвращает Proxy
```

<a id="sym-126109"></a>

## FCompositePassDistortionShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 22 · prototype

```
FCompositePassDistortionShader::DECLARE_GLOBAL_SHADER(FCompositePassDistortionShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126110"></a>

## FCompositePassDistortionShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 23 · prototype

```
FCompositePassDistortionShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassDistortionShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126111"></a>

## FDistortionCompositePassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 43 · prototype

```
FDistortionCompositePassProxy::IMPLEMENT_COMPOSITE_PASS(FDistortionCompositePassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126112"></a>

## FDistortionCompositePassProxy::FDistortionCompositePassProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 52 · function

```
FDistortionCompositePassProxy::FDistortionCompositePassProxy(UE::CompositeCore::FPassInputDeclArray InPassDeclaredInputs)
```

AST · строки 52–56

```
53 Инициализирует — : FCompositeCorePassProxy(MoveTemp(InPassDeclaredInputs))
54 Пустое тело функции.
```

<a id="sym-126113"></a>

## FDistortionCompositePassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 58 · function

```
UE::CompositeCore::FPassTexture FDistortionCompositePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassContext & PassContext) const
```

AST · строки 58–159

```
60 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeDistortion, "Composite.Distortion")
62 Вызывает check(ValidateInputs(Inputs))
64 Объявляет — UE::CompositeCore::FResourceMetadata Metadata = Inputs[0].Metadata;
65 Объявляет — const FScreenPassTexture& Input = Inputs[0].Texture;
66 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
69 Если (!Output.IsValid())
71   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("DistortionCompositePass"))
74 Объявляет — FLensDistortionLUT ViewDistortionLUT = LensDistortion::GetLUTUnsafe(InView);
75 Объявляет — bool bValidLensDistortion = ViewDistortionLUT.IsEnabled();
77 Если (!bValidLensDistortion)
80   Если (InView.Family->EngineShowFlags.LensDistortion && FPaniniProjectionConfig::IsEnabledByCVars())
82     Объявляет — const FPaniniProjectionConfig PaniniProjection = FPaniniProjectionConfig::ReadCVars();
84     Вызывает checkSlow(InView.bIsViewInfo)
85     Записывает в ViewDistortionLUT значение PaniniProjection.GenerateLUTPassesUnsafe(GraphBuilder, InView)
86     Записывает в bValidLensDistortion значение ViewDistortionLUT.IsEnabled()
88   Иначе
88     Если (LensDistortionSVE)
90       Объявляет — const TOptional<EDistortionRenderingMode> RenderingMode = LensDistortionSVE->GetRenderingMode_AnyThread(InView.ViewActor.ActorUniqueId);
91       Если (RenderingMode.IsSet() && RenderingMode.GetValue() != EDistortionRenderingMode::TemporalSuperResolution)
93         Вызывает UE_CALL_ONCE([] { UE_LOG(LogComposite, Warning, TEXT("Composite distortion pass requires the Lens Component's Distortion Rendering Mode to be TemporalSuperResolution.")); })
99       Записывает в bValidLensDistortion значение LensDistortionSVE->RenderViewDistortionLUT(GraphBuilder, InView.ViewActor.ActorUniqueId, ViewDistortionLUT)
103 Если (bValidLensDistortion)
105   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
106   Объявляет — FScreenPassTextureViewport Viewport = FScreenPassTextureViewport(Output);
108   Объявляет — FCompositePassDistortionShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositePassDistortionShader::FParameters>();
110   Записывает в PassParameters->Input значение GetScreenPassTextureInput(Input, TStaticSamplerState<SF_Bilinear>::GetRHI())
111   Записывает в PassParameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(Output))
112   Если (ViewDistortionLUT.IsEnabled())
114     Записывает в PassParameters->DistortingDisplacementTexture значение ViewDistortionLUT.DistortingDisplacementTexture
115     Записывает в PassParameters->UndistortingDisplacementTexture значение ViewDistortionLUT.UndistortingDisplacementTexture
117   Иначе
119     Записывает в PassParameters->UndistortingDisplacementTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
120     Записывает в PassParameters->DistortingDisplacementTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
122   Записывает в PassParameters->UndistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
123   Записывает в PassParameters->DistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
125   Выбор ветви — switch (Distortion)
127     Ветка ECompositeDistortion::Distort
128       Записывает в PassParameters->DistortionUV значение static_cast<uint32>(EDistortionUV::Undistorted)
129       Выходит из ближайшего цикла или switch — break;
130     Ветка ECompositeDistortion::Undistort
131       Записывает в PassParameters->DistortionUV значение static_cast<uint32>(EDistortionUV::Distorted)
132       Выходит из ближайшего цикла или switch — break;
133     Ветка default
134       Вызывает checkNoEntry()
135       Выходит из ближайшего цикла или switch — break;
138   Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
140   Объявляет — TShaderMapRef<FCompositePassDistortionShader> PixelShader(GlobalShaderMap);
142   Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Distortion (%dx%d)", Viewport.Extent.X, Viewport.Extent.Y), PixelShader, PassParameters, Output.ViewRect )
151   Записывает в Metadata.bDistorted значение (Distortion == ECompositeDistortion::Distort)
153 Иначе
155   Вызывает AddDrawTexturePass(GraphBuilder, InView, Input, Output)
158 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126114"></a>

## FDistortionCompositePassProxy::Add::__anone4e344870102

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 94 · function

```
FDistortionCompositePassProxy::Add::__anone4e344870102
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — []
95 Вызывает UE_LOG(LogComposite, Warning, TEXT("Composite distortion pass requires the Lens Component's Distortion Rendering Mode to be TemporalSuperResolution."))
```

<a id="sym-126115"></a>

## UCompositePassDistortion::UCompositePassDistortion

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 165 · function

```
UCompositePassDistortion::UCompositePassDistortion(const FObjectInitializer & ObjectInitializer)
```

AST · строки 165–169

```
166 Инициализирует — : Super(ObjectInitializer)
168 Записывает в Distortion значение ECompositeDistortion::Undistort
```

<a id="sym-126116"></a>

## UCompositePassDistortion::~UCompositePassDistortion

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 171 · prototype

```
UCompositePassDistortion::~UCompositePassDistortion()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126117"></a>

## UCompositePassDistortion::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 173 · function

```
void UCompositePassDistortion::PostInitProperties()
```

AST · строки 173–182

```
175 Вызывает Super::PostInitProperties()
177 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine ? GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>() : nullptr;
178 Если (Subsystem)
180   Записывает в LensDistortionSVE значение Subsystem->GetSceneViewExtension()
```

<a id="sym-126118"></a>

## UCompositePassDistortion::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 184 · function

```
bool UCompositePassDistortion::GetIsActive() const
```

AST · строки 184–202

```
186 Объявляет — bool bIsDistortionActive = false;
188 Если (Super::GetIsActive())
190   Объявляет — static IConsoleVariable* PaniniCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LensDistortion.Panini.D"));
191   Если (LensDistortionSVE && LensDistortionSVE->HasDistortionState_AnyThread())
193     Записывает в bIsDistortionActive значение true
195   Иначе
195     Если (PaniniCVar->GetFloat() > 0.01f)
197       Записывает в bIsDistortionActive значение true
201 Возвращает bIsDistortionActive
```

<a id="sym-126119"></a>

## UCompositePassDistortion::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassDistortion.cpp, строка 204 · function

```
FCompositeCorePassProxy * UCompositePassDistortion::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 204–211

```
206 Объявляет — FDistortionCompositePassProxy* Proxy = InFrameAllocator.Create<FDistortionCompositePassProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
207 Записывает в Proxy->Distortion значение Distortion
208 Записывает в Proxy->LensDistortionSVE значение LensDistortionSVE
210 Возвращает Proxy
```

<a id="sym-126120"></a>

## UCompositePassFXAA::UCompositePassFXAA

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassFXAA.cpp, строка 7 · function

```
UCompositePassFXAA::UCompositePassFXAA(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer) , Quality(5)
10 Пустое тело функции.
```

<a id="sym-126121"></a>

## UCompositePassFXAA::~UCompositePassFXAA

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassFXAA.cpp, строка 13 · prototype

```
UCompositePassFXAA::~UCompositePassFXAA()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126122"></a>

## UCompositePassFXAA::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassFXAA.cpp, строка 15 · function

```
FCompositeCorePassProxy * UCompositePassFXAA::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 15–24

```
17 Объявляет — using namespace UE::CompositeCore;
19 Объявляет — FFXAAPassProxy* Proxy = InFrameAllocator.Create<FFXAAPassProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
20 Записывает в Proxy->QualityOverride значение Quality
21 Записывает в Proxy->bDisplayTransform значение bDisplayTransform
23 Возвращает Proxy
```

<a id="sym-126123"></a>

## FCompositePassMaskingShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 22 · prototype

```
FCompositePassMaskingShader::DECLARE_GLOBAL_SHADER(FCompositePassMaskingShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126124"></a>

## FCompositePassMaskingShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 23 · prototype

```
FCompositePassMaskingShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassMaskingShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126125"></a>

## UE::Composite::Private::GetPassTextureParameters

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 51 · function

```
FCompositePassMaskingShader::FInputPassTextureParameters UE::Composite::Private::GetPassTextureParameters(const UE::CompositeCore::FPassInput & Input)
```

AST · строки 51–59

```
53 Объявляет — FCompositePassMaskingShader::FInputPassTextureParameters Parameters;
54 Записывает в Parameters.Texture значение Input.Texture.Texture
55 Записывает в Parameters.Sampler значение Input.Metadata.GetSamplerState()
56 Записывает в Parameters.bInvertedAlpha значение static_cast<uint32>(Input.Metadata.bInvertedAlpha)
57 Записывает в Parameters.SourceEncoding значение static_cast<uint32>(Input.Metadata.Encoding)
58 Возвращает Parameters
```

<a id="sym-126126"></a>

## UE::Composite::Private::FMaskingPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 61 · function

```
FPassTexture UE::Composite::Private::FMaskingPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 61–104

```
63 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeMasking, "Composite.Masking")
65 Вызывает check(ValidateInputs(Inputs))
67 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
68 Объявляет — const FScreenPassTexture& InputTexture = Inputs[0].Texture;
69 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
72 Если (!Output.IsValid())
74   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, InputTexture.Texture->Desc, TEXT("MaskingCompositePass"))
77 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
78 Объявляет — FCompositePassMaskingShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassMaskingShader::FParameters>();
79 Записывает в Parameters->Input значение GetPassTextureParameters(Inputs[0])
80 Записывает в Parameters->Mask значение GetPassTextureParameters(Inputs[1])
81 Записывает в Parameters->MaskSourceChannel значение MaskSourceChannel
82 Записывает в Parameters->bInputIsPremultiplied значение static_cast<uint32>(bInputIsPremultiplied)
83 Записывает в Parameters->bPremultipliedInDisplaySpace значение static_cast<uint32>(bPremultipliedInDisplaySpace)
84 Записывает в Parameters->bInvert значение static_cast<uint32>(bInvert)
85 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Inputs[0].Texture), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
88 Записывает в Parameters->SvPositionToMaskTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Inputs[1].Texture), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
91 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
93 Объявляет — TShaderMapRef<FCompositePassMaskingShader> PixelShader(GlobalShaderMap);
94 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Masking (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
103 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126127"></a>

## UCompositePassMasking::UCompositePassMasking

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 107 · function

```
UCompositePassMasking::UCompositePassMasking(const FObjectInitializer & ObjectInitializer)
```

AST · строки 107–118

```
108 Инициализирует — : Super(ObjectInitializer) , MaskingMode{ ECompositeMaskingMode::Texture } , MaskTexture{} , MaskSource{ ECompositeColorChannel::Red } , RenderTargetResolution{ FCompositeRenderTargetPool::DefaultSize } , bVisibleInSceneCaptureOnly{ true } , bInputIsPremultiplied{ true } , bPremultipliedInDisplaySpace{ false } , bInvert{ false }
117 Пустое тело функции.
```

<a id="sym-126128"></a>

## UCompositePassMasking::~UCompositePassMasking

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 120 · prototype

```
UCompositePassMasking::~UCompositePassMasking()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126129"></a>

## UCompositePassMasking::GetTickableTickType

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 122 · function

```
ETickableTickType UCompositePassMasking::GetTickableTickType() const
```

AST · строки 122–125

```
124 Возвращает HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Conditional
```

<a id="sym-126130"></a>

## UCompositePassMasking::IsTickable

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 127 · function

```
bool UCompositePassMasking::IsTickable() const
```

AST · строки 127–136

```
129 Если (HasAnyFlags(RF_BeginDestroyed) || MaskingMode != ECompositeMaskingMode::Geometry)
131   Возвращает false
134 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
135 Возвращает IsValid(CompositeActor) && !CompositeActor->HasAnyFlags(RF_ClassDefaultObject)
```

<a id="sym-126131"></a>

## UCompositePassMasking::GetTickableGameObjectWorld

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 138 · function

```
UWorld * UCompositePassMasking::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetWorld()
```

<a id="sym-126132"></a>

## UCompositePassMasking::GetStatId

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 143 · function

```
TStatId UCompositePassMasking::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UCompositePassMasking, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UCompositePassMasking, STATGROUP_Tickables)
```

<a id="sym-126133"></a>

## UCompositePassMasking::Tick

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 148 · function

```
void UCompositePassMasking::Tick(float DeltaTime)
```

AST · строки 148–179

```
152 Если (SpawnableBindings.TickResolveStale(MaskActors, GetTickableGameObjectWorld(), GetUniqueID()) && MaskingMode == ECompositeMaskingMode::Geometry)
155   Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
158 Объявляет — UCompositeSceneCapture2DComponent* SceneCaptureComponent = FindOrCreateSceneCaptureComponent();
159 Если (!IsValid(SceneCaptureComponent))
161   Завершает вызов без значения
165 Вызывает SceneCaptureComponent->ShowOnlyComponents.Reset(MaskActors.Num())
166 Перебор — for (const TSoftObjectPtr<AActor>& SoftActor : MaskActors)
168   Если (const AActor* Actor = SoftActor.Get())
170     Перебор — for (UActorComponent* Component : Actor->GetComponents())
172       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
174         Вызывает SceneCaptureComponent->ShowOnlyComponents.Add(PrimitiveComponent)
```

<a id="sym-126134"></a>

## UCompositePassMasking::FindOrCreateSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 181 · function

```
UCompositeSceneCapture2DComponent * UCompositePassMasking::FindOrCreateSceneCaptureComponent() const
```

AST · строки 181–199

```
183 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
184 Если (!IsValid(CompositeActor))
186   Возвращает nullptr
189 Объявляет — UCompositeSceneCapture2DComponent* CaptureComponent = CompositeActor->FindOrCreateSceneCapture<UCompositeSceneCapture2DComponent>(this, 0, FName("MaskingGeometryCapture"));
190 Если (IsValid(CaptureComponent) && !CaptureComponent->bRenderInMainRenderer)
193   Записывает в CaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_SceneColorHDR
194   Записывает в CaptureComponent->bRenderInMainRenderer значение true
195   Записывает в CaptureComponent->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
198 Возвращает CaptureComponent
```

<a id="sym-126135"></a>

## UCompositePassMasking::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 201 · function

```
void UCompositePassMasking::UpdatePrimitiveVisibilityState(bool bInVisibleInSceneCaptureOnly) const
```

AST · строки 201–220

```
203 Перебор — for (const TSoftObjectPtr<AActor>& SoftActor : MaskActors)
205   Если (const AActor* Actor = SoftActor.Get())
207     Перебор — for (UActorComponent* Component : Actor->GetComponents())
209       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
211         Если (PrimitiveComponent->bVisibleInSceneCaptureOnly != bInVisibleInSceneCaptureOnly)
213           Вызывает PrimitiveComponent->Modify()
214           Вызывает PrimitiveComponent->SetVisibleInSceneCaptureOnly(bInVisibleInSceneCaptureOnly)
```

<a id="sym-126136"></a>

## UCompositePassMasking::RestorePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 222 · function

```
void UCompositePassMasking::RestorePrimitiveVisibilityState() const
```

AST · строки 222–228

```
226 Объявляет — UPrimitiveComponent* CDO = UPrimitiveComponent::StaticClass()->GetDefaultObject<UPrimitiveComponent>();
227 Вызывает UpdatePrimitiveVisibilityState(CDO->bVisibleInSceneCaptureOnly)
```

<a id="sym-126137"></a>

## UCompositePassMasking::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 230 · function

```
void UCompositePassMasking::BeginDestroy()
```

AST · строки 230–243

```
232 Если (MaskingMode == ECompositeMaskingMode::Geometry)
234   Если (ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>())
236     Вызывает CompositeActor->DestroySceneCaptures(this)
239   Вызывает RestorePrimitiveVisibilityState()
242 Вызывает Super::BeginDestroy()
```

<a id="sym-126138"></a>

## UCompositePassMasking::SetMaskingMode

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 245 · function

```
void UCompositePassMasking::SetMaskingMode(ECompositeMaskingMode InMaskingMode)
```

AST · строки 245–270

```
247 Если (MaskingMode == InMaskingMode)
249   Завершает вызов без значения
253 Если (MaskingMode == ECompositeMaskingMode::Geometry)
255   Если (ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>())
257     Вызывает CompositeActor->DestroySceneCaptures(this)
260   Вызывает RestorePrimitiveVisibilityState()
263 Записывает в MaskingMode значение InMaskingMode
266 Если (MaskingMode == ECompositeMaskingMode::Geometry)
268   Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
```

<a id="sym-126139"></a>

## UCompositePassMasking::GetMaskActors

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 272 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositePassMasking::GetMaskActors() const
```

AST · строки 272–275

```
274 Возвращает MaskActors
```

<a id="sym-126140"></a>

## UCompositePassMasking::SetMaskActors

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 277 · function

```
void UCompositePassMasking::SetMaskActors(TArray<TSoftObjectPtr<AActor>> InMaskActors)
```

AST · строки 277–282

```
279 Вызывает SpawnableBindings.CachePreEditState(MaskActors)
280 Вызывает SetMaskActorsInternal(MoveTemp(InMaskActors))
281 Вызывает SpawnableBindings.SyncOnPropertyChange(MaskActors, GetTickableGameObjectWorld())
```

<a id="sym-126141"></a>

## UCompositePassMasking::SetMaskActorsInternal

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 284 · function

```
void UCompositePassMasking::SetMaskActorsInternal(TArray<TSoftObjectPtr<AActor>> InMaskActors)
```

AST · строки 284–297

```
286 Если (MaskingMode == ECompositeMaskingMode::Geometry)
288   Вызывает RestorePrimitiveVisibilityState()
291 Записывает в MaskActors значение MoveTemp(InMaskActors)
293 Если (MaskingMode == ECompositeMaskingMode::Geometry)
295   Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
```

<a id="sym-126142"></a>

## UCompositePassMasking::IsVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 299 · function

```
bool UCompositePassMasking::IsVisibleInSceneCaptureOnly() const
```

AST · строки 299–302

```
301 Возвращает bVisibleInSceneCaptureOnly
```

<a id="sym-126143"></a>

## UCompositePassMasking::SetVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 304 · function

```
void UCompositePassMasking::SetVisibleInSceneCaptureOnly(bool bInVisible)
```

AST · строки 304–312

```
306 Записывает в bVisibleInSceneCaptureOnly значение bInVisible
308 Если (MaskingMode == ECompositeMaskingMode::Geometry)
310   Вызывает UpdatePrimitiveVisibilityState(bVisibleInSceneCaptureOnly)
```

<a id="sym-126144"></a>

## UCompositePassMasking::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 314 · function

```
void UCompositePassMasking::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

AST · строки 314–318

```
316 Записывает в RenderTargetResolution.X значение FMath::Max(InRenderTargetResolution.X, 1)
317 Записывает в RenderTargetResolution.Y значение FMath::Max(InRenderTargetResolution.Y, 1)
```

<a id="sym-126145"></a>

## UCompositePassUltimatteMasking::UCompositePassUltimatteMasking

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 320 · function

```
UCompositePassUltimatteMasking::UCompositePassUltimatteMasking(const FObjectInitializer & ObjectInitializer)
```

AST · строки 320–325

```
321 Инициализирует — : Super(ObjectInitializer) , MaskTexture{} , bInvert{ true }
324 Пустое тело функции.
```

<a id="sym-126146"></a>

## UCompositePassUltimatteMasking::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 327 · function

```
bool UCompositePassUltimatteMasking::GetIsActive() const
```

AST · строки 327–330

```
329 Возвращает GetIsEnabled() && IsValid(MaskTexture)
```

<a id="sym-126147"></a>

## UCompositePassUltimatteMasking::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 332 · function

```
FCompositeCorePassProxy * UCompositePassUltimatteMasking::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 332–358

```
334 Объявляет — using namespace UE::Composite::Private;
335 Объявляет — using namespace UE::CompositeCore;
337 Если (!ensureMsgf(IsValid(MaskTexture), TEXT("Texture is expected to be valid for active pass.")))
339   Возвращает nullptr
342 Объявляет — FResourceMetadata MaskMetadata = { .DebugName = TEXT("MaskTexture") };
343 Записывает в MaskMetadata.Filter значение (MaskTexture->Filter == TF_Nearest) ? SF_Point : SF_Bilinear
345 Объявляет — const ResourceId TextureId = InContext.FindOrCreateExternalTexture(MaskTexture, MaskMetadata);
347 Объявляет — FPassInputDecl MaskInputDecl;
348 Вызывает MaskInputDecl.Set<FPassExternalResourceDesc>({ TextureId })
350 Объявляет — FPassInputDeclArray Inputs = { InputDecl, MaskInputDecl };
351 Объявляет — FMaskingPassProxy* Proxy = InFrameAllocator.Create<FMaskingPassProxy>(Inputs);
352 Записывает в Proxy->MaskSourceChannel значение static_cast<uint32>(ECompositeColorChannel::Red)
353 Записывает в Proxy->bInputIsPremultiplied значение true
354 Записывает в Proxy->bPremultipliedInDisplaySpace значение true
355 Записывает в Proxy->bInvert значение bInvert
357 Возвращает Proxy
```

<a id="sym-126148"></a>

## UCompositePassMasking::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 361 · function

```
void UCompositePassMasking::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 361–385

```
363 Вызывает Super::PreEditChange(PropertyAboutToChange)
365 Если (!PropertyAboutToChange)
367   Завершает вызов без значения
370 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
372 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaskingMode))
374   Записывает в PreEditMaskingMode значение MaskingMode
376 Иначе
376   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaskActors))
378     Вызывает SpawnableBindings.CachePreEditState(MaskActors)
380     Если (MaskingMode == ECompositeMaskingMode::Geometry)
382       Вызывает RestorePrimitiveVisibilityState()
```

<a id="sym-126149"></a>

## UCompositePassMasking::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 387 · function

```
void UCompositePassMasking::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 387–416

```
389 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
391 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
393 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaskingMode))
399   Объявляет — ECompositeMaskingMode NewMode = MaskingMode;
400   Записывает в MaskingMode значение PreEditMaskingMode
401   Вызывает SetMaskingMode(NewMode)
403 Иначе
403   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaskActors))
405     Вызывает SetMaskActorsInternal(MoveTemp(MaskActors))
406     Вызывает SpawnableBindings.SyncOnPropertyChange(MaskActors, GetTickableGameObjectWorld())
408   Иначе
408     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bVisibleInSceneCaptureOnly))
410       Вызывает SetVisibleInSceneCaptureOnly(bVisibleInSceneCaptureOnly)
412     Иначе
412       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution))
414         Вызывает SetRenderTargetResolution(RenderTargetResolution)
```

<a id="sym-126150"></a>

## UCompositePassMasking::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 418 · function

```
void UCompositePassMasking::PostEditUndo()
```

AST · строки 418–428

```
420 Вызывает Super::PostEditUndo()
427 Вызывает SetMaskActorsInternal(MoveTemp(MaskActors))
```

<a id="sym-126151"></a>

## UCompositePassMasking::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 431 · function

```
bool UCompositePassMasking::GetIsActive() const
```

AST · строки 431–462

```
433 Если (!GetIsEnabled())
435   Возвращает false
438 Выбор ветви — switch (MaskingMode)
440   Ветка ECompositeMaskingMode::Texture
441     Возвращает IsValid(MaskTexture)
443   Ветка ECompositeMaskingMode::Geometry
445     Если (!IsValid(GetTypedOuter<ACompositeActor>()))
447       Возвращает false
449     Перебор — for (const TSoftObjectPtr<AActor>& SoftActor : MaskActors)
451       Если (SoftActor.Get())
453         Возвращает true
456     Возвращает false
459   Ветка default
460     Возвращает false
```

<a id="sym-126152"></a>

## UCompositePassMasking::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMasking.cpp, строка 464 · function

```
FCompositeCorePassProxy * UCompositePassMasking::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 464–511

```
466 Объявляет — using namespace UE::Composite::Private;
467 Объявляет — using namespace UE::CompositeCore;
469 Объявляет — FPassInputDecl MaskInputDecl;
471 Если (MaskingMode == ECompositeMaskingMode::Texture)
473   Если (!ensureMsgf(IsValid(MaskTexture), TEXT("Texture is expected to be valid for active pass.")))
475     Возвращает nullptr
478   Объявляет — FResourceMetadata MaskMetadata = { .DebugName = TEXT("MaskTexture") };
479   Записывает в MaskMetadata.Filter значение (MaskTexture->Filter == TF_Nearest) ? SF_Point : SF_Bilinear
481   Объявляет — ResourceId TextureId = InContext.FindOrCreateExternalTexture(MaskTexture, MaskMetadata);
482   Вызывает MaskInputDecl.Set<FPassExternalResourceDesc>({ TextureId })
484 Иначе
486   Объявляет — UCompositeSceneCapture2DComponent* CaptureComponent = FindOrCreateSceneCaptureComponent();
487   Если (!ensureMsgf(IsValid(CaptureComponent), TEXT("Scene capture component is expected to be valid for active geometry mask pass.")))
489     Возвращает nullptr
492   Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(CaptureComponent, CaptureComponent->TextureTarget, RenderTargetResolution)
494   Объявляет — FResourceMetadata MaskMetadata = {};
495   Записывает в MaskMetadata.bInvertedAlpha значение true
496   Записывает в MaskMetadata.DebugName значение TEXT("MaskingGeometryCaptureTex")
498   Объявляет — ResourceId TextureId = InContext.FindOrCreateExternalTexture(CaptureComponent->TextureTarget, MaskMetadata);
499   Вызывает MaskInputDecl.Set<FPassExternalResourceDesc>({ TextureId })
502 Объявляет — FPassInputDeclArray Inputs = { InputDecl, MaskInputDecl };
503 Объявляет — FMaskingPassProxy* Proxy = InFrameAllocator.Create<FMaskingPassProxy>(Inputs);
504 Объявляет — constexpr uint32 AlphaChannelIndex = static_cast<uint32>(ECompositeColorChannel::Alpha);
505 Записывает в Proxy->MaskSourceChannel значение (MaskingMode == ECompositeMaskingMode::Geometry) ? AlphaChannelIndex : static_cast<uint32>(MaskSource)
506 Записывает в Proxy->bInputIsPremultiplied значение bInputIsPremultiplied
507 Записывает в Proxy->bPremultipliedInDisplaySpace значение bPremultipliedInDisplaySpace
508 Записывает в Proxy->bInvert значение bInvert
510 Возвращает Proxy
```

<a id="sym-126153"></a>

## FCompositePassMaterialProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 18 · prototype

```
FCompositePassMaterialProxy::IMPLEMENT_COMPOSITE_PASS(FCompositePassMaterialProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126154"></a>

## FCompositePassMaterialProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 28 · function

```
UE::CompositeCore::FPassTexture FCompositePassMaterialProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassContext & PassContext) const
```

AST · строки 28–104

```
30 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeMaterial, "Composite.Material")
32 Вызывает check(ValidateInputs(Inputs))
34 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
36 Объявляет — FSceneTextureShaderParameters SceneTextures = PassContext.SceneTextures;
37 Если (bStandalone)
43   Объявляет — FSceneTextureUniformParameters* DummyParams = GraphBuilder.AllocParameters<FSceneTextureUniformParameters>();
44   Объявляет — const FRDGTextureRef BlackDummy = GSystemTextures.GetBlackDummy(GraphBuilder);
45   Объявляет — const FRDGTextureRef DepthDummy = GSystemTextures.GetDepthDummy(GraphBuilder);
46   Записывает в DummyParams->PointClampSampler значение TStaticSamplerState<SF_Point>::GetRHI()
47   Записывает в DummyParams->SceneColorTexture значение BlackDummy
48   Записывает в DummyParams->SceneDepthTexture значение DepthDummy
49   Записывает в DummyParams->ScenePartialDepthTexture значение DepthDummy
50   Записывает в DummyParams->GBufferATexture значение BlackDummy
51   Записывает в DummyParams->GBufferBTexture значение BlackDummy
52   Записывает в DummyParams->GBufferCTexture значение BlackDummy
53   Записывает в DummyParams->GBufferDTexture значение BlackDummy
54   Записывает в DummyParams->GBufferETexture значение BlackDummy
55   Записывает в DummyParams->GBufferFTexture значение BlackDummy
56   Записывает в DummyParams->GBufferVelocityTexture значение BlackDummy
57   Записывает в DummyParams->GBufferSGGXTexture значение BlackDummy
58   Записывает в DummyParams->ScreenSpaceAOTexture значение BlackDummy
59   Записывает в DummyParams->CustomDepthTexture значение DepthDummy
60   Записывает в DummyParams->CustomStencilTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc(GSystemTextures.GetStencilDummy(GraphBuilder)))
61   Записывает в SceneTextures.SceneTextures значение GraphBuilder.CreateUniformBuffer(DummyParams)
66   Если (!InView.ViewUniformBuffer.IsValid())
68     Объявляет — const FIntPoint Extent = Inputs[0].Texture.Texture ? Inputs[0].Texture.Texture->Desc.Extent : FIntPoint(1, 1);
69     Объявляет — const float Width = static_cast<float>(Extent.X);
70     Объявляет — const float Height = static_cast<float>(Extent.Y);
72     Объявляет — FViewUniformShaderParameters MinimalViewParameters;
73     Записывает в MinimalViewParameters.ViewSizeAndInvSize значение FVector4f(Width, Height, 1.0f / Width, 1.0f / Height)
74     Записывает в MinimalViewParameters.BufferSizeAndInvSize значение FVector4f(Width, Height, 1.0f / Width, 1.0f / Height)
75     Записывает в MinimalViewParameters.PreExposure значение 1.0f
76     Записывает в MinimalViewParameters.OneOverPreExposure значение 1.0f
78     Записывает в const_cast<FSceneView&>(InView).ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(MinimalViewParameters, UniformBuffer_SingleFrame)
83 Объявляет — FPostProcessMaterialInputs PostInputs = Inputs.ToPostProcessInputs(GraphBuilder, SceneTextures);
84 Записывает в PostInputs.OverrideOutput значение Inputs.OverrideOutput
85 Записывает в PostInputs.bStandalonePass значение bStandalone
87 Если (!bStandalone && !PostInputs.OverrideOutput.IsValid())
91   Записывает в PostInputs.OutputFormat значение GetSceneColorFormatChecked()
94 Объявляет — constexpr bool bEvenIfPendingKill = false;
95 Объявляет — constexpr bool bThreadsafeTest = true;
96 Если (Material.IsValid(bEvenIfPendingKill, bThreadsafeTest))
98   Объявляет — FScreenPassTexture Output = AddPostProcessMaterialPass(GraphBuilder, InView, PostInputs, Material.GetEvenIfUnreachable());
100   Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
103 Возвращает UE::CompositeCore::FPassTexture{ PostInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder), Metadata }
```

<a id="sym-126155"></a>

## UCompositePassMaterial::UCompositePassMaterial

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 108 · function

```
UCompositePassMaterial::UCompositePassMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 108–112

```
109 Инициализирует — : Super(ObjectInitializer)
110 Пустое тело функции.
```

<a id="sym-126156"></a>

## UCompositePassMaterial::~UCompositePassMaterial

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 114 · prototype

```
UCompositePassMaterial::~UCompositePassMaterial()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126157"></a>

## UCompositePassMaterial::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 116 · function

```
bool UCompositePassMaterial::GetIsActive() const
```

AST · строки 116–119

```
118 Возвращает Super::GetIsActive() && IsValid(PostProcessMaterial) && PostProcessMaterial->IsPostProcessMaterial()
```

<a id="sym-126158"></a>

## UCompositePassMaterial::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassMaterial.cpp, строка 121 · function

```
FCompositeCorePassProxy * UCompositePassMaterial::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 121–135

```
123 Объявляет — FCompositePassMaterialProxy* Proxy = InFrameAllocator.Create<FCompositePassMaterialProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
124 Записывает в Proxy->Material значение PostProcessMaterial
125 Записывает в Proxy->bStandalone значение InContext.bIsPreprocessing
129 Если (!InContext.bIsPreprocessing)
131   Записывает в InContext.bNeedsSceneTextures значение true
134 Возвращает Proxy
```

<a id="sym-126159"></a>

## FOpenColorIOCompositePassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 16 · prototype

```
FOpenColorIOCompositePassProxy::IMPLEMENT_COMPOSITE_PASS(FOpenColorIOCompositePassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126160"></a>

## FOpenColorIOCompositePassProxy::FOpenColorIOCompositePassProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 18 · function

```
FOpenColorIOCompositePassProxy::FOpenColorIOCompositePassProxy(UE::CompositeCore::FPassInputDeclArray InPassDeclaredInputs,FOpenColorIORenderPassResources && InPassResources)
```

AST · строки 18–23

```
19 Инициализирует — : FCompositeCorePassProxy(MoveTemp(InPassDeclaredInputs)) , PassResources(InPassResources)
21 Пустое тело функции.
```

<a id="sym-126161"></a>

## FOpenColorIOCompositePassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 25 · function

```
UE::CompositeCore::FPassTexture FOpenColorIOCompositePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassContext & PassContext) const
```

AST · строки 25–59

```
27 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeOpenColorIO, "Composite.OpenColorIO")
29 Вызывает check(ValidateInputs(Inputs))
31 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
32 Объявляет — const FScreenPassTexture& Input = Inputs[0].Texture;
33 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
36 Если (!Output.IsValid())
38   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("OcioCompositePass"))
41 Объявляет — EOpenColorIOTransformAlpha TransformAlpha = EOpenColorIOTransformAlpha::None;
42 Если (bInputIsPremultiplied)
44   Записывает в TransformAlpha значение Metadata.bInvertedAlpha ? EOpenColorIOTransformAlpha::InvertUnpremultiply : EOpenColorIOTransformAlpha::Unpremultiply
49 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, InView, Input, Output, PassResources, TransformAlpha )
58 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126162"></a>

## UCompositePassOpenColorIO::UCompositePassOpenColorIO

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 65 · function

```
UCompositePassOpenColorIO::UCompositePassOpenColorIO(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–70

```
66 Инициализирует — : Super(ObjectInitializer) , ColorConversionSettings{} , bInputIsPremultiplied{true}
69 Пустое тело функции.
```

<a id="sym-126163"></a>

## UCompositePassOpenColorIO::~UCompositePassOpenColorIO

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 72 · prototype

```
UCompositePassOpenColorIO::~UCompositePassOpenColorIO()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126164"></a>

## UCompositePassOpenColorIO::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassOpenColorIO.cpp, строка 74 · function

```
FCompositeCorePassProxy * UCompositePassOpenColorIO::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 74–82

```
76 Объявляет — FOpenColorIOCompositePassProxy* Proxy = InFrameAllocator.Create<FOpenColorIOCompositePassProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl }, FOpenColorIORendering::GetRenderPassResources(ColorConversionSettings, GMaxRHIFeatureLevel) );
79 Записывает в Proxy->bInputIsPremultiplied значение bInputIsPremultiplied
81 Возвращает Proxy
```

<a id="sym-126165"></a>

## UE::Composite::FSMAAPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 23 · prototype

```
UE::Composite::FSMAAPassProxy::IMPLEMENT_COMPOSITE_PASS(FSMAAPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126166"></a>

## UE::Composite::FSMAAPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 27 · function

```
FPassTexture UE::Composite::FSMAAPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 27–71

```
29 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeSMAA, "Composite.SMAA")
31 Вызывает check(ValidateInputs(Inputs))
33 Объявляет — FScreenPassTexture Input = Inputs[0].Texture;
34 Объявляет — FResourceMetadata Metadata = Inputs[0].Metadata;
35 Объявляет — const bool bLinearSourceColors = (Metadata.Encoding == EEncoding::Linear);
36 Объявляет — const bool bApplyDisplayTransform = bLinearSourceColors && bDisplayTransform;
38 Если (bApplyDisplayTransform)
41   Объявляет — constexpr bool bIsForward = true;
42   Записывает в Input значение CompositeCore::Private::AddDisplayTransformPass(GraphBuilder, InView, Input, {}, bIsForward)
45 Объявляет — static IConsoleVariable* SMAAQualityCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SMAA.Quality"));
46 Вызывает check(SMAAQualityCVar)
47 Объявляет — int32 Quality = SMAAQualityCVar ? SMAAQualityCVar->GetInt() : static_cast<int32>(ESMAAQuality::MAX);
48 Записывает в Quality значение QualityOverride.Get(Quality)
50 Объявляет — FSMAAInputs SMAAInputs{};
51 Записывает в SMAAInputs.SceneColor значение Input
52 Записывает в SMAAInputs.SceneColorBeforeTonemap значение Inputs[0].Texture
53 Записывает в SMAAInputs.Quality значение static_cast<ESMAAQuality>(FMath::Clamp(Quality, 0, static_cast<int32>(ESMAAQuality::MAX) - 1))
54 Если (!bApplyDisplayTransform)
56   Записывает в SMAAInputs.OverrideOutput значение Inputs.OverrideOutput.IsValid() ? Inputs.OverrideOutput : CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("CompositePassSMAA"))
61 Объявляет — FScreenPassTexture Output = AddSMAAPasses(GraphBuilder, InView, SMAAInputs);
63 Если (bApplyDisplayTransform)
66   Объявляет — constexpr bool bIsForward = false;
67   Записывает в Output значение CompositeCore::Private::AddDisplayTransformPass(GraphBuilder, InView, Output, Inputs.OverrideOutput, bIsForward)
70 Возвращает FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126167"></a>

## UCompositePassSMAA::UCompositePassSMAA

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 82 · function

```
UCompositePassSMAA::UCompositePassSMAA(const FObjectInitializer & ObjectInitializer)
```

AST · строки 82–86

```
83 Инициализирует — : Super(ObjectInitializer) , Quality(5)
85 Пустое тело функции.
```

<a id="sym-126168"></a>

## UCompositePassSMAA::~UCompositePassSMAA

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 88 · prototype

```
UCompositePassSMAA::~UCompositePassSMAA()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126169"></a>

## UCompositePassSMAA::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 90 · function

```
FCompositeCorePassProxy * UCompositePassSMAA::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 90–106

```
92 Объявляет — using namespace UE::Composite;
94 Вызывает UE_CALL_ONCE([&]{ if (ensure(GEngine)) { GEngine->LoadSMAATextures(); } })
101 Объявляет — FSMAAPassProxy* Proxy = InFrameAllocator.Create<FSMAAPassProxy>(UE::CompositeCore::FPassInputDeclArray{ InputDecl });
102 Записывает в Proxy->QualityOverride значение Quality
103 Записывает в Proxy->bDisplayTransform значение bDisplayTransform
105 Возвращает Proxy
```

<a id="sym-126170"></a>

## UCompositePassSMAA::GetProxy::__anon93cb211a0102

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassSMAA.cpp, строка 94 · function

```
UCompositePassSMAA::GetProxy::__anon93cb211a0102
```

Лямбда AST · строки 94–99

```
94 Захват лямбды — [&]
95 Если (ensure(GEngine))
97   Вызывает GEngine->LoadSMAATextures()
```

<a id="sym-126171"></a>

## FCompositePassTransform2DShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 21 · prototype

```
FCompositePassTransform2DShader::DECLARE_GLOBAL_SHADER(FCompositePassTransform2DShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126172"></a>

## FCompositePassTransform2DShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 22 · prototype

```
FCompositePassTransform2DShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassTransform2DShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126173"></a>

## UE::Composite::Private::FTransform2DPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 43 · function

```
FPassTexture UE::Composite::Private::FTransform2DPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 43–89

```
45 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeTransform2D, "Composite.Transform2D")
47 Вызывает check(ValidateInputs(Inputs))
49 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
50 Объявляет — const FScreenPassTexture& Input = Inputs[0].Texture;
51 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
54 Если (!Output.IsValid())
56   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("Transform2DCompositePass"))
59 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
60 Объявляет — FCompositePassTransform2DShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassTransform2DShader::FParameters>();
61 Объявляет — FRHISamplerState* InputSampler = Metadata.GetSamplerState();
62 Записывает в Parameters->Input значение GetScreenPassTextureInput(Input, InputSampler)
63 Записывает в Parameters->SvPositionToOutputViewportUV значение FScreenTransform::ChangeTextureBasisFromTo( FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV)
67 Записывает в Parameters->OutputViewportUVToInputTextureUV значение FScreenTransform::ChangeTextureBasisFromTo( FScreenPassTextureViewport(Input), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV)
71 Записывает в Parameters->ScaleUV значение ScaleUV
72 Записывает в Parameters->Translation значение Translation
73 Записывает в Parameters->RotationRadians значение RotationRadians
74 Записывает в Parameters->Pivot значение Pivot
75 Записывает в Parameters->AspectRatio значение AspectRatio
76 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
78 Объявляет — TShaderMapRef<FCompositePassTransform2DShader> PixelShader(GlobalShaderMap);
79 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Transform2D (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
88 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126174"></a>

## UCompositePassTransform2D::UCompositePassTransform2D

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 92 · function

```
UCompositePassTransform2D::UCompositePassTransform2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 92–105

```
93 Инициализирует — : Super(ObjectInitializer) , Pivot(0.5f, 0.5f) , ScaleMode(ECompositePassScaleMode::Automatic) , ContainerAspectRatio(16.0f, 9.0f) , ContentAspectRatio(16.0f, 9.0f) , bScaleSingleAxis(true) , UnpadPixels(FIntPoint::ZeroValue) , ManualScale(1.0f, 1.0f) , bRemoveOverscan(false) , RotationAngle(0.0f) , Translation(FVector2f::ZeroVector)
104 Пустое тело функции.
```

<a id="sym-126175"></a>

## UCompositePassTransform2D::~UCompositePassTransform2D

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 107 · prototype

```
UCompositePassTransform2D::~UCompositePassTransform2D()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126176"></a>

## UCompositePassTransform2D::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 109 · function

```
FCompositeCorePassProxy * UCompositePassTransform2D::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 109–130

```
111 Объявляет — using namespace UE::Composite::Private;
114 Объявляет — const FVector2f ScaleUV = CachedScaleUV.IsSet() ? CachedScaleUV.GetValue() : CalculateScale();
115 Вызывает CachedScaleUV.Reset()
117 Объявляет — FTransform2DPassProxy* Proxy = InFrameAllocator.Create<FTransform2DPassProxy>(FPassInputDeclArray{ InputDecl });
118 Записывает в Proxy->ScaleUV значение ScaleUV
119 Записывает в Proxy->Translation значение Translation
120 Записывает в Proxy->RotationRadians значение -FMath::DegreesToRadians(RotationAngle)
121 Записывает в Proxy->Pivot значение Pivot
124 Объявляет — const FIntVector2 TextureSize = GetPlateTextureSize();
125 Записывает в Proxy->AspectRatio значение (TextureSize.X > 0 && TextureSize.Y > 0) ? static_cast<float>(TextureSize.X) / TextureSize.Y : 1.0f
129 Возвращает Proxy
```

<a id="sym-126177"></a>

## UCompositePassTransform2D::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 132 · function

```
bool UCompositePassTransform2D::GetIsActive() const
```

AST · строки 132–143

```
134 Записывает в CachedScaleUV значение CalculateScale()
136 Объявляет — const bool bHasScale = !CachedScaleUV.GetValue().Equals(FVector2f::One(), UE_SMALL_NUMBER);
137 Объявляет — const bool bHasRotation = !FMath::IsNearlyZero(RotationAngle, UE_SMALL_NUMBER);
138 Объявляет — const bool bHasTranslation = !Translation.IsNearlyZero(UE_SMALL_NUMBER);
140 Возвращает GetIsEnabled() && (ScaleMode != ECompositePassScaleMode::None || bRemoveOverscan || bHasRotation || bHasTranslation) && (bHasScale || bHasRotation || bHasTranslation)
```

<a id="sym-126178"></a>

## UCompositePassTransform2D::CalculateScale

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 145 · function

```
FVector2f UCompositePassTransform2D::CalculateScale() const
```

AST · строки 145–229

```
147 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
148 Объявляет — UCameraComponent* CameraComponent = nullptr;
150 Если (CompositeActor)
152   Записывает в CameraComponent значение CompositeActor->GetCameraComponent()
155 Объявляет — FVector2f ScaleUV = FVector2f::One();
157 Объявляет — auto ApplyAspectRatioScaleFn = [this, &ScaleUV](float ContainerAR, float ContentAR) { if (ContainerAR > ContentAR) { const float Factor = (ContainerAR != 0.0f) ? ContentAR / ContainerAR : 0.0f; ScaleUV *= FVector2f(Factor, bScaleSingleAxis ? 1.0f : Factor); } else if (ContainerAR < ContentAR) { const float Factor = (ContentAR != 0.0f) ? ContainerAR / ContentAR : 0.0f; ScaleUV *= FVector2f(bScaleSingleAxis ? 1.0f : Factor, Factor); } };
174 Объявляет — const FIntVector2 TextureSize = (ScaleMode == ECompositePassScaleMode::Automatic || ScaleMode == ECompositePassScaleMode::Unpad) ? GetPlateTextureSize() : FIntVector2::ZeroValue;
178 Выбор ветви — switch (ScaleMode)
180   Ветка ECompositePassScaleMode::None
181     Выходит из ближайшего цикла или switch — break;
182   Ветка ECompositePassScaleMode::Automatic
184     Если (TextureSize.X > 0 && TextureSize.Y > 0)
186       Объявляет — const float ContainerAR = FMath::SafeDivide(TextureSize.X, static_cast<float>(TextureSize.Y));
187       Объявляет — const float ContentAR = CameraComponent ? CameraComponent->AspectRatio : ContainerAR;
189       Вызывает ApplyAspectRatioScaleFn(ContainerAR, ContentAR)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ECompositePassScaleMode::AspectRatio
195     Объявляет — const float ContainerAR = FMath::SafeDivide(ContainerAspectRatio.X, ContainerAspectRatio.Y);
196     Объявляет — const float ContentAR = FMath::SafeDivide(ContentAspectRatio.X, ContentAspectRatio.Y);
198     Вызывает ApplyAspectRatioScaleFn(ContainerAR, ContentAR)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка ECompositePassScaleMode::Unpad
203     Если (TextureSize.X > 2 * UnpadPixels.X && TextureSize.X > 0)
205       Обновляет ScaleUV.X операцией *= с static_cast<float>(TextureSize.X - 2 * UnpadPixels.X) / TextureSize.X
207     Если (TextureSize.Y > 2 * UnpadPixels.Y && TextureSize.Y > 0)
209       Обновляет ScaleUV.Y операцией *= с static_cast<float>(TextureSize.Y - 2 * UnpadPixels.Y) / TextureSize.Y
212     Выходит из ближайшего цикла или switch — break;
213   Ветка ECompositePassScaleMode::Manual
214     Записывает в ScaleUV.X значение FMath::SafeDivide(ScaleUV.X, ManualScale.X)
215     Записывает в ScaleUV.Y значение FMath::SafeDivide(ScaleUV.Y, ManualScale.Y)
216     Выходит из ближайшего цикла или switch — break;
218   Ветка default
219     Вызывает checkNoEntry()
220     Выходит из ближайшего цикла или switch — break;
221 Операция — ;
223 Если (bRemoveOverscan && CameraComponent && CameraComponent->bCropOverscan)
225   Обновляет ScaleUV операцией *= с 1.0f + CameraComponent->Overscan
228 Возвращает ScaleUV
```

<a id="sym-126179"></a>

## UCompositePassTransform2D::CalculateScale::__anond8ff000a0102

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 158 · function

```
UCompositePassTransform2D::CalculateScale::__anond8ff000a0102(float ContainerAR, float ContentAR)
```

Лямбда AST · строки 158–171

```
157 Захват лямбды — [this, &ScaleUV]
159 Если (ContainerAR > ContentAR)
161   Объявляет — const float Factor = (ContainerAR != 0.0f) ? ContentAR / ContainerAR : 0.0f;
163   Обновляет ScaleUV операцией *= с FVector2f(Factor, bScaleSingleAxis ? 1.0f : Factor)
165 Иначе
165   Если (ContainerAR < ContentAR)
167     Объявляет — const float Factor = (ContentAR != 0.0f) ? ContainerAR / ContentAR : 0.0f;
169     Обновляет ScaleUV операцией *= с FVector2f(bScaleSingleAxis ? 1.0f : Factor, Factor)
```

<a id="sym-126180"></a>

## UCompositePassTransform2D::GetPlateTextureSize

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTransform2D.cpp, строка 231 · function

```
FIntVector2 UCompositePassTransform2D::GetPlateTextureSize() const
```

AST · строки 231–257

```
233 Если (const UCompositeLayerPlate* PlateLayer = GetTypedOuter<UCompositeLayerPlate>())
235   Если (IsValid(PlateLayer->Texture))
237     Если (const UMediaTexture* MediaTexture = Cast<UMediaTexture>(PlateLayer->Texture))
239       Возвращает FIntVector2(MediaTexture->GetWidth(), MediaTexture->GetHeight())
241     Иначе
241       Если (const UTexture2D* Texture2D = Cast<UTexture2D>(PlateLayer->Texture))
243         Возвращает FIntVector2(Texture2D->GetSizeX(), Texture2D->GetSizeY())
245       Иначе
245         Если (const UTexture2DDynamic* Texture2DDynamic = Cast<UTexture2DDynamic>(PlateLayer->Texture))
247           Возвращает FIntVector2(Texture2DDynamic->SizeX, Texture2DDynamic->SizeY)
249         Иначе
249           Если (const UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(PlateLayer->Texture))
251             Возвращает FIntVector2(RenderTarget2D->SizeX, RenderTarget2D->SizeY)
256 Возвращает FIntVector2::ZeroValue
```

<a id="sym-126181"></a>

## FCompositePassTranslucencyShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 16 · prototype

```
FCompositePassTranslucencyShader::DECLARE_GLOBAL_SHADER(FCompositePassTranslucencyShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-126182"></a>

## FCompositePassTranslucencyShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 17 · prototype

```
FCompositePassTranslucencyShader::SHADER_USE_PARAMETER_STRUCT(FCompositePassTranslucencyShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-126183"></a>

## UE::Composite::Private::FTranslucencyPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 38 · function

```
FPassTexture UE::Composite::Private::FTranslucencyPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 38–77

```
40 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeTranslucency, "Composite.Translucency")
42 Вызывает check(ValidateInputs(Inputs))
44 Объявляет — const UE::CompositeCore::FResourceMetadata& Metadata = Inputs[0].Metadata;
45 Объявляет — const FScreenPassTexture& InputTexture = Inputs[0].Texture;
46 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
48 Если (!Output.IsValid())
50   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, InputTexture.Texture->Desc, TEXT("TranslucencyCompositePass"))
53 Объявляет — FRHISamplerState* InputSampler = Metadata.GetSamplerState();
54 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
55 Объявляет — FCompositePassTranslucencyShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePassTranslucencyShader::FParameters>();
56 Записывает в Parameters->Input значение GetScreenPassTextureInput(InputTexture, InputSampler)
57 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(InputTexture), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
60 Записывает в Parameters->PremultOp значение static_cast<uint32>(PremultOp)
61 Записывает в Parameters->Fade значение Fade
62 Записывает в Parameters->OverrideOutputAlpha значение static_cast<uint32>(OverrideOutputAlpha)
63 Записывает в Parameters->bInvertedAlpha значение static_cast<uint32>(Metadata.bInvertedAlpha)
64 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
66 Объявляет — TShaderMapRef<FCompositePassTranslucencyShader> PixelShader(GlobalShaderMap);
67 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.Translucency (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
76 Возвращает UE::CompositeCore::FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-126184"></a>

## UCompositePassTranslucency::UCompositePassTranslucency

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 82 · function

```
UCompositePassTranslucency::UCompositePassTranslucency(const FObjectInitializer & ObjectInitializer)
```

AST · строки 82–88

```
83 Инициализирует — : Super(ObjectInitializer) , PremultOp{ ECompositeAlphaPremultiplication::None } , Fade{ 1.0f } , OverrideOutputAlpha{ ECompositeAlphaOverride::None }
87 Пустое тело функции.
```

<a id="sym-126185"></a>

## UCompositePassTranslucency::~UCompositePassTranslucency

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 90 · prototype

```
UCompositePassTranslucency::~UCompositePassTranslucency()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126186"></a>

## UCompositePassTranslucency::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Passes/CompositePassTranslucency.cpp, строка 92 · function

```
FCompositeCorePassProxy * UCompositePassTranslucency::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 92–102

```
94 Объявляет — using namespace UE::Composite::Private;
96 Объявляет — FTranslucencyPassProxy* Proxy = InFrameAllocator.Create<FTranslucencyPassProxy>(FPassInputDeclArray{ InputDecl });
97 Записывает в Proxy->PremultOp значение PremultOp
98 Записывает в Proxy->Fade значение Fade
99 Записывает в Proxy->OverrideOutputAlpha значение OverrideOutputAlpha
101 Возвращает Proxy
```

<a id="sym-126187"></a>

## UE::Composite::Tests::Blur::BlurUniformCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 39 · function

```
FLinearColor UE::Composite::Tests::Blur::BlurUniformCPU(FLinearColor In)
```

AST · строки 39–42

```
41 Возвращает In
```

<a id="sym-126188"></a>

## UE::Composite::Tests::FCompositeBlurPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeBlurPassTest,"Composite.UnitTests.BlurPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeBlurPassTest::RunTest(const FString & Parameter)
```

AST · строки 66–184

```
68 Объявляет — using namespace UE::Composite::Private;
69 Объявляет — using namespace UE::CompositeCore;
70 Объявляет — using namespace Blur;
72 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
74 Объявляет — TArray<FLinearColor> ResultRDG;
75 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
77 Объявляет — TArray<FCompositePassBlurProxy> Proxies;
78 Вызывает Proxies.Reserve(NumScenarios)
79 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
81   Объявляет — const FBlurScenario& S = GScenarios[i];
82   Объявляет — FCompositePassBlurProxy Proxy(GetDefaultInputDeclArray());
83   Записывает в Proxy.Radius значение S.Radius
84   Записывает в Proxy.bAlphaOnly значение S.bAlphaOnly
85   Вызывает Proxies.Emplace(MoveTemp(Proxy))
88 Объявляет — FCompositeTestView TestView;
89 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FBlurScenario& S = GScenarios[i]; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurTest.Output")); { FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.Input; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
170 Объявляет — constexpr float Tolerance = 5e-4f;
171 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
173   Объявляет — const FBlurScenario& S = GScenarios[i];
174   Объявляет — const FLinearColor Expected = BlurUniformCPU(S.Input);
175   Объявляет — const FLinearColor& Actual = ResultRDG[i];
177   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
178   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
179   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
180   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
183 Возвращает true
```

<a id="sym-126189"></a>

## UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 91 · function

```
UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 91–165

```
90 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
92 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
94 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
96   Объявляет — const FBlurScenario& S = GScenarios[i];
98   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
101   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurTest.Input"));
103   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
106   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurTest.Output"));
109   Объявляет — FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>();
110   Записывает в Params->InputTexture значение InputTexture
112   Объявляет — const FLinearColor PixelValue = S.Input;
113   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
132   Объявляет — FPassInputArray Inputs;
134   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
135   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
136   Записывает в In.Metadata.Filter значение SF_Point
138   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
141   Объявляет — FPassContext PassContext;
142   Записывает в PassContext.OutputViewRect значение PixelRect
144   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
147   Объявляет — FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>();
148   Записывает в Params->OutputTexture значение OutputTexture
150   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
151   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126190"></a>

## UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102::__anoned5b4e910202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 117 · function

```
UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102::__anoned5b4e910202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 117–129

```
116 Захват лямбды — [PixelValue, Params]
118 Объявляет — uint32 Stride = 0;
119 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
120 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
122   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
123   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
125     Записывает в RowPtr[Col] значение PixelValue
128 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126191"></a>

## UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102::__anoned5b4e910302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 155 · function

```
UE::Composite::Tests::FCompositeBlurPassTest::RunTest::__anoned5b4e910102::__anoned5b4e910302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 155–162

```
154 Захват лямбды — [ResultPtr, Params]
156 Объявляет — uint32 Stride = 0;
157 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
158 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
160 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor))
161 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126192"></a>

## UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeBlurStepPassTest,"Composite.UnitTests.BlurPassStep",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest(const FString & Parameter)
```

AST · строки 199–318

```
201 Объявляет — using namespace UE::Composite::Private;
202 Объявляет — using namespace UE::CompositeCore;
207 Объявляет — static constexpr int32 ReadCols[4] = { 0, 31, 32, 63 };
208 Объявляет — static constexpr int32 BlurRadius = 4;
210 Объявляет — TArray<FLinearColor> ResultRDG;
211 Вызывает ResultRDG.SetNumZeroed(4)
213 Объявляет — FCompositePassBlurProxy BlurProxy(GetDefaultInputDeclArray());
214 Записывает в BlurProxy.Radius значение FIntPoint(BlurRadius, BlurRadius)
215 Записывает в BlurProxy.bAlphaOnly значение false
217 Объявляет — FCompositeTestView TestView;
218 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, Proxy = MoveTemp(BlurProxy)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); const int32 CenterRow = GTestViewSize.Y / 2; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurStepTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurStepTest.Output")); // Upload: left half (cols 0-31) = black, right half (cols 32-63) = white. { FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>(); Params->InputTexture = InputTexture; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurStepTest.Upload"), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Bilinear; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxy.Add(GraphBuilder, View, Inputs, PassContext); for (int32 i = 0; i < 4; ++i) { FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; const int32 Col = ReadCols[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurStepTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params, CenterRow, Col](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } })
297 Объявляет — constexpr float Tol = 2e-3f;
299 Объявляет — const FLinearColor& BlackFarField = ResultRDG[0];
300 Объявляет — const FLinearColor& BlackBoundary = ResultRDG[1];
301 Объявляет — const FLinearColor& WhiteBoundary = ResultRDG[2];
302 Объявляет — const FLinearColor& WhiteFarField = ResultRDG[3];
305 Вызывает UTEST_TRUE("BlackFarField is black", BlackFarField.R < Tol)
306 Вызывает UTEST_TRUE("WhiteFarField is white", WhiteFarField.R > 1.0f - Tol)
309 Вызывает UTEST_TRUE("BlackBoundary is non-zero", BlackBoundary.R > Tol)
310 Вызывает UTEST_TRUE("BlackBoundary is non-one", BlackBoundary.R < 1.0f - Tol)
311 Вызывает UTEST_TRUE("WhiteBoundary is non-zero", WhiteBoundary.R > Tol)
312 Вызывает UTEST_TRUE("WhiteBoundary is non-one", WhiteBoundary.R < 1.0f - Tol)
315 Вызывает UTEST_EQUAL_TOLERANCE("BoundarySum", BlackBoundary.R + WhiteBoundary.R, 1.0f, Tol)
317 Возвращает true
```

<a id="sym-126193"></a>

## UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 220 · function

```
UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 220–294

```
219 Захват лямбды — [&ResultRDG, Proxy = MoveTemp(BlurProxy)]
221 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
222 Объявляет — const int32 CenterRow = GTestViewSize.Y / 2;
224 Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
227 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurStepTest.Input"));
229 Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
232 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurStepTest.Output"));
236 Объявляет — FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>();
237 Записывает в Params->InputTexture значение InputTexture
239 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurStepTest.Upload"), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
260 Объявляет — FPassInputArray Inputs;
262 Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
263 Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
264 Записывает в In.Metadata.Filter значение SF_Bilinear
266 Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
269 Объявляет — FPassContext PassContext;
270 Записывает в PassContext.OutputViewRect значение PixelRect
272 Вызывает Proxy.Add(GraphBuilder, View, Inputs, PassContext)
274 Цикл — for (int32 i = 0; i < 4; ++i)
276   Объявляет — FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>();
277   Записывает в Params->OutputTexture значение OutputTexture
279   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
280   Объявляет — const int32 Col = ReadCols[i];
281   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurStepTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params, CenterRow, Col](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126194"></a>

## UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402::__anoned5b4e910502

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 243 · function

```
UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402::__anoned5b4e910502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 243–257

```
242 Захват лямбды — [Params]
244 Объявляет — uint32 Stride = 0;
245 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
246 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
248   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
249   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
251     Записывает в RowPtr[Col] значение (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
256 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126195"></a>

## UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402::__anoned5b4e910602

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 285 · function

```
UE::Composite::Tests::FCompositeBlurStepPassTest::RunTest::__anoned5b4e910402::__anoned5b4e910602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [ResultPtr, Params, CenterRow, Col]
286 Объявляет — uint32 Stride = 0;
287 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
288 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride);
290 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor))
291 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126196"></a>

## UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 333 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeBlurAlphaOnlyPassTest,"Composite.UnitTests.BlurPassAlphaOnly",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest(const FString & Parameter)
```

AST · строки 333–452

```
335 Объявляет — using namespace UE::Composite::Private;
336 Объявляет — using namespace UE::CompositeCore;
338 Объявляет — static constexpr int32 ReadCols[4] = { 0, 31, 32, 63 };
339 Объявляет — static constexpr int32 BlurRadius = 4;
341 Объявляет — TArray<FLinearColor> ResultRDG;
342 Вызывает ResultRDG.SetNumZeroed(4)
344 Объявляет — FCompositePassBlurProxy BlurProxy(GetDefaultInputDeclArray());
345 Записывает в BlurProxy.Radius значение FIntPoint(BlurRadius, BlurRadius)
346 Записывает в BlurProxy.bAlphaOnly значение true
348 Объявляет — FCompositeTestView TestView;
349 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, Proxy = MoveTemp(BlurProxy)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); const int32 CenterRow = GTestViewSize.Y / 2; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurAlphaOnlyTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurAlphaOnlyTest.Output")); // Upload: left half (cols 0-31) = black (0,0,0,0), right half (cols 32-63) = white (1,1,1,1). { FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>(); Params->InputTexture = InputTexture; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurAlphaOnlyTest.Upload"), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Bilinear; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxy.Add(GraphBuilder, View, Inputs, PassContext); for (int32 i = 0; i < 4; ++i) { FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; const int32 Col = ReadCols[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("BlurAlphaOnlyTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params, CenterRow, Col](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } })
428 Объявляет — constexpr float Tol = 2e-3f;
430 Объявляет — const FLinearColor& BlackFarField = ResultRDG[0];
431 Объявляет — const FLinearColor& BlackBoundary = ResultRDG[1];
432 Объявляет — const FLinearColor& WhiteBoundary = ResultRDG[2];
433 Объявляет — const FLinearColor& WhiteFarField = ResultRDG[3];
436 Вызывает UTEST_TRUE("BlackFarField.R is black", BlackFarField.R < Tol)
437 Вызывает UTEST_TRUE("BlackFarField.A is zero", BlackFarField.A < Tol)
438 Вызывает UTEST_TRUE("WhiteFarField.R is white", WhiteFarField.R > 1.0f - Tol)
439 Вызывает UTEST_TRUE("WhiteFarField.A is one", WhiteFarField.A > 1.0f - Tol)
442 Вызывает UTEST_TRUE("BlackBoundary.R is not blurred", BlackBoundary.R < Tol)
443 Вызывает UTEST_TRUE("WhiteBoundary.R is not blurred", WhiteBoundary.R > 1.0f - Tol)
446 Вызывает UTEST_TRUE("BlackBoundary.A is non-zero", BlackBoundary.A > Tol)
447 Вызывает UTEST_TRUE("BlackBoundary.A is non-one", BlackBoundary.A < 1.0f - Tol)
448 Вызывает UTEST_TRUE("WhiteBoundary.A is non-zero", WhiteBoundary.A > Tol)
449 Вызывает UTEST_TRUE("WhiteBoundary.A is non-one", WhiteBoundary.A < 1.0f - Tol)
451 Возвращает true
```

<a id="sym-126197"></a>

## UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 351 · function

```
UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 351–425

```
350 Захват лямбды — [&ResultRDG, Proxy = MoveTemp(BlurProxy)]
352 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
353 Объявляет — const int32 CenterRow = GTestViewSize.Y / 2;
355 Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
358 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("BlurAlphaOnlyTest.Input"));
360 Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
363 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("BlurAlphaOnlyTest.Output"));
367 Объявляет — FBlurTestUploadParameters* Params = GraphBuilder.AllocParameters<FBlurTestUploadParameters>();
368 Записывает в Params->InputTexture значение InputTexture
370 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurAlphaOnlyTest.Upload"), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
391 Объявляет — FPassInputArray Inputs;
393 Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
394 Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
395 Записывает в In.Metadata.Filter значение SF_Bilinear
397 Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
400 Объявляет — FPassContext PassContext;
401 Записывает в PassContext.OutputViewRect значение PixelRect
403 Вызывает Proxy.Add(GraphBuilder, View, Inputs, PassContext)
405 Цикл — for (int32 i = 0; i < 4; ++i)
407   Объявляет — FBlurTestDownloadParameters* Params = GraphBuilder.AllocParameters<FBlurTestDownloadParameters>();
408   Записывает в Params->OutputTexture значение OutputTexture
410   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
411   Объявляет — const int32 Col = ReadCols[i];
412   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BlurAlphaOnlyTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params, CenterRow, Col](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126198"></a>

## UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702::__anoned5b4e910802

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 374 · function

```
UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702::__anoned5b4e910802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 374–388

```
373 Захват лямбды — [Params]
375 Объявляет — uint32 Stride = 0;
376 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
377 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
379   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
380   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
382     Записывает в RowPtr[Col] значение (Col < GTestViewSize.X / 2) ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
387 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126199"></a>

## UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702::__anoned5b4e910902

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassBlurTest.cpp, строка 416 · function

```
UE::Composite::Tests::FCompositeBlurAlphaOnlyPassTest::RunTest::__anoned5b4e910702::__anoned5b4e910902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 416–423

```
415 Захват лямбды — [ResultPtr, Params, CenterRow, Col]
417 Объявляет — uint32 Stride = 0;
418 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
419 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + CenterRow * Stride);
421 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[Col], sizeof(FLinearColor))
422 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126200"></a>

## UE::Composite::Tests::ColorGrading::ColorGradingIdentityCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 36 · function

```
FLinearColor UE::Composite::Tests::ColorGrading::ColorGradingIdentityCPU(FLinearColor In)
```

AST · строки 36–39

```
38 Возвращает In
```

<a id="sym-126201"></a>

## UE::Composite::Tests::ColorGrading::ColorGradingShadowOffsetCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 43 · function

```
FLinearColor UE::Composite::Tests::ColorGrading::ColorGradingShadowOffsetCPU(FLinearColor In,float Offset)
```

Возвращает результат FLinearColor с аргументами In.R + Offset, In.G + Offset, In.B + Offset, In.A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FLinearColor(In.R + Offset, In.G + Offset, In.B + Offset, In.A)
```

<a id="sym-126202"></a>

## UE::Composite::Tests::ColorGrading::ColorGradingCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 74 · function

```
FLinearColor UE::Composite::Tests::ColorGrading::ColorGradingCPU(const FColorGradingScenario & S)
```

AST · строки 74–81

```
76 Если (S.GlobalOffsetW != 0.0f)
78   Возвращает ColorGradingShadowOffsetCPU(S.Input, S.GlobalOffsetW)
80 Возвращает ColorGradingIdentityCPU(S.Input)
```

<a id="sym-126203"></a>

## UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 90 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeColorGradingPassTest,"Composite.UnitTests.ColorGradingPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest(const FString & Parameter)
```

AST · строки 90–208

```
92 Объявляет — using namespace UE::Composite::Private;
93 Объявляет — using namespace UE::CompositeCore;
94 Объявляет — using namespace ColorGrading;
96 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
98 Объявляет — TArray<FLinearColor> ResultRDG;
99 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
101 Объявляет — TArray<FColorGradingCompositePassProxy> Proxies;
102 Вызывает Proxies.Reserve(NumScenarios)
103 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
105   Объявляет — const FColorGradingScenario& S = GScenarios[i];
106   Объявляет — FColorGradingCompositePassProxy Proxy(GetDefaultInputDeclArray());
107   Записывает в Proxy.bInputIsPremultiplied значение S.bInputIsPremultiplied
108   Если (S.GlobalOffsetW != 0.0f)
110     Записывает в Proxy.ColorGradingSettings.Global.Offset значение FVector4(0.0, 0.0, 0.0, static_cast<double>(S.GlobalOffsetW))
112   Вызывает Proxies.Emplace(MoveTemp(Proxy))
115 Объявляет — FCompositeTestView TestView;
116 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FColorGradingScenario& S = GScenarios[i]; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("ColorGradingTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("ColorGradingTest.Output")); { FColorGradingTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorGradingTestUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.Input; GraphBuilder.AddPass( RDG_EVENT_NAME("ColorGradingTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FColorGradingTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorGradingTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("ColorGradingTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
194 Объявляет — constexpr float Tolerance = 1e-4f;
195 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
197   Объявляет — const FColorGradingScenario& S = GScenarios[i];
198   Объявляет — const FLinearColor Expected = ColorGradingCPU(S);
199   Объявляет — const FLinearColor& Actual = ResultRDG[i];
201   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
202   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
203   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
204   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
207 Возвращает true
```

<a id="sym-126204"></a>

## UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 118 · function

```
UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 118–192

```
117 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
119 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
121 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
123   Объявляет — const FColorGradingScenario& S = GScenarios[i];
125   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
128   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("ColorGradingTest.Input"));
130   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
133   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("ColorGradingTest.Output"));
136   Объявляет — FColorGradingTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorGradingTestUploadParameters>();
137   Записывает в Params->InputTexture значение InputTexture
139   Объявляет — const FLinearColor PixelValue = S.Input;
140   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorGradingTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
159   Объявляет — FPassInputArray Inputs;
161   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
162   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
163   Записывает в In.Metadata.Filter значение SF_Point
165   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
168   Объявляет — FPassContext PassContext;
169   Записывает в PassContext.OutputViewRect значение PixelRect
171   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
174   Объявляет — FColorGradingTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorGradingTestDownloadParameters>();
175   Записывает в Params->OutputTexture значение OutputTexture
177   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
178   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorGradingTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126205"></a>

## UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102::__anon3d246df70202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 144 · function

```
UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102::__anon3d246df70202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 144–156

```
143 Захват лямбды — [PixelValue, Params]
145 Объявляет — uint32 Stride = 0;
146 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
147 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
149   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
150   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
152     Записывает в RowPtr[Col] значение PixelValue
155 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126206"></a>

## UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102::__anon3d246df70302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorGradingTest.cpp, строка 182 · function

```
UE::Composite::Tests::FCompositeColorGradingPassTest::RunTest::__anon3d246df70102::__anon3d246df70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 182–189

```
181 Захват лямбды — [ResultPtr, Params]
183 Объявляет — uint32 Stride = 0;
184 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
185 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
187 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor))
188 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126207"></a>

## UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 61 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeColorKeyerPassTest,"Composite.UnitTests.ColorKeyerPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest(const FString & Parameter)
```

AST · строки 61–185

```
63 Объявляет — using namespace UE::Composite::Private;
64 Объявляет — using namespace UE::CompositeCore;
65 Объявляет — using namespace ColorKeyer;
67 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
69 Объявляет — TArray<FLinearColor> ResultRDG;
70 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
72 Объявляет — TArray<FCompositePassColorKeyerProxy> Proxies;
73 Вызывает Proxies.Reserve(NumScenarios)
74 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
76   Объявляет — const FColorKeyerScenario& S = GScenarios[i];
77   Объявляет — FCompositePassColorKeyerProxy Proxy(GetDefaultInputDeclArray());
78   Записывает в Proxy.ScreenType значение ECompositeColorKeyerScreenType::Green
79   Записывает в Proxy.KeyColor значение S.KeyColor
80   Записывает в Proxy.Params0 значение FVector4f(S.RedWeight, 0.5f, S.BlueWeight, 0.0f)
81   Записывает в Proxy.Params1 значение FVector4f(S.AlphaMin, S.AlphaMax, 0.0f, 0.0f)
82   Записывает в Proxy.Visualization значение ECompositeColorKeyerVisualization::Key
83   Записывает в Proxy.bPreserveVignetteAfterKey значение false
84   Записывает в Proxy.DenoiseMethod значение ECompositeDenoiseMethod::None
85   Записывает в Proxy.bDespillOnly значение false
86   Записывает в Proxy.bInvertAlpha значение S.bInvertAlpha
87   Вызывает Proxies.Emplace(MoveTemp(Proxy))
90 Объявляет — FCompositeTestView TestView;
91 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FColorKeyerScenario& S = GScenarios[i]; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("ColorKeyerTest.Input")); // Output needs RenderTargetable + UAV flags. const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("ColorKeyerTest.Output")); { FColorKeyerTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.Input; GraphBuilder.AddPass( RDG_EVENT_NAME("ColorKeyerTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FColorKeyerTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("ColorKeyerTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
171 Объявляет — constexpr float Tolerance = 1e-4f;
172 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
174   Объявляет — const FColorKeyerScenario& S = GScenarios[i];
175   Объявляет — const FLinearColor& Expected = S.Expected;
176   Объявляет — const FLinearColor& Actual = ResultRDG[i];
178   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
179   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
180   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
181   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
184 Возвращает true
```

<a id="sym-126208"></a>

## UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 93 · function

```
UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 93–169

```
92 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
94 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
96 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
98   Объявляет — const FColorKeyerScenario& S = GScenarios[i];
100   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
103   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("ColorKeyerTest.Input"));
106   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV);
110   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("ColorKeyerTest.Output"));
113   Объявляет — FColorKeyerTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestUploadParameters>();
114   Записывает в Params->InputTexture значение InputTexture
116   Объявляет — const FLinearColor PixelValue = S.Input;
117   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorKeyerTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
136   Объявляет — FPassInputArray Inputs;
138   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
139   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
140   Записывает в In.Metadata.Filter значение SF_Point
142   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
145   Объявляет — FPassContext PassContext;
146   Записывает в PassContext.OutputViewRect значение PixelRect
148   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
151   Объявляет — FColorKeyerTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestDownloadParameters>();
152   Записывает в Params->OutputTexture значение OutputTexture
154   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
155   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorKeyerTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126209"></a>

## UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102::__anondc54ca7b0202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 121 · function

```
UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102::__anondc54ca7b0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 121–133

```
120 Захват лямбды — [PixelValue, Params]
122 Объявляет — uint32 Stride = 0;
123 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
124 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
126   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
127   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
129     Записывает в RowPtr[Col] значение PixelValue
132 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126210"></a>

## UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102::__anondc54ca7b0302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 159 · function

```
UE::Composite::Tests::FCompositeColorKeyerPassTest::RunTest::__anondc54ca7b0102::__anondc54ca7b0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 159–166

```
158 Захват лямбды — [ResultPtr, Params]
160 Объявляет — uint32 Stride = 0;
161 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
162 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
164 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor))
165 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126211"></a>

## UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeLumaKeyerPassTest,"Composite.UnitTests.LumaKeyerPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest(const FString & Parameter)
```

AST · строки 230–350

```
232 Объявляет — using namespace UE::Composite::Private;
233 Объявляет — using namespace UE::CompositeCore;
234 Объявляет — using namespace LumaKeyer;
236 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
238 Объявляет — TArray<FLinearColor> ResultRDG;
239 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
241 Объявляет — TArray<FCompositePassColorKeyerProxy> Proxies;
242 Вызывает Proxies.Reserve(NumScenarios)
243 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
245   Объявляет — const FLumaKeyerScenario& S = GScenarios[i];
246   Объявляет — FCompositePassColorKeyerProxy Proxy(GetDefaultInputDeclArray());
247   Записывает в Proxy.KeyerMode значение ECompositeColorKeyerMode::Luma
249   Записывает в Proxy.Params1 значение FVector4f(S.LumaRange.X, S.LumaRange.Y, 0.0f, 0.0f)
250   Записывает в Proxy.Visualization значение ECompositeColorKeyerVisualization::Key
251   Записывает в Proxy.bInvertAlpha значение S.bInvertAlpha
252   Записывает в Proxy.bDisplaySpaceLuminance значение S.bDisplaySpaceLuminance
253   Вызывает Proxies.Emplace(MoveTemp(Proxy))
256 Объявляет — FCompositeTestView TestView;
257 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FLumaKeyerScenario& S = GScenarios[i]; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("LumaKeyerTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("LumaKeyerTest.Output")); { FColorKeyerTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.Input; GraphBuilder.AddPass( RDG_EVENT_NAME("LumaKeyerTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FColorKeyerTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("LumaKeyerTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
336 Объявляет — constexpr float Tolerance = 1e-4f;
337 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
339   Объявляет — const FLumaKeyerScenario& S = GScenarios[i];
340   Объявляет — const FLinearColor& Expected = S.Expected;
341   Объявляет — const FLinearColor& Actual = ResultRDG[i];
343   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
344   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
345   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
346   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
349 Возвращает true
```

<a id="sym-126212"></a>

## UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 259 · function

```
UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 259–334

```
258 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
260 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
262 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
264   Объявляет — const FLumaKeyerScenario& S = GScenarios[i];
266   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
269   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("LumaKeyerTest.Input"));
271   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV);
275   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("LumaKeyerTest.Output"));
278   Объявляет — FColorKeyerTestUploadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestUploadParameters>();
279   Записывает в Params->InputTexture значение InputTexture
281   Объявляет — const FLinearColor PixelValue = S.Input;
282   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LumaKeyerTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
301   Объявляет — FPassInputArray Inputs;
303   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
304   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
305   Записывает в In.Metadata.Filter значение SF_Point
307   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
310   Объявляет — FPassContext PassContext;
311   Записывает в PassContext.OutputViewRect значение PixelRect
313   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
316   Объявляет — FColorKeyerTestDownloadParameters* Params = GraphBuilder.AllocParameters<FColorKeyerTestDownloadParameters>();
317   Записывает в Params->OutputTexture значение OutputTexture
319   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
320   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LumaKeyerTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126213"></a>

## UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402::__anondc54ca7b0502

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 286 · function

```
UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402::__anondc54ca7b0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 286–298

```
285 Захват лямбды — [PixelValue, Params]
287 Объявляет — uint32 Stride = 0;
288 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
289 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
291   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
292   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
294     Записывает в RowPtr[Col] значение PixelValue
297 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126214"></a>

## UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402::__anondc54ca7b0602

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassColorKeyerTest.cpp, строка 324 · function

```
UE::Composite::Tests::FCompositeLumaKeyerPassTest::RunTest::__anondc54ca7b0402::__anondc54ca7b0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 324–331

```
323 Захват лямбды — [ResultPtr, Params]
325 Объявляет — uint32 Stride = 0;
326 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
327 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
329 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor))
330 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126215"></a>

## UE::Composite::Tests::Dilation::UploadPixels

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 38 · function

```
void UE::Composite::Tests::Dilation::UploadPixels(FRDGBuilder & GraphBuilder,FRDGTextureRef Tex,FillFn && Fill,const TCHAR * PassName)
```

AST · строки 38–67

```
40 Объявляет — TArray<FLinearColor> PixelData;
41 Вызывает PixelData.SetNumUninitialized(GTestViewSize.X * GTestViewSize.Y)
42 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
44   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
46     Записывает в PixelData[Row * GTestViewSize.X + Col] значение Fill(Row, Col)
50 Объявляет — FDilationTestUploadParameters* Params = GraphBuilder.AllocParameters<FDilationTestUploadParameters>();
51 Записывает в Params->InputTexture значение Tex
53 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("DilationTest.Upload(%s)", PassName), Params, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [Params, PixelData = MoveTemp(PixelData)](FRHICommandListImmediate& RHICmdList) { const uint32 SrcPitch = GTestViewSize.X * sizeof(FLinearColor); RHICmdList.UpdateTexture2D( Params->InputTexture->GetRHI(), 0, FUpdateTextureRegion2D(0, 0, 0, 0, GTestViewSize.X, GTestViewSize.Y), SrcPitch, reinterpret_cast<const uint8*>(PixelData.GetData()) ); })
```

<a id="sym-126216"></a>

## UE::Composite::Tests::Dilation::UploadPixels::__anona07afc300102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 57 · function

```
UE::Composite::Tests::Dilation::UploadPixels::__anona07afc300102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 57–66

```
56 Захват лямбды — [Params, PixelData = MoveTemp(PixelData)]
58 Объявляет — const uint32 SrcPitch = GTestViewSize.X * sizeof(FLinearColor);
59 Вызывает RHICmdList.UpdateTexture2D( Params->InputTexture->GetRHI(), 0, FUpdateTextureRegion2D(0, 0, 0, 0, GTestViewSize.X, GTestViewSize.Y), SrcPitch, reinterpret_cast<const uint8*>(PixelData.GetData()) )
```

<a id="sym-126217"></a>

## UE::Composite::Tests::Dilation::UploadVerticalStrip

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 72 · function

```
void UE::Composite::Tests::Dilation::UploadVerticalStrip(FRDGBuilder & GraphBuilder,FRDGTextureRef Tex,bool bInvertedAlpha,const TCHAR * PassName)
```

AST · строки 72–85

```
74 Объявляет — const int32 HalfWidth = GTestViewSize.X / 2;
75 Объявляет — const float OpaqueAlpha = bInvertedAlpha ? 0.0f : 1.0f;
76 Объявляет — const float TransparentAlpha = 1.0f - OpaqueAlpha;
78 Вызывает UploadPixels(GraphBuilder, Tex, [HalfWidth, OpaqueAlpha, TransparentAlpha](int32, int32 Col) -> FLinearColor { return (Col < HalfWidth) ? FLinearColor(1.0f, 0.0f, 0.0f, OpaqueAlpha) : FLinearColor(0.0f, 0.0f, 0.0f, TransparentAlpha); }, PassName)
```

<a id="sym-126218"></a>

## UE::Composite::Tests::Dilation::UploadVerticalStrip::__anona07afc300202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 80 · function

```
FLinearColor UE::Composite::Tests::Dilation::UploadVerticalStrip::__anona07afc300202(int32, int32 Col)
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [HalfWidth, OpaqueAlpha, TransparentAlpha]
81 Возвращает (Col < HalfWidth) ? FLinearColor(1.0f, 0.0f, 0.0f, OpaqueAlpha) : FLinearColor(0.0f, 0.0f, 0.0f, TransparentAlpha)
```

<a id="sym-126219"></a>

## UE::Composite::Tests::Dilation::UploadSoftAlphaRamp

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 91 · function

```
void UE::Composite::Tests::Dilation::UploadSoftAlphaRamp(FRDGBuilder & GraphBuilder,FRDGTextureRef Tex,const TCHAR * PassName)
```

AST · строки 91–103

```
93 Вызывает UploadPixels(GraphBuilder, Tex, [](int32, int32 Col) -> FLinearColor { float A = 1.0f; if (Col == 30) A = 0.75f; else if (Col == 31) A = 0.5f; else if (Col == 32) A = 0.25f; else if (Col >= 33) A = 0.0f; return FLinearColor(1.0f, 0.0f, 0.0f, A); }, PassName)
```

<a id="sym-126220"></a>

## UE::Composite::Tests::Dilation::UploadSoftAlphaRamp::__anona07afc300302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 95 · function

```
FLinearColor UE::Composite::Tests::Dilation::UploadSoftAlphaRamp::__anona07afc300302(int32, int32 Col)
```

Лямбда AST · строки 95–102

```
94 Захват лямбды — []
96 Объявляет — float A = 1.0f;
97 Если (Col == 30)
97   Записывает в A значение 0.75f
98 Иначе
98   Если (Col == 31)
98     Записывает в A значение 0.5f
99   Иначе
99     Если (Col == 32)
99       Записывает в A значение 0.25f
100     Иначе
100       Если (Col >= 33)
100         Записывает в A значение 0.0f
101 Возвращает FLinearColor(1.0f, 0.0f, 0.0f, A)
```

<a id="sym-126221"></a>

## UE::Composite::Tests::Dilation::UploadVerticalStripRGB

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 107 · function

```
void UE::Composite::Tests::Dilation::UploadVerticalStripRGB(FRDGBuilder & GraphBuilder,FRDGTextureRef Tex,const TCHAR * PassName)
```

AST · строки 107–117

```
109 Объявляет — const int32 HalfWidth = GTestViewSize.X / 2;
110 Вызывает UploadPixels(GraphBuilder, Tex, [HalfWidth](int32, int32 Col) -> FLinearColor { return (Col < HalfWidth) ? FLinearColor(1.0f, 0.0f, 0.0f, 0.5f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f); }, PassName)
```

<a id="sym-126222"></a>

## UE::Composite::Tests::Dilation::UploadVerticalStripRGB::__anona07afc300402

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 112 · function

```
FLinearColor UE::Composite::Tests::Dilation::UploadVerticalStripRGB::__anona07afc300402(int32, int32 Col)
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [HalfWidth]
113 Возвращает (Col < HalfWidth) ? FLinearColor(1.0f, 0.0f, 0.0f, 0.5f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-126223"></a>

## UE::Composite::Tests::Dilation::RunAndSample

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 123 · function

```
void UE::Composite::Tests::Dilation::RunAndSample(FRDGBuilder & GraphBuilder,const FSceneView & View,FCompositePassDilationProxy & Proxy,bool bInvertedAlpha,FRHIGPUTextureReadback & Readback,FUploader Upload,const TCHAR * Tag)
```

AST · строки 123–155

```
128 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
130 Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource);
132 Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV);
136 Объявляет — FRDGTextureRef InputTex = GraphBuilder.CreateTexture(InputDesc, *FString::Printf(TEXT("%s.Input"), Tag));
137 Объявляет — FRDGTextureRef OutputTex = GraphBuilder.CreateTexture(OutputDesc, *FString::Printf(TEXT("%s.Output"), Tag));
138 Вызывает Upload(GraphBuilder, InputTex, Tag)
140 Объявляет — FPassInputArray Inputs;
141 Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
142 Записывает в In.Texture значение FScreenPassTexture{ InputTex, PixelRect }
143 Записывает в In.Metadata.Filter значение SF_Point
144 Записывает в In.Metadata.bInvertedAlpha значение bInvertedAlpha
145 Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTex, PixelRect }, ERenderTargetLoadAction::ENoAction }
148 Объявляет — FPassContext PassContext;
149 Записывает в PassContext.OutputViewRect значение PixelRect
150 Вызывает Proxy.Add(GraphBuilder, View, Inputs, PassContext)
154 Вызывает AddEnqueueCopyPass(GraphBuilder, &Readback, OutputTex)
```

<a id="sym-126224"></a>

## UE::Composite::Tests::Dilation::ExtractColumns

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 159 · function

```
void UE::Composite::Tests::Dilation::ExtractColumns(FRHIGPUTextureReadback & Readback,const TArray<int32> & Cols,FLinearColor * Out)
```

AST · строки 159–170

```
161 Объявляет — const int32 CenterRow = GTestViewSize.Y / 2;
162 Объявляет — int32 RowPitchInPixels = 0;
163 Объявляет — const FLinearColor* Pixels = static_cast<const FLinearColor*>(Readback.Lock(RowPitchInPixels));
164 Вызывает checkf(Pixels != nullptr, TEXT("GPU readback Lock() returned null - staging texture may not have been enqueued or a GPU error occurred"))
165 Цикл — for (int32 i = 0; i < Cols.Num(); ++i)
167   Записывает в Out[i] значение Pixels[CenterRow * RowPitchInPixels + Cols[i]]
169 Вызывает Readback.Unlock()
```

<a id="sym-126225"></a>

## UE::Composite::Tests::Dilation::ConfigureAlphaThresholdedProxy

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 173 · function

```
void UE::Composite::Tests::Dilation::ConfigureAlphaThresholdedProxy(FCompositePassDilationProxy & Proxy,int32 AbsSize,bool bErode)
```

AST · строки 173–179

```
175 Записывает в Proxy.AbsSize значение AbsSize
176 Записывает в Proxy.bErode значение bErode
177 Записывает в Proxy.ChannelMask значение kAlphaMask
178 Записывает в Proxy.bUseThreshold значение true
```

<a id="sym-126226"></a>

## UE::Composite::Tests::FCompositeDilationPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 204 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassTest,"Composite.UnitTests.DilationPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassTest::RunTest(const FString & Parameter)
```

AST · строки 204–249

```
206 Объявляет — using namespace Dilation;
208 Объявляет — TArray<FLinearColor> Results;
209 Вызывает Results.SetNumZeroed(8)
211 Объявляет — FCompositePassDilationProxy DilateProxy(GetDefaultInputDeclArray());
212 Вызывает ConfigureAlphaThresholdedProxy(DilateProxy, /*AbsSize*/ 1, /*bErode*/ false)
214 Объявляет — FCompositePassDilationProxy ErodeProxy(GetDefaultInputDeclArray());
215 Вызывает ConfigureAlphaThresholdedProxy(ErodeProxy, /*AbsSize*/ 1, /*bErode*/ true)
217 Объявляет — FRHIGPUTextureReadback DilateRB(TEXT("DilateS1")), ErodeRB(TEXT("ErodeS1"));
219 Объявляет — FCompositeTestView TestView;
220 Вызывает DispatchAndWait(TestView.Get(), [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); }; RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("DilateS1")); RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("ErodeS1")); }, [&](FRHICommandListImmediate&) { ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0]); ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4]); })
234 Объявляет — constexpr float Tol = 1e-3f;
237 Вызывает UTEST_TRUE("Dilate S1 col30: stays opaque", Results[0].A < Tol)
238 Вызывает UTEST_TRUE("Dilate S1 col31: stays opaque", Results[1].A < Tol)
239 Вызывает UTEST_TRUE("Dilate S1 col32: becomes opaque", Results[2].A < Tol)
240 Вызывает UTEST_TRUE("Dilate S1 col33: stays transparent", Results[3].A > 1.0f - Tol)
243 Вызывает UTEST_TRUE("Erode S1 col30: stays opaque", Results[4].A < Tol)
244 Вызывает UTEST_TRUE("Erode S1 col31: becomes transparent", Results[5].A > 1.0f - Tol)
245 Вызывает UTEST_TRUE("Erode S1 col32: stays transparent", Results[6].A > 1.0f - Tol)
246 Вызывает UTEST_TRUE("Erode S1 col33: stays transparent", Results[7].A > 1.0f - Tol)
248 Возвращает true
```

<a id="sym-126227"></a>

## UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300502

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 223 · function

```
UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300502(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 223–227

```
221 Захват лямбды — [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)]
224 Объявляет — auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); };
225 Вызывает RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("DilateS1"))
226 Вызывает RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("ErodeS1"))
```

<a id="sym-126228"></a>

## UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300502::__anona07afc300602

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 224 · function

```
UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300502::__anona07afc300602(FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Вызывает UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag)
```

<a id="sym-126229"></a>

## UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300702

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 229 · function

```
UE::Composite::Tests::FCompositeDilationPassTest::RunTest::__anona07afc300702(FRHICommandListImmediate&)
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [&]
230 Вызывает ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0])
231 Вызывает ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4])
```

<a id="sym-126230"></a>

## UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 273 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassSize4Test,"Composite.UnitTests.DilationPassSize4",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest(const FString & Parameter)
```

AST · строки 273–318

```
275 Объявляет — using namespace Dilation;
277 Объявляет — TArray<FLinearColor> Results;
278 Вызывает Results.SetNumZeroed(8)
280 Объявляет — FCompositePassDilationProxy DilateProxy(GetDefaultInputDeclArray());
281 Вызывает ConfigureAlphaThresholdedProxy(DilateProxy, /*AbsSize*/ 4, /*bErode*/ false)
283 Объявляет — FCompositePassDilationProxy ErodeProxy(GetDefaultInputDeclArray());
284 Вызывает ConfigureAlphaThresholdedProxy(ErodeProxy, /*AbsSize*/ 4, /*bErode*/ true)
286 Объявляет — FRHIGPUTextureReadback DilateRB(TEXT("DilateS4")), ErodeRB(TEXT("ErodeS4"));
288 Объявляет — FCompositeTestView TestView;
289 Вызывает DispatchAndWait(TestView.Get(), [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); }; RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("DilateS4")); RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("ErodeS4")); }, [&](FRHICommandListImmediate&) { ExtractColumns(DilateRB, {30, 32, 35, 36}, &Results[0]); ExtractColumns(ErodeRB, {27, 28, 31, 32}, &Results[4]); })
303 Объявляет — constexpr float Tol = 1e-3f;
306 Вызывает UTEST_TRUE("Dilate S4 col30: stays opaque", Results[0].A < Tol)
307 Вызывает UTEST_TRUE("Dilate S4 col32: becomes opaque", Results[1].A < Tol)
308 Вызывает UTEST_TRUE("Dilate S4 col35: becomes opaque", Results[2].A < Tol)
309 Вызывает UTEST_TRUE("Dilate S4 col36: stays transparent", Results[3].A > 1.0f - Tol)
312 Вызывает UTEST_TRUE("Erode S4 col27: stays opaque", Results[4].A < Tol)
313 Вызывает UTEST_TRUE("Erode S4 col28: becomes transparent", Results[5].A > 1.0f - Tol)
314 Вызывает UTEST_TRUE("Erode S4 col31: becomes transparent", Results[6].A > 1.0f - Tol)
315 Вызывает UTEST_TRUE("Erode S4 col32: stays transparent", Results[7].A > 1.0f - Tol)
317 Возвращает true
```

<a id="sym-126231"></a>

## UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300802

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 292 · function

```
UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300802(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 292–296

```
290 Захват лямбды — [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)]
293 Объявляет — auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); };
294 Вызывает RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("DilateS4"))
295 Вызывает RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("ErodeS4"))
```

<a id="sym-126232"></a>

## UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300802::__anona07afc300902

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 293 · function

```
UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300802::__anona07afc300902(FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag)
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — []
293 Вызывает UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag)
```

<a id="sym-126233"></a>

## UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300a02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 298 · function

```
UE::Composite::Tests::FCompositeDilationPassSize4Test::RunTest::__anona07afc300a02(FRHICommandListImmediate&)
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [&]
299 Вызывает ExtractColumns(DilateRB, {30, 32, 35, 36}, &Results[0])
300 Вызывает ExtractColumns(ErodeRB, {27, 28, 31, 32}, &Results[4])
```

<a id="sym-126234"></a>

## UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 330 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassStdAlphaTest,"Composite.UnitTests.DilationPassStdAlpha",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest(const FString & Parameter)
```

AST · строки 330–376

```
332 Объявляет — using namespace Dilation;
334 Объявляет — TArray<FLinearColor> Results;
335 Вызывает Results.SetNumZeroed(8)
337 Объявляет — FCompositePassDilationProxy DilateProxy(GetDefaultInputDeclArray());
338 Вызывает ConfigureAlphaThresholdedProxy(DilateProxy, /*AbsSize*/ 1, /*bErode*/ false)
340 Объявляет — FCompositePassDilationProxy ErodeProxy(GetDefaultInputDeclArray());
341 Вызывает ConfigureAlphaThresholdedProxy(ErodeProxy, /*AbsSize*/ 1, /*bErode*/ true)
343 Объявляет — FRHIGPUTextureReadback DilateRB(TEXT("DilateStd")), ErodeRB(TEXT("ErodeStd"));
345 Объявляет — FCompositeTestView TestView;
346 Вызывает DispatchAndWait(TestView.Get(), [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { auto StripStd = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ false, Tag); }; RunAndSample(GraphBuilder, View, DProxy, false, DilateRB, StripStd, TEXT("DilateStd")); RunAndSample(GraphBuilder, View, EProxy, false, ErodeRB, StripStd, TEXT("ErodeStd")); }, [&](FRHICommandListImmediate&) { ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0]); ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4]); })
360 Объявляет — constexpr float Tol = 1e-3f;
364 Вызывает UTEST_TRUE("Dilate StdAlpha col30: stays opaque", Results[0].A > 1.0f - Tol)
365 Вызывает UTEST_TRUE("Dilate StdAlpha col31: stays opaque", Results[1].A > 1.0f - Tol)
366 Вызывает UTEST_TRUE("Dilate StdAlpha col32: becomes opaque", Results[2].A > 1.0f - Tol)
367 Вызывает UTEST_TRUE("Dilate StdAlpha col33: stays transparent", Results[3].A < Tol)
370 Вызывает UTEST_TRUE("Erode StdAlpha col30: stays opaque", Results[4].A > 1.0f - Tol)
371 Вызывает UTEST_TRUE("Erode StdAlpha col31: becomes transparent", Results[5].A < Tol)
372 Вызывает UTEST_TRUE("Erode StdAlpha col32: stays transparent", Results[6].A < Tol)
373 Вызывает UTEST_TRUE("Erode StdAlpha col33: stays transparent", Results[7].A < Tol)
375 Возвращает true
```

<a id="sym-126235"></a>

## UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300b02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 349 · function

```
UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300b02(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 349–353

```
347 Захват лямбды — [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)]
350 Объявляет — auto StripStd = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ false, Tag); };
351 Вызывает RunAndSample(GraphBuilder, View, DProxy, false, DilateRB, StripStd, TEXT("DilateStd"))
352 Вызывает RunAndSample(GraphBuilder, View, EProxy, false, ErodeRB, StripStd, TEXT("ErodeStd"))
```

<a id="sym-126236"></a>

## UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300b02::__anona07afc300c02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 350 · function

```
UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300b02::__anona07afc300c02(FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — []
350 Вызывает UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ false, Tag)
```

<a id="sym-126237"></a>

## UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300d02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 355 · function

```
UE::Composite::Tests::FCompositeDilationPassStdAlphaTest::RunTest::__anona07afc300d02(FRHICommandListImmediate&)
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — [&]
356 Вызывает ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0])
357 Вызывает ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4])
```

<a id="sym-126238"></a>

## UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 389 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassMinMaxAlphaTest,"Composite.UnitTests.DilationPassMinMaxAlpha",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest(const FString & Parameter)
```

AST · строки 389–439

```
391 Объявляет — using namespace Dilation;
393 Объявляет — TArray<FLinearColor> Results;
394 Вызывает Results.SetNumZeroed(8)
396 Объявляет — FCompositePassDilationProxy DilateProxy(GetDefaultInputDeclArray());
397 Записывает в DilateProxy.AbsSize значение 1
398 Записывает в DilateProxy.bErode значение false
399 Записывает в DilateProxy.ChannelMask значение kAlphaMask
400 Записывает в DilateProxy.bUseThreshold значение false
402 Объявляет — FCompositePassDilationProxy ErodeProxy(GetDefaultInputDeclArray());
403 Записывает в ErodeProxy.AbsSize значение 1
404 Записывает в ErodeProxy.bErode значение true
405 Записывает в ErodeProxy.ChannelMask значение kAlphaMask
406 Записывает в ErodeProxy.bUseThreshold значение false
408 Объявляет — FRHIGPUTextureReadback DilateRB(TEXT("MinMaxDilate")), ErodeRB(TEXT("MinMaxErode"));
410 Объявляет — FCompositeTestView TestView;
411 Вызывает DispatchAndWait(TestView.Get(), [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); }; RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("MinMaxDilate")); RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("MinMaxErode")); }, [&](FRHICommandListImmediate&) { ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0]); ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4]); })
425 Объявляет — constexpr float Tol = 1e-3f;
428 Вызывает UTEST_TRUE("MinMaxDilate col30: stays opaque", Results[0].A < Tol)
429 Вызывает UTEST_TRUE("MinMaxDilate col31: stays opaque", Results[1].A < Tol)
430 Вызывает UTEST_TRUE("MinMaxDilate col32: becomes opaque", Results[2].A < Tol)
431 Вызывает UTEST_TRUE("MinMaxDilate col33: stays transparent", Results[3].A > 1.0f - Tol)
433 Вызывает UTEST_TRUE("MinMaxErode col30: stays opaque", Results[4].A < Tol)
434 Вызывает UTEST_TRUE("MinMaxErode col31: becomes transparent", Results[5].A > 1.0f - Tol)
435 Вызывает UTEST_TRUE("MinMaxErode col32: stays transparent", Results[6].A > 1.0f - Tol)
436 Вызывает UTEST_TRUE("MinMaxErode col33: stays transparent", Results[7].A > 1.0f - Tol)
438 Возвращает true
```

<a id="sym-126239"></a>

## UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc300e02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 414 · function

```
UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc300e02(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 414–418

```
412 Захват лямбды — [&, DProxy = MoveTemp(DilateProxy), EProxy = MoveTemp(ErodeProxy)]
415 Объявляет — auto StripInv = [](FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag) { UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag); };
416 Вызывает RunAndSample(GraphBuilder, View, DProxy, true, DilateRB, StripInv, TEXT("MinMaxDilate"))
417 Вызывает RunAndSample(GraphBuilder, View, EProxy, true, ErodeRB, StripInv, TEXT("MinMaxErode"))
```

<a id="sym-126240"></a>

## UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc300e02::__anona07afc300f02

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 415 · function

```
UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc300e02::__anona07afc300f02(FRDGBuilder& GB, FRDGTextureRef T, const TCHAR* Tag)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — []
415 Вызывает UploadVerticalStrip(GB, T, /*bInvertedAlpha*/ true, Tag)
```

<a id="sym-126241"></a>

## UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc301002

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 420 · function

```
UE::Composite::Tests::FCompositeDilationPassMinMaxAlphaTest::RunTest::__anona07afc301002(FRHICommandListImmediate&)
```

Лямбда AST · строки 420–423

```
419 Захват лямбды — [&]
421 Вызывает ExtractColumns(DilateRB, {30, 31, 32, 33}, &Results[0])
422 Вызывает ExtractColumns(ErodeRB, {30, 31, 32, 33}, &Results[4])
```

<a id="sym-126242"></a>

## UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 461 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassSoftMatteTest,"Composite.UnitTests.DilationPassSoftMatte",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest(const FString & Parameter)
```

AST · строки 461–498

```
463 Объявляет — using namespace Dilation;
465 Объявляет — TArray<FLinearColor> Results;
466 Вызывает Results.SetNumZeroed(5)
468 Объявляет — FCompositePassDilationProxy Proxy(GetDefaultInputDeclArray());
469 Записывает в Proxy.AbsSize значение 1
470 Записывает в Proxy.bErode значение false
471 Записывает в Proxy.ChannelMask значение kAlphaMask
472 Записывает в Proxy.bUseThreshold значение false
474 Объявляет — FRHIGPUTextureReadback ReadBack(TEXT("SoftMatte"));
476 Объявляет — FCompositeTestView TestView;
477 Вызывает DispatchAndWait(TestView.Get(), [&, P = MoveTemp(Proxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { RunAndSample(GraphBuilder, View, P, /*bInvertedAlpha*/ false, ReadBack, UploadSoftAlphaRamp, TEXT("SoftMatte")); }, [&](FRHICommandListImmediate&) { ExtractColumns(ReadBack, {30, 31, 32, 33, 34}, Results.GetData()); })
488 Объявляет — constexpr float Tol = 1e-3f;
491 Вызывает UTEST_TRUE("SoftMatte col30: A≈1.0", FMath::IsNearlyEqual(Results[0].A, 1.00f, Tol))
492 Вызывает UTEST_TRUE("SoftMatte col31: A≈0.75", FMath::IsNearlyEqual(Results[1].A, 0.75f, Tol))
493 Вызывает UTEST_TRUE("SoftMatte col32: A≈0.50", FMath::IsNearlyEqual(Results[2].A, 0.50f, Tol))
494 Вызывает UTEST_TRUE("SoftMatte col33: A≈0.25", FMath::IsNearlyEqual(Results[3].A, 0.25f, Tol))
495 Вызывает UTEST_TRUE("SoftMatte col34: A≈0.0", Results[4].A < Tol)
497 Возвращает true
```

<a id="sym-126243"></a>

## UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest::__anona07afc301102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 480 · function

```
UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest::__anona07afc301102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 480–482

```
478 Захват лямбды — [&, P = MoveTemp(Proxy)]
481 Вызывает RunAndSample(GraphBuilder, View, P, /*bInvertedAlpha*/ false, ReadBack, UploadSoftAlphaRamp, TEXT("SoftMatte"))
```

<a id="sym-126244"></a>

## UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest::__anona07afc301202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 484 · function

```
UE::Composite::Tests::FCompositeDilationPassSoftMatteTest::RunTest::__anona07afc301202(FRHICommandListImmediate&)
```

Лямбда AST · строки 484–486

```
483 Захват лямбды — [&]
485 Вызывает ExtractColumns(ReadBack, {30, 31, 32, 33, 34}, Results.GetData())
```

<a id="sym-126245"></a>

## UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 516 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassRGBTest,"Composite.UnitTests.DilationPassRGB",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest(const FString & Parameter)
```

AST · строки 516–556

```
518 Объявляет — using namespace Dilation;
520 Объявляет — TArray<FLinearColor> Results;
521 Вызывает Results.SetNumZeroed(4)
523 Объявляет — FCompositePassDilationProxy Proxy(GetDefaultInputDeclArray());
524 Записывает в Proxy.AbsSize значение 1
525 Записывает в Proxy.bErode значение false
526 Записывает в Proxy.ChannelMask значение kRgbMask
527 Записывает в Proxy.bUseThreshold значение false
529 Объявляет — FRHIGPUTextureReadback ReadBack(TEXT("RGBDilate"));
531 Объявляет — FCompositeTestView TestView;
532 Вызывает DispatchAndWait(TestView.Get(), [&, P = MoveTemp(Proxy)] (FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { RunAndSample(GraphBuilder, View, P, /*bInvertedAlpha*/ false, ReadBack, UploadVerticalStripRGB, TEXT("RGBDilate")); }, [&](FRHICommandListImmediate&) { ExtractColumns(ReadBack, {31, 32, 33, 34}, Results.GetData()); })
543 Объявляет — constexpr float Tol = 1e-3f;
545 Вызывает UTEST_TRUE("RGBDilate col31: stays red (R≈1)", FMath::IsNearlyEqual(Results[0].R, 1.0f, Tol))
546 Вызывает UTEST_TRUE("RGBDilate col32: becomes red (R≈1)", FMath::IsNearlyEqual(Results[1].R, 1.0f, Tol))
547 Вызывает UTEST_TRUE("RGBDilate col33: still black (R≈0)", Results[2].R < Tol)
548 Вызывает UTEST_TRUE("RGBDilate col34: still black (R≈0)", Results[3].R < Tol)
551 Вызывает UTEST_TRUE("RGBDilate col31: alpha untouched", FMath::IsNearlyEqual(Results[0].A, 0.5f, Tol))
552 Вызывает UTEST_TRUE("RGBDilate col32: alpha untouched", FMath::IsNearlyEqual(Results[1].A, 0.5f, Tol))
553 Вызывает UTEST_TRUE("RGBDilate col33: alpha untouched", FMath::IsNearlyEqual(Results[2].A, 0.5f, Tol))
555 Возвращает true
```

<a id="sym-126246"></a>

## UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest::__anona07afc301302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 535 · function

```
UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest::__anona07afc301302(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 535–537

```
533 Захват лямбды — [&, P = MoveTemp(Proxy)]
536 Вызывает RunAndSample(GraphBuilder, View, P, /*bInvertedAlpha*/ false, ReadBack, UploadVerticalStripRGB, TEXT("RGBDilate"))
```

<a id="sym-126247"></a>

## UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest::__anona07afc301402

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 539 · function

```
UE::Composite::Tests::FCompositeDilationPassRGBTest::RunTest::__anona07afc301402(FRHICommandListImmediate&)
```

Лямбда AST · строки 539–541

```
538 Захват лямбды — [&]
540 Вызывает ExtractColumns(ReadBack, {31, 32, 33, 34}, Results.GetData())
```

<a id="sym-126248"></a>

## UE::Composite::Tests::FCompositeDilationPassIdentityTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassDilationTest.cpp, строка 567 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeDilationPassIdentityTest,"Composite.UnitTests.DilationPassIdentity",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool UE::Composite::Tests::FCompositeDilationPassIdentityTest::RunTest(const FString & Parameter)
```

AST · строки 567–586

```
569 Объявляет — UCompositePassDilation* Pass = NewObject<UCompositePassDilation>(GetTransientPackage());
570 Вызывает UTEST_NOT_NULL("Constructed pass", Pass)
573 Вызывает UTEST_TRUE("Defaults: active", Pass->GetIsActive())
575 Записывает в Pass->Size значение 0
576 Вызывает UTEST_FALSE("Size==0: inactive", Pass->GetIsActive())
578 Записывает в Pass->Size значение 3
579 Записывает в Pass->Channels значение 0
580 Вызывает UTEST_FALSE("Channels==0: inactive", Pass->GetIsActive())
582 Записывает в Pass->Channels значение static_cast<int32>(ECompositeDilationChannel::Alpha)
583 Вызывает UTEST_TRUE("Restored: active", Pass->GetIsActive())
585 Возвращает true
```

<a id="sym-126249"></a>

## UE::Composite::Tests::Masking::MaskingCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 43 · function

```
FLinearColor UE::Composite::Tests::Masking::MaskingCPU(FLinearColor Main,FLinearColor Mask,uint32 Channel,bool bInputIsPremultiplied,bool bInvert)
```

AST · строки 43–70

```
45 Если (bInputIsPremultiplied)
47   Объявляет — const float InvA = (Main.A > 0.0f) ? 1.0f / Main.A : 0.0f;
48   Обновляет Main.R операцией *= с InvA
49   Обновляет Main.G операцией *= с InvA
50   Обновляет Main.B операцией *= с InvA
53 Объявляет — const float MaskChannels[4] = { Mask.R, Mask.G, Mask.B, Mask.A };
54 Объявляет — float AlphaMask = FMath::Clamp(MaskChannels[Channel], 0.0f, 1.0f);
55 Если (bInvert)
57   Записывает в AlphaMask значение 1.0f - AlphaMask
60 Обновляет Main.A операцией *= с AlphaMask
62 Если (bInputIsPremultiplied)
64   Обновляет Main.R операцией *= с Main.A
65   Обновляет Main.G операцией *= с Main.A
66   Обновляет Main.B операцией *= с Main.A
69 Возвращает Main
```

<a id="sym-126250"></a>

## UE::Composite::Tests::FCompositeMaskingPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 103 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeMaskingPassTest,"Composite.UnitTests.MaskingPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeMaskingPassTest::RunTest(const FString & Parameter)
```

AST · строки 103–256

```
105 Объявляет — using namespace UE::Composite::Private;
106 Объявляет — using namespace UE::CompositeCore;
107 Объявляет — using namespace Masking;
109 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
111 Объявляет — TArray<FLinearColor> ResultRDG;
112 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
114 Объявляет — TArray<FMaskingPassProxy> Proxies;
115 Вызывает Proxies.Reserve(NumScenarios)
116 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
118   Объявляет — const FMaskingScenario& S = GScenarios[i];
119   Объявляет — FPassInputDeclArray InputDecls;
120   Вызывает InputDecls.AddDefaulted_GetRef().Set<FPassInternalResourceDesc>(FPassInternalResourceDesc{})
121   Вызывает InputDecls.AddDefaulted_GetRef().Set<FPassInternalResourceDesc>(FPassInternalResourceDesc{})
122   Объявляет — FMaskingPassProxy Proxy(MoveTemp(InputDecls));
123   Записывает в Proxy.MaskSourceChannel значение S.Channel
124   Записывает в Proxy.bInputIsPremultiplied значение S.bInputIsPremultiplied
125   Записывает в Proxy.bInvert значение S.bInvert
126   Вызывает Proxies.Emplace(MoveTemp(Proxy))
129 Объявляет — FCompositeTestView TestView;
130 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FMaskingScenario& S = GScenarios[i]; const FRDGTextureDesc MainDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(MainDesc, TEXT("MaskingTest.Input")); const FRDGTextureDesc MaskDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef MaskTexture = GraphBuilder.CreateTexture(MaskDesc, TEXT("MaskingTest.Mask")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("MaskingTest.Output")); { FMaskingTestMainUploadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestMainUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.MainInput; GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } { FMaskingTestMaskUploadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestMaskUploadParameters>(); Params->MaskTexture = MaskTexture; const FLinearColor MaskValue = S.MaskInput; GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.MaskUpload[%d]", i), Params, ERDGPassFlags::Readback, [MaskValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->MaskTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = MaskValue; } } RHICmdList.UnlockTexture2D(Params->MaskTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& InMain = Inputs.GetInputs().AddDefaulted_GetRef(); InMain.Texture = FScreenPassTexture{ InputTexture, PixelRect }; InMain.Metadata.Filter = SF_Point; } { FPassInput& InMask = Inputs.GetInputs().AddDefaulted_GetRef(); InMask.Texture = FScreenPassTexture{ MaskTexture, PixelRect }; InMask.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FMaskingTestDownloadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
242 Объявляет — constexpr float Tolerance = 1e-4f;
243 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
245   Объявляет — const FMaskingScenario& S = GScenarios[i];
246   Объявляет — const FLinearColor Expected = MaskingCPU(S.MainInput, S.MaskInput, S.Channel, S.bInputIsPremultiplied, S.bInvert);
247   Объявляет — const FLinearColor& Actual = ResultRDG[i];
249   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
250   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
251   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
252   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
255 Возвращает true
```

<a id="sym-126251"></a>

## UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 132 · function

```
UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 132–240

```
131 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
133 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
135 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
137   Объявляет — const FMaskingScenario& S = GScenarios[i];
139   Объявляет — const FRDGTextureDesc MainDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
142   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(MainDesc, TEXT("MaskingTest.Input"));
144   Объявляет — const FRDGTextureDesc MaskDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
147   Объявляет — FRDGTextureRef MaskTexture = GraphBuilder.CreateTexture(MaskDesc, TEXT("MaskingTest.Mask"));
149   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
152   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("MaskingTest.Output"));
155   Объявляет — FMaskingTestMainUploadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestMainUploadParameters>();
156   Записывает в Params->InputTexture значение InputTexture
158   Объявляет — const FLinearColor PixelValue = S.MainInput;
159   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = PixelValue; } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
179   Объявляет — FMaskingTestMaskUploadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestMaskUploadParameters>();
180   Записывает в Params->MaskTexture значение MaskTexture
182   Объявляет — const FLinearColor MaskValue = S.MaskInput;
183   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.MaskUpload[%d]", i), Params, ERDGPassFlags::Readback, [MaskValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->MaskTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = MaskValue; } } RHICmdList.UnlockTexture2D(Params->MaskTexture->GetRHI(), 0, false); })
202   Объявляет — FPassInputArray Inputs;
204   Объявляет — FPassInput& InMain = Inputs.GetInputs().AddDefaulted_GetRef();
205   Записывает в InMain.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
206   Записывает в InMain.Metadata.Filter значение SF_Point
209   Объявляет — FPassInput& InMask = Inputs.GetInputs().AddDefaulted_GetRef();
210   Записывает в InMask.Texture значение FScreenPassTexture{ MaskTexture, PixelRect }
211   Записывает в InMask.Metadata.Filter значение SF_Point
213   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
216   Объявляет — FPassContext PassContext;
217   Записывает в PassContext.OutputViewRect значение PixelRect
219   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
222   Объявляет — FMaskingTestDownloadParameters* Params = GraphBuilder.AllocParameters<FMaskingTestDownloadParameters>();
223   Записывает в Params->OutputTexture значение OutputTexture
225   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
226   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MaskingTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126252"></a>

## UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 163 · function

```
UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 163–175

```
162 Захват лямбды — [PixelValue, Params]
164 Объявляет — uint32 Stride = 0;
165 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
166 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
168   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
169   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
171     Записывает в RowPtr[Col] значение PixelValue
174 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126253"></a>

## UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 187 · function

```
UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 187–199

```
186 Захват лямбды — [MaskValue, Params]
188 Объявляет — uint32 Stride = 0;
189 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->MaskTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
190 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
192   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
193   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
195     Записывает в RowPtr[Col] значение MaskValue
198 Вызывает RHICmdList.UnlockTexture2D(Params->MaskTexture->GetRHI(), 0, false)
```

<a id="sym-126254"></a>

## UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860402

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassMaskingTest.cpp, строка 230 · function

```
UE::Composite::Tests::FCompositeMaskingPassTest::RunTest::__anon279f3a860102::__anon279f3a860402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 230–237

```
229 Захват лямбды — [ResultPtr, Params]
231 Объявляет — uint32 Stride = 0;
232 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
233 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
235 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 2], sizeof(FLinearColor))
236 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126255"></a>

## UE::Composite::Tests::Transform2D::Transform2DExpectedR

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTransform2DTest.cpp, строка 37 · function

```
float UE::Composite::Tests::Transform2D::Transform2DExpectedR(FVector2f ScaleUV,FVector2f Translation,float RotationDegrees,FVector2f Pivot,float AspectRatio,int32 SampleCol,int32 SampleRow,int32 W,int32 H)
```

AST · строки 37–69

```
40 Объявляет — const float UOut = (SampleCol + 0.5f) / W;
41 Объявляет — const float VOut = (SampleRow + 0.5f) / H;
43 Объявляет — const float RotRad = -FMath::DegreesToRadians(RotationDegrees);
46 Объявляет — const float UVPivotX = Pivot.X;
47 Объявляет — const float UVPivotY = 1.0f - Pivot.Y;
49 Объявляет — float U = UOut - Translation.X;
50 Объявляет — float V = VOut + Translation.Y;
51 Обновляет U операцией -= с UVPivotX
52 Обновляет V операцией -= с UVPivotY
54 Обновляет V операцией /= с AspectRatio
55 Объявляет — const float c = FMath::Cos(RotRad);
56 Объявляет — const float s = FMath::Sin(RotRad);
57 Объявляет — const float RotU = U * c - V * s;
58 Объявляет — const float RotV = U * s + V * c;
59 Записывает в U значение RotU
60 Записывает в V значение RotV
61 Обновляет U операцией *= с ScaleUV.X
62 Обновляет V операцией *= с ScaleUV.Y
63 Обновляет V операцией *= с AspectRatio
64 Обновляет U операцией += с UVPivotX
65 Обновляет V операцией += с UVPivotY
68 Возвращает FMath::Clamp(U * W - 0.5f, 0.0f, float(W - 1)) / (W - 1)
```

<a id="sym-126256"></a>

## UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTransform2DTest.cpp, строка 109 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeTransform2DPassTest,"Composite.UnitTests.Transform2DPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest(const FString & Parameter)
```

AST · строки 109–227

```
111 Объявляет — using namespace UE::Composite::Private;
112 Объявляет — using namespace UE::CompositeCore;
113 Объявляет — using namespace Transform2D;
115 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
117 Объявляет — TArray<FLinearColor> ResultRDG;
118 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
120 Объявляет — TArray<FTransform2DPassProxy> Proxies;
121 Вызывает Proxies.Reserve(NumScenarios)
122 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
124   Объявляет — const FTransform2DScenario& S = GScenarios[i];
125   Объявляет — FTransform2DPassProxy Proxy(GetDefaultInputDeclArray());
126   Записывает в Proxy.ScaleUV значение S.ScaleUV
127   Записывает в Proxy.Translation значение S.Translation
128   Записывает в Proxy.RotationRadians значение -FMath::DegreesToRadians(S.RotationDegrees)
129   Записывает в Proxy.Pivot значение S.Pivot
130   Записывает в Proxy.AspectRatio значение S.AspectRatio
131   Вызывает Proxies.Emplace(MoveTemp(Proxy))
134 Объявляет — FCompositeTestView TestView;
135 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y); for (int32 i = 0; i < NumScenarios; ++i) { const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("Transform2DTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("Transform2DTest.Output")); { FTransform2DTestUploadParameters* Params = GraphBuilder.AllocParameters<FTransform2DTestUploadParameters>(); Params->InputTexture = InputTexture; GraphBuilder.AddPass( RDG_EVENT_NAME("Transform2DTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = FLinearColor(Col / (GTestViewSize.X - 1.0f), 0.0f, 0.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Bilinear; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FTransform2DTestDownloadParameters* Params = GraphBuilder.AllocParameters<FTransform2DTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("Transform2DTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 4], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
210 Объявляет — constexpr float Tolerance = 1e-3f;
211 Объявляет — const int32 SampleCol = GTestViewSize.X / 4;
212 Объявляет — const int32 SampleRow = GTestViewSize.Y / 2;
213 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
215   Объявляет — const FTransform2DScenario& S = GScenarios[i];
216   Объявляет — const FLinearColor& Actual = ResultRDG[i];
218   Объявляет — const float ExpectedR = Transform2DExpectedR( S.ScaleUV, S.Translation, S.RotationDegrees, S.Pivot, S.AspectRatio, SampleCol, SampleRow, GTestViewSize.X, GTestViewSize.Y);
222   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, ExpectedR, Tolerance)
223   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, 1.0f, Tolerance)
226 Возвращает true
```

<a id="sym-126257"></a>

## UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTransform2DTest.cpp, строка 137 · function

```
UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 137–208

```
136 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
138 Объявляет — const FIntRect PixelRect(0, 0, GTestViewSize.X, GTestViewSize.Y);
140 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
142   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
145   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("Transform2DTest.Input"));
147   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( GTestViewSize, PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
150   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("Transform2DTest.Output"));
153   Объявляет — FTransform2DTestUploadParameters* Params = GraphBuilder.AllocParameters<FTransform2DTestUploadParameters>();
154   Записывает в Params->InputTexture значение InputTexture
156   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Transform2DTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); for (int32 Row = 0; Row < GTestViewSize.Y; ++Row) { FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride); for (int32 Col = 0; Col < GTestViewSize.X; ++Col) { RowPtr[Col] = FLinearColor(Col / (GTestViewSize.X - 1.0f), 0.0f, 0.0f, 1.0f); } } RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
175   Объявляет — FPassInputArray Inputs;
177   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
178   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
179   Записывает в In.Metadata.Filter значение SF_Bilinear
181   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
184   Объявляет — FPassContext PassContext;
185   Записывает в PassContext.OutputViewRect значение PixelRect
187   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
190   Объявляет — FTransform2DTestDownloadParameters* Params = GraphBuilder.AllocParameters<FTransform2DTestDownloadParameters>();
191   Записывает в Params->OutputTexture значение OutputTexture
193   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
194   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Transform2DTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride); FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 4], sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126258"></a>

## UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102::__anon3727e1ae0202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTransform2DTest.cpp, строка 160 · function

```
UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102::__anon3727e1ae0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 160–172

```
159 Захват лямбды — [Params]
161 Объявляет — uint32 Stride = 0;
162 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
163 Цикл — for (int32 Row = 0; Row < GTestViewSize.Y; ++Row)
165   Объявляет — FLinearColor* RowPtr = reinterpret_cast<FLinearColor*>(static_cast<uint8*>(Data) + Row * Stride);
166   Цикл — for (int32 Col = 0; Col < GTestViewSize.X; ++Col)
168     Записывает в RowPtr[Col] значение FLinearColor(Col / (GTestViewSize.X - 1.0f), 0.0f, 0.0f, 1.0f)
171 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126259"></a>

## UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102::__anon3727e1ae0302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTransform2DTest.cpp, строка 198 · function

```
UE::Composite::Tests::FCompositeTransform2DPassTest::RunTest::__anon3727e1ae0102::__anon3727e1ae0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [ResultPtr, Params]
199 Объявляет — uint32 Stride = 0;
200 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
201 Объявляет — const FLinearColor* RowPtr = reinterpret_cast<const FLinearColor*>( static_cast<const uint8*>(Data) + (GTestViewSize.Y / 2) * Stride);
203 Вызывает FMemory::Memcpy(ResultPtr, &RowPtr[GTestViewSize.X / 4], sizeof(FLinearColor))
204 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126260"></a>

## UE::Composite::Tests::Translucency::TranslucencyCPU

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTranslucencyTest.cpp, строка 35 · function

```
FLinearColor UE::Composite::Tests::Translucency::TranslucencyCPU(FLinearColor In,ECompositeAlphaPremultiplication PremultOp,float Fade,ECompositeAlphaOverride Override)
```

AST · строки 35–65

```
41 Если (PremultOp == ECompositeAlphaPremultiplication::Premultiply)
43   Обновляет In.R операцией *= с In.A
44   Обновляет In.G операцией *= с In.A
45   Обновляет In.B операцией *= с In.A
46   Обновляет In.R операцией *= с Fade
46   Обновляет In.G операцией *= с Fade
46   Обновляет In.B операцией *= с Fade
46   Обновляет In.A операцией *= с Fade
48 Иначе
48   Если (PremultOp == ECompositeAlphaPremultiplication::Unpremultiply)
50     Объявляет — const float Rcp = In.A > 0.f ? 1.f / In.A : 0.f;
51     Обновляет In.R операцией *= с Rcp
52     Обновляет In.G операцией *= с Rcp
53     Обновляет In.B операцией *= с Rcp
54     Обновляет In.A операцией *= с Fade
56   Иначе
58     Обновляет In.R операцией *= с Fade
58     Обновляет In.G операцией *= с Fade
58     Обновляет In.B операцией *= с Fade
58     Обновляет In.A операцией *= с Fade
61 Если (Override == ECompositeAlphaOverride::Zero)
61   Записывает в In.A значение 0.f
62 Если (Override == ECompositeAlphaOverride::One)
62   Записывает в In.A значение 1.f
64 Возвращает In
```

<a id="sym-126261"></a>

## UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTranslucencyTest.cpp, строка 95 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeTranslucencyPassTest,"Composite.UnitTests.TranslucencyPass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest(const FString & Parameter)
```

AST · строки 95–203

```
97 Объявляет — using namespace UE::Composite::Private;
98 Объявляет — using namespace UE::CompositeCore;
99 Объявляет — using namespace Translucency;
101 Объявляет — const int32 NumScenarios = UE_ARRAY_COUNT(GScenarios);
103 Объявляет — TArray<FLinearColor> ResultRDG;
104 Вызывает ResultRDG.SetNumZeroed(NumScenarios)
106 Объявляет — TArray<FTranslucencyPassProxy> Proxies;
107 Вызывает Proxies.Reserve(NumScenarios)
108 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
110   Объявляет — const FTranslucencyScenario& S = GScenarios[i];
111   Объявляет — FTranslucencyPassProxy Proxy(GetDefaultInputDeclArray());
112   Записывает в Proxy.PremultOp значение S.PremultOp
113   Записывает в Proxy.Fade значение S.Fade
114   Записывает в Proxy.OverrideOutputAlpha значение S.Override
115   Вызывает Proxies.Emplace(MoveTemp(Proxy))
118 Объявляет — FCompositeTestView TestView;
119 Вызывает DispatchAndWait(TestView.Get(), [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)](FRDGBuilder& GraphBuilder, const FSceneView& View) mutable { // 1×1 textures are sufficient: the translucency pass operates per-pixel uniformly. const FIntRect PixelRect(0, 0, 1, 1); for (int32 i = 0; i < NumScenarios; ++i) { const FTranslucencyScenario& S = GScenarios[i]; const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( FIntPoint(1, 1), PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("TranslucencyTest.Input")); const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( FIntPoint(1, 1), PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("TranslucencyTest.Output")); { FTranslucencyTestUploadParameters* Params = GraphBuilder.AllocParameters<FTranslucencyTestUploadParameters>(); Params->InputTexture = InputTexture; const FLinearColor PixelValue = S.Input; GraphBuilder.AddPass( RDG_EVENT_NAME("TranslucencyTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); FMemory::Memcpy(Data, &PixelValue, sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); }); } FPassInputArray Inputs; { FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef(); In.Texture = FScreenPassTexture{ InputTexture, PixelRect }; In.Metadata.Filter = SF_Point; } Inputs.OverrideOutput = FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }; FPassContext PassContext; PassContext.OutputViewRect = PixelRect; Proxies[i].Add(GraphBuilder, View, Inputs, PassContext); { FTranslucencyTestDownloadParameters* Params = GraphBuilder.AllocParameters<FTranslucencyTestDownloadParameters>(); Params->OutputTexture = OutputTexture; FLinearColor* ResultPtr = &ResultRDG[i]; GraphBuilder.AddPass( RDG_EVENT_NAME("TranslucencyTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); FMemory::Memcpy(ResultPtr, Data, sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); }); } } })
189 Объявляет — constexpr float Tolerance = 1e-4f;
190 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
192   Объявляет — const FTranslucencyScenario& S = GScenarios[i];
193   Объявляет — const FLinearColor Expected = TranslucencyCPU(S.Input, S.PremultOp, S.Fade, S.Override);
194   Объявляет — const FLinearColor& Actual = ResultRDG[i];
196   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.R, Expected.R, Tolerance)
197   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.G, Expected.G, Tolerance)
198   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.B, Expected.B, Tolerance)
199   Вызывает UTEST_EQUAL_TOLERANCE(S.Label, Actual.A, Expected.A, Tolerance)
202 Возвращает true
```

<a id="sym-126262"></a>

## UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTranslucencyTest.cpp, строка 121 · function

```
UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102(FRDGBuilder& GraphBuilder, const FSceneView& View)
```

Лямбда AST · строки 121–187

```
120 Захват лямбды — [&ResultRDG, NumScenarios, Proxies = MoveTemp(Proxies)]
123 Объявляет — const FIntRect PixelRect(0, 0, 1, 1);
125 Цикл — for (int32 i = 0; i < NumScenarios; ++i)
127   Объявляет — const FTranslucencyScenario& S = GScenarios[i];
129   Объявляет — const FRDGTextureDesc InputDesc = FRDGTextureDesc::Create2D( FIntPoint(1, 1), PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
132   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputDesc, TEXT("TranslucencyTest.Input"));
134   Объявляет — const FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( FIntPoint(1, 1), PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::RenderTargetable);
137   Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("TranslucencyTest.Output"));
140   Объявляет — FTranslucencyTestUploadParameters* Params = GraphBuilder.AllocParameters<FTranslucencyTestUploadParameters>();
141   Записывает в Params->InputTexture значение InputTexture
143   Объявляет — const FLinearColor PixelValue = S.Input;
144   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TranslucencyTest.Upload[%d]", i), Params, ERDGPassFlags::Readback, [PixelValue, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false); FMemory::Memcpy(Data, &PixelValue, sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false); })
156   Объявляет — FPassInputArray Inputs;
158   Объявляет — FPassInput& In = Inputs.GetInputs().AddDefaulted_GetRef();
159   Записывает в In.Texture значение FScreenPassTexture{ InputTexture, PixelRect }
160   Записывает в In.Metadata.Filter значение SF_Point
162   Записывает в Inputs.OverrideOutput значение FScreenPassRenderTarget{ FScreenPassTexture{ OutputTexture, PixelRect }, ERenderTargetLoadAction::ENoAction }
165   Объявляет — FPassContext PassContext;
166   Записывает в PassContext.OutputViewRect значение PixelRect
168   Вызывает Proxies[i].Add(GraphBuilder, View, Inputs, PassContext)
171   Объявляет — FTranslucencyTestDownloadParameters* Params = GraphBuilder.AllocParameters<FTranslucencyTestDownloadParameters>();
172   Записывает в Params->OutputTexture значение OutputTexture
174   Объявляет — FLinearColor* ResultPtr = &ResultRDG[i];
175   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TranslucencyTest.Download[%d]", i), Params, ERDGPassFlags::Readback, [ResultPtr, Params](FRHICommandListImmediate& RHICmdList) { uint32 Stride = 0; const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false); FMemory::Memcpy(ResultPtr, Data, sizeof(FLinearColor)); RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false); })
```

<a id="sym-126263"></a>

## UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102::__anond695bbb70202

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTranslucencyTest.cpp, строка 148 · function

```
UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102::__anond695bbb70202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 148–153

```
147 Захват лямбды — [PixelValue, Params]
149 Объявляет — uint32 Stride = 0;
150 Объявляет — void* Data = RHICmdList.LockTexture2D(Params->InputTexture->GetRHI(), 0, RLM_WriteOnly, Stride, false);
151 Вызывает FMemory::Memcpy(Data, &PixelValue, sizeof(FLinearColor))
152 Вызывает RHICmdList.UnlockTexture2D(Params->InputTexture->GetRHI(), 0, false)
```

<a id="sym-126264"></a>

## UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102::__anond695bbb70302

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositePassTranslucencyTest.cpp, строка 179 · function

```
UE::Composite::Tests::FCompositeTranslucencyPassTest::RunTest::__anond695bbb70102::__anond695bbb70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 179–184

```
178 Захват лямбды — [ResultPtr, Params]
180 Объявляет — uint32 Stride = 0;
181 Объявляет — const void* Data = RHICmdList.LockTexture2D(Params->OutputTexture->GetRHI(), 0, RLM_ReadOnly, Stride, false);
182 Вызывает FMemory::Memcpy(ResultPtr, Data, sizeof(FLinearColor))
183 Вызывает RHICmdList.UnlockTexture2D(Params->OutputTexture->GetRHI(), 0, false)
```

<a id="sym-126265"></a>

## __anonb6e58c860111::CountShadowReflectionCatchers

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 14 · function

```
int32 __anonb6e58c860111::CountShadowReflectionCatchers(const ACompositeActor * InActor)
```

AST · строки 14–24

```
16 Если (!InActor)
18   Возвращает 0
21 Объявляет — TArray<UCompositeShadowReflectionCatcherComponent*> Catchers;
22 Вызывает InActor->GetComponents<UCompositeShadowReflectionCatcherComponent>(Catchers)
23 Возвращает Catchers.Num()
```

<a id="sym-126266"></a>

## BEFORE_EACH

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 37 · function

```
BEFORE_EACH()
```

AST · строки 37–47

```
39 Записывает в Spawner значение MakeUnique<FActorTestSpawner>()
41 Записывает в CompositeActor значение &Spawner->SpawnActor<ACompositeActor>()
42 Записывает в HiddenActor значение &Spawner->SpawnActor<AStaticMeshActor>()
44 Записывает в Layer значение NewObject<UCompositeLayerShadowReflection>(CompositeActor)
45 Вызывает CompositeActor->SetCompositeLayers({ Layer })
46 Вызывает Layer->SetIsEnabled(true)
```

<a id="sym-126267"></a>

## AFTER_EACH

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 49 · function

```
AFTER_EACH()
```

AST · строки 49–55

```
51 Записывает в Layer значение nullptr
52 Записывает в HiddenActor значение nullptr
53 Записывает в CompositeActor значение nullptr
54 Вызывает Spawner.Reset()
```

<a id="sym-126268"></a>

## TEST_METHOD

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 57 · function

```
TEST_METHOD(CreatesExactlyTwoCatchersWhenLayerEnabled)
```

AST · строки 57–62

```
59 Вызывает Layer->SetActors({ HiddenActor })
61 Вызывает ASSERT_THAT(AreEqual(2, CountShadowReflectionCatchers(CompositeActor)))
```

<a id="sym-126269"></a>

## TEST_METHOD

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 64 · function

```
TEST_METHOD(DoesNotAccumulateOnDisableEnableCycle)
```

AST · строки 64–74

```
66 Вызывает Layer->SetActors({ HiddenActor })
67 Вызывает ASSERT_THAT(AreEqual(2, CountShadowReflectionCatchers(CompositeActor)))
69 Вызывает Layer->SetIsEnabled(false)
70 Вызывает Layer->SetIsEnabled(true)
71 Вызывает Layer->SetActors({ HiddenActor })
73 Вызывает ASSERT_THAT(AreEqual(2, CountShadowReflectionCatchers(CompositeActor)))
```

<a id="sym-126270"></a>

## TEST_METHOD

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionLifecycleTest.cpp, строка 76 · function

```
TEST_METHOD(RepeatedSetActorsDoesNotDuplicate)
```

AST · строки 76–84

```
78 Цикл — for (int32 Iteration = 0; Iteration < 5; ++Iteration)
80   Вызывает Layer->SetActors({ HiddenActor })
83 Вызывает ASSERT_THAT(AreEqual(2, CountShadowReflectionCatchers(CompositeActor)))
```

<a id="sym-126271"></a>

## __anon6dbf91bb0111::GetShadowReflectionCatcherCount

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 23 · function

```
int32 __anon6dbf91bb0111::GetShadowReflectionCatcherCount(const ACompositeActor * InActor)
```

AST · строки 23–33

```
25 Если (!InActor)
27   Возвращает 0
30 Объявляет — TArray<UCompositeShadowReflectionCatcherComponent*> Catchers;
31 Вызывает InActor->GetComponents<UCompositeShadowReflectionCatcherComponent>(Catchers)
32 Возвращает Catchers.Num()
```

<a id="sym-126272"></a>

## __anon6dbf91bb0111::FindCompositeActor

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 35 · function

```
ACompositeActor * __anon6dbf91bb0111::FindCompositeActor(UWorld * InWorld)
```

AST · строки 35–44

```
37 Если (!InWorld)
39   Возвращает nullptr
42 Объявляет — TActorIterator<ACompositeActor> It(InWorld);
43 Возвращает It ? *It : nullptr
```

<a id="sym-126273"></a>

## __anon6dbf91bb0111::CreateTestWorld

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 46 · function

```
UWorld * __anon6dbf91bb0111::CreateTestWorld(UPackage * InPackage,FName InName)
```

AST · строки 46–52

```
48 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(EWorldType::Editor);
49 Объявляет — UWorld* World = UWorld::CreateWorld(EWorldType::Editor, /*bInformEngineOfWorld=*/false, InName, InPackage);
50 Вызывает WorldContext.SetCurrentWorld(World)
51 Возвращает World
```

<a id="sym-126274"></a>

## __anon6dbf91bb0111::TearDownTestWorld

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 54 · function

```
void __anon6dbf91bb0111::TearDownTestWorld(UWorld * & InOutWorld)
```

AST · строки 54–65

```
56 Если (!InOutWorld)
58   Завершает вызов без значения
61 Вызывает GEngine->DestroyWorldContext(InOutWorld)
62 Вызывает InOutWorld->DestroyWorld(/*bBroadcastWorldDestroyedEvent=*/true)
63 Вызывает InOutWorld->MarkAsGarbage()
64 Записывает в InOutWorld значение nullptr
```

<a id="sym-126275"></a>

## BEFORE_EACH

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 84 · function

```
BEFORE_EACH()
```

AST · строки 84–109

```
86 Записывает в OriginalPackageName значение FString::Printf( TEXT("/Engine/Transient/ShadowReflectionTest_%s"), *FGuid::NewGuid().ToString(EGuidFormats::Digits))
89 Записывает в TempFilename значение FPaths::ConvertRelativePathToFull( FPackageName::LongPackageNameToFilename(OriginalPackageName, FPackageName::GetMapPackageExtension()))
92 Записывает в OriginalPackage значение CreatePackage(*OriginalPackageName)
93 Вызывает OriginalPackage->SetFlags(RF_Standalone | RF_Public)
95 Записывает в OriginalWorld значение CreateTestWorld(OriginalPackage, FName("PersistedWorld"))
96 Вызывает OriginalWorld->SetFlags(RF_Standalone | RF_Public)
97 Вызывает OriginalPackage->ThisContainsMap()
99 Записывает в CompositeActor значение OriginalWorld->SpawnActor<ACompositeActor>()
100 Записывает в HiddenActor значение OriginalWorld->SpawnActor<AStaticMeshActor>()
102 Записывает в Layer значение NewObject<UCompositeLayerShadowReflection>(CompositeActor)
103 Вызывает CompositeActor->SetCompositeLayers({ Layer })
104 Вызывает Layer->SetIsEnabled(true)
105 Вызывает Layer->SetActors({ HiddenActor })
108 Вызывает ASSERT_THAT(AreEqual(2, GetShadowReflectionCatcherCount(CompositeActor)))
```

<a id="sym-126276"></a>

## AFTER_EACH

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 111 · function

```
AFTER_EACH()
```

AST · строки 111–128

```
113 Записывает в CompositeActor значение nullptr
114 Записывает в HiddenActor значение nullptr
115 Записывает в Layer значение nullptr
117 Вызывает TearDownTestWorld(OriginalWorld)
118 Вызывает TearDownTestWorld(ReloadedWorld)
120 Записывает в OriginalPackage значение nullptr
122 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
124 Если (!TempFilename.IsEmpty())
126   Вызывает IFileManager::Get().Delete(*TempFilename, /*RequireExists=*/false, /*EvenReadOnly=*/true, /*Quiet=*/true)
```

<a id="sym-126277"></a>

## TEST_METHOD

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeShadowReflectionPersistenceTest.cpp, строка 130 · function

```
TEST_METHOD(SurvivesSaveReloadWithoutDuplication)
```

AST · строки 130–163

```
133 Объявляет — const bool bSaved = UPackage::SavePackage(OriginalPackage, OriginalWorld, *TempFilename, FSavePackageArgs());
134 Вызывает ASSERT_THAT(IsTrue(bSaved))
138 Вызывает TearDownTestWorld(OriginalWorld)
140 Объявляет — const FString SavedLongName = OriginalPackageName;
141 Объявляет — const FName DiscardedName = MakeUniqueObjectName(GetTransientPackage(), UPackage::StaticClass(), TEXT("DiscardedShadowReflectionPkg"));
142 Вызывает OriginalPackage->Rename( *DiscardedName.ToString(), GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
146 Записывает в OriginalPackage значение nullptr
149 Объявляет — UPackage* LoadedPackage = LoadPackage(nullptr, *SavedLongName, LOAD_None);
150 Вызывает ASSERT_THAT(IsNotNull(LoadedPackage))
152 Записывает в ReloadedWorld значение UWorld::FindWorldInPackage(LoadedPackage)
153 Вызывает ASSERT_THAT(IsNotNull(ReloadedWorld))
155 Объявляет — FWorldContext& ReloadedContext = GEngine->CreateNewWorldContext(EWorldType::Editor);
156 Вызывает ReloadedContext.SetCurrentWorld(ReloadedWorld)
158 Объявляет — ACompositeActor* ReloadedActor = FindCompositeActor(ReloadedWorld);
159 Вызывает ASSERT_THAT(IsNotNull(ReloadedActor))
162 Вызывает ASSERT_THAT(AreEqual(2, GetShadowReflectionCatcherCount(ReloadedActor)))
```

<a id="sym-126278"></a>

## UE::Composite::Tests::FCompositeTestView::FDummyRenderTarget::GetSizeXY

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeTestHelpers.h, строка 31 · function

```
FIntPoint UE::Composite::Tests::FCompositeTestView::FDummyRenderTarget::GetSizeXY() const
```

AST · строки 31–31

```
31 Возвращает GTestViewSize
```

<a id="sym-126279"></a>

## UE::Composite::Tests::FCompositeTestView::FCompositeTestView

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeTestHelpers.h, строка 39 · function

```
UE::Composite::Tests::FCompositeTestView::FCompositeTestView()
```

AST · строки 39–50

```
40 Инициализирует — : ViewFamily(FSceneViewFamily::ConstructionValues(&DummyRT, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()))
43 Объявляет — FSceneViewInitOptions ViewInitOptions;
44 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
45 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
46 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
47 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
48 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint::ZeroValue, GTestViewSize))
49 Записывает в TestView значение MakeUnique<FSceneView>(ViewInitOptions)
```

<a id="sym-126280"></a>

## UE::Composite::Tests::FCompositeTestView::Get

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeTestHelpers.h, строка 52 · function

```
FSceneView * UE::Composite::Tests::FCompositeTestView::Get() const
```

Возвращает результат TestView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TestView.Get()
```

<a id="sym-126281"></a>

## UE::Composite::Tests::DispatchAndWait

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeTestHelpers.h, строка 60 · function

```
void UE::Composite::Tests::DispatchAndWait(FSceneView * ViewPtr,TUniqueFunction<void (FRDGBuilder &,const FSceneView &)> Work,TUniqueFunction<void (FRHICommandListImmediate &)> PostWork={})
```

AST · строки 60–80

```
65 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
67 Вызывает ENQUEUE_RENDER_COMMAND(CompositeTestDispatch)( [ViewPtr, Signal, Work = MoveTemp(Work), PostWork = MoveTemp(PostWork)](FRHICommandListImmediate& RHICmdList) mutable { FRDGBuilder GraphBuilder(RHICmdList); Work(GraphBuilder, *ViewPtr); GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); if (PostWork) { PostWork(RHICmdList); } Signal->Trigger(); })
78 Вызывает Signal->Wait()
79 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Signal)
```

<a id="sym-126282"></a>

## UE::Composite::Tests::DispatchAndWait::__anon78cd3a7d0102

Plugins/Compositing/Composite/Source/Composite/Private/Tests/CompositeTestHelpers.h, строка 69 · function

```
UE::Composite::Tests::DispatchAndWait::__anon78cd3a7d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — [ViewPtr, Signal, Work = MoveTemp(Work), PostWork = MoveTemp(PostWork)]
70 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
71 Вызывает Work(GraphBuilder, *ViewPtr)
72 Вызывает GraphBuilder.Execute()
73 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
74 Если (PostWork)
74   Вызывает PostWork(RHICmdList)
75 Вызывает Signal->Trigger()
```

<a id="sym-126283"></a>

## UCompositeDepthMeshComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 20 · prototype

```
UE_API void UCompositeDepthMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125671)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-126284"></a>

## UCompositeDepthMeshComponent::OnComponentCreated

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 24 · prototype

```
UE_API void UCompositeDepthMeshComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0126.md#sym-125672)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-126285"></a>

## UCompositeDepthMeshComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 25 · prototype

```
UE_API void UCompositeDepthMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125673)

<a id="sym-126286"></a>

## UCompositeDepthMeshComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 26 · prototype

```
UE_API void UCompositeDepthMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125674)

<a id="sym-126287"></a>

## UCompositeDepthMeshComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 30 · prototype

```
UE_API void UCompositeDepthMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125678)

<a id="sym-126288"></a>

## UCompositeDepthMeshComponent::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 31 · prototype

```
UE_API void UCompositeDepthMeshComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125679)

<a id="sym-126289"></a>

## UCompositeDepthMeshComponent::CalcBounds

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 47 · prototype

```
UE_API FBoxSphereBounds UCompositeDepthMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125675)

<a id="sym-126290"></a>

## UCompositeDepthMeshComponent::UpdateMaterial

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 51 · prototype

```
void UCompositeDepthMeshComponent::UpdateMaterial()
```

[Разбор связанной реализации](symbols-0126.md#sym-125676)

Комментарий исходника

```
Convert material to MID and update its parameters.
```

<a id="sym-126291"></a>

## UCompositeDepthMeshComponent::GenerateGridMesh_Editor

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeDepthMeshComponent.h, строка 55 · prototype

```
void UCompositeDepthMeshComponent::GenerateGridMesh_Editor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125680)

Комментарий исходника

```
Generate our static grid mesh based on the resolution parameters.
```

<a id="sym-126292"></a>

## UCompositeMeshComponent::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 33 · prototype

```
UE_API void UCompositeMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0126.md#sym-125683)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-126293"></a>

## UCompositeMeshComponent::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 34 · prototype

```
UE_API void UCompositeMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0126.md#sym-125685)

<a id="sym-126294"></a>

## UCompositeMeshComponent::PostEditImport

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 35 · prototype

```
UE_API void UCompositeMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0126.md#sym-125686)

<a id="sym-126295"></a>

## UCompositeMeshComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 36 · prototype

```
UE_API void UCompositeMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125687)

<a id="sym-126296"></a>

## UCompositeMeshComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 40 · prototype

```
UE_API void UCompositeMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125684)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-126297"></a>

## UCompositeMeshComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 41 · prototype

```
UE_API void UCompositeMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125688)

<a id="sym-126298"></a>

## UCompositeMeshComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 45 · prototype

```
UE_API void UCompositeMeshComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125692)

<a id="sym-126299"></a>

## UCompositeMeshComponent::GetMaterialType

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 50 · function

```
ECompositeMeshMaterialType UCompositeMeshComponent::GetMaterialType() const
```

AST · строки 50–50

```
50 Возвращает MaterialType
```

<a id="sym-126300"></a>

## UCompositeMeshComponent::SetMaterialType

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 54 · prototype

```
void UCompositeMeshComponent::SetMaterialType(ECompositeMeshMaterialType InMaterialType)
```

[Разбор связанной реализации](symbols-0126.md#sym-125689)

Комментарий исходника

```
Set material type.
```

<a id="sym-126301"></a>

## UCompositeMeshComponent::CreateRenderState_Concurrent

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeMeshComponent.h, строка 58 · prototype

```
void UCompositeMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0126.md#sym-125690)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-126302"></a>

## UCompositeSceneCapture2DComponent::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeSceneCapture2DComponent.h, строка 20 · prototype

```
UE_API void UCompositeSceneCapture2DComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125705)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126303"></a>

## UCompositeSceneCapture2DComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeSceneCapture2DComponent.h, строка 23 · prototype

```
UE_API void UCompositeSceneCapture2DComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125706)

<a id="sym-126304"></a>

## UCompositeSceneCapture2DComponent::GetViewOwner

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeSceneCapture2DComponent.h, строка 28 · prototype

```
UE_API const AActor * UCompositeSceneCapture2DComponent::GetViewOwner() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125707)

Комментарий исходника

```
~ Begin USceneCaptureComponent Interface
```

<a id="sym-126305"></a>

## UCompositeViewProjectionComponent::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 24 · prototype

```
UE_API void UCompositeViewProjectionComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0126.md#sym-125719)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-126306"></a>

## UCompositeViewProjectionComponent::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 25 · prototype

```
UE_API void UCompositeViewProjectionComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0126.md#sym-125721)

<a id="sym-126307"></a>

## UCompositeViewProjectionComponent::PostEditImport

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 26 · prototype

```
UE_API void UCompositeViewProjectionComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0126.md#sym-125722)

<a id="sym-126308"></a>

## UCompositeViewProjectionComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 27 · prototype

```
UE_API void UCompositeViewProjectionComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125723)

<a id="sym-126309"></a>

## UCompositeViewProjectionComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 31 · prototype

```
UE_API void UCompositeViewProjectionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125720)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-126310"></a>

## UCompositeViewProjectionComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 32 · prototype

```
UE_API void UCompositeViewProjectionComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0126.md#sym-125724)

<a id="sym-126311"></a>

## UCompositeViewProjectionComponent::TickComponent

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 33 · prototype

```
UE_API void UCompositeViewProjectionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0126.md#sym-125726)

<a id="sym-126312"></a>

## UCompositeViewProjectionComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 37 · prototype

```
UE_API void UCompositeViewProjectionComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125727)

<a id="sym-126313"></a>

## UCompositeViewProjectionComponent::ForceUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 64 · prototype

```
UE_API void UCompositeViewProjectionComponent::ForceUpdate()
```

[Разбор связанной реализации](symbols-0126.md#sym-125713)

Комментарий исходника

```
Force update the Material Parameter Collection this frame.
```

<a id="sym-126314"></a>

## UCompositeViewProjectionComponent::GetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 68 · prototype

```
UE_API UCameraComponent * UCompositeViewProjectionComponent::GetCameraComponent() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125714)

Комментарий исходника

```
Camera component getter.
```

<a id="sym-126315"></a>

## UCompositeViewProjectionComponent::SetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 72 · prototype

```
UE_API void UCompositeViewProjectionComponent::SetCameraComponent(UCameraComponent * InComponent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125715)

Комментарий исходника

```
Camera component setter.
```

<a id="sym-126316"></a>

## UCompositeViewProjectionComponent::GetCameraActor

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 76 · prototype

```
UE_API const TSoftObjectPtr<AActor> & UCompositeViewProjectionComponent::GetCameraActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125716)

Комментарий исходника

```
Camera actor getter.
```

<a id="sym-126317"></a>

## UCompositeViewProjectionComponent::SetCameraActor

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 80 · prototype

```
UE_API void UCompositeViewProjectionComponent::SetCameraActor(const TSoftObjectPtr<AActor> & InActor)
```

[Разбор связанной реализации](symbols-0126.md#sym-125717)

Комментарий исходника

```
Camera actor setter.
```

<a id="sym-126318"></a>

## UCompositeViewProjectionComponent::InitDefaultCamera

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 94 · prototype

```
void UCompositeViewProjectionComponent::InitDefaultCamera()
```

[Разбор связанной реализации](symbols-0126.md#sym-125718)

Комментарий исходника

```
Initialize CameraActor from the outer CompositeActor's camera, or default to the owning actor.
```

<a id="sym-126319"></a>

## UCompositeViewProjectionComponent::UpdateProjection

Plugins/Compositing/Composite/Source/Composite/Public/Components/CompositeViewProjectionComponent.h, строка 97 · prototype

```
void UCompositeViewProjectionComponent::UpdateProjection(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125725)

Комментарий исходника

```
Update the Material Parameter Collection with the camera view transform information.
```

<a id="sym-126320"></a>

## ACompositeActor::ACompositeActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 60 · prototype

```
UE_API ACompositeActor::ACompositeActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125733)

Комментарий исходника

```
Constructor.
```

<a id="sym-126321"></a>

## ACompositeActor::~ACompositeActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 63 · prototype

```
UE_API ACompositeActor::~ACompositeActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125734)

Комментарий исходника

```
Destructor.
```

<a id="sym-126322"></a>

## ACompositeActor::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 66 · prototype

```
UE_API void ACompositeActor::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125735)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-126323"></a>

## ACompositeActor::PreRegisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 70 · prototype

```
UE_API void ACompositeActor::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0126.md#sym-125736)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-126324"></a>

## ACompositeActor::PostRegisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 71 · prototype

```
UE_API void ACompositeActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0126.md#sym-125737)

<a id="sym-126325"></a>

## ACompositeActor::UnregisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 72 · prototype

```
UE_API void ACompositeActor::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-0126.md#sym-125738)

<a id="sym-126326"></a>

## ACompositeActor::PostUnregisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 73 · prototype

```
UE_API void ACompositeActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0126.md#sym-125739)

<a id="sym-126327"></a>

## ACompositeActor::Tick

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 74 · prototype

```
UE_API void ACompositeActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0126.md#sym-125740)

<a id="sym-126328"></a>

## ACompositeActor::Destroyed

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 75 · prototype

```
UE_API void ACompositeActor::Destroyed()
```

[Разбор связанной реализации](symbols-0126.md#sym-125741)

<a id="sym-126329"></a>

## ACompositeActor::PreDuplicateFromRoot

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 79 · prototype

```
UE_API void ACompositeActor::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0126.md#sym-125742)

<a id="sym-126330"></a>

## ACompositeActor::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 80 · prototype

```
UE_API void ACompositeActor::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0126.md#sym-125743)

<a id="sym-126331"></a>

## ACompositeActor::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 81 · prototype

```
UE_API void ACompositeActor::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125744)

<a id="sym-126332"></a>

## ACompositeActor::PostEditChangeChainProperty

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 82 · prototype

```
UE_API void ACompositeActor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125745)

<a id="sym-126333"></a>

## ACompositeActor::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 83 · prototype

```
UE_API void ACompositeActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125746)

<a id="sym-126334"></a>

## ACompositeActor::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 84 · prototype

```
UE_API void ACompositeActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125747)

<a id="sym-126335"></a>

## ACompositeActor::SetIsTemporarilyHiddenInEditor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 85 · prototype

```
UE_API void ACompositeActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-0126.md#sym-125748)

<a id="sym-126336"></a>

## ACompositeActor::ShouldTickIfViewportsOnly

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 86 · prototype

```
UE_API bool ACompositeActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125749)

<a id="sym-126337"></a>

## ACompositeActor::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 91 · prototype

```
UE_API bool ACompositeActor::GetIsActive() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125750)

Комментарий исходника

```
Get the (locally) active state.
```

<a id="sym-126338"></a>

## ACompositeActor::SetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 95 · prototype

```
UE_API void ACompositeActor::SetIsActive(bool bInActive)
```

[Разбор связанной реализации](symbols-0126.md#sym-125751)

Комментарий исходника

```
Set the (locally) active state.
```

<a id="sym-126339"></a>

## ACompositeActor::GetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 99 · prototype

```
UE_API bool ACompositeActor::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125752)

Комментарий исходника

```
Get the enabled state.
```

<a id="sym-126340"></a>

## ACompositeActor::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 103 · prototype

```
UE_API void ACompositeActor::SetIsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0126.md#sym-125753)

Комментарий исходника

```
Set the enabled state.
```

<a id="sym-126341"></a>

## ACompositeActor::GetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 107 · prototype

```
UE_API UCameraComponent * ACompositeActor::GetCameraComponent() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125754)

Комментарий исходника

```
Camera component getter.
```

<a id="sym-126342"></a>

## ACompositeActor::SetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 111 · prototype

```
UE_API void ACompositeActor::SetCameraComponent(UCameraComponent * InComponent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125755)

Комментарий исходника

```
Camera component setter.
```

<a id="sym-126343"></a>

## ACompositeActor::GetCameraActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 115 · prototype

```
UE_API const TSoftObjectPtr<AActor> & ACompositeActor::GetCameraActor() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125756)

Комментарий исходника

```
Camera actor getter.
```

<a id="sym-126344"></a>

## ACompositeActor::SetCameraActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 119 · prototype

```
UE_API void ACompositeActor::SetCameraActor(const TSoftObjectPtr<AActor> & InActor)
```

[Разбор связанной реализации](symbols-0126.md#sym-125757)

Комментарий исходника

```
Camera actor setter.
```

<a id="sym-126345"></a>

## ACompositeActor::ClearCameraActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 123 · prototype

```
UE_API void ACompositeActor::ClearCameraActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125758)

Комментарий исходника

```
Clear the camera actor and any stored spawnable binding. Use this rather than SetCameraActor(nullptr) to fully clear; SetCameraActor(nullptr) preserves the binding so Tick can re-resolve through sequencer despawns.
```

<a id="sym-126346"></a>

## ACompositeActor::GetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 127 · prototype

```
UE_API TArray<UCompositeLayerBase * > ACompositeActor::GetCompositeLayers()
```

[Разбор связанной реализации](symbols-0126.md#sym-125759)

Комментарий исходника

```
Get the composite layers.
```

<a id="sym-126347"></a>

## ACompositeActor::GetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 130 · prototype

```
UE_API const TArray<TObjectPtr<UCompositeLayerBase>> & ACompositeActor::GetCompositeLayers() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125760)

Комментарий исходника

```
Get the composite layers.
```

<a id="sym-126348"></a>

## ACompositeActor::SetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 134 · prototype

```
UE_API void ACompositeActor::SetCompositeLayers(TArray<UCompositeLayerBase * > InLayers)
```

[Разбор связанной реализации](symbols-0126.md#sym-125761)

Комментарий исходника

```
Set the composite layers.
```

<a id="sym-126349"></a>

## ACompositeActor::GetVPRole

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 138 · prototype

```
UE_API FGameplayTag ACompositeActor::GetVPRole() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125766)

Комментарий исходника

```
Get the vp role.
```

<a id="sym-126350"></a>

## ACompositeActor::SetVPRole

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 142 · prototype

```
UE_API void ACompositeActor::SetVPRole(FGameplayTag Value)
```

[Разбор связанной реализации](symbols-0126.md#sym-125767)

Комментарий исходника

```
Set the vp role.
```

<a id="sym-126351"></a>

## ACompositeActor::ShowPlatePreview

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 150 · prototype

```
UE_API bool ACompositeActor::ShowPlatePreview(TObjectPtr<class UCompositePassColorKeyer> InRequestingKeyer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125762)

Комментарий исходника

```
Displays the plate texture preview in the level editor's 'picture-in-picture'
@param InRequestingKeyer The keyer pass on the plate layer that is requesting the preview be displayed
@return true if the preview was started
```

<a id="sym-126352"></a>

## ACompositeActor::HidePlatePreview

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 152 · prototype

```
UE_API void ACompositeActor::HidePlatePreview()
```

[Разбор связанной реализации](symbols-0126.md#sym-125763)

Комментарий исходника

```
Hides the plate texture preview
```

<a id="sym-126353"></a>

## ACompositeActor::IsPlatePreviewActive

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 155 · prototype

```
UE_API bool ACompositeActor::IsPlatePreviewActive() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125764)

Комментарий исходника

```
Gets whether the plate texture preview is currently being displayed
```

<a id="sym-126354"></a>

## ACompositeActor::HasSpawnableBinding

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 188 · function

```
bool ACompositeActor::HasSpawnableBinding() const
```

Возвращает результат CameraSpawnableBinding.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает CameraSpawnableBinding.IsValid()
```

<a id="sym-126355"></a>

## ACompositeActor::DetectAndStoreSpawnableBinding

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 191 · prototype

```
UE_API void ACompositeActor::DetectAndStoreSpawnableBinding(AActor * InActor)
```

[Разбор связанной реализации](symbols-0126.md#sym-125765)

Комментарий исходника

```
Detect if a camera actor is a sequencer spawnable and store its binding info.
```

<a id="sym-126356"></a>

## ACompositeActor::FindOrCreateSceneCapture

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 240 · prototype

```
UE_API RetType * ACompositeActor::FindOrCreateSceneCapture(const UCompositePassBase * InPass,int32 InIndex=0,FName InBaseName=NAME_None)
```

Комментарий исходника

```
Convenience function used by passes or layers to request a scene capture component.
```

<a id="sym-126357"></a>

## ACompositeActor::DestroySceneCaptures

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 243 · prototype

```
UE_API void ACompositeActor::DestroySceneCaptures(const UCompositePassBase * InPass)
```

[Разбор связанной реализации](symbols-0126.md#sym-125770)

Комментарий исходника

```
Convenience function used by passes or layers to remove scene capture components.
```

<a id="sym-126358"></a>

## ACompositeActor::IsRendering

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 246 · prototype

```
UE_API bool ACompositeActor::IsRendering() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125771)

Комментарий исходника

```
Returns true if the composite is actively rendering.
```

<a id="sym-126359"></a>

## ACompositeActor::IsInVPRole

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 249 · prototype

```
UE_API bool ACompositeActor::IsInVPRole() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125772)

Комментарий исходника

```
Check if the actor's role matches the session role.
```

<a id="sym-126360"></a>

## ACompositeActor::PropagateStateChange

Plugins/Compositing/Composite/Source/Composite/Public/CompositeActor.h, строка 253 · prototype

```
void ACompositeActor::PropagateStateChange(ECompositeStateChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0126.md#sym-125773)

Комментарий исходника

```
Propagate rendering state changes to layers and the composite core subsystem.
```

<a id="sym-126361"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/Composite/Public/CompositeAssetUserData.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPostEditChangeOwner,UPrimitiveComponent &)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPostEditChangeOwner,UPrimitiveComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-126362"></a>

## UCompositeAssetUserData::PostEditChangeOwner

Plugins/Compositing/Composite/Source/Composite/Public/CompositeAssetUserData.h, строка 25 · prototype

```
void UCompositeAssetUserData::PostEditChangeOwner(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125774)

Комментарий исходника

```
~ Begin UAssetUserData
```

<a id="sym-126363"></a>

## ACompositeDepthMeshActor::ACompositeDepthMeshActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeDepthMeshActor.h, строка 21 · prototype

```
UE_API ACompositeDepthMeshActor::ACompositeDepthMeshActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125792)

<a id="sym-126364"></a>

## ACompositeDepthMeshActor::~ACompositeDepthMeshActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeDepthMeshActor.h, строка 22 · prototype

```
UE_API ACompositeDepthMeshActor::~ACompositeDepthMeshActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125793)

<a id="sym-126365"></a>

## ACompositeMeshActor::ACompositeMeshActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeMeshActor.h, строка 21 · prototype

```
UE_API ACompositeMeshActor::ACompositeMeshActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125794)

<a id="sym-126366"></a>

## ACompositeMeshActor::~ACompositeMeshActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeMeshActor.h, строка 22 · prototype

```
UE_API ACompositeMeshActor::~ACompositeMeshActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125795)

<a id="sym-126367"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/Composite/Source/Composite/Public/CompositeModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogComposite,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-126368"></a>

## FCompositeModule::StartupModule

Plugins/Compositing/Composite/Source/Composite/Public/CompositeModule.h, строка 17 · prototype

```
void FCompositeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125797)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-126369"></a>

## FCompositeModule::ShutdownModule

Plugins/Compositing/Composite/Source/Composite/Public/CompositeModule.h, строка 18 · prototype

```
void FCompositeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125798)

<a id="sym-126370"></a>

## FCompositeModule::OnAllModuleLoadingPhasesComplete

Plugins/Compositing/Composite/Source/Composite/Public/CompositeModule.h, строка 23 · prototype

```
void FCompositeModule::OnAllModuleLoadingPhasesComplete()
```

[Разбор связанной реализации](symbols-0126.md#sym-125799)

Комментарий исходника

```
Engine all module loaded callback
```

<a id="sym-126371"></a>

## FCompositeModule::OnEnginePreExit

Plugins/Compositing/Composite/Source/Composite/Public/CompositeModule.h, строка 25 · prototype

```
void FCompositeModule::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0126.md#sym-125800)

Комментарий исходника

```
Engine pre-exit callback
```

<a id="sym-126372"></a>

## ACompositeSkySphereActor::ACompositeSkySphereActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 28 · prototype

```
UE_API ACompositeSkySphereActor::ACompositeSkySphereActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125834)

<a id="sym-126373"></a>

## ACompositeSkySphereActor::~ACompositeSkySphereActor

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 29 · prototype

```
UE_API ACompositeSkySphereActor::~ACompositeSkySphereActor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125836)

<a id="sym-126374"></a>

## ACompositeSkySphereActor::OnConstruction

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 32 · prototype

```
UE_API void ACompositeSkySphereActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0126.md#sym-125837)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-126375"></a>

## ACompositeSkySphereActor::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 33 · prototype

```
UE_API void ACompositeSkySphereActor::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125838)

<a id="sym-126376"></a>

## ACompositeSkySphereActor::EndPlay

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 34 · prototype

```
UE_API void ACompositeSkySphereActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0126.md#sym-125839)

<a id="sym-126377"></a>

## ACompositeSkySphereActor::SetTexture

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 39 · prototype

```
UE_API void ACompositeSkySphereActor::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0126.md#sym-125841)

Комментарий исходника

```
Sets the sky sphere texture and immediately updates the material.
```

<a id="sym-126378"></a>

## ACompositeSkySphereActor::GetTexture

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 43 · function

```
UE_API UTexture * ACompositeSkySphereActor::GetTexture() const
```

AST · строки 43–43

```
43 Возвращает Texture
```

<a id="sym-126379"></a>

## ACompositeSkySphereActor::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 50 · prototype

```
UE_API void ACompositeSkySphereActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125844)

<a id="sym-126380"></a>

## ACompositeSkySphereActor::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 51 · prototype

```
UE_API void ACompositeSkySphereActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125845)

<a id="sym-126381"></a>

## ACompositeSkySphereActor::UpdateMaterial

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 58 · prototype

```
void ACompositeSkySphereActor::UpdateMaterial()
```

[Разбор связанной реализации](symbols-0126.md#sym-125840)

Комментарий исходника

```
Updates the sky sphere MID with the current Texture value.
```

<a id="sym-126382"></a>

## ACompositeSkySphereActor::TryOpenMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 61 · prototype

```
void ACompositeSkySphereActor::TryOpenMediaProfileSource()
```

[Разбор связанной реализации](symbols-0126.md#sym-125842)

Комментарий исходника

```
If Texture is a MediaTexture from the active Media Profile, registers this actor as a consumer.
```

<a id="sym-126383"></a>

## ACompositeSkySphereActor::TryCloseMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSkySphereActor.h, строка 64 · prototype

```
void ACompositeSkySphereActor::TryCloseMediaProfileSource()
```

[Разбор связанной реализации](symbols-0126.md#sym-125843)

Комментарий исходника

```
Unregisters this actor as a consumer of any Media Profile source it previously opened.
```

<a id="sym-126384"></a>

## FCompositeSpawnableBinding::IsValid

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 36 · prototype

```
UE_API bool FCompositeSpawnableBinding::IsValid() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125848)

Комментарий исходника

```
Returns true if this binding has been populated with valid data.
```

<a id="sym-126385"></a>

## FCompositeSpawnableBinding::Invalidate

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 39 · prototype

```
UE_API void FCompositeSpawnableBinding::Invalidate()
```

[Разбор связанной реализации](symbols-0126.md#sym-125849)

Комментарий исходника

```
Reset the binding to an invalid state.
```

<a id="sym-126386"></a>

## FCompositeSpawnableBindings::HasBindingAt

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 59 · prototype

```
UE_API bool FCompositeSpawnableBindings::HasBindingAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125850)

Комментарий исходника

```
True if a spawnable binding is stored at Index. Used by details-panel customizations
to detect entries that should surface a [Pending Spawnable] hint — the caller is
responsible for first checking that the corresponding actor soft pointer is unresolved.
```

<a id="sym-126387"></a>

## FCompositeSpawnableBindings::TryResolveStale

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 66 · prototype

```
UE_API bool FCompositeSpawnableBindings::TryResolveStale(TArray<TSoftObjectPtr<AActor>> & Actors,UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125851)

Комментарий исходника

```
Resolve stale actor soft pointers from their stored bindings.
Returns true if at least one actor was resolved (callers may want to
re-apply side effects such as scene-capture component updates).
```

<a id="sym-126388"></a>

## FCompositeSpawnableBindings::TickResolveStale

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 75 · prototype

```
UE_API bool FCompositeSpawnableBindings::TickResolveStale(TArray<TSoftObjectPtr<AActor>> & Actors,UWorld * InWorld,uint32 InstanceId) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125852)

Комментарий исходника

```
Throttled wrapper around TryResolveStale for per-frame contexts (Tick / OnEndOfFrameUpdate).
Fires once every 60 frames (≈1 Hz at 60 FPS; scales with frame rate at higher refresh rates,
which is intentional — the throttle is a per-frame amortization, not a wall-clock cadence).
The frame phase is salted by InstanceId so different instances don't all hit Sequencer/world
iteration on the same frame. Pass the owning UObject's GetUniqueID().
```

<a id="sym-126389"></a>

## FCompositeSpawnableBindings::CachePreEditState

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 81 · prototype

```
UE_API void FCompositeSpawnableBindings::CachePreEditState(TArrayView<const TSoftObjectPtr<AActor>> Actors)
```

[Разбор связанной реализации](symbols-0126.md#sym-125853)

Комментарий исходника

```
Cache pre-edit state. Call before any operation that will replace the actor array
(PreEditChange, Blueprint/C++ setter) so that SyncOnPropertyChange can diff against it.
```

<a id="sym-126390"></a>

## FCompositeSpawnableBindings::SyncOnPropertyChange

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 90 · prototype

```
UE_API void FCompositeSpawnableBindings::SyncOnPropertyChange(TArrayView<TSoftObjectPtr<AActor>> NewActors,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0126.md#sym-125854)

Комментарий исходника

```
Sync bindings after the actor array has been replaced, using the state cached by
CachePreEditState. Carries over existing bindings for actors whose soft path is
unchanged, detects bindings for newly resolved actors, and leaves the side-channel
empty for stale entries with no prior binding. Call AFTER the internal setter has
applied the new array.
```

<a id="sym-126391"></a>

## UE::Composite::DetectSpawnableBinding

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 109 · prototype

```
UE_API FCompositeSpawnableBinding UE::Composite::DetectSpawnableBinding(AActor * InActor,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0126.md#sym-125846)

Комментарий исходника

```
Detect if an actor is a sequencer spawnable. Returns a valid binding or an empty struct.
```

<a id="sym-126392"></a>

## UE::Composite::TryResolveSpawnable

Plugins/Compositing/Composite/Source/Composite/Public/CompositeSpawnableBinding.h, строка 112 · prototype

```
UE_API AActor * UE::Composite::TryResolveSpawnable(const FCompositeSpawnableBinding & Binding,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0126.md#sym-125847)

Комментарий исходника

```
Resolve a spawnable actor from binding data. Returns nullptr if unresolved.
```

<a id="sym-126393"></a>

## UCompositeLayerBase::UCompositeLayerBase

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 40 · prototype

```
UE_API UCompositeLayerBase::UCompositeLayerBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125880)

Комментарий исходника

```
Constructor.
```

<a id="sym-126394"></a>

## UCompositeLayerBase::~UCompositeLayerBase

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 43 · prototype

```
UE_API UCompositeLayerBase::~UCompositeLayerBase()
```

[Разбор связанной реализации](symbols-0126.md#sym-125881)

Комментарий исходника

```
Destructor.
```

<a id="sym-126395"></a>

## UCompositeLayerBase::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 46 · prototype

```
UE_API void UCompositeLayerBase::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125882)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126396"></a>

## UCompositeLayerBase::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 47 · prototype

```
UE_API void UCompositeLayerBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125883)

<a id="sym-126397"></a>

## UCompositeLayerBase::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 50 · prototype

```
UE_API bool UCompositeLayerBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125884)

<a id="sym-126398"></a>

## UCompositeLayerBase::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 51 · prototype

```
UE_API void UCompositeLayerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125885)

<a id="sym-126399"></a>

## UCompositeLayerBase::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 59 · function

```
UE_API void UCompositeLayerBase::OnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-126400"></a>

## UCompositeLayerBase::OnRenderingStateChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 65 · function

```
UE_API void UCompositeLayerBase::OnRenderingStateChange(ECompositeStateChangeType ChangeType)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-126401"></a>

## UCompositeLayerBase::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 72 · function

```
UE_API void UCompositeLayerBase::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-126402"></a>

## UCompositeLayerBase::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 75 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerBase::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125886)

Комментарий исходника

```
Override to return a render-thread proxy for this layer. Proxy objects should be allocated from the provided allocator. Only called when GetIsActive() returns true.
```

<a id="sym-126403"></a>

## UCompositeLayerBase::UpdateSceneCaptureComponents

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 79 · prototype

```
UE_API void UCompositeLayerBase::UpdateSceneCaptureComponents(USceneCaptureComponent2D & SceneCaptureComponent,TArrayView<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0126.md#sym-125887)

Комментарий исходника

```
Convenience function to update scene capture primitive components, depending on the scene capture primitive render mode.
```

<a id="sym-126404"></a>

## UCompositeLayerBase::RegisterEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 82 · prototype

```
UE_API void UCompositeLayerBase::RegisterEndOfFrameUpdate(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0126.md#sym-125889)

Комментарий исходника

```
Activate the end-of-frame update callback.
```

<a id="sym-126405"></a>

## UCompositeLayerBase::AddChildPasses

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 105 · prototype

```
void UCompositeLayerBase::AddChildPasses(UE::CompositeCore::FPassInputDecl & InBasePassInput,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator,TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125890)

Комментарий исходника

```
Convenience function to register post-processing child passes.
```

<a id="sym-126406"></a>

## UCompositeLayerBase::GetMergeOperation

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 111 · prototype

```
ECompositeCoreMergeOp UCompositeLayerBase::GetMergeOperation(const FCompositeTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125891)

Комментарий исходника

```
Convenience function that returns the merge operation depending on the traversal context.
```

<a id="sym-126407"></a>

## UCompositeLayerBase::GetDefaultSecondInput

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 114 · prototype

```
UE::CompositeCore::FPassInputDecl UCompositeLayerBase::GetDefaultSecondInput(const FCompositeTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125892)

Комментарий исходника

```
Convenience function that returns the default secondary input depending on the traversal context.
```

<a id="sym-126408"></a>

## UCompositeLayerBase::ConditionalOnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerBase.h, строка 118 · prototype

```
void UCompositeLayerBase::ConditionalOnEndOfFrameUpdate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0126.md#sym-125893)

Комментарий исходника

```
Private end of frame callback implementation to condition the inherited function.
```

<a id="sym-126409"></a>

## UCompositeLayerMainRender::UCompositeLayerMainRender

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerMainRender.h, строка 22 · prototype

```
UE_API UCompositeLayerMainRender::UCompositeLayerMainRender(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125894)

Комментарий исходника

```
Constructor.
```

<a id="sym-126410"></a>

## UCompositeLayerMainRender::~UCompositeLayerMainRender

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerMainRender.h, строка 25 · prototype

```
UE_API UCompositeLayerMainRender::~UCompositeLayerMainRender()
```

[Разбор связанной реализации](symbols-0126.md#sym-125895)

Комментарий исходника

```
Destructor.
```

<a id="sym-126411"></a>

## UCompositeLayerMainRender::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerMainRender.h, строка 28 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerMainRender::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125896)

Комментарий исходника

```
Getter function to override, returning pass layer proxies to be passed to the render thread. (Proxy objects should be allocated from the provided allocator.)
```

<a id="sym-126412"></a>

## UCompositeLayerPlanarReflection::UCompositeLayerPlanarReflection

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 27 · prototype

```
UE_API UCompositeLayerPlanarReflection::UCompositeLayerPlanarReflection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125904)

Комментарий исходника

```
Constructor.
```

<a id="sym-126413"></a>

## UCompositeLayerPlanarReflection::~UCompositeLayerPlanarReflection

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 30 · prototype

```
UE_API UCompositeLayerPlanarReflection::~UCompositeLayerPlanarReflection()
```

[Разбор связанной реализации](symbols-0126.md#sym-125905)

Комментарий исходника

```
Destructor.
```

<a id="sym-126414"></a>

## UCompositeLayerPlanarReflection::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 32 · prototype

```
UE_API void UCompositeLayerPlanarReflection::OnRemoved(ACompositeActor * LastOwner)
```

[Разбор связанной реализации](symbols-0126.md#sym-125906)

<a id="sym-126415"></a>

## UCompositeLayerPlanarReflection::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 35 · prototype

```
UE_API void UCompositeLayerPlanarReflection::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125907)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126416"></a>

## UCompositeLayerPlanarReflection::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 38 · prototype

```
UE_API void UCompositeLayerPlanarReflection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125908)

<a id="sym-126417"></a>

## UCompositeLayerPlanarReflection::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 39 · prototype

```
UE_API void UCompositeLayerPlanarReflection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125909)

<a id="sym-126418"></a>

## UCompositeLayerPlanarReflection::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 40 · prototype

```
UE_API void UCompositeLayerPlanarReflection::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125910)

<a id="sym-126419"></a>

## UCompositeLayerPlanarReflection::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 41 · prototype

```
UE_API void UCompositeLayerPlanarReflection::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125911)

<a id="sym-126420"></a>

## UCompositeLayerPlanarReflection::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 46 · prototype

```
UE_API void UCompositeLayerPlanarReflection::OnEndOfFrameUpdate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0126.md#sym-125912)

Комментарий исходника

```
End-of-frame update callback.
```

<a id="sym-126421"></a>

## UCompositeLayerPlanarReflection::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 48 · prototype

```
UE_API bool UCompositeLayerPlanarReflection::GetIsActive() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125913)

<a id="sym-126422"></a>

## UCompositeLayerPlanarReflection::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 49 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerPlanarReflection::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125914)

<a id="sym-126423"></a>

## UCompositeLayerPlanarReflection::GetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 53 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositeLayerPlanarReflection::GetActors() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125915)

Комментарий исходника

```
Get reflection & shadow caster actors.
```

<a id="sym-126424"></a>

## UCompositeLayerPlanarReflection::SetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 57 · prototype

```
UE_API void UCompositeLayerPlanarReflection::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0126.md#sym-125916)

Комментарий исходника

```
Set reflection & shadow caster actors.
```

<a id="sym-126425"></a>

## UCompositeLayerPlanarReflection::IsCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 61 · prototype

```
UE_API bool UCompositeLayerPlanarReflection::IsCustomRenderPass() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125918)

Комментарий исходника

```
Get whether the planar reflection is rendered as a custom render pass.
```

<a id="sym-126426"></a>

## UCompositeLayerPlanarReflection::SetCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 65 · prototype

```
UE_API void UCompositeLayerPlanarReflection::SetCustomRenderPass(bool bInIsFastRenderPass)
```

[Разбор связанной реализации](symbols-0126.md#sym-125919)

Комментарий исходника

```
Set whether the planar reflection is rendered as a custom render pass.
```

<a id="sym-126427"></a>

## UCompositeLayerPlanarReflection::GetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 69 · function

```
UE_API FIntPoint UCompositeLayerPlanarReflection::GetRenderTargetResolution() const
```

AST · строки 69–69

```
69 Возвращает RenderTargetResolution
```

<a id="sym-126428"></a>

## UCompositeLayerPlanarReflection::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 73 · prototype

```
UE_API void UCompositeLayerPlanarReflection::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

[Разбор связанной реализации](symbols-0126.md#sym-125920)

Комментарий исходника

```
Set the render target resolution for the planar reflection.
```

<a id="sym-126429"></a>

## UCompositeLayerPlanarReflection::GetReflectionStrength

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 77 · function

```
UE_API float UCompositeLayerPlanarReflection::GetReflectionStrength() const
```

AST · строки 77–77

```
77 Возвращает ReflectionStrength
```

<a id="sym-126430"></a>

## UCompositeLayerPlanarReflection::SetReflectionStrength

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 81 · prototype

```
UE_API void UCompositeLayerPlanarReflection::SetReflectionStrength(float InReflectionStrength)
```

[Разбор связанной реализации](symbols-0126.md#sym-125921)

Комментарий исходника

```
Set the planar reflection strength.
```

<a id="sym-126431"></a>

## UCompositeLayerPlanarReflection::GetSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 86 · prototype

```
class:UCompositeSceneCapture2DComponent * UCompositeLayerPlanarReflection::GetSceneCaptureComponent() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125922)

Комментарий исходника

```
Convenience function to access the actor-managed planar reflection component.
```

<a id="sym-126432"></a>

## UCompositeLayerPlanarReflection::UpdatePlanarReflectionTransform

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 89 · prototype

```
void UCompositeLayerPlanarReflection::UpdatePlanarReflectionTransform(USceneCaptureComponent2D * CaptureComponent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125923)

Комментарий исходника

```
Update the scene capture transform for planar reflection.
```

<a id="sym-126433"></a>

## UCompositeLayerPlanarReflection::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlanarReflection.h, строка 92 · prototype

```
void UCompositeLayerPlanarReflection::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0126.md#sym-125917)

Комментарий исходника

```
Apply actor-change side effects without touching spawnable bindings.
```

<a id="sym-126434"></a>

## UCompositeLayerPlate::UCompositeLayerPlate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 63 · prototype

```
UE_API UCompositeLayerPlate::UCompositeLayerPlate(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125934)

Комментарий исходника

```
Constructor.
```

<a id="sym-126435"></a>

## UCompositeLayerPlate::~UCompositeLayerPlate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 66 · prototype

```
UE_API UCompositeLayerPlate::~UCompositeLayerPlate()
```

[Разбор связанной реализации](symbols-0126.md#sym-125935)

Комментарий исходника

```
Destructor.
```

<a id="sym-126436"></a>

## UCompositeLayerPlate::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 68 · prototype

```
UE_API void UCompositeLayerPlate::OnRemoved(ACompositeActor * LastOwner)
```

[Разбор связанной реализации](symbols-0126.md#sym-125943)

<a id="sym-126437"></a>

## UCompositeLayerPlate::OnRenderingStateChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 70 · prototype

```
UE_API void UCompositeLayerPlate::OnRenderingStateChange(ECompositeStateChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0126.md#sym-125944)

<a id="sym-126438"></a>

## UCompositeLayerPlate::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 73 · prototype

```
UE_API void UCompositeLayerPlate::SetIsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0126.md#sym-125936)

Комментарий исходника

```
Set the enabled state.
```

<a id="sym-126439"></a>

## UCompositeLayerPlate::Tick

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 76 · prototype

```
UE_API void UCompositeLayerPlate::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0126.md#sym-125937)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-126440"></a>

## UCompositeLayerPlate::IsTickableWhenPaused

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 78 · function

```
UE_API bool UCompositeLayerPlate::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-126441"></a>

## UCompositeLayerPlate::IsTickableInEditor

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 79 · function

```
UE_API bool UCompositeLayerPlate::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-126442"></a>

## UCompositeLayerPlate::GetTickableTickType

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 80 · prototype

```
UE_API ETickableTickType UCompositeLayerPlate::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125938)

<a id="sym-126443"></a>

## UCompositeLayerPlate::IsTickable

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 81 · prototype

```
UE_API bool UCompositeLayerPlate::IsTickable() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125939)

<a id="sym-126444"></a>

## UCompositeLayerPlate::GetTickableGameObjectWorld

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 83 · prototype

```
UE_API UWorld * UCompositeLayerPlate::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125940)

<a id="sym-126445"></a>

## UCompositeLayerPlate::GetStatId

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 84 · prototype

```
UE_API TStatId UCompositeLayerPlate::GetStatId() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125941)

<a id="sym-126446"></a>

## UCompositeLayerPlate::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 88 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerPlate::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125960)

Комментарий исходника

```
Getter function to override, returning pass layer proxies to be passed to the render thread. (Proxy objects should be allocated from the provided allocator.)
```

<a id="sym-126447"></a>

## UCompositeLayerPlate::GetPrimitives

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 91 · prototype

```
UE_API TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitives() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125966)

Комментарий исходника

```
Get array of all composite mesh primitives.
```

<a id="sym-126448"></a>

## UCompositeLayerPlate::GetPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 94 · prototype

```
UE_API TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitivesForActor(TSoftObjectPtr<AActor> InActor) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125967)

Комментарий исходника

```
Get list of composite mesh primitives for a specified composite mesh actor
```

<a id="sym-126449"></a>

## UCompositeLayerPlate::GetIncludedPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 98 · prototype

```
UE_API TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetIncludedPrimitivesForActor(TSoftObjectPtr<AActor> InActor) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125968)

Комментарий исходника

```
Gets the list of primitives that are specifically included for the composite mesh actor. Differs from GetPrimitivesForActor in that
this returns an empty list if no primitives are specifically included, whereas GetPrimitivesForActor falls back to all primitives
```

<a id="sym-126450"></a>

## UCompositeLayerPlate::SetPrimitiveIncluded

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 101 · prototype

```
UE_API void UCompositeLayerPlate::SetPrimitiveIncluded(UPrimitiveComponent * InPrimitive,bool bInIncluded)
```

[Разбор связанной реализации](symbols-0126.md#sym-125969)

Комментарий исходника

```
Sets whether a composite mesh actor's primitive should be included as a composite mesh primitive or not
```

<a id="sym-126451"></a>

## UCompositeLayerPlate::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 105 · prototype

```
UE_API void UCompositeLayerPlate::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125942)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126452"></a>

## UCompositeLayerPlate::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 106 · prototype

```
UE_API void UCompositeLayerPlate::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125945)

<a id="sym-126453"></a>

## UCompositeLayerPlate::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 109 · prototype

```
UE_API bool UCompositeLayerPlate::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125953)

<a id="sym-126454"></a>

## UCompositeLayerPlate::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 110 · prototype

```
UE_API void UCompositeLayerPlate::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125954)

<a id="sym-126455"></a>

## UCompositeLayerPlate::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 111 · prototype

```
UE_API void UCompositeLayerPlate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125955)

<a id="sym-126456"></a>

## UCompositeLayerPlate::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 112 · prototype

```
UE_API void UCompositeLayerPlate::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125957)

<a id="sym-126457"></a>

## UCompositeLayerPlate::GetCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 120 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositeLayerPlate::GetCompositeMeshes() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125946)

Комментарий исходника

```
Get composite meshes.
```

<a id="sym-126458"></a>

## UCompositeLayerPlate::SetCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 124 · prototype

```
UE_API void UCompositeLayerPlate::SetCompositeMeshes(TArray<TSoftObjectPtr<AActor>> InCompositeMeshes)
```

[Разбор связанной реализации](symbols-0126.md#sym-125947)

Комментарий исходника

```
Set composite meshes.
```

<a id="sym-126459"></a>

## UCompositeLayerPlate::GetPlateMode

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 128 · function

```
UE_API ECompositePlateMode UCompositeLayerPlate::GetPlateMode() const
```

AST · строки 128–128

```
128 Возвращает PlateMode
```

<a id="sym-126460"></a>

## UCompositeLayerPlate::SetPlateMode

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 132 · prototype

```
UE_API void UCompositeLayerPlate::SetPlateMode(ECompositePlateMode InPlateMode)
```

[Разбор связанной реализации](symbols-0126.md#sym-125949)

Комментарий исходника

```
Set the plate sampling & rendering mode
```

<a id="sym-126461"></a>

## UCompositeLayerPlate::GetIsHoldoutEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 136 · function

```
UE_API bool UCompositeLayerPlate::GetIsHoldoutEnabled() const
```

AST · строки 136–136

```
136 Возвращает bIsHoldoutEnabled
```

<a id="sym-126462"></a>

## UCompositeLayerPlate::SetIsHoldoutEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 140 · prototype

```
UE_API void UCompositeLayerPlate::SetIsHoldoutEnabled(bool bInIsHoldoutEnabled)
```

[Разбор связанной реализации](symbols-0126.md#sym-125950)

Комментарий исходника

```
Set whether primitive alpha holdout is active for composite meshes in the main render.
```

<a id="sym-126463"></a>

## UCompositeLayerPlate::GetControlMeshVisibility

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 144 · function

```
UE_API bool UCompositeLayerPlate::GetControlMeshVisibility() const
```

AST · строки 144–144

```
144 Возвращает bControlMeshVisibility
```

<a id="sym-126464"></a>

## UCompositeLayerPlate::SetControlMeshVisibility

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 151 · prototype

```
UE_API void UCompositeLayerPlate::SetControlMeshVisibility(bool bInControlMeshVisibility)
```

[Разбор связанной реализации](symbols-0126.md#sym-125951)

Комментарий исходника

```
Set whether plate layers automatically control the visibility of registered composite meshes: turned invisible
if the layer or actor is disabled or hidden. Disabling restores visibility on all registered composite meshes.
```

<a id="sym-126465"></a>

## UCompositeLayerPlate::GetCompositeTexture

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 155 · prototype

```
UTexture * UCompositeLayerPlate::GetCompositeTexture() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125952)

Комментарий исходника

```
Returns the media texture, optionally pre-processed with layer & scene-only passes into a render target.
```

<a id="sym-126466"></a>

## UCompositeLayerPlate::AppendIncludedPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 239 · prototype

```
void UCompositeLayerPlate::AppendIncludedPrimitivesForActor(const TSoftObjectPtr<AActor> & InActor,TArray<UPrimitiveComponent * > & OutPrimitiveComponents) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125964)

Комментарий исходника

```
Append specifically-included primitives for InActor to OutPrimitiveComponents. Empty if none are specifically included.
```

<a id="sym-126467"></a>

## UCompositeLayerPlate::AppendPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 242 · prototype

```
void UCompositeLayerPlate::AppendPrimitivesForActor(const TSoftObjectPtr<AActor> & InActor,TArray<UPrimitiveComponent * > & OutPrimitiveComponents) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125965)

Комментарий исходника

```
Append effective primitives for InActor to OutPrimitiveComponents (included, or all valid as fallback).
```

<a id="sym-126468"></a>

## UCompositeLayerPlate::SetCompositeMeshesInternal

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 245 · prototype

```
void UCompositeLayerPlate::SetCompositeMeshesInternal(TArray<TSoftObjectPtr<AActor>> InCompositeMeshes)
```

[Разбор связанной реализации](symbols-0126.md#sym-125948)

Комментарий исходника

```
Apply composite-mesh-change side effects without touching spawnable bindings.
```

<a id="sym-126469"></a>

## UCompositeLayerPlate::TryRegisterCompositePrimitives

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 248 · prototype

```
void UCompositeLayerPlate::TryRegisterCompositePrimitives(const TArray<UPrimitiveComponent * > & InPrimitives,const UWorld * SourceWorld=nullptr) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125981)

Комментарий исходника

```
Condtionally register composite mesh primitives: active holdout and add to the scene view extension custom render pass.
```

<a id="sym-126470"></a>

## UCompositeLayerPlate::UnregisterCompositePrimitives

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 251 · prototype

```
void UCompositeLayerPlate::UnregisterCompositePrimitives(const TArray<UPrimitiveComponent * > & InPrimitives,const UWorld * SourceWorld=nullptr) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125982)

Комментарий исходника

```
Unregister composite mesh primitives: deactive holdout and remove from the scene view extension custom render pass.
```

<a id="sym-126471"></a>

## UCompositeLayerPlate::UpdateCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 254 · prototype

```
void UCompositeLayerPlate::UpdateCompositeMeshes(bool bRegisterOnly=false) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125983)

Комментарий исходника

```
Update the (media) texture on all composite meshes. We also add a user asset data to track changes.
```

<a id="sym-126472"></a>

## UCompositeLayerPlate::UpdatePrimitiveComponent

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 257 · prototype

```
void UCompositeLayerPlate::UpdatePrimitiveComponent(UPrimitiveComponent & InPrimitiveComponent) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125984)

Комментарий исходника

```
Update the (media) texture on a primitive component.
```

<a id="sym-126473"></a>

## UCompositeLayerPlate::PropagateStateChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 260 · prototype

```
void UCompositeLayerPlate::PropagateStateChange(ECompositeStateChangeType ChangeType,const UWorld * SourceWorld) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125986)

Комментарий исходника

```
Propagate rendering state change to composite meshes.
```

<a id="sym-126474"></a>

## UCompositeLayerPlate::IsCompositeMeshActorAlreadyInUse

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 263 · prototype

```
bool UCompositeLayerPlate::IsCompositeMeshActorAlreadyInUse(TSoftObjectPtr<AActor> InCompositeMeshActor) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125987)

Комментарий исходника

```
Convenience function verify if the composite mesh actor is already in use by another layer.
```

<a id="sym-126475"></a>

## UCompositeLayerPlate::GetPrimitivesUsedByOtherActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 266 · prototype

```
TSet<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitivesUsedByOtherActors() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125988)

Комментарий исходника

```
Get set of primitives already in use by other actors.
```

<a id="sym-126476"></a>

## UCompositeLayerPlate::GetOrCreateRenderTarget

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 269 · prototype

```
TObjectPtr<UTextureRenderTarget2D> UCompositeLayerPlate::GetOrCreateRenderTarget(TObjectPtr<UTextureRenderTarget2D> & InRenderTarget) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125989)

Комментарий исходника

```
Convenience function to get or create the specified render target at composite actor resolution.
```

<a id="sym-126477"></a>

## UCompositeLayerPlate::GetValidPrimitivesNum

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 272 · prototype

```
int32 UCompositeLayerPlate::GetValidPrimitivesNum() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125970)

Комментарий исходника

```
Get number of valid primitives.
```

<a id="sym-126478"></a>

## UCompositeLayerPlate::GetValidPassesNum

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 275 · prototype

```
int32 UCompositeLayerPlate::GetValidPassesNum(TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125971)

Комментарий исходника

```
Get number of valid passes.
```

<a id="sym-126479"></a>

## UCompositeLayerPlate::TryOpenMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 278 · prototype

```
void UCompositeLayerPlate::TryOpenMediaProfileSource()
```

[Разбор связанной реализации](symbols-0126.md#sym-125972)

Комментарий исходника

```
If Texture is a media profile media texture, attempt to open the associated media source
```

<a id="sym-126480"></a>

## UCompositeLayerPlate::TryCloseMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 281 · prototype

```
void UCompositeLayerPlate::TryCloseMediaProfileSource()
```

[Разбор связанной реализации](symbols-0126.md#sym-125973)

Комментарий исходника

```
Attempt to close any media profile sources being played for this plate
```

<a id="sym-126481"></a>

## UCompositeLayerPlate::IsRendering

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 284 · prototype

```
bool UCompositeLayerPlate::IsRendering() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125974)

Комментарий исходника

```
Returns true if the plate layer is actively rendering.
```

<a id="sym-126482"></a>

## UCompositeLayerPlate::FindLastValidPassIndex

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 288 · prototype

```
int32 UCompositeLayerPlate::FindLastValidPassIndex(TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125958)

Комментарий исходника

```
Convenience function to find the last valid pass.
```

<a id="sym-126483"></a>

## UCompositeLayerPlate::AddPreprocessingPasses

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 291 · prototype

```
UE::CompositeCore::ResourceId UCompositeLayerPlate::AddPreprocessingPasses(FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator,TArrayView<const TObjectPtr<UCompositePassBase>> InPasses,UE::CompositeCore::ResourceId TextureId,UE::CompositeCore::ResourceId OriginalTextureId,TFunction<TObjectPtr<UTextureRenderTarget2D> ()> GetRenderTargetFn) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125959)

Комментарий исходника

```
Convenience function to register pre-processing child passes.
```

<a id="sym-126484"></a>

## UCompositeLayerPlate::OnPreSaveWorld

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 310 · prototype

```
void UCompositeLayerPlate::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0126.md#sym-125975)

Комментарий исходника

```
Called before a level saves.
```

<a id="sym-126485"></a>

## UCompositeLayerPlate::OnPostSaveWorld

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 315 · prototype

```
void UCompositeLayerPlate::OnPostSaveWorld(UWorld * InWorld,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0126.md#sym-125976)

Комментарий исходника

```
Called after a level has saved.
```

<a id="sym-126486"></a>

## UCompositeLayerPlate::OverrideTranslucencyConsoleVariables

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 322 · prototype

```
void UCompositeLayerPlate::OverrideTranslucencyConsoleVariables(bool bOverride) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125977)

Комментарий исходника

```
Override the required translucency console variables.
These overrides are needed to avoid double depth-of-field on keyed footaged + composite meshes.
```

<a id="sym-126487"></a>

## UCompositeLayerPlate::HasAfterDOFTranslucentMaterial

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 325 · prototype

```
bool UCompositeLayerPlate::HasAfterDOFTranslucentMaterial() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125978)

Комментарий исходника

```
Returns true if any composite mesh primitive in this layer currently uses at least one AfterDOF translucent material.
```

<a id="sym-126488"></a>

## UCompositeLayerPlate::UpdateTranslucencyOverride

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 328 · prototype

```
void UCompositeLayerPlate::UpdateTranslucencyOverride() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125979)

Комментарий исходника

```
Pushes or releases the translucency CVar overrides based on whether AfterDOF translucent materials are currently present in this layer.
```

<a id="sym-126489"></a>

## UCompositeLayerPlate::IsUsingAfterDOFTranslucency

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerPlate.h, строка 331 · prototype

```
bool UCompositeLayerPlate::IsUsingAfterDOFTranslucency(UMaterialInterface * MaterialInterface) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125980)

Комментарий исходника

```
Convenience function to check if the material is AfterDOF translucent.
```

<a id="sym-126490"></a>

## UCompositeLayerProcessing::UCompositeLayerProcessing

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerProcessing.h, строка 22 · prototype

```
UE_API UCompositeLayerProcessing::UCompositeLayerProcessing(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125990)

Комментарий исходника

```
Constructor.
```

<a id="sym-126491"></a>

## UCompositeLayerProcessing::~UCompositeLayerProcessing

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerProcessing.h, строка 25 · prototype

```
UE_API UCompositeLayerProcessing::~UCompositeLayerProcessing()
```

[Разбор связанной реализации](symbols-0126.md#sym-125991)

Комментарий исходника

```
Destructor.
```

<a id="sym-126492"></a>

## UCompositeLayerProcessing::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerProcessing.h, строка 28 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerProcessing::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125994)

Комментарий исходника

```
Getter function to override, returning pass layer proxies to be passed to the render thread. (Proxy objects should be allocated from the provided allocator.)
```

<a id="sym-126493"></a>

## UCompositeLayerProcessing::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerProcessing.h, строка 31 · prototype

```
UE_API bool UCompositeLayerProcessing::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125992)

<a id="sym-126494"></a>

## UCompositeLayerProcessing::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerProcessing.h, строка 32 · prototype

```
UE_API void UCompositeLayerProcessing::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125993)

<a id="sym-126495"></a>

## UCompositeLayerSceneCapture::UCompositeLayerSceneCapture

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 27 · prototype

```
UE_API UCompositeLayerSceneCapture::UCompositeLayerSceneCapture(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125995)

Комментарий исходника

```
Constructor.
```

<a id="sym-126496"></a>

## UCompositeLayerSceneCapture::~UCompositeLayerSceneCapture

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 30 · prototype

```
UE_API UCompositeLayerSceneCapture::~UCompositeLayerSceneCapture()
```

[Разбор связанной реализации](symbols-0126.md#sym-125996)

Комментарий исходника

```
Destructor.
```

<a id="sym-126497"></a>

## UCompositeLayerSceneCapture::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 32 · prototype

```
UE_API void UCompositeLayerSceneCapture::OnRemoved(ACompositeActor * LastOwner)
```

[Разбор связанной реализации](symbols-0126.md#sym-125997)

<a id="sym-126498"></a>

## UCompositeLayerSceneCapture::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 35 · prototype

```
UE_API void UCompositeLayerSceneCapture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125998)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126499"></a>

## UCompositeLayerSceneCapture::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 38 · prototype

```
UE_API void UCompositeLayerSceneCapture::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125999)

<a id="sym-126500"></a>

## UCompositeLayerSceneCapture::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 39 · prototype

```
UE_API void UCompositeLayerSceneCapture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-126000)

<a id="sym-126501"></a>

## UCompositeLayerSceneCapture::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 40 · prototype

```
UE_API void UCompositeLayerSceneCapture::PreEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126001)

<a id="sym-126502"></a>

## UCompositeLayerSceneCapture::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 41 · prototype

```
UE_API void UCompositeLayerSceneCapture::PostEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126002)

<a id="sym-126503"></a>

## UCompositeLayerSceneCapture::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 42 · prototype

```
UE_API void UCompositeLayerSceneCapture::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126003)

<a id="sym-126504"></a>

## UCompositeLayerSceneCapture::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 47 · prototype

```
UE_API void UCompositeLayerSceneCapture::OnEndOfFrameUpdate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0127.md#sym-126004)

Комментарий исходника

```
End-of-frame update callback.
```

<a id="sym-126505"></a>

## UCompositeLayerSceneCapture::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 49 · prototype

```
UE_API bool UCompositeLayerSceneCapture::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126005)

<a id="sym-126506"></a>

## UCompositeLayerSceneCapture::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 50 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerSceneCapture::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126006)

<a id="sym-126507"></a>

## UCompositeLayerSceneCapture::GetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 54 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositeLayerSceneCapture::GetActors() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126007)

Комментарий исходника

```
Get reflection & shadow caster actors.
```

<a id="sym-126508"></a>

## UCompositeLayerSceneCapture::SetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 58 · prototype

```
UE_API void UCompositeLayerSceneCapture::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126008)

Комментарий исходника

```
Set reflection & shadow caster actors.
```

<a id="sym-126509"></a>

## UCompositeLayerSceneCapture::IsCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 62 · prototype

```
UE_API bool UCompositeLayerSceneCapture::IsCustomRenderPass() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126010)

Комментарий исходника

```
Get whether the scene capture is rendered as a custom render pass.
```

<a id="sym-126510"></a>

## UCompositeLayerSceneCapture::SetCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 66 · prototype

```
UE_API void UCompositeLayerSceneCapture::SetCustomRenderPass(bool bInIsFastRenderPass)
```

[Разбор связанной реализации](symbols-0127.md#sym-126011)

Комментарий исходника

```
Set whether the scene capture is rendered as a custom render pass.
```

<a id="sym-126511"></a>

## UCompositeLayerSceneCapture::IsVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 70 · prototype

```
UE_API bool UCompositeLayerSceneCapture::IsVisibleInSceneCaptureOnly() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126012)

Комментарий исходника

```
Get whether registered meshes are marked as visible in scene capture only.
```

<a id="sym-126512"></a>

## UCompositeLayerSceneCapture::SetVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 74 · prototype

```
UE_API void UCompositeLayerSceneCapture::SetVisibleInSceneCaptureOnly(bool bInVisible)
```

[Разбор связанной реализации](symbols-0127.md#sym-126013)

Комментарий исходника

```
Set whether registered meshes are marked as visible in scene capture only.
```

<a id="sym-126513"></a>

## UCompositeLayerSceneCapture::GetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 78 · function

```
UE_API FIntPoint UCompositeLayerSceneCapture::GetRenderTargetResolution() const
```

AST · строки 78–78

```
78 Возвращает RenderTargetResolution
```

<a id="sym-126514"></a>

## UCompositeLayerSceneCapture::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 82 · prototype

```
UE_API void UCompositeLayerSceneCapture::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

[Разбор связанной реализации](symbols-0127.md#sym-126014)

Комментарий исходника

```
Set the render target resolution for the scene capture.
```

<a id="sym-126515"></a>

## UCompositeLayerSceneCapture::GetSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 87 · prototype

```
class:UCompositeSceneCapture2DComponent * UCompositeLayerSceneCapture::GetSceneCaptureComponent() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126015)

Комментарий исходника

```
Convenience function to access the actor-managed scene capture component.
```

<a id="sym-126516"></a>

## UCompositeLayerSceneCapture::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 90 · prototype

```
void UCompositeLayerSceneCapture::UpdatePrimitiveVisibilityState(bool bInVisibleInSceneCaptureOnly) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126016)

Комментарий исходника

```
Update scene capture visibility on registered mesh actors primitives.
```

<a id="sym-126517"></a>

## UCompositeLayerSceneCapture::RestorePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 93 · prototype

```
void UCompositeLayerSceneCapture::RestorePrimitiveVisibilityState() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126017)

Комментарий исходника

```
Restore scene capture visibility on registered mesh actors primitives.
```

<a id="sym-126518"></a>

## UCompositeLayerSceneCapture::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSceneCapture.h, строка 96 · prototype

```
void UCompositeLayerSceneCapture::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126009)

Комментарий исходника

```
Apply actor-change side effects (visibility, scene capture update) without touching spawnable bindings.
```

<a id="sym-126519"></a>

## FCompositeShadowReflectionPrimitiveState::GENERATED_USTRUCT_BODY

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 35 · prototype

```
FCompositeShadowReflectionPrimitiveState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-126520"></a>

## UCompositeLayerShadowReflection::UCompositeLayerShadowReflection

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 60 · prototype

```
UE_API UCompositeLayerShadowReflection::UCompositeLayerShadowReflection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126018)

Комментарий исходника

```
Constructor.
```

<a id="sym-126521"></a>

## UCompositeLayerShadowReflection::~UCompositeLayerShadowReflection

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 63 · prototype

```
UE_API UCompositeLayerShadowReflection::~UCompositeLayerShadowReflection()
```

[Разбор связанной реализации](symbols-0127.md#sym-126019)

Комментарий исходника

```
Destructor.
```

<a id="sym-126522"></a>

## UCompositeLayerShadowReflection::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 65 · prototype

```
UE_API void UCompositeLayerShadowReflection::OnRemoved(ACompositeActor * LastOwner)
```

[Разбор связанной реализации](symbols-0127.md#sym-126020)

<a id="sym-126523"></a>

## UCompositeLayerShadowReflection::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 68 · prototype

```
UE_API void UCompositeLayerShadowReflection::PostLoad()
```

[Разбор связанной реализации](symbols-0127.md#sym-126021)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126524"></a>

## UCompositeLayerShadowReflection::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 69 · prototype

```
UE_API void UCompositeLayerShadowReflection::BeginDestroy()
```

[Разбор связанной реализации](symbols-0127.md#sym-126022)

<a id="sym-126525"></a>

## UCompositeLayerShadowReflection::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 72 · prototype

```
UE_API void UCompositeLayerShadowReflection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0127.md#sym-126023)

<a id="sym-126526"></a>

## UCompositeLayerShadowReflection::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 73 · prototype

```
UE_API void UCompositeLayerShadowReflection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126024)

<a id="sym-126527"></a>

## UCompositeLayerShadowReflection::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 74 · prototype

```
UE_API void UCompositeLayerShadowReflection::PreEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126025)

<a id="sym-126528"></a>

## UCompositeLayerShadowReflection::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 75 · prototype

```
UE_API void UCompositeLayerShadowReflection::PostEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126026)

<a id="sym-126529"></a>

## UCompositeLayerShadowReflection::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 76 · prototype

```
UE_API void UCompositeLayerShadowReflection::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126027)

<a id="sym-126530"></a>

## UCompositeLayerShadowReflection::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 81 · prototype

```
UE_API void UCompositeLayerShadowReflection::OnEndOfFrameUpdate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0127.md#sym-126028)

Комментарий исходника

```
End-of-frame update callback.
```

<a id="sym-126531"></a>

## UCompositeLayerShadowReflection::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 83 · prototype

```
UE_API bool UCompositeLayerShadowReflection::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126029)

<a id="sym-126532"></a>

## UCompositeLayerShadowReflection::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 84 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerShadowReflection::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126030)

<a id="sym-126533"></a>

## UCompositeLayerShadowReflection::GetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 88 · function

```
UE_API FIntPoint UCompositeLayerShadowReflection::GetRenderTargetResolution() const
```

AST · строки 88–88

```
88 Возвращает RenderTargetResolution
```

<a id="sym-126534"></a>

## UCompositeLayerShadowReflection::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 92 · prototype

```
UE_API void UCompositeLayerShadowReflection::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

[Разбор связанной реализации](symbols-0127.md#sym-126034)

Комментарий исходника

```
Set the render target resolution for the scene captures.
```

<a id="sym-126535"></a>

## UCompositeLayerShadowReflection::GetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 96 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositeLayerShadowReflection::GetActors() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126031)

Комментарий исходника

```
Get reflection & shadow caster actors.
```

<a id="sym-126536"></a>

## UCompositeLayerShadowReflection::SetActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 100 · prototype

```
UE_API void UCompositeLayerShadowReflection::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126032)

Комментарий исходника

```
Set reflection & shadow caster actors.
```

<a id="sym-126537"></a>

## UCompositeLayerShadowReflection::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 103 · prototype

```
UE_API void UCompositeLayerShadowReflection::SetIsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0127.md#sym-126035)

Комментарий исходника

```
Set the enabled state.
```

<a id="sym-126538"></a>

## UCompositeLayerShadowReflection::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 115 · prototype

```
void UCompositeLayerShadowReflection::UpdatePrimitiveVisibilityState(bool bInHiddenInSceneCapture,bool bInAffectIndirectLightingWhileHidden,bool bInCastHiddenShadow,bool bConditionOnVisibility) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126036)

Комментарий исходника

```
Update scene capture visibility on registered mesh actors primitives.
```

<a id="sym-126539"></a>

## UCompositeLayerShadowReflection::SetHiddenPrimitiveState

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 118 · prototype

```
void UCompositeLayerShadowReflection::SetHiddenPrimitiveState(bool bInHiddenInSceneCapture) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126037)

Комментарий исходника

```
Set primitive visibility state and console variables required for hidden in scene capture.
```

<a id="sym-126540"></a>

## UCompositeLayerShadowReflection::FindOrCreateSceneCapturePair

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 121 · prototype

```
TStaticArray<TWeakObjectPtr<UCompositeShadowReflectionCatcherComponent>,2> UCompositeLayerShadowReflection::FindOrCreateSceneCapturePair(ACompositeActor & InOuter) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126038)

Комментарий исходника

```
Find or create scene captures with CG and without CG.
```

<a id="sym-126541"></a>

## UCompositeLayerShadowReflection::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerShadowReflection.h, строка 129 · prototype

```
void UCompositeLayerShadowReflection::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126033)

Комментарий исходника

```
Apply actor-change side effects without touching spawnable bindings.
```

<a id="sym-126542"></a>

## UCompositeLayerSingleLightShadow::UCompositeLayerSingleLightShadow

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 37 · prototype

```
UE_API UCompositeLayerSingleLightShadow::UCompositeLayerSingleLightShadow(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126043)

Комментарий исходника

```
Constructor.
```

<a id="sym-126543"></a>

## UCompositeLayerSingleLightShadow::~UCompositeLayerSingleLightShadow

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 40 · prototype

```
UE_API UCompositeLayerSingleLightShadow::~UCompositeLayerSingleLightShadow()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126544"></a>

## UCompositeLayerSingleLightShadow::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 42 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::OnRemoved(ACompositeActor * LastOwner)
```

[Разбор связанной реализации](symbols-0127.md#sym-126044)

<a id="sym-126545"></a>

## UCompositeLayerSingleLightShadow::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 45 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::BeginDestroy()
```

[Разбор связанной реализации](symbols-0127.md#sym-126045)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126546"></a>

## UCompositeLayerSingleLightShadow::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 48 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0127.md#sym-126047)

<a id="sym-126547"></a>

## UCompositeLayerSingleLightShadow::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 49 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126048)

<a id="sym-126548"></a>

## UCompositeLayerSingleLightShadow::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 50 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::PostEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126049)

<a id="sym-126549"></a>

## UCompositeLayerSingleLightShadow::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 51 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126050)

<a id="sym-126550"></a>

## UCompositeLayerSingleLightShadow::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 56 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::OnEndOfFrameUpdate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0127.md#sym-126051)

Комментарий исходника

```
End-of-frame update callback.
```

<a id="sym-126551"></a>

## UCompositeLayerSingleLightShadow::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 58 · prototype

```
UE_API bool UCompositeLayerSingleLightShadow::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126052)

<a id="sym-126552"></a>

## UCompositeLayerSingleLightShadow::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 59 · prototype

```
UE_API FCompositeCorePassProxy * UCompositeLayerSingleLightShadow::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126053)

<a id="sym-126553"></a>

## UCompositeLayerSingleLightShadow::GetShadowCastingActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 72 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositeLayerSingleLightShadow::GetShadowCastingActors() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126054)

Комментарий исходника

```
Get shadow caster actors.
```

<a id="sym-126554"></a>

## UCompositeLayerSingleLightShadow::SetShadowCastingActors

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 76 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::SetShadowCastingActors(TArray<TSoftObjectPtr<AActor>> InShadowCaster)
```

[Разбор связанной реализации](symbols-0127.md#sym-126055)

Комментарий исходника

```
Set shadow caster actors.
```

<a id="sym-126555"></a>

## UCompositeLayerSingleLightShadow::GetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 94 · function

```
UE_API FIntPoint UCompositeLayerSingleLightShadow::GetRenderTargetResolution() const
```

AST · строки 94–94

```
94 Возвращает RenderTargetResolution
```

<a id="sym-126556"></a>

## UCompositeLayerSingleLightShadow::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 98 · prototype

```
UE_API void UCompositeLayerSingleLightShadow::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

[Разбор связанной реализации](symbols-0127.md#sym-126046)

Комментарий исходника

```
Set the render target resolution for the scene depth capture.
```

<a id="sym-126557"></a>

## UCompositeLayerSingleLightShadow::FindOrCreateSceneDepthCapture

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 118 · prototype

```
UCompositeSceneCapture2DComponent * UCompositeLayerSingleLightShadow::FindOrCreateSceneDepthCapture(ACompositeActor & InOuter) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126057)

Комментарий исходника

```
Find or create scene depth capture component, correctly configured.
```

<a id="sym-126558"></a>

## UCompositeLayerSingleLightShadow::FindOrCreateShadowMapCapture

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 121 · prototype

```
UCompositeSceneCapture2DComponent * UCompositeLayerSingleLightShadow::FindOrCreateShadowMapCapture(ACompositeActor & InOuter) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126058)

Комментарий исходника

```
Find or create shadow map capture component, correctly configured.
```

<a id="sym-126559"></a>

## UCompositeLayerSingleLightShadow::GetShadowMatrices

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 124 · prototype

```
void UCompositeLayerSingleLightShadow::GetShadowMatrices(UCompositeSceneCapture2DComponent & ShadowMapCapture,FMatrix44f & OutShadowMatrix,FVector4f & OutShadowInvDeviceZToWorldZ) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126059)

Комментарий исходника

```
Convenience function to calculate shadow matrices.
```

<a id="sym-126560"></a>

## UCompositeLayerSingleLightShadow::SetShadowCastingActorsInternal

Plugins/Compositing/Composite/Source/Composite/Public/Layers/CompositeLayerSingleLightShadow.h, строка 132 · prototype

```
void UCompositeLayerSingleLightShadow::SetShadowCastingActorsInternal(TArray<TSoftObjectPtr<AActor>> InShadowCasters)
```

[Разбор связанной реализации](symbols-0127.md#sym-126056)

Комментарий исходника

```
Apply actor-change side effects without touching spawnable bindings.
```

<a id="sym-126561"></a>

## FCompositeTraversalContext::FindOrCreateExternalTexture

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 41 · prototype

```
UE::CompositeCore::ResourceId FCompositeTraversalContext::FindOrCreateExternalTexture(TWeakObjectPtr<UTexture> InTexture,UE::CompositeCore::FResourceMetadata InMetadata)
```

[Разбор связанной реализации](symbols-0127.md#sym-126060)

Комментарий исходника

```
Find or create an external texture resource.

@return ResourceId Texture resource identifier
```

<a id="sym-126562"></a>

## FCompositeTraversalContext::GetExternalTextures

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 44 · prototype

```
const TArray<UE::CompositeCore::FExternalTexture> & FCompositeTraversalContext::GetExternalTextures() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126062)

Комментарий исходника

```
Get external textures.
```

<a id="sym-126563"></a>

## UCompositePassBase::UCompositePassBase

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 62 · prototype

```
UE_API UCompositePassBase::UCompositePassBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126063)

Комментарий исходника

```
Constructor.
```

<a id="sym-126564"></a>

## UCompositePassBase::~UCompositePassBase

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 65 · prototype

```
UE_API UCompositePassBase::~UCompositePassBase()
```

[Разбор связанной реализации](symbols-0127.md#sym-126064)

Комментарий исходника

```
Destructor.
```

<a id="sym-126565"></a>

## UCompositePassBase::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 68 · prototype

```
UE_API bool UCompositePassBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126067)

<a id="sym-126566"></a>

## UCompositePassBase::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 72 · function

```
UE_API FCompositeCorePassProxy * UCompositePassBase::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-126567"></a>

## UCompositePassBase::GetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 76 · prototype

```
UE_API bool UCompositePassBase::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126065)

Комментарий исходника

```
Get the enabled state.
```

<a id="sym-126568"></a>

## UCompositePassBase::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 80 · prototype

```
UE_API void UCompositePassBase::SetIsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0127.md#sym-126066)

Комментарий исходника

```
Set the enabled state.
```

<a id="sym-126569"></a>

## UCompositePassBase::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 83 · function

```
bool UCompositePassBase::GetIsActive() const
```

Возвращает результат GetIsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает GetIsEnabled()
```

<a id="sym-126570"></a>

## UCompositePassBase::GetDisplayName

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 87 · function

```
FString UCompositePassBase::GetDisplayName() const
```

AST · строки 87–87

```
87 Возвращает DisplayName
```

<a id="sym-126571"></a>

## UCompositePassBase::SetDisplayName

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 90 · function

```
void UCompositePassBase::SetDisplayName(const FString & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в DisplayName значение InDisplayName
```

<a id="sym-126572"></a>

## UCompositePassBase::MakeUniqueDisplayName

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBase.h, строка 94 · function

```
FString UCompositePassBase::MakeUniqueDisplayName(const FString & BaseName,TArrayView<TObjectPtr<T>> Siblings,const UCompositePassBase * Exclude)
```

AST · строки 94–113

```
96 Операция — static_assert(std::is_base_of_v<UCompositePassBase, T>, "T must derive from UCompositePassBase");
98 Объявляет — int32 MatchCount = 0;
99 Перебор — for (const TObjectPtr<T>& Sibling : Siblings)
101   Если (Sibling && Sibling != Exclude && Sibling->GetClass()->GetDisplayNameText().ToString() == BaseName)
103     Операция — ++MatchCount
107 Если (MatchCount == 0)
109   Возвращает BaseName
112 Возвращает FString::Printf(TEXT("%s %d"), *BaseName, MatchCount + 1)
```

<a id="sym-126573"></a>

## UCompositePassBlur::UCompositePassBlur

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 29 · prototype

```
UE_API UCompositePassBlur::UCompositePassBlur(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126071)

Комментарий исходника

```
Constructor
```

<a id="sym-126574"></a>

## UCompositePassBlur::~UCompositePassBlur

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 32 · prototype

```
UE_API UCompositePassBlur::~UCompositePassBlur()
```

[Разбор связанной реализации](symbols-0127.md#sym-126072)

Комментарий исходника

```
Destructor
```

<a id="sym-126575"></a>

## UCompositePassBlur::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 34 · prototype

```
UE_API bool UCompositePassBlur::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126074)

<a id="sym-126576"></a>

## UCompositePassBlur::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 36 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassBlur::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126075)

<a id="sym-126577"></a>

## UCompositePassBlur::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 38 · prototype

```
UE_API void UCompositePassBlur::PostLoad()
```

[Разбор связанной реализации](symbols-0127.md#sym-126073)

<a id="sym-126578"></a>

## UE::Composite::Private::FCompositePassBlurProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 74 · prototype

```
UE::Composite::Private::FCompositePassBlurProxy::IMPLEMENT_COMPOSITE_PASS(FCompositePassBlurProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126579"></a>

## UE::Composite::Private::FCompositePassBlurProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassBlur.h, строка 79 · prototype

```
FPassTexture UE::Composite::Private::FCompositePassBlurProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126070)

Комментарий исходника

```
Adds the Gaussian blur RDG passes (horizontal then vertical) and returns the blurred output.
```

<a id="sym-126580"></a>

## UCompositePassColorGrading::UCompositePassColorGrading

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 48 · prototype

```
UE_API UCompositePassColorGrading::UCompositePassColorGrading(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126081)

Комментарий исходника

```
Constructor
```

<a id="sym-126581"></a>

## UCompositePassColorGrading::~UCompositePassColorGrading

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 50 · prototype

```
UE_API UCompositePassColorGrading::~UCompositePassColorGrading()
```

[Разбор связанной реализации](symbols-0127.md#sym-126082)

Комментарий исходника

```
Destructor
```

<a id="sym-126582"></a>

## UCompositePassColorGrading::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 52 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassColorGrading::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126083)

<a id="sym-126583"></a>

## FCompositeColorGradingPassSettings::GENERATED_USTRUCT_BODY

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 75 · prototype

```
FCompositeColorGradingPassSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-126584"></a>

## UE::Composite::Private::FColorGradingCompositePassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 108 · prototype

```
UE::Composite::Private::FColorGradingCompositePassProxy::IMPLEMENT_COMPOSITE_PASS(FColorGradingCompositePassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126585"></a>

## UE::Composite::Private::FColorGradingCompositePassProxy::FColorGradingCompositePassProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 111 · prototype

```
UE::Composite::Private::FColorGradingCompositePassProxy::FColorGradingCompositePassProxy(CompositeCore::FPassInputDeclArray InPassDeclaredInputs)
```

[Разбор связанной реализации](symbols-0127.md#sym-126079)

Комментарий исходника

```
Constructor
```

<a id="sym-126586"></a>

## UE::Composite::Private::FColorGradingCompositePassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorGrading.h, строка 114 · prototype

```
CompositeCore::FPassTexture UE::Composite::Private::FColorGradingCompositePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const CompositeCore::FPassInputArray & Inputs,const CompositeCore::FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126080)

Комментарий исходника

```
Adds the color grading RDG pass; applies temperature and color grading adjustments and returns the graded output.
```

<a id="sym-126587"></a>

## UCompositePassColorKeyer::UCompositePassColorKeyer

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 63 · prototype

```
UE_API UCompositePassColorKeyer::UCompositePassColorKeyer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126091)

Комментарий исходника

```
Constructor
```

<a id="sym-126588"></a>

## UCompositePassColorKeyer::~UCompositePassColorKeyer

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 66 · prototype

```
UE_API UCompositePassColorKeyer::~UCompositePassColorKeyer()
```

[Разбор связанной реализации](symbols-0127.md#sym-126092)

Комментарий исходника

```
Destructor
```

<a id="sym-126589"></a>

## UCompositePassColorKeyer::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 68 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassColorKeyer::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126093)

<a id="sym-126590"></a>

## UCompositePassColorKeyer::PostLoad

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 70 · prototype

```
UE_API void UCompositePassColorKeyer::PostLoad()
```

[Разбор связанной реализации](symbols-0127.md#sym-126094)

<a id="sym-126591"></a>

## UCompositePassColorKeyer::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 73 · prototype

```
UE_API void UCompositePassColorKeyer::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0127.md#sym-126095)

<a id="sym-126592"></a>

## UCompositePassColorKeyer::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 74 · prototype

```
UE_API void UCompositePassColorKeyer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126096)

<a id="sym-126593"></a>

## UCompositePassLumaKeyer::UCompositePassLumaKeyer

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 180 · prototype

```
UE_API UCompositePassLumaKeyer::UCompositePassLumaKeyer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126097)

<a id="sym-126594"></a>

## UCompositePassLumaKeyer::~UCompositePassLumaKeyer

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 181 · prototype

```
UE_API UCompositePassLumaKeyer::~UCompositePassLumaKeyer()
```

[Разбор связанной реализации](symbols-0127.md#sym-126098)

<a id="sym-126595"></a>

## UCompositePassLumaKeyer::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 183 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassLumaKeyer::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126099)

<a id="sym-126596"></a>

## UE::Composite::Private::FCompositePassColorKeyerProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 221 · prototype

```
UE::Composite::Private::FCompositePassColorKeyerProxy::IMPLEMENT_COMPOSITE_PASS(FCompositePassColorKeyerProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126597"></a>

## UE::Composite::Private::FCompositePassColorKeyerProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassColorKeyer.h, строка 225 · prototype

```
FPassTexture UE::Composite::Private::FCompositePassColorKeyerProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126090)

Комментарий исходника

```
Adds the color keyer RDG pass and returns a premultiplied keyed RGBA output.
```

<a id="sym-126598"></a>

## ENUM_CLASS_FLAGS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(ECompositeDilationChannel)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-126599"></a>

## UCompositePassDilation::UCompositePassDilation

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 35 · prototype

```
UE_API UCompositePassDilation::UCompositePassDilation(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126105)

Комментарий исходника

```
Constructor
```

<a id="sym-126600"></a>

## UCompositePassDilation::~UCompositePassDilation

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 38 · prototype

```
UE_API UCompositePassDilation::~UCompositePassDilation()
```

[Разбор связанной реализации](symbols-0127.md#sym-126106)

Комментарий исходника

```
Destructor
```

<a id="sym-126601"></a>

## UCompositePassDilation::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 40 · prototype

```
UE_API bool UCompositePassDilation::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126107)

<a id="sym-126602"></a>

## UCompositePassDilation::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 42 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassDilation::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126108)

<a id="sym-126603"></a>

## UE::Composite::Private::FCompositePassDilationProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 85 · prototype

```
UE::Composite::Private::FCompositePassDilationProxy::IMPLEMENT_COMPOSITE_PASS(FCompositePassDilationProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126604"></a>

## UE::Composite::Private::FCompositePassDilationProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDilation.h, строка 92 · prototype

```
FPassTexture UE::Composite::Private::FCompositePassDilationProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126104)

Комментарий исходника

```
Adds ceil(AbsSize/2) RDG compute passes covering AbsSize pixels of dilation or erosion and returns the result.
 Each pass uses a DILATION_SIZE=2 kernel (2 pixels/dispatch) where possible, falling back to
 DILATION_SIZE=1 for an odd remainder. Intermediate results ping-pong through internal textures.
```

<a id="sym-126605"></a>

## UCompositePassDistortion::UCompositePassDistortion

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDistortion.h, строка 33 · prototype

```
UE_API UCompositePassDistortion::UCompositePassDistortion(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126115)

Комментарий исходника

```
Constructor
```

<a id="sym-126606"></a>

## UCompositePassDistortion::~UCompositePassDistortion

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDistortion.h, строка 35 · prototype

```
UE_API UCompositePassDistortion::~UCompositePassDistortion()
```

[Разбор связанной реализации](symbols-0127.md#sym-126116)

Комментарий исходника

```
Destructor
```

<a id="sym-126607"></a>

## UCompositePassDistortion::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDistortion.h, строка 38 · prototype

```
void UCompositePassDistortion::PostInitProperties()
```

[Разбор связанной реализации](symbols-0127.md#sym-126117)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126608"></a>

## UCompositePassDistortion::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDistortion.h, строка 41 · prototype

```
bool UCompositePassDistortion::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126118)

<a id="sym-126609"></a>

## UCompositePassDistortion::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassDistortion.h, строка 43 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassDistortion::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126119)

<a id="sym-126610"></a>

## UCompositePassFXAA::UCompositePassFXAA

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassFXAA.h, строка 22 · prototype

```
UE_API UCompositePassFXAA::UCompositePassFXAA(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126120)

Комментарий исходника

```
Constructor
```

<a id="sym-126611"></a>

## UCompositePassFXAA::~UCompositePassFXAA

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassFXAA.h, строка 25 · prototype

```
UE_API UCompositePassFXAA::~UCompositePassFXAA()
```

[Разбор связанной реализации](symbols-0127.md#sym-126121)

Комментарий исходника

```
Destructor
```

<a id="sym-126612"></a>

## UCompositePassFXAA::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassFXAA.h, строка 27 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassFXAA::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126122)

<a id="sym-126613"></a>

## UCompositePassMasking::UCompositePassMasking

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 46 · prototype

```
UE_API UCompositePassMasking::UCompositePassMasking(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126127)

Комментарий исходника

```
Constructor
```

<a id="sym-126614"></a>

## UCompositePassMasking::~UCompositePassMasking

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 49 · prototype

```
UE_API UCompositePassMasking::~UCompositePassMasking()
```

[Разбор связанной реализации](symbols-0127.md#sym-126128)

Комментарий исходника

```
Destructor
```

<a id="sym-126615"></a>

## UCompositePassMasking::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 51 · prototype

```
UE_API bool UCompositePassMasking::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126151)

<a id="sym-126616"></a>

## UCompositePassMasking::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 53 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassMasking::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126152)

<a id="sym-126617"></a>

## UCompositePassMasking::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 56 · prototype

```
UE_API void UCompositePassMasking::BeginDestroy()
```

[Разбор связанной реализации](symbols-0127.md#sym-126137)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-126618"></a>

## UCompositePassMasking::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 59 · prototype

```
UE_API void UCompositePassMasking::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0127.md#sym-126148)

<a id="sym-126619"></a>

## UCompositePassMasking::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 60 · prototype

```
UE_API void UCompositePassMasking::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126149)

<a id="sym-126620"></a>

## UCompositePassMasking::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 61 · prototype

```
UE_API void UCompositePassMasking::PostEditUndo()
```

[Разбор связанной реализации](symbols-0127.md#sym-126150)

<a id="sym-126621"></a>

## UCompositePassMasking::Tick

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 66 · prototype

```
UE_API void UCompositePassMasking::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0127.md#sym-126133)

Комментарий исходника

```
~ Begin FTickableGameObject Interface
```

<a id="sym-126622"></a>

## UCompositePassMasking::IsTickableWhenPaused

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 67 · function

```
UE_API bool UCompositePassMasking::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-126623"></a>

## UCompositePassMasking::IsTickableInEditor

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 68 · function

```
UE_API bool UCompositePassMasking::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-126624"></a>

## UCompositePassMasking::GetTickableTickType

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 69 · prototype

```
UE_API ETickableTickType UCompositePassMasking::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126129)

<a id="sym-126625"></a>

## UCompositePassMasking::IsTickable

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 70 · prototype

```
UE_API bool UCompositePassMasking::IsTickable() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126130)

<a id="sym-126626"></a>

## UCompositePassMasking::GetTickableGameObjectWorld

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 71 · prototype

```
UE_API UWorld * UCompositePassMasking::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126131)

<a id="sym-126627"></a>

## UCompositePassMasking::GetStatId

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 72 · prototype

```
UE_API TStatId UCompositePassMasking::GetStatId() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126132)

<a id="sym-126628"></a>

## UCompositePassMasking::GetMaskingMode

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 77 · function

```
UE_API ECompositeMaskingMode UCompositePassMasking::GetMaskingMode() const
```

AST · строки 77–77

```
77 Возвращает MaskingMode
```

<a id="sym-126629"></a>

## UCompositePassMasking::SetMaskingMode

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 81 · prototype

```
UE_API void UCompositePassMasking::SetMaskingMode(ECompositeMaskingMode InMaskingMode)
```

[Разбор связанной реализации](symbols-0127.md#sym-126138)

Комментарий исходника

```
Set the masking mode.
```

<a id="sym-126630"></a>

## UCompositePassMasking::GetMaskActors

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 85 · prototype

```
UE_API const TArray<TSoftObjectPtr<AActor>> UCompositePassMasking::GetMaskActors() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126139)

Комментарий исходника

```
Get mask actors.
```

<a id="sym-126631"></a>

## UCompositePassMasking::SetMaskActors

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 89 · prototype

```
UE_API void UCompositePassMasking::SetMaskActors(TArray<TSoftObjectPtr<AActor>> InMaskActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126140)

Комментарий исходника

```
Set mask actors.
```

<a id="sym-126632"></a>

## UCompositePassMasking::IsVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 93 · prototype

```
UE_API bool UCompositePassMasking::IsVisibleInSceneCaptureOnly() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126142)

Комментарий исходника

```
Get whether mask meshes are visible in scene capture only.
```

<a id="sym-126633"></a>

## UCompositePassMasking::SetVisibleInSceneCaptureOnly

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 97 · prototype

```
UE_API void UCompositePassMasking::SetVisibleInSceneCaptureOnly(bool bInVisible)
```

[Разбор связанной реализации](symbols-0127.md#sym-126143)

Комментарий исходника

```
Set whether mask meshes are visible in scene capture only.
```

<a id="sym-126634"></a>

## UCompositePassMasking::GetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 101 · function

```
UE_API FIntPoint UCompositePassMasking::GetRenderTargetResolution() const
```

AST · строки 101–101

```
101 Возвращает RenderTargetResolution
```

<a id="sym-126635"></a>

## UCompositePassMasking::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 105 · prototype

```
UE_API void UCompositePassMasking::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

[Разбор связанной реализации](symbols-0127.md#sym-126144)

Комментарий исходника

```
Set the render target resolution for the geometry mask.
```

<a id="sym-126636"></a>

## UCompositePassMasking::SetMaskActorsInternal

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 163 · prototype

```
void UCompositePassMasking::SetMaskActorsInternal(TArray<TSoftObjectPtr<AActor>> InMaskActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126141)

Комментарий исходника

```
Apply mask-actor-change side effects without touching spawnable bindings.
```

<a id="sym-126637"></a>

## UCompositePassMasking::FindOrCreateSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 166 · prototype

```
UCompositeSceneCapture2DComponent * UCompositePassMasking::FindOrCreateSceneCaptureComponent() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126134)

Комментарий исходника

```
Find or create the scene capture component from the owning composite actor. Configures it as custom render pass on creation.
```

<a id="sym-126638"></a>

## UCompositePassMasking::UpdatePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 174 · prototype

```
void UCompositePassMasking::UpdatePrimitiveVisibilityState(bool bInVisibleInSceneCaptureOnly) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126135)

Комментарий исходника

```
Update scene capture visibility on mask actor primitives.
```

<a id="sym-126639"></a>

## UCompositePassMasking::RestorePrimitiveVisibilityState

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 177 · prototype

```
void UCompositePassMasking::RestorePrimitiveVisibilityState() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126136)

Комментарий исходника

```
Restore scene capture visibility on mask actor primitives to class defaults.
```

<a id="sym-126640"></a>

## UE::Composite::Private::FMaskingPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 194 · prototype

```
UE::Composite::Private::FMaskingPassProxy::IMPLEMENT_COMPOSITE_PASS(FMaskingPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126641"></a>

## UE::Composite::Private::FMaskingPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 199 · prototype

```
FPassTexture UE::Composite::Private::FMaskingPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126126)

Комментарий исходника

```
Adds the masking RDG pass; multiplies the main input's alpha by the chosen mask channel and returns the masked output.
```

<a id="sym-126642"></a>

## UCompositePassUltimatteMasking::UCompositePassUltimatteMasking

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 225 · prototype

```
UE_API UCompositePassUltimatteMasking::UCompositePassUltimatteMasking(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126145)

<a id="sym-126643"></a>

## UCompositePassUltimatteMasking::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 227 · prototype

```
UE_API bool UCompositePassUltimatteMasking::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126146)

<a id="sym-126644"></a>

## UCompositePassUltimatteMasking::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMasking.h, строка 228 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassUltimatteMasking::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126147)

<a id="sym-126645"></a>

## UCompositePassMaterial::UCompositePassMaterial

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMaterial.h, строка 24 · prototype

```
UE_API UCompositePassMaterial::UCompositePassMaterial(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126155)

Комментарий исходника

```
Constructor
```

<a id="sym-126646"></a>

## UCompositePassMaterial::~UCompositePassMaterial

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMaterial.h, строка 27 · prototype

```
UE_API UCompositePassMaterial::~UCompositePassMaterial()
```

[Разбор связанной реализации](symbols-0127.md#sym-126156)

Комментарий исходника

```
Destructor
```

<a id="sym-126647"></a>

## UCompositePassMaterial::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMaterial.h, строка 29 · prototype

```
UE_API bool UCompositePassMaterial::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126157)

<a id="sym-126648"></a>

## UCompositePassMaterial::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassMaterial.h, строка 31 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassMaterial::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126158)

<a id="sym-126649"></a>

## UCompositePassOpenColorIO::UCompositePassOpenColorIO

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassOpenColorIO.h, строка 26 · prototype

```
UE_API UCompositePassOpenColorIO::UCompositePassOpenColorIO(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126162)

Комментарий исходника

```
Constructor
```

<a id="sym-126650"></a>

## UCompositePassOpenColorIO::~UCompositePassOpenColorIO

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassOpenColorIO.h, строка 28 · prototype

```
UE_API UCompositePassOpenColorIO::~UCompositePassOpenColorIO()
```

[Разбор связанной реализации](symbols-0127.md#sym-126163)

Комментарий исходника

```
Destructor
```

<a id="sym-126651"></a>

## UCompositePassOpenColorIO::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassOpenColorIO.h, строка 30 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassOpenColorIO::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126164)

<a id="sym-126652"></a>

## UCompositePassSMAA::UCompositePassSMAA

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassSMAA.h, строка 22 · prototype

```
UE_API UCompositePassSMAA::UCompositePassSMAA(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126167)

Комментарий исходника

```
Constructor
```

<a id="sym-126653"></a>

## UCompositePassSMAA::~UCompositePassSMAA

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassSMAA.h, строка 25 · prototype

```
UE_API UCompositePassSMAA::~UCompositePassSMAA()
```

[Разбор связанной реализации](symbols-0127.md#sym-126168)

Комментарий исходника

```
Destructor
```

<a id="sym-126654"></a>

## UCompositePassSMAA::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassSMAA.h, строка 27 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassSMAA::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126169)

<a id="sym-126655"></a>

## UCompositePassTransform2D::UCompositePassTransform2D

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 42 · prototype

```
UE_API UCompositePassTransform2D::UCompositePassTransform2D(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126174)

Комментарий исходника

```
Constructor
```

<a id="sym-126656"></a>

## UCompositePassTransform2D::~UCompositePassTransform2D

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 45 · prototype

```
UE_API UCompositePassTransform2D::~UCompositePassTransform2D()
```

[Разбор связанной реализации](symbols-0127.md#sym-126175)

Комментарий исходника

```
Destructor
```

<a id="sym-126657"></a>

## UCompositePassTransform2D::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 47 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassTransform2D::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126176)

<a id="sym-126658"></a>

## UCompositePassTransform2D::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 49 · prototype

```
UE_API bool UCompositePassTransform2D::GetIsActive() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126177)

<a id="sym-126659"></a>

## UCompositePassTransform2D::CalculateScale

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 53 · prototype

```
UE_API FVector2f UCompositePassTransform2D::CalculateScale() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126178)

Комментарий исходника

```
Calculate the final texture UV scale.
```

<a id="sym-126660"></a>

## UCompositePassTransform2D::GetPlateTextureSize

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 98 · prototype

```
FIntVector2 UCompositePassTransform2D::GetPlateTextureSize() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126180)

Комментарий исходника

```
Return the plate texture size from the owning plate layer, or ZeroValue if unavailable.
```

<a id="sym-126661"></a>

## UE::Composite::Private::FTransform2DPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 116 · prototype

```
UE::Composite::Private::FTransform2DPassProxy::IMPLEMENT_COMPOSITE_PASS(FTransform2DPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126662"></a>

## UE::Composite::Private::FTransform2DPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTransform2D.h, строка 121 · prototype

```
FPassTexture UE::Composite::Private::FTransform2DPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126173)

Комментарий исходника

```
Adds the 2D transform RDG pass; bilinear-resamples the input with the full affine transform and returns the transformed output.
```

<a id="sym-126663"></a>

## UCompositePassTranslucency::UCompositePassTranslucency

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTranslucency.h, строка 40 · prototype

```
UE_API UCompositePassTranslucency::UCompositePassTranslucency(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126184)

Комментарий исходника

```
Constructor
```

<a id="sym-126664"></a>

## UCompositePassTranslucency::~UCompositePassTranslucency

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTranslucency.h, строка 43 · prototype

```
UE_API UCompositePassTranslucency::~UCompositePassTranslucency()
```

[Разбор связанной реализации](symbols-0127.md#sym-126185)

Комментарий исходника

```
Destructor
```

<a id="sym-126665"></a>

## UCompositePassTranslucency::GetProxy

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTranslucency.h, строка 45 · prototype

```
UE_API FCompositeCorePassProxy * UCompositePassTranslucency::GetProxy(const UE::CompositeCore::FPassInputDecl & InputDecl,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126186)

<a id="sym-126666"></a>

## UE::Composite::Private::FTranslucencyPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTranslucency.h, строка 72 · prototype

```
UE::Composite::Private::FTranslucencyPassProxy::IMPLEMENT_COMPOSITE_PASS(FTranslucencyPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-126667"></a>

## UE::Composite::Private::FTranslucencyPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Public/Passes/CompositePassTranslucency.h, строка 77 · prototype

```
FPassTexture UE::Composite::Private::FTranslucencyPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126183)

Комментарий исходника

```
Adds the translucency RDG pass and returns the modified output texture.
```

<a id="sym-126668"></a>

## UCompositeActorFactory::UCompositeActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeActorFactory.cpp, строка 15 · function

```
UCompositeActorFactory::UCompositeActorFactory(const FObjectInitializer & ObjInit)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjInit)
18 Записывает в DisplayName значение LOCTEXT("DisplayName", "Composite Actor")
19 Записывает в NewActorClass значение ACompositeActor::StaticClass()
```

<a id="sym-126669"></a>

## UCompositeActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeActorFactory.cpp, строка 22 · function

```
void UCompositeActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 22–52

```
24 Вызывает Super::PostSpawnActor(Asset, NewActor)
26 Объявляет — ACompositeActor* CompositeActor = Cast<ACompositeActor>(NewActor);
29 Если (IsValid(CompositeActor) && !CompositeActor->IsTemplate() && !CompositeActor->HasAnyFlags(RF_Transient))
32   Объявляет — TArray<TObjectPtr<UCompositeLayerBase>> NewLayers;
33   Вызывает NewLayers.Reserve(3)
34   Вызывает NewLayers.Add(NewObject<UCompositeLayerMainRender>(CompositeActor, TEXT("MainRenderLayer"), RF_Transactional))
35   Вызывает NewLayers.Add(NewObject<UCompositeLayerShadowReflection>(CompositeActor, TEXT("ShadowReflectionLayer"), RF_Transactional))
36   Вызывает NewLayers.Add(NewObject<UCompositeLayerPlate>(CompositeActor, TEXT("PlateLayer"), RF_Transactional))
39   Вызывает NewLayers[1]->SetIsEnabled(false)
42   Вызывает CompositeActor->SetCompositeLayers(NewLayers)
45   Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
46   Объявляет — FPropertyChangedEvent LayersChangedEvent(CompositeLayersProperty, EPropertyChangeType::ArrayAdd);
47   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(NewActor, LayersChangedEvent)
50   Вызывает Composite::Analytics::RecordActorAdded(*CompositeActor)
```

<a id="sym-126670"></a>

## UCompositeActorFactory::UCompositeActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeActorFactory.h, строка 17 · prototype

```
UCompositeActorFactory::UCompositeActorFactory(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0127.md#sym-126668)

Комментарий исходника

```
Constructor
```

<a id="sym-126671"></a>

## UCompositeActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeActorFactory.h, строка 22 · prototype

```
void UCompositeActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126669)

Комментарий исходника

```
~ Begin UActorFactory interface
```

<a id="sym-126672"></a>

## UCompositeDepthMeshActorFactory::UCompositeDepthMeshActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeDepthMeshActorFactory.cpp, строка 12 · function

```
UCompositeDepthMeshActorFactory::UCompositeDepthMeshActorFactory(const FObjectInitializer & ObjInit)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjInit)
15 Записывает в DisplayName значение LOCTEXT("DisplayName", "Composite Depth Mesh Actor")
16 Записывает в NewActorClass значение ACompositeDepthMeshActor::StaticClass()
```

<a id="sym-126673"></a>

## UCompositeDepthMeshActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeDepthMeshActorFactory.cpp, строка 19 · function

```
void UCompositeDepthMeshActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 19–29

```
21 Вызывает Super::PostSpawnActor(Asset, NewActor)
23 Объявляет — ACompositeDepthMeshActor* DepthMeshActor = Cast<ACompositeDepthMeshActor>(NewActor);
25 Если (IsValid(DepthMeshActor) && !DepthMeshActor->IsTemplate() && !DepthMeshActor->HasAnyFlags(RF_Transient))
27   Вызывает Composite::Analytics::RecordActorAdded(*DepthMeshActor)
```

<a id="sym-126674"></a>

## UCompositeDepthMeshActorFactory::UCompositeDepthMeshActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeDepthMeshActorFactory.h, строка 17 · prototype

```
UCompositeDepthMeshActorFactory::UCompositeDepthMeshActorFactory(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0127.md#sym-126672)

Комментарий исходника

```
Constructor
```

<a id="sym-126675"></a>

## UCompositeDepthMeshActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeDepthMeshActorFactory.h, строка 21 · prototype

```
void UCompositeDepthMeshActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126673)

Комментарий исходника

```
~ Begin UActorFactory interface
```

<a id="sym-126676"></a>

## UCompositeSkySphereActorFactory::UCompositeSkySphereActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeSkySphereActorFactory.cpp, строка 12 · function

```
UCompositeSkySphereActorFactory::UCompositeSkySphereActorFactory(const FObjectInitializer & ObjInit)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjInit)
15 Записывает в DisplayName значение LOCTEXT("DisplayName", "Composite Sky Sphere Actor")
16 Записывает в NewActorClass значение ACompositeSkySphereActor::StaticClass()
```

<a id="sym-126677"></a>

## UCompositeSkySphereActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeSkySphereActorFactory.cpp, строка 19 · function

```
void UCompositeSkySphereActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 19–29

```
21 Вызывает Super::PostSpawnActor(Asset, NewActor)
23 Объявляет — ACompositeSkySphereActor* SkySphereActor = Cast<ACompositeSkySphereActor>(NewActor);
25 Если (IsValid(SkySphereActor) && !SkySphereActor->IsTemplate() && !SkySphereActor->HasAnyFlags(RF_Transient))
27   Вызывает Composite::Analytics::RecordActorAdded(*SkySphereActor)
```

<a id="sym-126678"></a>

## UCompositeSkySphereActorFactory::UCompositeSkySphereActorFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeSkySphereActorFactory.h, строка 17 · prototype

```
UCompositeSkySphereActorFactory::UCompositeSkySphereActorFactory(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0127.md#sym-126676)

Комментарий исходника

```
Constructor
```

<a id="sym-126679"></a>

## UCompositeSkySphereActorFactory::PostSpawnActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ActorFactories/CompositeSkySphereActorFactory.h, строка 21 · prototype

```
void UCompositeSkySphereActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126677)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-126680"></a>

## UE::Composite::ColorGrading::FCompositePassColorGradingCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 21 · function

```
void UE::Composite::ColorGrading::FCompositePassColorGradingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–51

```
23 Объявляет — TArray<FName> Categories;
24 Вызывает DetailBuilder.GetCategoryNames(Categories)
27 Перебор — for (const FName& Category : Categories)
29   Вызывает DetailBuilder.HideCategory(Category)
32 Объявляет — IDetailCategoryBuilder& ColorGradingHeaderCategory = DetailBuilder.EditCategory(TEXT("ColorGradingHeader"));
33 Вызывает ColorGradingHeaderCategory.AddProperty(DetailBuilder.GetProperty(TEXT("bIsEnabled"), UCompositePassBase::StaticClass()))
35 Объявляет — IDetailCategoryBuilder& ColorGradingElementsCategory = DetailBuilder.EditCategory(TEXT("ColorGradingElements"));
37 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.Global)))
38 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.Shadows)))
39 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.Midtones)))
40 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.Highlights)))
42 Объявляет — IDetailCategoryBuilder& TemperatureCategory = DetailBuilder.EditCategory(TEXT("Details_Temperature"), LOCTEXT("TemperatureCategory", "Temperature"));
43 Вызывает TemperatureCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, TemperatureSettings.TemperatureType)))
44 Вызывает TemperatureCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, TemperatureSettings.WhiteTemp)))
45 Вызывает TemperatureCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, TemperatureSettings.WhiteTint)))
47 Объявляет — IDetailCategoryBuilder& ColorGradingCategory = DetailBuilder.EditCategory(TEXT("Details_ColorGrading"), LOCTEXT("ColorGradingCategory", "Color Grading"));
48 Вызывает ColorGradingCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.ShadowsMax)))
49 Вызывает ColorGradingCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.HighlightsMin)))
50 Вызывает ColorGradingCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorGrading, ColorGradingSettings.HighlightsMax)))
```

<a id="sym-126681"></a>

## FColorGradingDataModelGenerator_Composite::Initialize

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 56 · function

```
void FColorGradingDataModelGenerator_Composite::Initialize(const TSharedRef<FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 56–62

```
58 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(UCompositePassColorGrading::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<UE::Composite::ColorGrading::FCompositePassColorGradingCustomization>(); }))
```

<a id="sym-126682"></a>

## FColorGradingDataModelGenerator_Composite::Initialize::__anonbfab70650102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 59 · function

```
FColorGradingDataModelGenerator_Composite::Initialize::__anonbfab70650102
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает MakeShared<UE::Composite::ColorGrading::FCompositePassColorGradingCustomization>()
```

<a id="sym-126683"></a>

## FColorGradingDataModelGenerator_Composite::Destroy

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 64 · function

```
void FColorGradingDataModelGenerator_Composite::Destroy(const TSharedRef<FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 64–67

```
66 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(UCompositePassColorGrading::StaticClass())
```

<a id="sym-126684"></a>

## FColorGradingDataModelGenerator_Composite::GenerateDataModel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 69 · function

```
void FColorGradingDataModelGenerator_Composite::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 69–144

```
71 Объявляет — TArray<TWeakObjectPtr<UCompositePassColorGrading>> SelectedPasses;
72 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
74 Объявляет — const bool bCanGenerateDataModel = SelectedObjects.ContainsByPredicate([](const TWeakObjectPtr<UObject>& Object) { return Object.IsValid() && Object->IsA<UCompositePassColorGrading>(); });
79 Если (!bCanGenerateDataModel)
81   Завершает вызов без значения
84 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
86 Объявляет — const TSharedRef<IDetailTreeNode>* ColorGradingElementsPtr = RootNodes.FindByPredicate([](const TSharedRef<IDetailTreeNode>& Node) { return Node->GetNodeName() == TEXT("ColorGradingElements"); });
91 Если (ColorGradingElementsPtr)
93   Объявляет — const TSharedRef<IDetailTreeNode> ColorGradingElements = *ColorGradingElementsPtr;
94   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup ColorGradingGroup;
96   Вызывает ColorGradingGroup.DetailsViewCategories.Append( { TEXT("Details_Temperature"), TEXT("Details_ColorGrading") })
102   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ColorGradingPropertyNodes;
103   Вызывает ColorGradingElements->GetChildren(ColorGradingPropertyNodes)
105   Перебор — for (const TSharedRef<IDetailTreeNode>& PropertyNode : ColorGradingPropertyNodes)
107     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyNode->CreatePropertyHandle();
109     Объявляет — FColorGradingEditorDataModel::FColorGradingElement ColorGradingElement = CreateColorGradingElement(PropertyNode, FText::FromName(PropertyNode->GetNodeName()));
110     Вызывает ColorGradingGroup.ColorGradingElements.Add(ColorGradingElement)
113   Объявляет — const TSharedRef<IDetailTreeNode>* ColorGradingHeaderPtr = RootNodes.FindByPredicate([](const TSharedRef<IDetailTreeNode>& Node) { return Node->GetNodeName() == TEXT("ColorGradingHeader"); });
118   Если (ColorGradingHeaderPtr)
120     Объявляет — const TSharedRef<IDetailTreeNode> ColorGradingHeader = *ColorGradingHeaderPtr;
122     Объявляет — TArray<TSharedRef<IDetailTreeNode>> ColorGradingHeaderProperties;
123     Вызывает ColorGradingHeader->GetChildren(ColorGradingHeaderProperties)
125     Если (ColorGradingHeaderProperties.Num() > 0)
127       Записывает в ColorGradingGroup.EditConditionPropertyHandle значение ColorGradingHeaderProperties[0]->CreatePropertyHandle()
128       Записывает в ColorGradingGroup.GroupHeaderWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EnabledColorGradingPassLabel", "Enable Color Grading Pass")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ]
142   Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(ColorGradingGroup)
```

<a id="sym-126685"></a>

## FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 75 · function

```
FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650202(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает Object.IsValid() && Object->IsA<UCompositePassColorGrading>()
```

<a id="sym-126686"></a>

## FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 87 · function

```
FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650302(const TSharedRef<IDetailTreeNode>& Node)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает Node->GetNodeName() == TEXT("ColorGradingElements")
```

<a id="sym-126687"></a>

## FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 114 · function

```
FColorGradingDataModelGenerator_Composite::GenerateDataModel::__anonbfab70650402(const TSharedRef<IDetailTreeNode>& Node)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Возвращает Node->GetNodeName() == TEXT("ColorGradingHeader")
```

<a id="sym-126688"></a>

## FColorGradingDataModelGenerator_Composite::CreateColorGradingElement

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.cpp, строка 146 · function

```
FColorGradingEditorDataModel::FColorGradingElement FColorGradingDataModelGenerator_Composite::CreateColorGradingElement(const TSharedRef<IDetailTreeNode> & GroupNode,FText ElementLabel)
```

AST · строки 146–188

```
148 Объявляет — FColorGradingEditorDataModel::FColorGradingElement ColorGradingElement;
149 Записывает в ColorGradingElement.DisplayName значение ElementLabel
151 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
152 Вызывает GroupNode->GetChildren(ChildNodes)
154 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
156   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ChildNode->CreatePropertyHandle();
157   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
159     Объявляет — const FString ColorGradingModeString = PropertyHandle->GetProperty()->GetMetaData(TEXT("ColorGradingMode")).ToLower();
161     Если (!ColorGradingModeString.IsEmpty())
163       Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
165         Записывает в ColorGradingElement.SaturationPropertyHandle значение PropertyHandle
167       Иначе
167         Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
169           Записывает в ColorGradingElement.ContrastPropertyHandle значение PropertyHandle
171         Иначе
171           Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
173             Записывает в ColorGradingElement.GammaPropertyHandle значение PropertyHandle
175           Иначе
175             Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
177               Записывает в ColorGradingElement.GainPropertyHandle значение PropertyHandle
179             Иначе
179               Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
181                 Записывает в ColorGradingElement.OffsetPropertyHandle значение PropertyHandle
187 Возвращает ColorGradingElement
```

<a id="sym-126689"></a>

## FColorGradingDataModelGenerator_Composite::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.h, строка 11 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_Composite::MakeInstance()
```

AST · строки 11–11

```
11 Возвращает MakeShareable(new FColorGradingDataModelGenerator_Composite())
```

<a id="sym-126690"></a>

## FColorGradingDataModelGenerator_Composite::Initialize

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.h, строка 14 · prototype

```
void FColorGradingDataModelGenerator_Composite::Initialize(const TSharedRef<FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0127.md#sym-126681)

Комментарий исходника

```
~ IColorGradingDataModelGenerator interface
```

<a id="sym-126691"></a>

## FColorGradingDataModelGenerator_Composite::Destroy

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.h, строка 15 · prototype

```
void FColorGradingDataModelGenerator_Composite::Destroy(const TSharedRef<FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0127.md#sym-126683)

<a id="sym-126692"></a>

## FColorGradingDataModelGenerator_Composite::GenerateDataModel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.h, строка 16 · prototype

```
void FColorGradingDataModelGenerator_Composite::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0127.md#sym-126684)

<a id="sym-126693"></a>

## FColorGradingDataModelGenerator_Composite::CreateColorGradingElement

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingDataModelGenerator_Composite.h, строка 21 · prototype

```
FColorGradingEditorDataModel::FColorGradingElement FColorGradingDataModelGenerator_Composite::CreateColorGradingElement(const TSharedRef<IDetailTreeNode> & GroupNode,FText ElementLabel)
```

[Разбор связанной реализации](symbols-0127.md#sym-126688)

Комментарий исходника

```
Creates a new color grading element structure for the specified detail tree node, which is expected to have child color properties with the ColorGradingMode metadata set
```

<a id="sym-126694"></a>

## UE::Composite::Private::CollectColorGradingPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.cpp, строка 17 · function

```
void UE::Composite::Private::CollectColorGradingPasses(UCompositeLayerBase * Layer,FName PropertyName,const FSlateBrush * IconBrush,TArray<FObjectMixerEditorActorSubObject> & OutSubObjects)
```

AST · строки 17–51

```
23 Объявляет — const FArrayProperty* ArrayProp = FindFProperty<FArrayProperty>(Layer->GetClass(), PropertyName);
24 Если (!ArrayProp)
26   Завершает вызов без значения
29 Объявляет — const FObjectProperty* InnerProp = CastField<FObjectProperty>(ArrayProp->Inner);
30 Если (!InnerProp || !InnerProp->PropertyClass->IsChildOf(UCompositePassBase::StaticClass()))
32   Завершает вызов без значения
35 Объявляет — FScriptArrayHelper Helper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(Layer));
36 Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
38   Объявляет — UCompositePassBase* Pass = Cast<UCompositePassBase>(InnerProp->GetObjectPropertyValue(Helper.GetRawPtr(Index)));
39   Если (IsValid(Pass) && Pass->IsA<UCompositePassColorGrading>())
41     Объявляет — FObjectMixerEditorActorSubObject SubObject;
42     Записывает в SubObject.Object значение Pass
43     Записывает в SubObject.DisplayName значение FText::FromString(Pass->GetDisplayName())
44     Записывает в SubObject.bIncludeObjectStack значение true
45     Записывает в SubObject.ContainerProperty.PropertyName значение PropertyName
46     Записывает в SubObject.ContainerProperty.PropertyIconOverride значение IconBrush
48     Вызывает OutSubObjects.Add(MoveTemp(SubObject))
```

<a id="sym-126695"></a>

## FColorGradingHierarchyConfig_Composite::GetActorSubObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.cpp, строка 54 · function

```
TArray<FObjectMixerEditorActorSubObject> FColorGradingHierarchyConfig_Composite::GetActorSubObjects(UObject * ParentObject) const
```

AST · строки 54–86

```
56 Объявляет — using namespace UE::Composite::Private;
58 Объявляет — TArray<FObjectMixerEditorActorSubObject> SubObjects;
60 Объявляет — const ACompositeActor* CompositeActor = Cast<ACompositeActor>(ParentObject);
61 Если (!CompositeActor)
63   Возвращает SubObjects
66 Объявляет — static const FName LayerPassesName = TEXT("LayerPasses");
67 Объявляет — static const FName MediaPassesName = TEXT("MediaPasses");
69 Перебор — for (const TObjectPtr<UCompositeLayerBase>& CompositeLayer : CompositeActor->GetCompositeLayers())
71   Если (!IsValid(CompositeLayer))
73     Переходит к следующей итерации — continue;
76   Вызывает CollectColorGradingPasses(CompositeLayer.Get(), LayerPassesName, FCompositeEditorStyle::Get().GetBrush("CompositeEditor.Passes.Layer"), SubObjects)
79   Если (CompositeLayer->IsA<UCompositeLayerPlate>())
81     Вызывает CollectColorGradingPasses(CompositeLayer.Get(), MediaPassesName, FCompositeEditorStyle::Get().GetBrush("CompositeEditor.Passes.Media"), SubObjects)
85 Возвращает MoveTemp(SubObjects)
```

<a id="sym-126696"></a>

## FColorGradingHierarchyConfig_Composite::GetPropertiesThatRequireListRefresh

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.cpp, строка 88 · function

```
TSet<FName> FColorGradingHierarchyConfig_Composite::GetPropertiesThatRequireListRefresh() const
```

AST · строки 88–96

```
90 Возвращает { TEXT("MediaPasses"), TEXT("LayerPasses"), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers) }
```

<a id="sym-126697"></a>

## FColorGradingHierarchyConfig_Composite::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.h, строка 11 · function

```
TSharedRef<IColorGradingMixerObjectHierarchyConfig> FColorGradingHierarchyConfig_Composite::MakeInstance()
```

AST · строки 11–11

```
11 Возвращает MakeShared<FColorGradingHierarchyConfig_Composite>()
```

<a id="sym-126698"></a>

## FColorGradingHierarchyConfig_Composite::GetActorSubObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.h, строка 14 · prototype

```
TArray<FObjectMixerEditorActorSubObject> FColorGradingHierarchyConfig_Composite::GetActorSubObjects(UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126695)

Комментарий исходника

```
~ IColorGradingMixerObjectHierarchyConfig interface
```

<a id="sym-126699"></a>

## FColorGradingHierarchyConfig_Composite::GetPropertiesThatRequireListRefresh

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingHierarchyConfig_Composite.h, строка 15 · prototype

```
TSet<FName> FColorGradingHierarchyConfig_Composite::GetPropertiesThatRequireListRefresh() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126696)

<a id="sym-126700"></a>

## FColorGradingSelectionHandler_Composite::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 9 · function

```
TSharedRef<IColorGradingMixerSelectionHandler> FColorGradingSelectionHandler_Composite::MakeInstance()
```

AST · строки 9–16

```
11 Объявляет — TSharedRef<FColorGradingSelectionHandler_Composite> SelectionHandler = MakeShared<FColorGradingSelectionHandler_Composite>();
13 Вызывает SCompositeEditorPanel::GetOnSelectionChanged().AddSP(SelectionHandler, &FColorGradingSelectionHandler_Composite::OnComposurePanelSelectionChanged)
15 Возвращает SelectionHandler
```

<a id="sym-126701"></a>

## FColorGradingSelectionHandler_Composite::CanSelectSubObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 18 · function

```
bool FColorGradingSelectionHandler_Composite::CanSelectSubObject(const UObject * InObject)
```

AST · строки 18–21

```
20 Возвращает InObject->IsA<ACompositeActor>() || InObject->IsA<UCompositeLayerBase>() || InObject->IsA<UCompositePassBase>()
```

<a id="sym-126702"></a>

## FColorGradingSelectionHandler_Composite::SelectSubObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 23 · function

```
void FColorGradingSelectionHandler_Composite::SelectSubObjects(const TArray<UObject * > & InSelectedObjects,bool bShouldSelect,bool bSelectEvenIfHidden) const
```

AST · строки 23–33

```
25 Если (bShouldSelect)
27   Вызывает SCompositeEditorPanel::UpdateActivePanelSelection(InSelectedObjects)
29 Иначе
31   Вызывает SCompositeEditorPanel::UpdateActivePanelSelection({ })
```

<a id="sym-126703"></a>

## FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 35 · function

```
TArray<UObject * > FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor() const
```

AST · строки 35–46

```
37 Объявляет — TArray<UObject*> SelectedObjects = SCompositeEditorPanel::GetActivePanelSelection();
40 Вызывает SelectedObjects.RemoveAll([](const UObject* Object) { return !Object->IsA<UCompositePassColorGrading>(); })
45 Возвращает SelectedObjects
```

<a id="sym-126704"></a>

## FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor::__anon101c7bf70102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 41 · function

```
FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor::__anon101c7bf70102(const UObject* Object)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Возвращает !Object->IsA<UCompositePassColorGrading>()
```

<a id="sym-126705"></a>

## FColorGradingSelectionHandler_Composite::OnComposurePanelSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.cpp, строка 48 · function

```
void FColorGradingSelectionHandler_Composite::OnComposurePanelSelectionChanged()
```

Передаёт управление OnSelectionChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-126706"></a>

## FColorGradingSelectionHandler_Composite::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.h, строка 11 · prototype

```
TSharedRef<IColorGradingMixerSelectionHandler> FColorGradingSelectionHandler_Composite::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126700)

<a id="sym-126707"></a>

## FColorGradingSelectionHandler_Composite::CanSelectSubObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.h, строка 14 · prototype

```
bool FColorGradingSelectionHandler_Composite::CanSelectSubObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0127.md#sym-126701)

Комментарий исходника

```
~ IColorGradingMixerSelectionHandler interface
```

<a id="sym-126708"></a>

## FColorGradingSelectionHandler_Composite::SelectSubObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.h, строка 15 · prototype

```
void FColorGradingSelectionHandler_Composite::SelectSubObjects(const TArray<UObject * > & InSelectedObjects,bool bShouldSelect,bool bSelectEvenIfHidden) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126702)

<a id="sym-126709"></a>

## FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.h, строка 16 · prototype

```
TArray<UObject * > FColorGradingSelectionHandler_Composite::GetSelectedSubObjectsInEditor() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126703)

<a id="sym-126710"></a>

## FColorGradingSelectionHandler_Composite::OnComposurePanelSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/ColorGradingDrawer/ColorGradingSelectionHandler_Composite.h, строка 20 · prototype

```
void FColorGradingSelectionHandler_Composite::OnComposurePanelSelectionChanged()
```

[Разбор связанной реализации](symbols-0127.md#sym-126705)

<a id="sym-126711"></a>

## Composite::Analytics::RecordActorAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.cpp, строка 10 · function

```
void Composite::Analytics::RecordActorAdded(const AActor & Actor)
```

Границы Ctags · строки 10–20

```
12 Если (!FEngineAnalytics::IsAvailable())
14   Завершает вызов без значения
17 Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
18 Вызывает Attrs.Add(FAnalyticsEventAttribute(TEXT("ActorClass"), Actor.GetClass()->GetName()))
19 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Composite.ActorAdded"), Attrs)
```

<a id="sym-126712"></a>

## Composite::Analytics::RecordLayerAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.cpp, строка 22 · function

```
void Composite::Analytics::RecordLayerAdded(const UCompositeLayerBase & Layer)
```

Границы Ctags · строки 22–32

```
24 Если (!FEngineAnalytics::IsAvailable())
26   Завершает вызов без значения
29 Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
30 Вызывает Attrs.Add(FAnalyticsEventAttribute(TEXT("LayerClass"), Layer.GetClass()->GetName()))
31 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Composite.LayerAdded"), Attrs)
```

<a id="sym-126713"></a>

## Composite::Analytics::RecordPassAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.cpp, строка 34 · function

```
void Composite::Analytics::RecordPassAdded(const UCompositePassBase & Pass)
```

Границы Ctags · строки 34–44

```
36 Если (!FEngineAnalytics::IsAvailable())
38   Завершает вызов без значения
41 Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
42 Вызывает Attrs.Add(FAnalyticsEventAttribute(TEXT("PassClass"), Pass.GetClass()->GetName()))
43 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Composite.PassAdded"), Attrs)
```

<a id="sym-126714"></a>

## Composite::Analytics::RecordActorAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.h, строка 12 · prototype

```
void Composite::Analytics::RecordActorAdded(const AActor & Actor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126711)

Комментарий исходника

```
Records Editor.Usage.Composite.ActorAdded with the actor's class name.
```

<a id="sym-126715"></a>

## Composite::Analytics::RecordLayerAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.h, строка 15 · prototype

```
void Composite::Analytics::RecordLayerAdded(const UCompositeLayerBase & Layer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126712)

Комментарий исходника

```
Records Editor.Usage.Composite.LayerAdded with the layer's class name.
```

<a id="sym-126716"></a>

## Composite::Analytics::RecordPassAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeAnalytics.h, строка 18 · prototype

```
void Composite::Analytics::RecordPassAdded(const UCompositePassBase & Pass)
```

[Разбор связанной реализации](symbols-0127.md#sym-126713)

Комментарий исходника

```
Records Editor.Usage.Composite.PassAdded with the pass's class name.
```

<a id="sym-126717"></a>

## FCompositeEditorCommands::RegisterCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorCommands.cpp, строка 9 · function

```
void FCompositeEditorCommands::RegisterCommands()
```

AST · строки 9–13

```
11 Вызывает UI_COMMAND(Enable, "Toggle Enable", "Toggle Enable State", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::D))
12 Вызывает UI_COMMAND(RemoveActor, "Remove Actor", "Removes selected actor(s) from the list", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::Delete))
```

<a id="sym-126718"></a>

## FCompositeEditorCommands::FCompositeEditorCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorCommands.h, строка 14 · function

```
FCompositeEditorCommands::FCompositeEditorCommands()
```

AST · строки 14–20

```
15 Инициализирует — : TCommands<FCompositeEditorCommands>( "CompositeEditor", NSLOCTEXT("FCompositeEditorCommands", "CompositeEditor", "Composite Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
20 Пустое тело функции.
```

<a id="sym-126719"></a>

## FCompositeEditorCommands::RegisterCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorCommands.h, строка 22 · prototype

```
void FCompositeEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0127.md#sym-126717)

<a id="sym-126720"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY(LogCompositeEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-126721"></a>

## FCompositeEditorModule::FCompositeEditorModule

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 61 · prototype

```
FCompositeEditorModule::FCompositeEditorModule()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126722"></a>

## FCompositeEditorModule::~FCompositeEditorModule

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 62 · prototype

```
FCompositeEditorModule::~FCompositeEditorModule()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-126723"></a>

## FCompositeEditorModule::StartupModule

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 64 · function

```
void FCompositeEditorModule::StartupModule()
```

AST · строки 64–92

```
66 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCompositeEditorModule::OnPostEngineInit)
68 Вызывает UHoldoutCompositeComponent::OnComponentCreatedDelegate.AddRaw(this, &FCompositeEditorModule::TriggerHoldoutCompositeWarning)
70 Вызывает FCompositeEditorCommands::Register()
71 Вызывает FCompositeEditorStyle::Register()
73 Вызывает RegisterTabSpawners()
74 Вызывает RegisterCustomizations()
76 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<UCompositePassColorGrading>( FGetDetailsDataModelGenerator::CreateStatic(&FColorGradingDataModelGenerator_Composite::MakeInstance))
79 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(ACompositeActor::StaticClass())
81 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter( ACompositeActor::StaticClass(), FGetObjectHierarchyConfig::CreateStatic(&FColorGradingHierarchyConfig_Composite::MakeInstance) )
86 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterSelectionHandler(FGetSelectionHandler::CreateStatic(&FColorGradingSelectionHandler_Composite::MakeInstance))
89 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
90 Записывает в CompositeActorObjectSchema значение MakeShared<UE::Sequencer::FCompositeActorObjectSchema>()
91 Вызывает SequencerModule.RegisterObjectSchema(CompositeActorObjectSchema)
```

<a id="sym-126724"></a>

## FCompositeEditorModule::ShutdownModule

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 94 · function

```
void FCompositeEditorModule::ShutdownModule()
```

AST · строки 94–121

```
96 Вызывает UnregisterConcertApplyListener()
98 Если (CompositeActorObjectSchema)
100   Если (ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer"))
102     Вызывает SequencerModule->UnregisterObjectSchema(CompositeActorObjectSchema)
104   Вызывает CompositeActorObjectSchema.Reset()
107 Вызывает UnregisterCustomizations()
108 Вызывает UnregisterTabSpawners()
110 Вызывает FCompositeEditorCommands::Unregister()
111 Вызывает FCompositeEditorStyle::Unregister()
113 Если (GEditor)
115   Вызывает GEditor->OnLevelActorAdded().RemoveAll(this)
118 Вызывает UHoldoutCompositeComponent::OnComponentCreatedDelegate.RemoveAll(this)
120 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-126725"></a>

## FCompositeEditorModule::OnPostEngineInit

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 123 · function

```
void FCompositeEditorModule::OnPostEngineInit()
```

AST · строки 123–151

```
126 Вызывает RegisterConcertApplyListener()
128 Если (GEditor)
130   Вызывает GEditor->OnLevelActorAdded().AddRaw(this, &FCompositeEditorModule::OnLevelActorAdded)
133 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
135   Объявляет — const TSharedRef<FFilterCategory> ComposureFilterCategory = MakeShared<FFilterCategory>( LOCTEXT("ComposureFilterCategory", "Composure"), FText::GetEmpty());
138   Объявляет — UClass* const CompositeActorClasses[] = { ACompositeActor::StaticClass(), ACompositeSkySphereActor::StaticClass(), ACompositeMeshActor::StaticClass(), ACompositeDepthMeshActor::StaticClass(), };
145   Перебор — for (UClass* ActorClass : CompositeActorClasses)
147     Вызывает LevelEditorModule->AddCustomClassFilterToOutliner( MakeShared<FCustomClassFilterData>(ActorClass, ComposureFilterCategory, FLinearColor::White))
```

<a id="sym-126726"></a>

## FCompositeEditorModule::OnLevelActorAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 153 · function

```
void FCompositeEditorModule::OnLevelActorAdded(AActor * InActor)
```

AST · строки 153–183

```
155 Если (!InActor || InActor->HasAnyFlags(RF_Transient) || !InActor->IsA<ACompositeActor>())
157   Завершает вызов без значения
160 Объявляет — UWorld* World = InActor->GetWorld();
161 Если (!IsValid(World))
163   Завершает вызов без значения
166 Объявляет — int32 CompositeActorCount = 0;
167 Цикл — for (TActorIterator<ACompositeActor> It(World); It; ++It)
169   Операция — CompositeActorCount++
171   Если (CompositeActorCount > 1)
173     Объявляет — ACompositeActor* CompositeActor = Cast<ACompositeActor>(InActor);
174     Если (IsValid(CompositeActor))
176       Вызывает CompositeActor->SetIsActive(false)
178       Вызывает UE_LOGF(LogCompositeEditor, Display, "No more than one composite actor should be active at the same time.")
180     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-126727"></a>

## FCompositeEditorModule::TriggerHoldoutCompositeWarning

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 185 · function

```
void FCompositeEditorModule::TriggerHoldoutCompositeWarning(const UHoldoutCompositeComponent * InComponent)
```

AST · строки 185–222

```
187 Объявляет — static bool bWarnOnce = true;
189 Если (bWarnOnce)
191   Объявляет — int32 CompositeActorNum = 0;
192   Объявляет — UWorld* World = nullptr;
193   Если (GEditor)
195     Записывает в World значение GEditor->GetEditorWorldContext().World()
198   Если (IsValid(World))
200     Цикл — for (TActorIterator<ACompositeActor> It(World); It; ++It)
202       Объявляет — ACompositeActor* CompositeActor = *It;
203       Если (IsValid(CompositeActor))
205         Операция — CompositeActorNum++
210   Если (CompositeActorNum > 0)
212     Объявляет — FNotificationInfo Info(LOCTEXT("FCompositeEditorModuleHoldoutCompositeCreated", "Holdout composite components are not designed to be used with the new Composite Actor. Prefer registering meshes on a plate layer directly."));
213     Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
214     Записывает в Info.bFireAndForget значение true
215     Записывает в Info.FadeOutDuration значение 4.0f
216     Записывает в Info.ExpireDuration значение 8.0f
217     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
219     Записывает в bWarnOnce значение false
```

<a id="sym-126728"></a>

## FCompositeEditorModule::RegisterTabSpawners

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 224 · function

```
void FCompositeEditorModule::RegisterTabSpawners()
```

AST · строки 224–232

```
226 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
228 Записывает в OnTabManagerChangedDelegateHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda([this]() { SCompositeEditorPanel::RegisterTabSpawner(); })
```

<a id="sym-126729"></a>

## FCompositeEditorModule::RegisterTabSpawners::__anon7a2e96b70102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 229 · function

```
FCompositeEditorModule::RegisterTabSpawners::__anon7a2e96b70102()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Вызывает SCompositeEditorPanel::RegisterTabSpawner()
```

<a id="sym-126730"></a>

## FCompositeEditorModule::UnregisterTabSpawners

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 234 · function

```
void FCompositeEditorModule::UnregisterTabSpawners()
```

AST · строки 234–240

```
236 Вызывает SCompositeEditorPanel::UnregisterTabSpawner()
238 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
239 Вызывает LevelEditorModule.OnTabManagerChanged().Remove(OnTabManagerChangedDelegateHandle)
```

<a id="sym-126731"></a>

## FCompositeEditorModule::RegisterCustomizations

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 242 · function

```
void FCompositeEditorModule::RegisterCustomizations()
```

AST · строки 242–314

```
244 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
245 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerPlate::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerPlateCustomization::MakeInstance) )
250 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerShadowReflection::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerShadowReflectionCustomization::MakeInstance) )
255 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerSceneCapture::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerSceneCaptureCustomization::MakeInstance) )
260 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerSingleLightShadow::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerSingleLightShadowCustomization::MakeInstance) )
265 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerPlanarReflection::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerPlanarReflectionCustomization::MakeInstance) )
270 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerMainRender::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerSimplePassesCustomization::MakeInstance) )
275 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeLayerProcessing::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeLayerSimplePassesCustomization::MakeInstance) )
280 Вызывает PropertyModule.RegisterCustomClassLayout( ACompositeActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeActorCustomization::MakeInstance) )
285 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeViewProjectionComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeViewProjectionComponentCustomization::MakeInstance) )
290 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositeDepthMeshComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeDepthMeshComponentCustomization::MakeInstance) )
295 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositePassColorKeyer::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositePassColorKeyerCustomization::MakeInstance) )
300 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositePassMasking::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositePassMaskingCustomization::MakeInstance) )
305 Вызывает PropertyModule.RegisterCustomClassLayout( UCompositePassUltimatteMasking::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositePassMaskingCustomization::MakeInstance) )
310 Вызывает PropertyModule.RegisterCustomClassLayout( ACompositeSkySphereActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositeSkySphereActorCustomization::MakeInstance) )
```

<a id="sym-126732"></a>

## FCompositeEditorModule::UnregisterCustomizations

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 316 · function

```
void FCompositeEditorModule::UnregisterCustomizations()
```

AST · строки 316–338

```
318 Если (UObjectInitialized() && !IsEngineExitRequested())
320   Если (FPropertyEditorModule* PropertyModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
322     Вызывает PropertyModule->UnregisterCustomClassLayout(ACompositeActor::StaticClass()->GetFName())
323     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerPlate::StaticClass()->GetFName())
324     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerShadowReflection::StaticClass()->GetFName())
325     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerSceneCapture::StaticClass()->GetFName())
326     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerSingleLightShadow::StaticClass()->GetFName())
327     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerPlanarReflection::StaticClass()->GetFName())
328     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerMainRender::StaticClass()->GetFName())
329     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeLayerProcessing::StaticClass()->GetFName())
330     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeViewProjectionComponent::StaticClass()->GetFName())
331     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositeDepthMeshComponent::StaticClass()->GetFName())
332     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositePassColorKeyer::StaticClass()->GetFName())
333     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositePassMasking::StaticClass()->GetFName())
334     Вызывает PropertyModule->UnregisterCustomClassLayout(UCompositePassUltimatteMasking::StaticClass()->GetFName())
335     Вызывает PropertyModule->UnregisterCustomClassLayout(ACompositeSkySphereActor::StaticClass()->GetFName())
```

<a id="sym-126733"></a>

## FCompositeEditorModule::RegisterConcertApplyListener

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 340 · function

```
void FCompositeEditorModule::RegisterConcertApplyListener()
```

AST · строки 340–346

```
342 Если (IConcertSyncClientModule::IsAvailable())
344   Вызывает IConcertSyncClientModule::Get().GetTransactionBridge().OnApplyTransaction().AddRaw(this, &FCompositeEditorModule::OnConcertApplyTransaction)
```

<a id="sym-126734"></a>

## FCompositeEditorModule::UnregisterConcertApplyListener

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 348 · function

```
void FCompositeEditorModule::UnregisterConcertApplyListener()
```

AST · строки 348–355

```
350 Если (IConcertSyncClientModule::IsAvailable())
352   Вызывает IConcertSyncClientModule::Get().GetTransactionBridge().OnApplyTransaction().RemoveAll(this)
354 Вызывает ConcertApplyAutoKeySuppression.Reset()
```

<a id="sym-126735"></a>

## FCompositeEditorModule::OnConcertApplyTransaction

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorModule.cpp, строка 357 · function

```
void FCompositeEditorModule::OnConcertApplyTransaction(ETransactionNotification InNotification,const bool)
```

AST · строки 357–369

```
360 Если (InNotification == ETransactionNotification::Begin)
362   Вызывает ensureMsgf(!ConcertApplyAutoKeySuppression.IsValid(), TEXT("Concert apply Begin received while a suppression guard is already held; the prior End was missed."))
363   Записывает в ConcertApplyAutoKeySuppression значение MakeUnique<FScopedSequencerAutoKeySuppression>()
365 Иначе
365   Если (InNotification == ETransactionNotification::End)
367     Вызывает ConcertApplyAutoKeySuppression.Reset()
```

<a id="sym-126736"></a>

## FCompositeEditorStyle::Get

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.cpp, строка 9 · function

```
FCompositeEditorStyle & FCompositeEditorStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FCompositeEditorStyle Instance;
12 Возвращает Instance
```

<a id="sym-126737"></a>

## FCompositeEditorStyle::Register

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.cpp, строка 15 · function

```
void FCompositeEditorStyle::Register()
```

AST · строки 15–18

```
17 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-126738"></a>

## FCompositeEditorStyle::Unregister

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.cpp, строка 20 · function

```
void FCompositeEditorStyle::Unregister()
```

AST · строки 20–23

```
22 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-126739"></a>

## FCompositeEditorStyle::FCompositeEditorStyle

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.cpp, строка 25 · function

```
FCompositeEditorStyle::FCompositeEditorStyle()
```

AST · строки 25–74

```
26 Инициализирует — : FSlateStyleSet("CompositeEditorStyle")
28 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
29 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
30 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
32 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("Composite"))->GetContentDir();
33 Вызывает FSlateStyleSet::SetContentRoot(ContentDir)
34 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/"))
36 Вызывает Set("CompositeEditor.Composure", new CORE_IMAGE_BRUSH_SVG("Starship/Common/ComposureCompositing", Icon16x16))
38 Вызывает Set("ClassIcon.CompositeActor", new CORE_IMAGE_BRUSH_SVG("Starship/Common/ComposureCompositing", Icon16x16))
39 Вызывает Set("ClassIcon.CompositeSkySphereActor", new IMAGE_BRUSH_SVG("Editor/Icons/CompositeSkySphere_16", Icon16x16))
40 Вызывает Set("ClassIcon.CompositeMeshActor", new IMAGE_BRUSH_SVG("Editor/Icons/CompositeMesh_16", Icon16x16))
41 Вызывает Set("ClassIcon.CompositeDepthMeshActor", new IMAGE_BRUSH_SVG("Editor/Icons/CompositeDepthMesh_16", Icon16x16))
42 Вызывает Set("ClassIcon.CompositeLayerMainRender", new IMAGE_BRUSH_SVG("Editor/Icons/MainRender", Icon16x16))
43 Вызывает Set("ClassIcon.CompositeLayerShadowReflection", new IMAGE_BRUSH_SVG("Editor/Icons/ShadowReflectionCatcher_16", Icon16x16))
44 Вызывает Set("ClassIcon.CompositeLayerSingleLightShadow", new IMAGE_BRUSH_SVG("Editor/Icons/Shadow", Icon16x16))
45 Вызывает Set("ClassIcon.CompositeLayerSceneCapture", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/SceneCapture2D_16", Icon16x16))
46 Вызывает Set("ClassIcon.CompositeLayerPlate", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/MediaPlayer_16", Icon16x16))
47 Вызывает Set("ClassIcon.CompositeLayerPlanarReflection", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Reflections", Icon16x16))
48 Вызывает Set("ClassIcon.CompositePassColorGrading", new CORE_IMAGE_BRUSH_SVG("Starship/TimelineEditor/TrackTypeColor", Icon16x16))
49 Вызывает Set("ClassIcon.CompositePassColorKeyer", new IMAGE_BRUSH_SVG("Editor/Icons/Chromakey", Icon16x16))
50 Вызывает Set("ClassIcon.CompositePassFXAA", new CORE_IMAGE_BRUSH_SVG("Starship/Common/AntiAliasing", Icon16x16))
51 Вызывает Set("ClassIcon.CompositePassSMAA", new CORE_IMAGE_BRUSH_SVG("Starship/Common/AntiAliasing", Icon16x16))
52 Вызывает Set("ClassIcon.CompositePassOpenColorIO", new IMAGE_BRUSH_SVG("Editor/Icons/OCIO", Icon16x16))
53 Вызывает Set("ClassIcon.CompositePassMaterial", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/Material_16", Icon16x16))
54 Вызывает Set("ClassIcon.CompositePassBlur", new IMAGE_BRUSH_SVG("Editor/Icons/BlurPass_16", Icon16x16))
55 Вызывает Set("ClassIcon.CompositePassMasking", new IMAGE_BRUSH_SVG("Editor/Icons/MaskingPass_16", Icon16x16))
56 Вызывает Set("ClassIcon.CompositePassUltimatteMasking", new IMAGE_BRUSH_SVG("Editor/Icons/MaskingPass_16", Icon16x16))
57 Вызывает Set("ClassIcon.CompositePassLumaKeyer", new IMAGE_BRUSH_SVG("Editor/Icons/Chromakey", Icon16x16))
58 Вызывает Set("ClassIcon.CompositePassTransform2D", new CORE_IMAGE_BRUSH_SVG("Starship/EditorViewport/translate", Icon16x16))
59 Вызывает Set("ClassIcon.CompositePassTranslucency", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Transparency", Icon16x16))
61 Вызывает Set("CompositeEditor.Passes.Media", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/MediaPlayer_16", Icon16x16))
62 Вызывает Set("CompositeEditor.Passes.Scene", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Levels", Icon16x16))
63 Вызывает Set("CompositeEditor.Passes.Layer", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Layers", Icon16x16))
65 Вызывает Set("CompositeEditor.MediaProfile", new IMAGE_BRUSH_SVG("Editor/Icons/MediaProfile", Icon16x16))
66 Вызывает Set("CompositeEditor.CaptureCleanPlate", new IMAGE_BRUSH_SVG("Editor/Icons/TextureCreate_16", Icon16x16))
67 Вызывает Set("CompositeEditor.CancelCapture", new IMAGE_BRUSH_SVG("Editor/Icons/TextureCancel_16", Icon16x16))
68 Вызывает Set("CompositeEditor.CompositeMeshVisualization", new IMAGE_BRUSH_SVG("Editor/Icons/CompositeMeshVisualization_16", Icon16x16))
70 Вызывает Set("CompositeEditor.LitMaterial", new CORE_IMAGE_BRUSH_SVG("Starship/Common/LitCube", Icon16x16))
71 Вызывает Set("CompositeEditor.UnlitMaterial", new CORE_IMAGE_BRUSH_SVG("Starship/Common/UnlitCube", Icon16x16))
72 Вызывает Set("CompositeEditor.CustomMaterial", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/Material_16", Icon16x16))
73 Вызывает Set("CompositeEditor.SyncSelection", new CORE_IMAGE_BRUSH("Icons/GeneralTools/SelectAll_40x", Icon16x16))
```

<a id="sym-126740"></a>

## FCompositeEditorStyle::Get

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.h, строка 9 · prototype

```
FCompositeEditorStyle & FCompositeEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0127.md#sym-126736)

<a id="sym-126741"></a>

## FCompositeEditorStyle::Register

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.h, строка 11 · prototype

```
void FCompositeEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0127.md#sym-126737)

<a id="sym-126742"></a>

## FCompositeEditorStyle::Unregister

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.h, строка 12 · prototype

```
void FCompositeEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0127.md#sym-126738)

<a id="sym-126743"></a>

## FCompositeEditorStyle::FCompositeEditorStyle

Plugins/Compositing/Composite/Source/CompositeEditor/Private/CompositeEditorStyle.h, строка 15 · prototype

```
FCompositeEditorStyle::FCompositeEditorStyle()
```

[Разбор связанной реализации](symbols-0127.md#sym-126739)

<a id="sym-126744"></a>

## FCompositeActorCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FCompositeActorCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FCompositeActorCustomization>()
```

<a id="sym-126745"></a>

## FCompositeActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.cpp, строка 27 · function

```
void FCompositeActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 27–78

```
29 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
30 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
31 Вызывает CompositeActors.Reserve(Objects.Num())
32 Перебор — for (TWeakObjectPtr<UObject>& Obj : Objects)
34   Объявляет — TWeakObjectPtr<ACompositeActor> CompositeActor = Cast<ACompositeActor>(Obj.Get());
35   Если (CompositeActor.IsValid())
37     Вызывает CompositeActors.Add(CompositeActor)
41 Вызывает DetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(ACompositeActor, bIsActive))
43 Операция — DetailLayout.EditCategory("Composite") .AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &FCompositeActorCustomization::OpenComposurePanel) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FCompositeEditorStyle::Get().GetBrush("CompositeEditor.Composure")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) [ SNew(STextBlock) .Text(LOCTEXT("OpenComposureButtonLabel", "Open Composure")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
76 Объявляет — TSharedPtr<IPropertyHandle> CameraActorHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ACompositeActor, CameraActor));
77 Вызывает CompositeCustomizationHelpers::CustomizeCameraActorProperty(DetailLayout, CameraActorHandle)
```

<a id="sym-126746"></a>

## FCompositeActorCustomization::OpenComposurePanel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.cpp, строка 80 · function

```
FReply FCompositeActorCustomization::OpenComposurePanel()
```

AST · строки 80–96

```
82 Объявляет — const FName ComposurePanelTabName = "CompositeEditorTab";
83 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
84 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
86   Если (TSharedPtr<SDockTab> Tab = LevelEditorTabManager->TryInvokeTab(ComposurePanelTabName))
88     Если (TSharedPtr<SCompositeEditorPanel> CompositePanel = StaticCastSharedPtr<SCompositeEditorPanel>(Tab->GetContent().ToSharedPtr()))
90       Вызывает CompositePanel->SelectCompositeActors(CompositeActors)
95 Возвращает FReply::Handled()
```

<a id="sym-126747"></a>

## FCompositeActorCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCompositeActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126744)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126748"></a>

## FCompositeActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.h, строка 20 · prototype

```
void FCompositeActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126745)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-126749"></a>

## FCompositeActorCustomization::OpenComposurePanel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeActorCustomization.h, строка 25 · prototype

```
FReply FCompositeActorCustomization::OpenComposurePanel()
```

[Разбор связанной реализации](symbols-0127.md#sym-126746)

Комментарий исходника

```
Raised when the 'Open Composure' button is clicked, and opens the Composure panel
```

<a id="sym-126750"></a>

## CompositeCustomizationHelpers::ClearPendingSpawnableBinding

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 26 · function

```
void CompositeCustomizationHelpers::ClearPendingSpawnableBinding(TSharedPtr<IPropertyHandle> CameraActorHandle)
```

AST · строки 26–41

```
28 Объявляет — TArray<UObject*> OuterObjects;
29 Вызывает CameraActorHandle->GetOuterObjects(OuterObjects)
30 Перебор — for (UObject* Outer : OuterObjects)
32   Если (ACompositeActor* CompositeActor = Cast<ACompositeActor>(Outer))
34     Если (CompositeActor->HasSpawnableBinding())
36       Вызывает CompositeActor->Modify()
37       Вызывает CompositeActor->DetectAndStoreSpawnableBinding(nullptr)
```

<a id="sym-126751"></a>

## CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 43 · function

```
bool CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(const FAssetData & AssetData,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 43–91

```
45 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
46 Если (!Property)
48   Возвращает false
51 Объявляет — TArray<UObject*> OuterObjects;
52 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
54 Объявляет — TArray<const UClass*> AllowedClassFilters;
55 Объявляет — TArray<const UClass*> DisallowedClassFilters;
56 Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses(OuterObjects, *Property, AllowedClassFilters, DisallowedClassFilters, /*bExactClass=*/ false)
58 Если (AllowedClassFilters.IsEmpty() && DisallowedClassFilters.IsEmpty())
60   Возвращает false
63 Объявляет — UClass* AssetClass = AssetData.GetClass();
64 Если (!AssetClass)
66   Возвращает true
69 Перебор — for (const UClass* DisallowedClass : DisallowedClassFilters)
71   Если (DisallowedClass && AssetClass->IsChildOf(DisallowedClass))
73     Возвращает true
77 Если (AllowedClassFilters.IsEmpty())
79   Возвращает false
82 Перебор — for (const UClass* AllowedClass : AllowedClassFilters)
84   Если (AllowedClass && AssetClass->IsChildOf(AllowedClass))
86     Возвращает false
90 Возвращает true
```

<a id="sym-126752"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 93 · function

```
void CompositeCustomizationHelpers::CustomizeCameraActorProperty(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IPropertyHandle> CameraActorHandle)
```

AST · строки 93–236

```
95 Если (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle())
97   Завершает вызов без значения
100 Объявляет — auto GetCurrentActor = [CameraActorHandle]() -> AActor* { UObject* Object = nullptr; if (CameraActorHandle->GetValue(Object) == FPropertyAccess::Success) { return Cast<AActor>(Object); } return nullptr; };
110 Объявляет — auto CameraFilter = FOnShouldFilterActor::CreateLambda([](const AActor* InActor) { // In FSceneOutlinerFilter, returning true means the item passes the filter (is shown). return InActor && InActor->GetComponentByClass<UCameraComponent>(); });
116 Объявляет — TSharedPtr<SComboButton> PickerCombo;
118 Объявляет — IDetailPropertyRow* PropertyRow = DetailLayout.EditDefaultProperty(CameraActorHandle);
121 Вызывает PropertyRow->OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([CameraActorHandle](TSharedPtr<IPropertyHandle>) -> bool { if (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle()) { return false; } TArray<UObject*> OuterObjects; CameraActorHandle->GetOuterObjects(OuterObjects); for (UObject* Outer : OuterObjects) { if (ACompositeActor* CompositeActor = Cast<ACompositeActor>(Outer)) { if (!CompositeActor->GetCameraActor().IsNull() || CompositeActor->HasSpawnableBinding()) { return true; } } } return false; }), FResetToDefaultHandler::CreateLambda([CameraActorHandle](TSharedPtr<IPropertyHandle>) { if (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle()) { return; } FScopedTransaction Transaction(LOCTEXT("ResetCompositeCamera", "Reset Composite Camera")); { FScopedSequencerAutoKeySuppression SequencerSuppress; CameraActorHandle->SetValue(FAssetData()); } ClearPendingSpawnableBinding(CameraActorHandle); }) ))
159 Операция — PropertyRow->CustomWidget() .NameContent() [ CameraActorHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) [ SAssignNew(PickerCombo, SComboButton) .ContentPadding(FMargin(4.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([GetCurrentActor, CameraActorHandle]() { if (AActor* Actor = GetCurrentActor()) { return FText::FromString(Actor->GetActorLabel()); } // Show a hint when a spawnable binding exists but the actor isn't spawned yet. TArray<UObject*> OuterObjects; CameraActorHandle->GetOuterObjects(OuterObjects); for (UObject* Outer : OuterObjects) { if (ACompositeActor* CompositeActor = Cast<ACompositeActor>(Outer)) { if (CompositeActor->HasSpawnableBinding()) { return LOCTEXT("SpawnableRef", "[Pending Spawnable]"); } } } return LOCTEXT("None", "None"); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
197 Вызывает PickerCombo->SetOnGetMenuContent(FOnGetContent::CreateLambda( [CameraActorHandle, GetCurrentActor, CameraFilter, WeakPickerCombo = PickerCombo.ToWeakPtr()]() -> TSharedRef<SWidget> { return PropertyCustomizationHelpers::MakeActorPickerWithMenu( GetCurrentActor(), /*AllowClear=*/ true, /*AllowPickingLevelInstanceContent=*/ false, CameraFilter, FOnActorSelected::CreateLambda([CameraActorHandle](AActor* InActor) { if (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle()) { return; } // Wrap in an outer transaction so the whole pick is one undoable unit. FScopedTransaction Transaction(LOCTEXT("SetCompositeCamera", "Set Composite Camera")); { FScopedSequencerAutoKeySuppression SequencerSuppress; CameraActorHandle->SetValue(FAssetData(InActor)); } if (!InActor) { ClearPendingSpawnableBinding(CameraActorHandle); } }), FSimpleDelegate::CreateLambda([WeakPickerCombo]() { if (TSharedPtr<SComboButton> Combo = WeakPickerCombo.Pin()) { Combo->SetIsOpen(false); } }), FSimpleDelegate(), // OnUseSelected /*bDisplayUseSelected=*/ false, /*bShowTransient=*/ true ); } ))
```

<a id="sym-126753"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 101 · function

```
AActor * CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510102()
```

Лямбда AST · строки 101–108

```
100 Захват лямбды — [CameraActorHandle]
102 Объявляет — UObject* Object = nullptr;
103 Если (CameraActorHandle->GetValue(Object) == FPropertyAccess::Success)
105   Возвращает Cast<AActor>(Object)
107 Возвращает nullptr
```

<a id="sym-126754"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 111 · function

```
CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510202(const AActor* InActor)
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — []
113 Возвращает InActor && InActor->GetComponentByClass<UCameraComponent>()
```

<a id="sym-126755"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 123 · function

```
bool CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510302(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 123–142

```
122 Захват лямбды — [CameraActorHandle]
124 Если (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle())
126   Возвращает false
129 Объявляет — TArray<UObject*> OuterObjects;
130 Вызывает CameraActorHandle->GetOuterObjects(OuterObjects)
131 Перебор — for (UObject* Outer : OuterObjects)
133   Если (ACompositeActor* CompositeActor = Cast<ACompositeActor>(Outer))
135     Если (!CompositeActor->GetCameraActor().IsNull() || CompositeActor->HasSpawnableBinding())
137       Возвращает true
141 Возвращает false
```

<a id="sym-126756"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 144 · function

```
CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510402(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 144–156

```
143 Захват лямбды — [CameraActorHandle]
145 Если (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle())
147   Завершает вызов без значения
150 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetCompositeCamera", "Reset Composite Camera"));
152 Объявляет — FScopedSequencerAutoKeySuppression SequencerSuppress;
153 Вызывает CameraActorHandle->SetValue(FAssetData())
155 Вызывает ClearPendingSpawnableBinding(CameraActorHandle)
```

<a id="sym-126757"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 173 · function

```
CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510502()
```

Лямбда AST · строки 173–192

```
172 Захват лямбды — [GetCurrentActor, CameraActorHandle]
174 Если (AActor* Actor = GetCurrentActor())
176   Возвращает FText::FromString(Actor->GetActorLabel())
179 Объявляет — TArray<UObject*> OuterObjects;
180 Вызывает CameraActorHandle->GetOuterObjects(OuterObjects)
181 Перебор — for (UObject* Outer : OuterObjects)
183   Если (ACompositeActor* CompositeActor = Cast<ACompositeActor>(Outer))
185     Если (CompositeActor->HasSpawnableBinding())
187       Возвращает LOCTEXT("SpawnableRef", "[Pending Spawnable]")
191 Возвращает LOCTEXT("None", "None")
```

<a id="sym-126758"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 199 · function

```
TSharedRef<SWidget> CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602()
```

Лямбда AST · строки 199–234

```
198 Захват лямбды — [CameraActorHandle, GetCurrentActor, CameraFilter, WeakPickerCombo = PickerCombo.ToWeakPtr()]
200 Возвращает PropertyCustomizationHelpers::MakeActorPickerWithMenu( GetCurrentActor(), /*AllowClear=*/ true, /*AllowPickingLevelInstanceContent=*/ false, CameraFilter, FOnActorSelected::CreateLambda([CameraActorHandle](AActor* InActor) { if (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle()) { return; } // Wrap in an outer transaction so the whole pick is one undoable unit. FScopedTransaction Transaction(LOCTEXT("SetCompositeCamera", "Set Composite Camera")); { FScopedSequencerAutoKeySuppression SequencerSuppress; CameraActorHandle->SetValue(FAssetData(InActor)); } if (!InActor) { ClearPendingSpawnableBinding(CameraActorHandle); } }), FSimpleDelegate::CreateLambda([WeakPickerCombo]() { if (TSharedPtr<SComboButton> Combo = WeakPickerCombo.Pin()) { Combo->SetIsOpen(false); } }), FSimpleDelegate(), // OnUseSelected /*bDisplayUseSelected=*/ false, /*bShowTransient=*/ true )
```

<a id="sym-126759"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602::__anonbf7050510702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 206 · function

```
CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602::__anonbf7050510702(AActor* InActor)
```

Лямбда AST · строки 206–222

```
205 Захват лямбды — [CameraActorHandle]
207 Если (!CameraActorHandle.IsValid() || !CameraActorHandle->IsValidHandle())
209   Завершает вызов без значения
213 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCompositeCamera", "Set Composite Camera"));
215 Объявляет — FScopedSequencerAutoKeySuppression SequencerSuppress;
216 Вызывает CameraActorHandle->SetValue(FAssetData(InActor))
218 Если (!InActor)
220   Вызывает ClearPendingSpawnableBinding(CameraActorHandle)
```

<a id="sym-126760"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602::__anonbf7050510802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.cpp, строка 224 · function

```
CompositeCustomizationHelpers::CustomizeCameraActorProperty::__anonbf7050510602::__anonbf7050510802()
```

Лямбда AST · строки 224–229

```
223 Захват лямбды — [WeakPickerCombo]
225 Если (TSharedPtr<SComboButton> Combo = WeakPickerCombo.Pin())
227   Вызывает Combo->SetIsOpen(false)
```

<a id="sym-126761"></a>

## CompositeCustomizationHelpers::CustomizeCameraActorProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.h, строка 18 · prototype

```
void CompositeCustomizationHelpers::CustomizeCameraActorProperty(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IPropertyHandle> CameraActorHandle)
```

[Разбор связанной реализации](symbols-0127.md#sym-126752)

Комментарий исходника

```
Customize a CameraActor soft object property to show an actor picker filtered to actors with a UCameraComponent.
Shows transient actors (e.g. Sequencer spawnables) in the picker.
```

<a id="sym-126762"></a>

## CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeCustomizationHelpers.h, строка 27 · prototype

```
bool CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(const FAssetData & AssetData,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0127.md#sym-126751)

Комментарий исходника

```
Asset filter predicate that consults the property's AllowedClasses / DisallowedClasses metadata.
Returns true (filter the asset OUT) when the asset's class is not a child of any AllowedClasses entry,
or when it is a child of a DisallowedClasses entry. Returns false (keep the asset) when the metadata
is empty or absent. Use as the OnShouldFilterAsset predicate for asset pickers so the metadata on the
UPROPERTY remains the single source of truth.
```

<a id="sym-126763"></a>

## FCompositeDepthMeshComponentCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeDepthMeshComponentCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeDepthMeshComponentCustomization>()
```

<a id="sym-126764"></a>

## FCompositeDepthMeshComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.cpp, строка 21 · function

```
void FCompositeDepthMeshComponentCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 21–25

```
23 Записывает в CachedDetailBuilder значение DetailBuilder
24 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-126765"></a>

## FCompositeDepthMeshComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.cpp, строка 27 · function

```
void FCompositeDepthMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–52

```
30 Объявляет — IDetailCategoryBuilder& CompositeCategory = DetailBuilder.EditCategory("Composite", FText::GetEmpty(), ECategoryPriority::Important);
32 Объявляет — TSharedRef<IPropertyHandle> DepthTextureHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositeDepthMeshComponent, DepthTexture));
33 Вызывает DetailBuilder.HideProperty(DepthTextureHandle)
35 Объявляет — IDetailPropertyRow& DepthTextureRow = CompositeCategory.AddProperty(DepthTextureHandle);
36 Операция — DepthTextureRow.CustomWidget() .NameContent() [ DepthTextureHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(DepthTextureHandle) .ThumbnailPool(CachedDetailBuilder.IsValid() ? CachedDetailBuilder.Pin()->GetThumbnailPool() : nullptr) .AllowedClass(UTexture::StaticClass()) .OnShouldFilterAsset_Lambda([Handle = DepthTextureHandle](const FAssetData& AssetData) { return CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle); }) ]
```

<a id="sym-126766"></a>

## FCompositeDepthMeshComponentCustomization::CustomizeDetails::__anon002adc130102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.cpp, строка 48 · function

```
FCompositeDepthMeshComponentCustomization::CustomizeDetails::__anon002adc130102(const FAssetData& AssetData)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [Handle = DepthTextureHandle]
49 Возвращает CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle)
```

<a id="sym-126767"></a>

## FCompositeDepthMeshComponentCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FCompositeDepthMeshComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126763)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126768"></a>

## FCompositeDepthMeshComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.h, строка 17 · prototype

```
void FCompositeDepthMeshComponentCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126764)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-126769"></a>

## FCompositeDepthMeshComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeDepthMeshComponentCustomization.h, строка 18 · prototype

```
void FCompositeDepthMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126765)

<a id="sym-126770"></a>

## UE::Composite::Editor::Private::IsLayerPassesProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 21 · function

```
bool UE::Composite::Editor::Private::IsLayerPassesProperty(const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 21–26

```
23 Объявляет — static const FName LayerPassesName = GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, LayerPasses);
24 Объявляет — const FProperty* Property = InProperty->GetProperty();
25 Возвращает Property != nullptr && Property->GetFName() == LayerPassesName
```

<a id="sym-126771"></a>

## FCompositeLayerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 29 · function

```
void FCompositeLayerCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 29–36

```
31 Записывает в CachedDetailBuilder значение DetailBuilder
32 Если (DetailBuilder.IsValid())
34   Вызывает CustomizeLayerDetails(*DetailBuilder)
```

<a id="sym-126772"></a>

## FCompositeLayerCustomization::GetPassPanelWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 38 · function

```
TSharedPtr<SCompositePassTreePanel> FCompositeLayerCustomization::GetPassPanelWidget() const
```

Возвращает результат PassPanel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает PassPanel.Pin()
```

<a id="sym-126773"></a>

## FCompositeLayerCustomization::IsCustomizingObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 43 · function

```
bool FCompositeLayerCustomization::IsCustomizingObject(UObject * InObject) const
```

AST · строки 43–52

```
45 Если (TSharedPtr<IDetailLayoutBuilder> Builder = CachedDetailBuilder.Pin())
47   Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
48   Вызывает Builder->GetObjectsBeingCustomized(ObjectsBeingCustomized)
49   Возвращает ObjectsBeingCustomized.Contains(InObject)
51 Возвращает false
```

<a id="sym-126774"></a>

## FCompositeLayerCustomization::AddDefaultLayerProperties

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 54 · function

```
void FCompositeLayerCustomization::AddDefaultLayerProperties(IDetailCategoryBuilder & InCategory,TArrayView<const FName> InAdditionalHidden,const FOnRowAdded & InOnRowAdded)
```

AST · строки 54–84

```
59 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
60 Вызывает InCategory.GetDefaultProperties(DefaultProperties, /* bSimpleProperties */ true, /* bAdvancedProperties */ false)
62 Перебор — for (const TSharedRef<IPropertyHandle>& Property : DefaultProperties)
64   Если (UE::Composite::Editor::Private::IsLayerPassesProperty(Property))
66     Переходит к следующей итерации — continue;
68   Если (Property->IsCustomized())
70     Переходит к следующей итерации — continue;
72   Объявляет — const FProperty* RawProperty = Property->GetProperty();
73   Если (RawProperty == nullptr || InAdditionalHidden.Contains(RawProperty->GetFName()))
75     Переходит к следующей итерации — continue;
78   Объявляет — IDetailPropertyRow& Row = InCategory.AddProperty(Property);
79   Если (InOnRowAdded)
81     Вызывает InOnRowAdded(Property, Row)
```

<a id="sym-126775"></a>

## FCompositeLayerCustomization::AddPassesGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 86 · function

```
void FCompositeLayerCustomization::AddPassesGroup(IDetailLayoutBuilder & InDetailLayout,IDetailCategoryBuilder & InCategory,UCompositeLayerBase * InLayer)
```

AST · строки 86–125

```
91 Вызывает HideLayerPasses(InDetailLayout)
93 Если (InLayer != nullptr)
95   Объявляет — IDetailGroup& PassesGroup = InCategory.AddGroup("Passes", LOCTEXT("PassesGroupName", "Passes"), false, true);
97   Объявляет — TSharedRef<SCompositePassTreePanel> Panel = SNew(SCompositePassTreePanel, MakeShared<FCompositeLayerPassListOwner>(InLayer)) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh));
101   Записывает в PassPanel значение Panel
103   Операция — PassesGroup.AddWidgetRow() .WholeRowContent() [ Panel ]
109 Иначе
111   Операция — InCategory.AddCustomRow(LOCTEXT("PassesGroupName", "Passes")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("PassesGroupName", "Passes")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-126776"></a>

## FCompositeLayerCustomization::HideLayerPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 127 · function

```
void FCompositeLayerCustomization::HideLayerPasses(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 127–134

```
131 Вызывает InDetailLayout.HideProperty( GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, LayerPasses), UCompositeLayerBase::StaticClass())
```

<a id="sym-126777"></a>

## FCompositeLayerCustomization::RequestLayoutRefresh

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.cpp, строка 136 · function

```
void FCompositeLayerCustomization::RequestLayoutRefresh()
```

AST · строки 136–144

```
140 Если (TSharedPtr<IDetailLayoutBuilder> Builder = CachedDetailBuilder.Pin())
142   Вызывает Builder->GetPropertyUtilities()->RequestRefresh()
```

<a id="sym-126778"></a>

## FCompositeLayerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 41 · prototype

```
void FCompositeLayerCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126771)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-126779"></a>

## FCompositeLayerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 42 · function

```
void FCompositeLayerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-126780"></a>

## FCompositeLayerCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 46 · prototype

```
void FCompositeLayerCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-126781"></a>

## FCompositeLayerCustomization::GetPassPanelWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 49 · prototype

```
TSharedPtr<SCompositePassTreePanel> FCompositeLayerCustomization::GetPassPanelWidget() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126772)

Комментарий исходника

```
Pass panel widget hosted by this customization, if alive.
```

<a id="sym-126782"></a>

## FCompositeLayerCustomization::IsCustomizingObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 52 · prototype

```
bool FCompositeLayerCustomization::IsCustomizingObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126773)

Комментарий исходника

```
True if this customization is currently customizing the given object.
```

<a id="sym-126783"></a>

## FCompositeLayerCustomization::RequestLayoutRefresh

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 56 · prototype

```
void FCompositeLayerCustomization::RequestLayoutRefresh()
```

[Разбор связанной реализации](symbols-0127.md#sym-126777)

Комментарий исходника

```
Forces the cached layout to regenerate. Public so derived classes can bind it as a
 SLATE_EVENT callback via FSimpleDelegate::CreateSP.
```

<a id="sym-126784"></a>

## FCompositeLayerCustomization::AddDefaultLayerProperties

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 68 · prototype

```
void FCompositeLayerCustomization::AddDefaultLayerProperties(IDetailCategoryBuilder & InCategory,TArrayView<const FName> InAdditionalHidden={},const FOnRowAdded & InOnRowAdded=nullptr)
```

[Разбор связанной реализации](symbols-0127.md#sym-126774)

Комментарий исходника

```
Adds the default simple-tier properties of InCategory in declaration order, skipping the
inherited UCompositeLayerBase::LayerPasses (handled by AddPassesGroup) and any names in
InAdditionalHidden. Already-customized properties are skipped to avoid double-adding rows.

If supplied, InOnRowAdded runs for each added row, allowing per-property overrides.
```

<a id="sym-126785"></a>

## FCompositeLayerCustomization::AddPassesGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 80 · prototype

```
void FCompositeLayerCustomization::AddPassesGroup(IDetailLayoutBuilder & InDetailLayout,IDetailCategoryBuilder & InCategory,UCompositeLayerBase * InLayer)
```

[Разбор связанной реализации](symbols-0127.md#sym-126775)

Комментарий исходника

```
Hides the inherited LayerPasses property and adds a "Passes" group to InCategory hosting an
SCompositePassTreePanel over the layer's LayerPasses array.

Pass nullptr for InLayer when multiple objects are selected; the helper inserts a "Multiple
Values" row instead. Stores the created panel as PassPanel.
```

<a id="sym-126786"></a>

## FCompositeLayerCustomization::HideLayerPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerCustomization.h, строка 89 · prototype

```
void FCompositeLayerCustomization::HideLayerPasses(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126776)

Комментарий исходника

```
Hides the inherited UCompositeLayerBase::LayerPasses property. Use when the layer drives
its own pass tree and AddPassesGroup is not appropriate.
```

<a id="sym-126787"></a>

## FCompositeLayerPlanarReflectionCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlanarReflectionCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerPlanarReflectionCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeLayerPlanarReflectionCustomization>()
```

<a id="sym-126788"></a>

## FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlanarReflectionCustomization.cpp, строка 21 · function

```
void FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 21–80

```
23 Вызывает InDetailLayout.RegisterInstancedCustomPropertyTypeLayout(NAME_IntPoint, FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FResolutionTypeCustomization>(); }), MakeShared<FResolutionPropertyIdentifier>())
29 Объявляет — static const FName HiddenProperties[] = { GET_MEMBER_NAME_CHECKED(UCompositeLayerPlanarReflection, Actors) };
34 Перебор — for (const FName& PropertyName : HiddenProperties)
36   Вызывает InDetailLayout.HideProperty(PropertyName)
39 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlanarReflection>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerPlanarReflection>();
41 Объявляет — IDetailCategoryBuilder& LayerCategory = InDetailLayout.EditCategory("Composite", UCompositeLayerPlanarReflection::StaticClass()->GetDisplayNameText());
43 Вызывает AddDefaultLayerProperties(LayerCategory, HiddenProperties)
45 Если (Objects.Num() == 1 && Objects[0].IsValid())
47   Объявляет — UCompositeLayerPlanarReflection* PlanarReflection = Cast<UCompositeLayerPlanarReflection>(Objects[0].Get());
49   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, PlanarReflection)
51   Объявляет — IDetailGroup& ActorListGroup = LayerCategory.AddGroup("ActorContent", LOCTEXT("ActorListGroupName", "Planar Reflection Content"), false, true);
52   Объявляет — FCompositeActorPickerListRef ActorListRef(PlanarReflection, GET_MEMBER_NAME_CHECKED(UCompositeLayerPlanarReflection, Actors), &PlanarReflection->Actors, &PlanarReflection->SpawnableBindings);
54   Операция — ActorListGroup.AddWidgetRow() .WholeRowContent() [ SNew(SCompositeActorPickerTable, ActorListRef) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) ]
61 Иначе
63   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, /* InLayer */ nullptr)
66   Операция — LayerCategory.AddCustomRow(LOCTEXT("ActorListGroupName", "Planar Reflection Content")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorListGroupName", "Planar Reflection Content")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-126789"></a>

## FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails::__anon263d06240102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlanarReflectionCustomization.cpp, строка 24 · function

```
FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails::__anon263d06240102
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает MakeShared<FResolutionTypeCustomization>()
```

<a id="sym-126790"></a>

## FCompositeLayerPlanarReflectionCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlanarReflectionCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerPlanarReflectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126787)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126791"></a>

## FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlanarReflectionCustomization.h, строка 19 · prototype

```
void FCompositeLayerPlanarReflectionCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126788)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126792"></a>

## FCompositeLayerPlateCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 51 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerPlateCustomization::MakeInstance()
```

AST · строки 51–54

```
53 Возвращает MakeShared<FCompositeLayerPlateCustomization>()
```

<a id="sym-126793"></a>

## FCompositeLayerPlateCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 56 · function

```
void FCompositeLayerPlateCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 56–172

```
58 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
60 Объявляет — static const FName HiddenProperties[] = { GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, CompositeMeshes), GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, MediaPasses) };
66 Перебор — for (const FName& PropertyName : HiddenProperties)
68   Вызывает InDetailLayout.HideProperty(PropertyName)
71 Вызывает HideLayerPasses(InDetailLayout)
73 Объявляет — IDetailCategoryBuilder& PlateCategory = InDetailLayout.EditCategory("Composite", UCompositeLayerPlate::StaticClass()->GetDisplayNameText());
75 Объявляет — static const FName TextureName = GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, Texture);
76 Объявляет — auto CustomizeRow = [this](const TSharedRef<IPropertyHandle>& InProperty, IDetailPropertyRow& InRow) { if (InProperty->GetProperty()->GetFName() == TextureName) { CustomizeTexturePropertyRow(InProperty, InRow); } };
83 Вызывает AddDefaultLayerProperties(PlateCategory, HiddenProperties, CustomizeRow)
85 Если (Objects.Num() == 1 && Objects[0].IsValid())
87   Объявляет — UCompositeLayerPlate* Plate = Cast<UCompositeLayerPlate>(Objects[0].Get());
89   Объявляет — IDetailGroup& ActorListGroup = PlateCategory.AddGroup("CompositeMeshContent", LOCTEXT("CompositeMeshGroupName", "Composite Mesh Content"), false, true);
90   Объявляет — FCompositeActorPickerListRef ActorListRef(Plate, GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, CompositeMeshes), &Plate->CompositeMeshes, &Plate->SpawnableBindings);
91   Вызывает ActorListRef.OnActorsAdded.BindSP(this, &FCompositeLayerPlateCustomization::OnCompositeMeshActorsAdded)
93   Объявляет — TArray<FName> HiddenColumns;
94   Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
96     Записывает в HiddenColumns значение Settings->CompositeMeshTableHiddenColumns
99   Вызывает ActorListGroup.SetToolTip(ActorListRef.GetToolTipText())
100   Операция — ActorListGroup.AddWidgetRow() .WholeRowContent() [ SAssignNew(CompositeMeshPicker, SCompositeActorPickerTable, ActorListRef) .SceneOutlinerFilters_Lambda([]() { constexpr bool bExcludeCompositeMeshActors = false; return SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bExcludeCompositeMeshActors); }) .HiddenColumnsList(HiddenColumns) .OnHiddenColumnsListChanged(this, &FCompositeLayerPlateCustomization::OnHiddenColumnsListChanged) .OnGenerateHeaderColumns_Lambda([](TSharedRef<SHeaderRow> InHeaderRow) { TArray<FName> HiddenColumns; if (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>()) { HiddenColumns = Settings->CompositeMeshTableHiddenColumns; } // .HiddenColumnsList workaround: // simulate what SHeaderRow::AddColumn( const FColumn::FArguments& NewColumnArgs ) does but allowing us to modify the bIsVisible property // Memory handling (delete) is done by TIndirectArray<FColumn> Columns; defined in SHeaderRow { SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(SHeaderRow::Column(CompositeLayerPlateCustomization::CompositeMeshListColumn_Material) .DefaultLabel(LOCTEXT("MaterialColumnLabel", "Material")) .FillWidth(0.4)); NewColumn->bIsVisible = !HiddenColumns.Contains(CompositeLayerPlateCustomization::CompositeMeshListColumn_Material); InHeaderRow->AddColumn(*NewColumn); } { SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(SHeaderRow::Column(CompositeLayerPlateCustomization::CompositeMeshListColumn_Components) .DefaultLabel(LOCTEXT("ComponentsColumnLabel", "Components")) .FillWidth(0.4)); NewColumn->bIsVisible = !HiddenColumns.Contains(CompositeLayerPlateCustomization::CompositeMeshListColumn_Components); InHeaderRow->AddColumn(*NewColumn); } }) .OnGenerateColumnWidget(this, &FCompositeLayerPlateCustomization::GetCompositeMeshColumnWidget) .OnExtendAddMenu(this, &FCompositeLayerPlateCustomization::OnExtendCompositeMeshAddMenu) .OnExtendContextMenu(this, &FCompositeLayerPlateCustomization::OnExtendCompositeMeshContextMenu) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) .ShowApplyMaterialSection(true) .OnApplyMaterialToActor(this, &FCompositeLayerPlateCustomization::ApplyMaterialToActor) ]
146   Объявляет — IDetailGroup& PassesGroup = PlateCategory.AddGroup("Passes", LOCTEXT("PassesGroupName", "Passes"), false, true);
148   Операция — PassesGroup.AddWidgetRow() .WholeRowContent() [ SAssignNew(PassPanel, SCompositePassTreePanel, MakeShared<FCompositePlatePassListOwner>(Plate)) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) ]
155 Иначе
158   Операция — PlateCategory.AddCustomRow(LOCTEXT("PassesGroupName", "Passes")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("PassesGroupName", "Passes")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-126794"></a>

## FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 77 · function

```
FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10102(const TSharedRef<IPropertyHandle>& InProperty, IDetailPropertyRow& InRow)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [this]
78 Если (InProperty->GetProperty()->GetFName() == TextureName)
80   Вызывает CustomizeTexturePropertyRow(InProperty, InRow)
```

<a id="sym-126795"></a>

## FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 105 · function

```
FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10202()
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — []
106 Объявляет — constexpr bool bExcludeCompositeMeshActors = false;
107 Возвращает SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bExcludeCompositeMeshActors)
```

<a id="sym-126796"></a>

## FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 112 · function

```
FCompositeLayerPlateCustomization::CustomizeLayerDetails::__anon49fa8ff10302(TSharedRef<SHeaderRow> InHeaderRow)
```

Лямбда AST · строки 112–137

```
111 Захват лямбды — []
113 Объявляет — TArray<FName> HiddenColumns;
114 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
116   Записывает в HiddenColumns значение Settings->CompositeMeshTableHiddenColumns
123 Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(SHeaderRow::Column(CompositeLayerPlateCustomization::CompositeMeshListColumn_Material) .DefaultLabel(LOCTEXT("MaterialColumnLabel", "Material")) .FillWidth(0.4));
126 Записывает в NewColumn->bIsVisible значение !HiddenColumns.Contains(CompositeLayerPlateCustomization::CompositeMeshListColumn_Material)
127 Вызывает InHeaderRow->AddColumn(*NewColumn)
131 Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(SHeaderRow::Column(CompositeLayerPlateCustomization::CompositeMeshListColumn_Components) .DefaultLabel(LOCTEXT("ComponentsColumnLabel", "Components")) .FillWidth(0.4));
134 Записывает в NewColumn->bIsVisible значение !HiddenColumns.Contains(CompositeLayerPlateCustomization::CompositeMeshListColumn_Components)
135 Вызывает InHeaderRow->AddColumn(*NewColumn)
```

<a id="sym-126797"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshPickerWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 174 · function

```
TSharedPtr<SCompositeActorPickerTable> FCompositeLayerPlateCustomization::GetCompositeMeshPickerWidget() const
```

Возвращает результат CompositeMeshPicker.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает CompositeMeshPicker.Pin()
```

<a id="sym-126798"></a>

## FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 179 · function

```
void FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow(const TSharedPtr<IPropertyHandle> & InPropertyHandle,IDetailPropertyRow & InPropertyRow)
```

AST · строки 179–216

```
181 Записывает в TexturePropertyHandle значение InPropertyHandle
183 Операция — InPropertyRow.CustomWidget() .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(InPropertyHandle) .ThumbnailPool(CachedDetailBuilder.IsValid() ? CachedDetailBuilder.Pin()->GetThumbnailPool() : nullptr) .AllowedClass(UTexture::StaticClass()) .OnShouldFilterAsset_Lambda([Handle = InPropertyHandle.ToSharedRef()](const FAssetData& AssetData) { return CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle); }) .AdditionalContentBeforeMediaButton(true) .AdditionalContent() [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("PlaceSkySphereButtonToolTip", "Place a Composite Sky Sphere Actor using the plate's current texture")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FCompositeLayerPlateCustomization::GetSkySphereActorMenu) .IsEnabled(this, &FCompositeLayerPlateCustomization::CanPlaceCompositeSkySphereActor) .ButtonContent() [ SNew(SImage) .Image(FCompositeEditorStyle::Get().GetBrush("ClassIcon.CompositeSkySphereActor")) ] ] ]
```

<a id="sym-126799"></a>

## FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow::__anon49fa8ff10402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 195 · function

```
FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow::__anon49fa8ff10402(const FAssetData& AssetData)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [Handle = InPropertyHandle.ToSharedRef()]
196 Возвращает CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle)
```

<a id="sym-126800"></a>

## FCompositeLayerPlateCustomization::OnHiddenColumnsListChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 218 · function

```
void FCompositeLayerPlateCustomization::OnHiddenColumnsListChanged()
```

AST · строки 218–231

```
220 Объявляет — TSharedPtr<SCompositeActorPickerTable> PinnedCompositeMeshPicker = CompositeMeshPicker.Pin();
221 Если (!PinnedCompositeMeshPicker.IsValid())
223   Завершает вызов без значения
226 Если (UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>())
228   Записывает в Settings->CompositeMeshTableHiddenColumns значение PinnedCompositeMeshPicker->GetHiddenColumnsList()
229   Вызывает Settings->SaveConfig()
```

<a id="sym-126801"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshColumnWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 233 · function

```
TSharedRef<SWidget> FCompositeLayerPlateCustomization::GetCompositeMeshColumnWidget(const TSoftObjectPtr<AActor> & InActor,const FName & InColumnName)
```

AST · строки 233–246

```
235 Если (InColumnName == CompositeLayerPlateCustomization::CompositeMeshListColumn_Material)
237   Возвращает SNew(STextBlock).Text(this, &FCompositeLayerPlateCustomization::GetCompositeMeshMaterialLabel, InActor)
240 Если (InColumnName == CompositeLayerPlateCustomization::CompositeMeshListColumn_Components)
242   Возвращает SNew(STextBlock).Text(this, &FCompositeLayerPlateCustomization::GetCompositeMeshComponentsLabel, InActor)
245 Возвращает SNullWidget::NullWidget
```

<a id="sym-126802"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshMaterialLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 248 · function

```
FText FCompositeLayerPlateCustomization::GetCompositeMeshMaterialLabel(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 248–301

```
250 Если (!InActor.IsValid())
252   Возвращает FText::GetEmpty()
255 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
256 Если (!DetailBuilder.IsValid())
258   Возвращает FText::GetEmpty()
261 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
262 Если (Plates.Num() != 1 || !Plates[0].IsValid())
264   Возвращает FText::GetEmpty()
267 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
268 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetPrimitivesForActor(InActor);
270 Объявляет — TSet<FString> MaterialNames;
271 Перебор — for (const UPrimitiveComponent* Primitive : CompositeMeshPrimitives)
273   Если (UMaterialInterface* Material = Primitive->GetMaterial(0))
275     Вызывает MaterialNames.Add(Material->GetName())
279 Если (MaterialNames.Num() > 1)
281   Возвращает FText::Format(LOCTEXT("MultipleMaterialsLabelFormat", "{0} Materials"), MaterialNames.Num())
283 Если (MaterialNames.Num() == 1)
285   Объявляет — const FString MaterialName = MaterialNames.Array()[0];
288   Если (MaterialName.Contains("CompositeMesh_Lit_Masked"))
290     Возвращает LOCTEXT("LitMaskedMaterialFriendlyName", "Lit Masked")
292   Если (MaterialName.Contains("CompositeMesh_Unlit_AlphaComposite"))
294     Возвращает LOCTEXT("UnlitAlphaMaterialFriendlyName", "Unlit Alpha")
297   Возвращает FText::FromString(MaterialName)
300 Возвращает LOCTEXT("NoMaterialsLabel", "No Materials")
```

<a id="sym-126803"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshComponentsLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 303 · function

```
FText FCompositeLayerPlateCustomization::GetCompositeMeshComponentsLabel(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 303–335

```
305 Если (!InActor.IsValid())
307   Возвращает FText::GetEmpty()
310 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
311 Если (!DetailBuilder.IsValid())
313   Возвращает FText::GetEmpty()
316 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
317 Если (Plates.Num() != 1 || !Plates[0].IsValid())
319   Возвращает FText::GetEmpty()
322 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
323 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
325 Если (CompositeMeshPrimitives.Num() > 1)
327   Возвращает FText::Format(LOCTEXT("MultipleComponentsLabelFormat", "{0} Components"), CompositeMeshPrimitives.Num())
329 Если (CompositeMeshPrimitives.Num() == 1)
331   Возвращает FText::FromString(CompositeMeshPrimitives[0]->GetName())
334 Возвращает FText::GetEmpty()
```

<a id="sym-126804"></a>

## FCompositeLayerPlateCustomization::OnExtendCompositeMeshAddMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 337 · function

```
void FCompositeLayerPlateCustomization::OnExtendCompositeMeshAddMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 337–392

```
339 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlaceCompositeMeshActorEntryLabel", "Place Composite Mesh Actor"), LOCTEXT("PlaceCompositeMeshActorEntryToolTip", "Place a composite mesh actor at the appropriate position in the level"), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.Composure"), FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CreateCompositeMeshActor), FCanExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor)) )
348 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlaceCompositeDepthMeshActorEntryLabel", "Place Composite Depth Mesh Actor"), LOCTEXT("PlaceCompositeDepthMeshActorEntryToolTip", "Place a composite depth mesh actor at the appropriate position in the level"), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.Composure"), FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CreateCompositeDepthMeshActor), FCanExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor)) )
357 Вызывает MenuBuilder.EndSection()
358 Вызывает MenuBuilder.BeginSection("ApplyMaterial", LOCTEXT("ApplyMaterialAddMenuSectionLabel", "Apply Material"))
360 Объявляет — FMenuEntryParams AutoApplyMaterialEntry;
361 Записывает в AutoApplyMaterialEntry.LabelOverride значение LOCTEXT("AutoApplyMaterialLabel", "Automatically Apply Material")
362 Записывает в AutoApplyMaterialEntry.ToolTipOverride значение LOCTEXT("AutoApplyMaterialToolTip", "Automatically applies the configured material to any actors added to this list")
363 Записывает в AutoApplyMaterialEntry.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
364 Записывает в AutoApplyMaterialEntry.bShouldCloseWindowAfterMenuSelection значение false
365 Записывает в AutoApplyMaterialEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::SetAutoApplyMaterial, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked, true))
369 Вызывает MenuBuilder.AddMenuEntry(AutoApplyMaterialEntry)
371 Объявляет — FMenuEntryParams NoModifyMaterialEntry;
372 Записывает в NoModifyMaterialEntry.LabelOverride значение LOCTEXT("NoModifyMaterialLabel", "Do Not Modify Actor's Material")
373 Записывает в NoModifyMaterialEntry.ToolTipOverride значение LOCTEXT("NoModifyMaterialToolTip", "The actor's materials are not modified when the actor is added to this list")
374 Записывает в NoModifyMaterialEntry.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
375 Записывает в NoModifyMaterialEntry.bShouldCloseWindowAfterMenuSelection значение false
376 Записывает в NoModifyMaterialEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::SetAutoApplyMaterial, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked, false))
380 Вызывает MenuBuilder.AddMenuEntry(NoModifyMaterialEntry)
382 Вызывает MenuBuilder.AddSeparator()
384 Вызывает MenuBuilder.AddSubMenu( TAttribute<FText>::CreateSP(this, &FCompositeLayerPlateCustomization::GetMaterialSubMenuLabel), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &FCompositeLayerPlateCustomization::CreateMaterialSubMenu), false, FSlateIcon(), false )
```

<a id="sym-126805"></a>

## FCompositeLayerPlateCustomization::SetAutoApplyMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 394 · function

```
void FCompositeLayerPlateCustomization::SetAutoApplyMaterial(bool bInAutoApplyMaterial)
```

AST · строки 394–401

```
396 Если (UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>())
398   Записывает в Settings->bAutoApplyCompositeMeshMaterial значение bInAutoApplyMaterial
399   Вызывает Settings->SaveConfig()
```

<a id="sym-126806"></a>

## FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 403 · function

```
bool FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked(bool bInAutoApplyMaterial) const
```

AST · строки 403–411

```
405 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
407   Возвращает Settings->bAutoApplyCompositeMeshMaterial == bInAutoApplyMaterial
410 Возвращает false
```

<a id="sym-126807"></a>

## FCompositeLayerPlateCustomization::GetMaterialSubMenuLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 413 · function

```
FText FCompositeLayerPlateCustomization::GetMaterialSubMenuLabel() const
```

AST · строки 413–439

```
415 Объявляет — FText MaterialName = FText::GetEmpty();
417 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
419   Выбор ветви — switch (Settings->CompositeMeshMaterialType)
421     Ветка ECompositeMeshAppliedMaterialType::LitMaskedMaterial
422       Записывает в MaterialName значение LOCTEXT("LitMaskedMaterialName", "Lit Masked")
423       Выходит из ближайшего цикла или switch — break;
425     Ветка ECompositeMeshAppliedMaterialType::UnlitAlphaMaterial
426       Записывает в MaterialName значение LOCTEXT("UnlitAlphaMaterialName", "Unlit Alpha")
427       Выходит из ближайшего цикла или switch — break;
429     Ветка ECompositeMeshAppliedMaterialType::CustomMaterial
430       Если (CustomMaterialAsset.IsValid())
432         Записывает в MaterialName значение FText::FromName(CustomMaterialAsset.AssetName)
434       Выходит из ближайшего цикла или switch — break;
438 Возвращает FText::Format(LOCTEXT("AutoApplyMaterialSubMenuLabelFormat", "Material ({0})"), MaterialName)
```

<a id="sym-126808"></a>

## FCompositeLayerPlateCustomization::CreateMaterialSubMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 441 · function

```
void FCompositeLayerPlateCustomization::CreateMaterialSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 441–518

```
443 Вызывает InMenuBuilder.BeginSection("Material", LOCTEXT("MaterialSectionLabel", "Material"))
445 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ApplyLitMaskedMaterial", "Apply Lit Masked Material"), LOCTEXT("ApplyLitMaskedMaterialToolTip", "Apply the plugin default lit masked material to selected actors: best for catching shadows and reflections."), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.LitMaterial"), FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType, ECompositeMeshAppliedMaterialType::LitMaskedMaterial), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked, ECompositeMeshAppliedMaterialType::LitMaskedMaterial) ), NAME_None, EUserInterfaceActionType::RadioButton )
458 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ApplyUnlitAlphaMaterial", "Apply Unlit Alpha Material"), LOCTEXT("ApplyUnlitAlphaMaterialToolTip", "Apply the plugin default unlit alpha material to selected actors: best for keying media."), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.UnlitMaterial"), FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType, ECompositeMeshAppliedMaterialType::UnlitAlphaMaterial), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked, ECompositeMeshAppliedMaterialType::UnlitAlphaMaterial) ), NAME_None, EUserInterfaceActionType::RadioButton )
471 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ApplyCustomMaterial", "Apply Custom Material"), LOCTEXT("ApplyCustomMaterialToolTip", "Apply a selected custom material"), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.CustomMaterial"), FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType, ECompositeMeshAppliedMaterialType::CustomMaterial), FCanExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CanApplyCustomMaterial), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked, ECompositeMeshAppliedMaterialType::CustomMaterial) ), NAME_None, EUserInterfaceActionType::RadioButton )
484 Вызывает InMenuBuilder.AddSeparator()
485 Вызывает InMenuBuilder.AddMenuEntry( TAttribute<FText>::CreateSP(this, &FCompositeLayerPlateCustomization::GetCustomMaterialEntryLabel), FText::GetEmpty(), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.CustomMaterial"), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([] { return false; })))
491 Вызывает InMenuBuilder.EndSection()
493 Вызывает InMenuBuilder.BeginSection("MaterialBrowser", LOCTEXT("MaterialBrowserSectionLabel", "Browse"))
495 Объявляет — FAssetPickerConfig AssetPickerConfig;
496 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMaterial::StaticClass()->GetClassPathName())
497 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMaterialInstance::StaticClass()->GetClassPathName())
498 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
499 Записывает в AssetPickerConfig.bAllowNullSelection значение false
500 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FCompositeLayerPlateCustomization::OnCustomMaterialSelected)
501 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
502 Записывает в AssetPickerConfig.InitialAssetSelection значение CustomMaterialAsset
504 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
506 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(600.0f) .WidthOverride(256.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true )
517 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-126809"></a>

## FCompositeLayerPlateCustomization::CreateMaterialSubMenu::__anon49fa8ff10502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 489 · function

```
FCompositeLayerPlateCustomization::CreateMaterialSubMenu::__anon49fa8ff10502
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — []
489 Возвращает false
```

<a id="sym-126810"></a>

## FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 520 · function

```
void FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType(ECompositeMeshAppliedMaterialType InMaterialType)
```

AST · строки 520–527

```
522 Если (UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>())
524   Записывает в Settings->CompositeMeshMaterialType значение InMaterialType
525   Вызывает Settings->SaveConfig()
```

<a id="sym-126811"></a>

## FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 529 · function

```
bool FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked(ECompositeMeshAppliedMaterialType InMaterialType) const
```

AST · строки 529–537

```
531 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
533   Возвращает Settings->CompositeMeshMaterialType == InMaterialType
536 Возвращает false
```

<a id="sym-126812"></a>

## FCompositeLayerPlateCustomization::GetCustomMaterialEntryLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 539 · function

```
FText FCompositeLayerPlateCustomization::GetCustomMaterialEntryLabel() const
```

AST · строки 539–547

```
541 Если (CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass()))
543   Возвращает FText::FromName(CustomMaterialAsset.AssetName)
546 Возвращает LOCTEXT("SelectCustomMaterial", "Select a Custom Material")
```

<a id="sym-126813"></a>

## FCompositeLayerPlateCustomization::CanApplyCustomMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 549 · function

```
bool FCompositeLayerPlateCustomization::CanApplyCustomMaterial() const
```

AST · строки 549–552

```
551 Возвращает CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass())
```

<a id="sym-126814"></a>

## FCompositeLayerPlateCustomization::OnCustomMaterialSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 554 · function

```
void FCompositeLayerPlateCustomization::OnCustomMaterialSelected(const FAssetData & AssetData)
```

AST · строки 554–558

```
556 Записывает в CustomMaterialAsset значение AssetData
557 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-126815"></a>

## FCompositeLayerPlateCustomization::OnExtendCompositeMeshContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 560 · function

```
void FCompositeLayerPlateCustomization::OnExtendCompositeMeshContextMenu(FMenuBuilder & MenuBuilder,TArray<TSoftObjectPtr<AActor>> & SelectedActors)
```

AST · строки 560–612

```
562 Если (SelectedActors.Num() != 1)
564   Завершает вызов без значения
567 Объявляет — TSoftObjectPtr<AActor> Actor = SelectedActors[0];
568 Если (!Actor.IsValid())
570   Завершает вызов без значения
573 Вызывает MenuBuilder.BeginSection("ComponentSection", LOCTEXT("ComponentSectionLabel", "Component"))
575 Объявляет — FMenuEntryParams SelectedActorEntry;
576 Записывает в SelectedActorEntry.LabelOverride значение LOCTEXT("SelectedActorEntryLabel", "Selected Actor")
577 Записывает в SelectedActorEntry.ToolTipOverride значение LOCTEXT("SelectedActorEntryToolTip", "Select all components of this actor")
578 Записывает в SelectedActorEntry.IconOverride значение FSlateIconFinder::FindIconForClass(Actor->GetClass())
579 Записывает в SelectedActorEntry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
580 Записывает в SelectedActorEntry.bShouldCloseWindowAfterMenuSelection значение false
581 Записывает в SelectedActorEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::OnCompositeMeshActorToggled, Actor), FCanExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::CanToggleCompositeMeshActor, Actor), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsCompositeMeshActorChecked, Actor))
586 Вызывает MenuBuilder.AddMenuEntry(SelectedActorEntry)
588 Вызывает MenuBuilder.AddSeparator()
590 Объявляет — const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>();
591 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents(Actor.Get());
593 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimComponents)
595   Если (Settings && Settings->IsAllowedPrimitiveClass(PrimitiveComponent))
597     Объявляет — FMenuEntryParams ComponentEntry;
598     Записывает в ComponentEntry.LabelOverride значение FText::FromString(PrimitiveComponent->GetName())
599     Записывает в ComponentEntry.IconOverride значение FSlateIconFinder::FindIconForClass(PrimitiveComponent->GetClass())
600     Записывает в ComponentEntry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
601     Записывает в ComponentEntry.bShouldCloseWindowAfterMenuSelection значение false
602     Записывает в ComponentEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::OnCompositeMeshPrimitiveToggled, Actor, PrimitiveComponent), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCompositeLayerPlateCustomization::IsCompositeMeshPrimitiveChecked, Actor, PrimitiveComponent))
607     Вызывает MenuBuilder.AddMenuEntry(ComponentEntry)
611 Вызывает MenuBuilder.EndSection()
```

<a id="sym-126816"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshActorToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 614 · function

```
void FCompositeLayerPlateCustomization::OnCompositeMeshActorToggled(TSoftObjectPtr<AActor> InActor)
```

AST · строки 614–644

```
616 Если (!InActor.IsValid())
618   Завершает вызов без значения
621 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
622 Если (!DetailBuilder.IsValid())
624   Завершает вызов без значения
627 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
628 Если (Plates.Num() != 1 || !Plates[0].IsValid())
630   Завершает вызов без значения
633 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
634 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
636 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleCompositeMeshActor", "Toggle Composite Mesh Actor"));
637 Вызывает Plate->Modify()
640 Перебор — for (UPrimitiveComponent* PrimitiveComponent : CompositeMeshPrimitives)
642   Вызывает Plate->SetPrimitiveIncluded(PrimitiveComponent, false)
```

<a id="sym-126817"></a>

## FCompositeLayerPlateCustomization::CanToggleCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 646 · function

```
bool FCompositeLayerPlateCustomization::CanToggleCompositeMeshActor(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 646–669

```
648 Если (!InActor.IsValid())
650   Возвращает false
653 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
654 Если (!DetailBuilder.IsValid())
656   Возвращает false
659 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
660 Если (Plates.Num() != 1 || !Plates[0].IsValid())
662   Возвращает false
665 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
666 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
668 Возвращает !CompositeMeshPrimitives.IsEmpty()
```

<a id="sym-126818"></a>

## FCompositeLayerPlateCustomization::IsCompositeMeshActorChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 671 · function

```
bool FCompositeLayerPlateCustomization::IsCompositeMeshActorChecked(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 671–694

```
673 Если (!InActor.IsValid())
675   Возвращает false
678 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
679 Если (!DetailBuilder.IsValid())
681   Возвращает false
684 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
685 Если (Plates.Num() != 1 || !Plates[0].IsValid())
687   Возвращает false
690 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
691 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
693 Возвращает CompositeMeshPrimitives.IsEmpty()
```

<a id="sym-126819"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshPrimitiveToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 696 · function

```
void FCompositeLayerPlateCustomization::OnCompositeMeshPrimitiveToggled(TSoftObjectPtr<AActor> InActor,UPrimitiveComponent * InPrimitive)
```

AST · строки 696–723

```
698 Если (!InActor.IsValid())
700   Завершает вызов без значения
703 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
704 Если (!DetailBuilder.IsValid())
706   Завершает вызов без значения
709 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
710 Если (Plates.Num() != 1 || !Plates[0].IsValid())
712   Завершает вызов без значения
715 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
716 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
718 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleCompositeMeshPrimitives", "Toggle Composite Mesh Primitive"));
719 Вызывает Plate->Modify()
721 Объявляет — const bool bInclude = !CompositeMeshPrimitives.Contains(InPrimitive);
722 Вызывает Plate->SetPrimitiveIncluded(InPrimitive, bInclude)
```

<a id="sym-126820"></a>

## FCompositeLayerPlateCustomization::IsCompositeMeshPrimitiveChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 725 · function

```
bool FCompositeLayerPlateCustomization::IsCompositeMeshPrimitiveChecked(TSoftObjectPtr<AActor> InActor,UPrimitiveComponent * InPrimitive) const
```

AST · строки 725–748

```
727 Если (!InActor.IsValid())
729   Возвращает false
732 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
733 Если (!DetailBuilder.IsValid())
735   Возвращает false
738 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
739 Если (Plates.Num() != 1 || !Plates[0].IsValid())
741   Возвращает false
744 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
745 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetIncludedPrimitivesForActor(InActor);
747 Возвращает CompositeMeshPrimitives.Contains(InPrimitive)
```

<a id="sym-126821"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshActorsAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 750 · function

```
void FCompositeLayerPlateCustomization::OnCompositeMeshActorsAdded(TArray<TSoftObjectPtr<AActor>> & InActors)
```

AST · строки 750–792

```
752 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
754   Если (Settings->bAutoApplyCompositeMeshMaterial)
756     Объявляет — UMaterialInterface* Material = nullptr;
757     Выбор ветви — switch (Settings->CompositeMeshMaterialType)
759       Ветка ECompositeMeshAppliedMaterialType::LitMaskedMaterial
760         Записывает в Material значение LoadObject<UMaterialInterface>(nullptr, TEXT("/Composite/Materials/M_CompositeMesh_Lit_Masked.M_CompositeMesh_Lit_Masked"))
761         Выходит из ближайшего цикла или switch — break;
763       Ветка ECompositeMeshAppliedMaterialType::UnlitAlphaMaterial
764         Записывает в Material значение LoadObject<UMaterialInterface>(nullptr, TEXT("/Composite/Materials/M_CompositeMesh_Unlit_AlphaComposite.M_CompositeMesh_Unlit_AlphaComposite"))
765         Выходит из ближайшего цикла или switch — break;
767       Ветка ECompositeMeshAppliedMaterialType::CustomMaterial
768         Если (CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass()))
770           Записывает в Material значение Cast<UMaterialInterface>(CustomMaterialAsset.GetAsset())
772         Выходит из ближайшего цикла или switch — break;
775     Если (Material == nullptr)
777       Завершает вызов без значения
780     Перебор — for (TSoftObjectPtr<AActor>& Actor : InActors)
783       Если (Actor->IsA<ACompositeDepthMeshActor>())
785         Переходит к следующей итерации — continue;
788       Вызывает ApplyMaterialToActor(Actor, Material)
```

<a id="sym-126822"></a>

## FCompositeLayerPlateCustomization::ApplyMaterialToActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 794 · function

```
void FCompositeLayerPlateCustomization::ApplyMaterialToActor(TSoftObjectPtr<AActor> & InActor,UMaterialInterface * InMaterial)
```

AST · строки 794–825

```
796 Если (!InActor.IsValid())
798   Завершает вызов без значения
801 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
802 Если (!DetailBuilder.IsValid())
804   Завершает вызов без значения
807 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Plates = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
808 Если (Plates.Num() != 1 || !Plates[0].IsValid())
810   Завершает вызов без значения
813 Объявляет — UCompositeLayerPlate* Plate = Plates[0].Get();
814 Объявляет — TArray<UPrimitiveComponent*> CompositeMeshPrimitives = Plate->GetPrimitivesForActor(InActor);
816 Перебор — for (UPrimitiveComponent* Primitive : CompositeMeshPrimitives)
818   Вызывает Primitive->Modify()
819   Объявляет — const int32 MaterialCount = Primitive->GetNumMaterials();
820   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; MaterialIndex++)
822     Вызывает Primitive->SetMaterial(MaterialIndex, InMaterial)
```

<a id="sym-126823"></a>

## FCompositeLayerPlateCustomization::CreateCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 827 · function

```
void FCompositeLayerPlateCustomization::CreateCompositeMeshActor()
```

AST · строки 827–924

```
829 Объявляет — TSharedPtr<IDetailLayoutBuilder> PinnedDetailBuilder = CachedDetailBuilder.Pin();
830 Если (!PinnedDetailBuilder.IsValid())
832   Завершает вызов без значения
835 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Objects = PinnedDetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
836 Если (Objects.Num() != 1)
838   Завершает вызов без значения
841 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> Plate = Objects[0].Pin();
842 Если (!Plate.IsValid())
844   Завершает вызов без значения
847 Объявляет — ACompositeActor* CompositeActor = Plate->GetTypedOuter<ACompositeActor>();
848 Если (!CompositeActor)
850   Завершает вызов без значения
853 Объявляет — FTransform SpawnTransform = FTransform::Identity;
854 Если (UCameraComponent* CameraComponent = CompositeActor->GetCameraComponent())
857   Объявляет — constexpr float MeshSize = 1000.0f;
859   Объявляет — const float FieldOfView = FMath::DegreesToRadians(CameraComponent->FieldOfView);
862   Объявляет — const float Distance = 0.5f * MeshSize / FMath::Tan(0.5f * FieldOfView);
864   Объявляет — const FVector Forward = CameraComponent->GetForwardVector();
865   Объявляет — const FVector Right = CameraComponent->GetRightVector();
866   Объявляет — const FVector Up = CameraComponent->GetUpVector();
868   Объявляет — const FVector CameraLoc = CameraComponent->GetComponentLocation();
871   Объявляет — const FVector MeshLoc = CameraLoc - 0.333 * MeshSize * Up + (Distance - MeshSize) * Forward;
873   Вызывает SpawnTransform.SetLocation(MeshLoc)
875   Объявляет — FRotator Rotation = CameraComponent->GetComponentRotation();
877   Записывает в Rotation.Pitch значение 0.0f
878   Записывает в Rotation.Roll значение 0.0f
879   Обновляет Rotation.Yaw операцией -= с 45.0f
880   Вызывает SpawnTransform.SetRotation(Rotation.Quaternion())
883   Вызывает SpawnTransform.SetScale3D(2.0 * FVector::One())
886 Объявляет — FScopedTransaction AddCompositeMeshTransaction(LOCTEXT("AddCompositeMeshTransaction", "Add Composite Mesh"));
887 Объявляет — ACompositeMeshActor* AddedMeshActor = Cast<ACompositeMeshActor>(CompositeActor->GetWorld()->SpawnActor(ACompositeMeshActor::StaticClass(), &SpawnTransform));
888 Если (AddedMeshActor)
890   Вызывает Plate->Modify()
892   Объявляет — FProperty* CompositeMeshesProperty = FindFProperty<FProperty>(UCompositeLayerPlate::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, CompositeMeshes));
893   Вызывает Plate->PreEditChange(CompositeMeshesProperty)
895   Вызывает Plate->CompositeMeshes.Add(AddedMeshActor)
897   Объявляет — TArray<TSoftObjectPtr<AActor>> AddedActors;
898   Вызывает AddedActors.Add(AddedMeshActor)
900   Вызывает OnCompositeMeshActorsAdded(AddedActors)
902   Объявляет — FPropertyChangedEvent ChangedEvent(CompositeMeshesProperty, EPropertyChangeType::ArrayAdd);
903   Вызывает Plate->PostEditChangeProperty(ChangedEvent)
905   Если (GEditor)
907     Вызывает GEditor->SelectNone(true, true)
908     Вызывает GEditor->SelectActor(AddedMeshActor, true, true)
910     Объявляет — bool bAlignViewport = true;
911     Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
915       Записывает в bAlignViewport значение !IsValid(LevelEditorSubsystem->GetPilotLevelActor())
918     Если (bAlignViewport)
920       Вызывает GUnrealEd->Exec(CompositeActor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
```

<a id="sym-126824"></a>

## FCompositeLayerPlateCustomization::CreateCompositeDepthMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 926 · function

```
void FCompositeLayerPlateCustomization::CreateCompositeDepthMeshActor()
```

AST · строки 926–968

```
928 Объявляет — TSharedPtr<IDetailLayoutBuilder> PinnedDetailBuilder = CachedDetailBuilder.Pin();
929 Если (!PinnedDetailBuilder.IsValid())
931   Завершает вызов без значения
934 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Objects = PinnedDetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
935 Если (Objects.Num() != 1)
937   Завершает вызов без значения
940 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> Plate = Objects[0].Pin();
941 Если (!Plate.IsValid())
943   Завершает вызов без значения
946 Объявляет — ACompositeActor* CompositeActor = Plate->GetTypedOuter<ACompositeActor>();
947 Если (!CompositeActor)
949   Завершает вызов без значения
952 Объявляет — FTransform SpawnTransform = FTransform::Identity;
954 Объявляет — FScopedTransaction AddCompositeDepthMeshTransaction(LOCTEXT("AddCompositeDepthMeshTransaction", "Add Composite Depth Mesh"));
955 Объявляет — ACompositeDepthMeshActor* AddedDepthMeshActor = Cast<ACompositeDepthMeshActor>(CompositeActor->GetWorld()->SpawnActor(ACompositeDepthMeshActor::StaticClass(), &SpawnTransform));
956 Если (AddedDepthMeshActor)
958   Вызывает Plate->Modify()
960   Объявляет — FProperty* CompositeMeshesProperty = FindFProperty<FProperty>(UCompositeLayerPlate::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, CompositeMeshes));
961   Вызывает Plate->PreEditChange(CompositeMeshesProperty)
963   Вызывает Plate->CompositeMeshes.Add(AddedDepthMeshActor)
965   Объявляет — FPropertyChangedEvent ChangedEvent(CompositeMeshesProperty, EPropertyChangeType::ArrayAdd);
966   Вызывает Plate->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-126825"></a>

## FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 970 · function

```
bool FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor() const
```

AST · строки 970–991

```
972 Объявляет — TSharedPtr<IDetailLayoutBuilder> PinnedDetailBuilder = CachedDetailBuilder.Pin();
973 Если (!PinnedDetailBuilder.IsValid())
975   Возвращает false
978 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Objects = PinnedDetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
979 Если (Objects.Num() != 1)
981   Возвращает false
984 Объявляет — ACompositeActor* CompositeActor = Objects[0].IsValid() ? Objects[0]->GetTypedOuter<ACompositeActor>() : nullptr;
985 Если (!CompositeActor)
987   Возвращает false
990 Возвращает true
```

<a id="sym-126826"></a>

## FCompositeLayerPlateCustomization::GetSkySphereActorMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 993 · function

```
TSharedRef<SWidget> FCompositeLayerPlateCustomization::GetSkySphereActorMenu()
```

AST · строки 993–1006

```
995 Объявляет — const bool bCloseAfterSelection = true;
996 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
998 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlaceSkySphereActorEntryLabel", "Place Composite SkySphere Actor"), FText::GetEmpty(), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "ClassIcon.CompositeSkySphereActor"), FUIAction(FExecuteAction::CreateSP(this, &FCompositeLayerPlateCustomization::PlaceCompositeSkySphereActor)) )
1005 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-126827"></a>

## FCompositeLayerPlateCustomization::PlaceCompositeSkySphereActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 1008 · function

```
void FCompositeLayerPlateCustomization::PlaceCompositeSkySphereActor()
```

AST · строки 1008–1071

```
1010 Объявляет — TSharedPtr<IDetailLayoutBuilder> PinnedDetailBuilder = CachedDetailBuilder.Pin();
1011 Если (!PinnedDetailBuilder.IsValid())
1013   Завершает вызов без значения
1016 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerPlate>> Objects = PinnedDetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositeLayerPlate>();
1017 Если (Objects.Num() != 1 || !Objects[0].IsValid())
1019   Завершает вызов без значения
1022 Объявляет — ACompositeActor* CompositeActor = Objects[0]->GetTypedOuter<ACompositeActor>();
1023 Если (!CompositeActor)
1025   Завершает вызов без значения
1029 Объявляет — UObject* TextureObj = nullptr;
1030 Если (TexturePropertyHandle.IsValid())
1032   Вызывает TexturePropertyHandle->GetValue(TextureObj)
1034 Объявляет — UTexture* CurrentTexture = Cast<UTexture>(TextureObj);
1036 Объявляет — UWorld* World = CompositeActor->GetWorld();
1037 Если (!World)
1039   Завершает вызов без значения
1043 Если (TActorIterator<ASkyLight>(World))
1045   Объявляет — const FText DialogMessage = LOCTEXT("PlaceSkySphereConfirmSkyLightWarning", "The scene already contains a Sky Light actor. The Composite Sky Sphere Actor includes its own real-time sky light, which may produce unexpected results.");
1048   Если (FMessageDialog::Open(EAppMsgType::YesNo, DialogMessage, LOCTEXT("PlaceSkySphereDialogTitle", "Create Composite Sky Sphere")) != EAppReturnType::Yes)
1051     Завершает вызов без значения
1055 Объявляет — FScopedTransaction Transaction(LOCTEXT("PlaceSkySphereTransaction", "Place Composite Sky Sphere"));
1058 Объявляет — ACompositeSkySphereActor* SkySphereActor = World->SpawnActorDeferred<ACompositeSkySphereActor>( ACompositeSkySphereActor::StaticClass(), FTransform::Identity);
1060 Если (SkySphereActor)
1062   Вызывает SkySphereActor->SetTexture(CurrentTexture)
1063   Вызывает SkySphereActor->FinishSpawning(FTransform::Identity)
1065   Если (GEditor)
1067     Вызывает GEditor->SelectNone(true, true)
1068     Вызывает GEditor->SelectActor(SkySphereActor, true, true)
```

<a id="sym-126828"></a>

## FCompositeLayerPlateCustomization::CanPlaceCompositeSkySphereActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.cpp, строка 1073 · function

```
bool FCompositeLayerPlateCustomization::CanPlaceCompositeSkySphereActor() const
```

AST · строки 1073–1087

```
1075 Если (!CanCreateCompositeMeshActor())
1077   Возвращает false
1080 Объявляет — UObject* TextureObj = nullptr;
1081 Если (TexturePropertyHandle.IsValid())
1083   Вызывает TexturePropertyHandle->GetValue(TextureObj)
1086 Возвращает Cast<UTexture>(TextureObj) != nullptr
```

<a id="sym-126829"></a>

## FCompositeLayerPlateCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerPlateCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126792)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126830"></a>

## FCompositeLayerPlateCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 29 · prototype

```
void FCompositeLayerPlateCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126793)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126831"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshPickerWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 32 · prototype

```
TSharedPtr<SCompositeActorPickerTable> FCompositeLayerPlateCustomization::GetCompositeMeshPickerWidget() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126797)

<a id="sym-126832"></a>

## FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 36 · prototype

```
void FCompositeLayerPlateCustomization::CustomizeTexturePropertyRow(const TSharedPtr<IPropertyHandle> & InPropertyHandle,IDetailPropertyRow & InPropertyRow)
```

[Разбор связанной реализации](symbols-0127.md#sym-126798)

Комментарий исходника

```
Customizes the Texture property in UCompositeLayerPlate to add in the media profile source selector
```

<a id="sym-126833"></a>

## FCompositeLayerPlateCustomization::OnHiddenColumnsListChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 39 · prototype

```
void FCompositeLayerPlateCustomization::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0127.md#sym-126800)

Комментарий исходника

```
Raised when the user has hidden columns in the composite mesh actor picker table
```

<a id="sym-126834"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshColumnWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FCompositeLayerPlateCustomization::GetCompositeMeshColumnWidget(const TSoftObjectPtr<AActor> & InActor,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0127.md#sym-126801)

Комментарий исходника

```
Creates the widget to display for each actor in the Components column of the actor picker table
```

<a id="sym-126835"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshMaterialLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 45 · prototype

```
FText FCompositeLayerPlateCustomization::GetCompositeMeshMaterialLabel(TSoftObjectPtr<AActor> Actor) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126802)

Комментарий исходника

```
Gets the label to display for the Material column for each actor in the actor picker table
```

<a id="sym-126836"></a>

## FCompositeLayerPlateCustomization::GetCompositeMeshComponentsLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 48 · prototype

```
FText FCompositeLayerPlateCustomization::GetCompositeMeshComponentsLabel(TSoftObjectPtr<AActor> InActor) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126803)

Комментарий исходника

```
Gets the label to display for each actor in the Components column of the actor picker table
```

<a id="sym-126837"></a>

## FCompositeLayerPlateCustomization::OnExtendCompositeMeshAddMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 51 · prototype

```
void FCompositeLayerPlateCustomization::OnExtendCompositeMeshAddMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126804)

Комментарий исходника

```
Raised by the composite mesh actor list when building the Add Actor menu
```

<a id="sym-126838"></a>

## FCompositeLayerPlateCustomization::SetAutoApplyMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 54 · prototype

```
void FCompositeLayerPlateCustomization::SetAutoApplyMaterial(bool bInAutoApplyMaterial)
```

[Разбор связанной реализации](symbols-0127.md#sym-126805)

Комментарий исходника

```
Sets the AutoApplyMaterial flag to the specified value
```

<a id="sym-126839"></a>

## FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 57 · prototype

```
bool FCompositeLayerPlateCustomization::IsAutoApplyMaterialChecked(bool bInAutoApplyMaterial) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126806)

Комментарий исходника

```
Checks if the AutoApplyMaterial flag is set to the specified value
```

<a id="sym-126840"></a>

## FCompositeLayerPlateCustomization::GetMaterialSubMenuLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 60 · prototype

```
FText FCompositeLayerPlateCustomization::GetMaterialSubMenuLabel() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126807)

Комментарий исходника

```
Gets the label for the Material selector sub menu in the Add menu
```

<a id="sym-126841"></a>

## FCompositeLayerPlateCustomization::CreateMaterialSubMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 63 · prototype

```
void FCompositeLayerPlateCustomization::CreateMaterialSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126808)

Комментарий исходника

```
Creates the Material selector submenu in the Add menu
```

<a id="sym-126842"></a>

## FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 66 · prototype

```
void FCompositeLayerPlateCustomization::SetAutoAppliedMaterialType(ECompositeMeshAppliedMaterialType InMaterialType)
```

[Разбор связанной реализации](symbols-0127.md#sym-126810)

Комментарий исходника

```
Sets the material type of the auto-applied material
```

<a id="sym-126843"></a>

## FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 69 · prototype

```
bool FCompositeLayerPlateCustomization::IsAutoAppliedMaterialTypeChecked(ECompositeMeshAppliedMaterialType InMaterialType) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126811)

Комментарий исходника

```
Gets whether the specified material type is the currently selected type
```

<a id="sym-126844"></a>

## FCompositeLayerPlateCustomization::GetCustomMaterialEntryLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 72 · prototype

```
FText FCompositeLayerPlateCustomization::GetCustomMaterialEntryLabel() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126812)

Комментарий исходника

```
Gets the label for the custom material menu entry in the Add dropdown menu
```

<a id="sym-126845"></a>

## FCompositeLayerPlateCustomization::CanApplyCustomMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 75 · prototype

```
bool FCompositeLayerPlateCustomization::CanApplyCustomMaterial() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126813)

Комментарий исходника

```
Gets whether a custom material can currently be auto-applied
```

<a id="sym-126846"></a>

## FCompositeLayerPlateCustomization::OnCustomMaterialSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 78 · prototype

```
void FCompositeLayerPlateCustomization::OnCustomMaterialSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0127.md#sym-126814)

Комментарий исходника

```
Raised when a new custom material is selected from the material browser in the Material submenu
```

<a id="sym-126847"></a>

## FCompositeLayerPlateCustomization::OnExtendCompositeMeshContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 81 · prototype

```
void FCompositeLayerPlateCustomization::OnExtendCompositeMeshContextMenu(FMenuBuilder & MenuBuilder,TArray<TSoftObjectPtr<AActor>> & SelectedActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126815)

Комментарий исходника

```
Raised by the composite mesh actor list when building the context menu
```

<a id="sym-126848"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshActorToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 84 · prototype

```
void FCompositeLayerPlateCustomization::OnCompositeMeshActorToggled(TSoftObjectPtr<AActor> InActor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126816)

Комментарий исходника

```
Raised when the composite mesh actor's entry in the Component section of the context menu is toggled
```

<a id="sym-126849"></a>

## FCompositeLayerPlateCustomization::CanToggleCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 87 · prototype

```
bool FCompositeLayerPlateCustomization::CanToggleCompositeMeshActor(TSoftObjectPtr<AActor> InActor) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126817)

Комментарий исходника

```
Gets whether the composite mesh actor's entry in the Component section of the context menu can be toggled
```

<a id="sym-126850"></a>

## FCompositeLayerPlateCustomization::IsCompositeMeshActorChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 90 · prototype

```
bool FCompositeLayerPlateCustomization::IsCompositeMeshActorChecked(TSoftObjectPtr<AActor> InActor) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126818)

Комментарий исходника

```
Gets the check state for the composite mesh actor's entry in the Component section of the context menu
```

<a id="sym-126851"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshPrimitiveToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 93 · prototype

```
void FCompositeLayerPlateCustomization::OnCompositeMeshPrimitiveToggled(TSoftObjectPtr<AActor> InActor,UPrimitiveComponent * InPrimitive)
```

[Разбор связанной реализации](symbols-0127.md#sym-126819)

Комментарий исходника

```
Raised when a composite mesh primitive entry is toggled in the Component section of the context menu
```

<a id="sym-126852"></a>

## FCompositeLayerPlateCustomization::IsCompositeMeshPrimitiveChecked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 96 · prototype

```
bool FCompositeLayerPlateCustomization::IsCompositeMeshPrimitiveChecked(TSoftObjectPtr<AActor> InActor,UPrimitiveComponent * InPrimitive) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126820)

Комментарий исходника

```
Gets whether a composite mesh primitive entry is checked in the Component section of the context menu
```

<a id="sym-126853"></a>

## FCompositeLayerPlateCustomization::OnCompositeMeshActorsAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 99 · prototype

```
void FCompositeLayerPlateCustomization::OnCompositeMeshActorsAdded(TArray<TSoftObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0127.md#sym-126821)

Комментарий исходника

```
Raised when actors are added to the Plate's CompositeMeshes list
```

<a id="sym-126854"></a>

## FCompositeLayerPlateCustomization::ApplyMaterialToActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 102 · prototype

```
void FCompositeLayerPlateCustomization::ApplyMaterialToActor(TSoftObjectPtr<AActor> & InActor,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0127.md#sym-126822)

Комментарий исходника

```
Raised when a material should be appplied to an actor in the actor picker list
```

<a id="sym-126855"></a>

## FCompositeLayerPlateCustomization::CreateCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 105 · prototype

```
void FCompositeLayerPlateCustomization::CreateCompositeMeshActor()
```

[Разбор связанной реализации](symbols-0127.md#sym-126823)

Комментарий исходника

```
Creates a composite mesh actor at the appropriate position in the level and adds it to the plate's composite meshes list
```

<a id="sym-126856"></a>

## FCompositeLayerPlateCustomization::CreateCompositeDepthMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 108 · prototype

```
void FCompositeLayerPlateCustomization::CreateCompositeDepthMeshActor()
```

[Разбор связанной реализации](symbols-0127.md#sym-126824)

Комментарий исходника

```
Creates a composite depth mesh actor at the appropriate position in the level and adds it to the plate's composite meshes list
```

<a id="sym-126857"></a>

## FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 111 · prototype

```
bool FCompositeLayerPlateCustomization::CanCreateCompositeMeshActor() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126825)

Комментарий исходника

```
Gets whether a composite mesh actor can be created for this plate layer
```

<a id="sym-126858"></a>

## FCompositeLayerPlateCustomization::GetSkySphereActorMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 114 · prototype

```
TSharedRef<SWidget> FCompositeLayerPlateCustomization::GetSkySphereActorMenu()
```

[Разбор связанной реализации](symbols-0127.md#sym-126826)

Комментарий исходника

```
Gets the dropdown menu widget to display when the sky sphere button is pressed
```

<a id="sym-126859"></a>

## FCompositeLayerPlateCustomization::PlaceCompositeSkySphereActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 117 · prototype

```
void FCompositeLayerPlateCustomization::PlaceCompositeSkySphereActor()
```

[Разбор связанной реализации](symbols-0127.md#sym-126827)

Комментарий исходника

```
Spawns a CompositeSkySphereActor in the current level
```

<a id="sym-126860"></a>

## FCompositeLayerPlateCustomization::CanPlaceCompositeSkySphereActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerPlateCustomization.h, строка 120 · prototype

```
bool FCompositeLayerPlateCustomization::CanPlaceCompositeSkySphereActor() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126828)

Комментарий исходника

```
Gets whether a sky sphere actor can be placed
```

<a id="sym-126861"></a>

## FCompositeLayerSceneCaptureCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerSceneCaptureCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeLayerSceneCaptureCustomization>()
```

<a id="sym-126862"></a>

## FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.cpp, строка 21 · function

```
void FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 21–85

```
23 Вызывает InDetailLayout.RegisterInstancedCustomPropertyTypeLayout(NAME_IntPoint, FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FResolutionTypeCustomization>(); }), MakeShared<FResolutionPropertyIdentifier>())
29 Объявляет — static const FName HiddenProperties[] = { GET_MEMBER_NAME_CHECKED(UCompositeLayerSceneCapture, Actors) };
34 Перебор — for (const FName& PropertyName : HiddenProperties)
36   Вызывает InDetailLayout.HideProperty(PropertyName)
39 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerSceneCapture>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerSceneCapture>();
41 Объявляет — IDetailCategoryBuilder& LayerCategory = InDetailLayout.EditCategory("Composite", UCompositeLayerSceneCapture::StaticClass()->GetDisplayNameText());
43 Вызывает AddDefaultLayerProperties(LayerCategory, HiddenProperties)
45 Если (Objects.Num() == 1 && Objects[0].IsValid())
47   Объявляет — UCompositeLayerSceneCapture* SceneCapture = Cast<UCompositeLayerSceneCapture>(Objects[0].Get());
49   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, SceneCapture)
51   Объявляет — IDetailGroup& ActorListGroup = LayerCategory.AddGroup("ActorContent", LOCTEXT("ActorListGroupName", "Scene Capture Content"), false, true);
52   Объявляет — FCompositeActorPickerListRef ActorListRef(SceneCapture, GET_MEMBER_NAME_CHECKED(UCompositeLayerSceneCapture, Actors), &SceneCapture->Actors, &SceneCapture->SpawnableBindings);
54   Операция — ActorListGroup.AddWidgetRow() .WholeRowContent() [ SNew(SCompositeActorPickerTable, ActorListRef) .SceneOutlinerFilters_Lambda([]() { constexpr bool bExcludeCompositeMeshActors = false; return SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bExcludeCompositeMeshActors); }) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) ]
66 Иначе
68   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, /* InLayer */ nullptr)
71   Операция — LayerCategory.AddCustomRow(LOCTEXT("ActorListGroupName", "Scene Capture Content")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorListGroupName", "Scene Capture Content")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-126863"></a>

## FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails::__anon9687e79d0102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.cpp, строка 24 · function

```
FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails::__anon9687e79d0102
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает MakeShared<FResolutionTypeCustomization>()
```

<a id="sym-126864"></a>

## FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails::__anon9687e79d0202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.cpp, строка 59 · function

```
FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails::__anon9687e79d0202()
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — []
60 Объявляет — constexpr bool bExcludeCompositeMeshActors = false;
61 Возвращает SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bExcludeCompositeMeshActors)
```

<a id="sym-126865"></a>

## FCompositeLayerSceneCaptureCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerSceneCaptureCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126861)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126866"></a>

## FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSceneCaptureCustomization.h, строка 19 · prototype

```
void FCompositeLayerSceneCaptureCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126862)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126867"></a>

## FCompositeLayerShadowReflectionCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerShadowReflectionCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerShadowReflectionCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeLayerShadowReflectionCustomization>()
```

<a id="sym-126868"></a>

## FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerShadowReflectionCustomization.cpp, строка 21 · function

```
void FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 21–81

```
23 Вызывает InDetailLayout.RegisterInstancedCustomPropertyTypeLayout(NAME_IntPoint, FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FResolutionTypeCustomization>(); }), MakeShared<FResolutionPropertyIdentifier>())
29 Объявляет — static const FName HiddenProperties[] = { GET_MEMBER_NAME_CHECKED(UCompositeLayerShadowReflection, Actors) };
34 Перебор — for (const FName& PropertyName : HiddenProperties)
36   Вызывает InDetailLayout.HideProperty(PropertyName)
39 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerShadowReflection>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerShadowReflection>();
41 Объявляет — IDetailCategoryBuilder& LayerCategory = InDetailLayout.EditCategory("Composite", UCompositeLayerShadowReflection::StaticClass()->GetDisplayNameText());
43 Вызывает AddDefaultLayerProperties(LayerCategory, HiddenProperties)
45 Если (Objects.Num() == 1 && Objects[0].IsValid())
47   Объявляет — UCompositeLayerShadowReflection* ShadowReflection = Cast<UCompositeLayerShadowReflection>(Objects[0].Get());
49   Объявляет — IDetailGroup& ActorListGroup = LayerCategory.AddGroup("ShadowReflectionCatcherContent", LOCTEXT("ActorListGroupName", "Shadow/Reflection Catcher Content"), false, true);
50   Объявляет — FCompositeActorPickerListRef ActorListRef(ShadowReflection, GET_MEMBER_NAME_CHECKED(UCompositeLayerShadowReflection, Actors), &ShadowReflection->Actors, &ShadowReflection->SpawnableBindings);
52   Вызывает ActorListGroup.SetToolTip(ActorListRef.GetToolTipText())
53   Операция — ActorListGroup.AddWidgetRow() .WholeRowContent() [ SNew(SCompositeActorPickerTable, ActorListRef) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) ]
60   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, ShadowReflection)
62 Иначе
65   Операция — LayerCategory.AddCustomRow(LOCTEXT("ActorListGroupName", "Shadow/Reflection Catcher Content")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorListGroupName", "Shadow/Reflection Catcher Content")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
79   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, /* InLayer */ nullptr)
```

<a id="sym-126869"></a>

## FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails::__anon06fe7c4c0102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerShadowReflectionCustomization.cpp, строка 24 · function

```
FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails::__anon06fe7c4c0102
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает MakeShared<FResolutionTypeCustomization>()
```

<a id="sym-126870"></a>

## FCompositeLayerShadowReflectionCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerShadowReflectionCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerShadowReflectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126867)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126871"></a>

## FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerShadowReflectionCustomization.h, строка 19 · prototype

```
void FCompositeLayerShadowReflectionCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126868)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126872"></a>

## FCompositeLayerSimplePassesCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSimplePassesCustomization.cpp, строка 9 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerSimplePassesCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FCompositeLayerSimplePassesCustomization>()
```

<a id="sym-126873"></a>

## FCompositeLayerSimplePassesCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSimplePassesCustomization.cpp, строка 14 · function

```
void FCompositeLayerSimplePassesCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 14–26

```
16 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerBase>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerBase>();
18 Объявляет — IDetailCategoryBuilder& LayerCategory = (Objects.Num() > 0 && Objects[0].IsValid()) ? InDetailLayout.EditCategory("Composite", Objects[0]->GetClass()->GetDisplayNameText()) : InDetailLayout.EditCategory("Composite");
22 Вызывает AddDefaultLayerProperties(LayerCategory)
24 Объявляет — UCompositeLayerBase* Layer = (Objects.Num() == 1 && Objects[0].IsValid()) ? Objects[0].Get() : nullptr;
25 Вызывает AddPassesGroup(InDetailLayout, LayerCategory, Layer)
```

<a id="sym-126874"></a>

## FCompositeLayerSimplePassesCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSimplePassesCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerSimplePassesCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126872)

<a id="sym-126875"></a>

## FCompositeLayerSimplePassesCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSimplePassesCustomization.h, строка 20 · prototype

```
void FCompositeLayerSimplePassesCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126873)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126876"></a>

## FCompositeLayerSingleLightShadowCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSingleLightShadowCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeLayerSingleLightShadowCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeLayerSingleLightShadowCustomization>()
```

<a id="sym-126877"></a>

## FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSingleLightShadowCustomization.cpp, строка 21 · function

```
void FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 21–81

```
23 Вызывает InDetailLayout.RegisterInstancedCustomPropertyTypeLayout(NAME_IntPoint, FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FResolutionTypeCustomization>(); }), MakeShared<FResolutionPropertyIdentifier>())
29 Объявляет — static const FName HiddenProperties[] = { GET_MEMBER_NAME_CHECKED(UCompositeLayerSingleLightShadow, ShadowCastingActors) };
34 Перебор — for (const FName& PropertyName : HiddenProperties)
36   Вызывает InDetailLayout.HideProperty(PropertyName)
39 Объявляет — TArray<TWeakObjectPtr<UCompositeLayerSingleLightShadow>> Objects = InDetailLayout.GetObjectsOfTypeBeingCustomized<UCompositeLayerSingleLightShadow>();
41 Объявляет — IDetailCategoryBuilder& LayerCategory = InDetailLayout.EditCategory("Composite", UCompositeLayerSingleLightShadow::StaticClass()->GetDisplayNameText());
43 Вызывает AddDefaultLayerProperties(LayerCategory, HiddenProperties)
45 Если (Objects.Num() == 1 && Objects[0].IsValid())
47   Объявляет — UCompositeLayerSingleLightShadow* SingleLightShadow = Cast<UCompositeLayerSingleLightShadow>(Objects[0].Get());
49   Объявляет — IDetailGroup& ActorListGroup = LayerCategory.AddGroup("ActorContent", LOCTEXT("ActorListGroupName", "Shadow Casting Content"), false, true);
50   Объявляет — FCompositeActorPickerListRef ActorListRef(SingleLightShadow, GET_MEMBER_NAME_CHECKED(UCompositeLayerSingleLightShadow, ShadowCastingActors), &SingleLightShadow->ShadowCastingActors, &SingleLightShadow->SpawnableBindings);
52   Вызывает ActorListGroup.SetToolTip(ActorListRef.GetToolTipText())
53   Операция — ActorListGroup.AddWidgetRow() .WholeRowContent() [ SNew(SCompositeActorPickerTable, ActorListRef) .OnLayoutSizeChanged(FSimpleDelegate::CreateSP(this, &FCompositeLayerCustomization::RequestLayoutRefresh)) ]
60   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, SingleLightShadow)
62 Иначе
65   Операция — LayerCategory.AddCustomRow(LOCTEXT("ActorListGroupName", "Shadow Casting Content")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorListGroupName", "Shadow Casting Content")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
79   Вызывает AddPassesGroup(InDetailLayout, LayerCategory, /* InLayer */ nullptr)
```

<a id="sym-126878"></a>

## FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails::__anonf79c711b0102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSingleLightShadowCustomization.cpp, строка 24 · function

```
FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails::__anonf79c711b0102
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает MakeShared<FResolutionTypeCustomization>()
```

<a id="sym-126879"></a>

## FCompositeLayerSingleLightShadowCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSingleLightShadowCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCompositeLayerSingleLightShadowCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126876)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126880"></a>

## FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeLayerSingleLightShadowCustomization.h, строка 19 · prototype

```
void FCompositeLayerSingleLightShadowCustomization::CustomizeLayerDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126877)

Комментарий исходника

```
~ Begin FCompositeLayerCustomization
```

<a id="sym-126881"></a>

## FCompositePassBaseCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FCompositePassBaseCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FCompositePassBaseCustomization>()
```

<a id="sym-126882"></a>

## FCompositePassBaseCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.cpp, строка 16 · function

```
void FCompositePassBaseCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 16–31

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
20 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
22 Если (Objects.Num() > 0)
24   Если (TStrongObjectPtr<UObject> PinnedObject = Objects[0].Pin())
26     Вызывает DetailLayout.EditCategory("Composite", PinnedObject->GetClass()->GetDisplayNameText())
30 Вызывает CustomizeIsEnabledProperty(DetailLayout)
```

<a id="sym-126883"></a>

## FCompositePassBaseCustomization::CustomizeIsEnabledProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.cpp, строка 33 · function

```
void FCompositePassBaseCustomization::CustomizeIsEnabledProperty(IDetailLayoutBuilder & DetailLayout,bool bInPlace)
```

AST · строки 33–66

```
35 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
36 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
39 Объявляет — FText ObjectTypeName = FText::GetEmpty();
40 Если (Objects.Num() == 1)
42   Если (TStrongObjectPtr<UObject> PinnedObject = Objects[0].Pin())
44     Записывает в ObjectTypeName значение PinnedObject->GetClass()->GetDisplayNameText()
47 Иначе
47   Если (Objects.Num() > 1)
49     Записывает в ObjectTypeName значение LOCTEXT("AllPassesLabel", "All Passes")
52 Объявляет — TSharedPtr<IPropertyHandle> EnabledHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassBase, bIsEnabled), UCompositePassBase::StaticClass());
54 Объявляет — IDetailPropertyRow* PropertyRow;
55 Если (bInPlace)
57   Записывает в PropertyRow значение DetailLayout.EditDefaultProperty(EnabledHandle)
59 Иначе
61   Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailLayout.EditCategory("Composite");
62   Записывает в PropertyRow значение &DefaultCategory.AddProperty(EnabledHandle)
65 Вызывает PropertyRow->DisplayName(FText::Format(LOCTEXT("PassEnabledLabelFormat", "Enable {0}"), ObjectTypeName))
```

<a id="sym-126884"></a>

## FCompositePassBaseCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FCompositePassBaseCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126881)

<a id="sym-126885"></a>

## FCompositePassBaseCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.h, строка 15 · prototype

```
void FCompositePassBaseCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126882)

<a id="sym-126886"></a>

## FCompositePassBaseCustomization::CustomizeIsEnabledProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassBaseCustomization.h, строка 23 · prototype

```
void FCompositePassBaseCustomization::CustomizeIsEnabledProperty(IDetailLayoutBuilder & DetailLayout,bool bInPlace=true)
```

[Разбор связанной реализации](symbols-0127.md#sym-126883)

Комментарий исходника

```
Renames the IsEnabled property on the composite pass to reference the property owner's type (e.g. 'Enable Color Grading Pass')
@param DetailLayout The detail layout builder
@param bInPlace Whether the IsEnabled property should remain in its default position or be placed with the rest of the customized properties
```

<a id="sym-126887"></a>

## SDelayedActionButton::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 50 · function

```
SDelayedActionButton::SLATE_BEGIN_ARGS(SDelayedActionButton)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-126888"></a>

## SDelayedActionButton::SLATE_NAMED_SLOT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 51 · function

```
SDelayedActionButton::SLATE_NAMED_SLOT(FArguments,ButtonContent)
```

Границы Ctags · строки 51–102

```
59 Записывает в Delay значение InArgs._Delay
60 Записывает в OnActivateAction значение InArgs._OnActivateAction
62 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .Padding(0.0f, 2.0f) [ SNew(SButton) .OnClicked(this, &SDelayedActionButton::OnButtonClicked) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SDelayedActionButton::GetButtonWidgetIndex) +SWidgetSwitcher::Slot() [ InArgs._ButtonContent.Widget ] +SWidgetSwitcher::Slot() [ InArgs._CancelContent.Widget ] ] ] +SOverlay::Slot() .Padding(0.0f, 2.0f) .VAlign(VAlign_Bottom) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(2.0f) [ SNew(SProgressBar) .Percent(this, &SDelayedActionButton::GetDelayProgress) .Visibility(this, &SDelayedActionButton::GetProgressBarVisibility) ] ] ]
```

<a id="sym-126889"></a>

## SDelayedActionButton::OnButtonClicked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 105 · function

```
FReply SDelayedActionButton::OnButtonClicked()
```

AST · строки 105–127

```
108 Если (DelayedActionTimer.IsValid())
110   Вызывает GEditor->GetTimerManager()->ClearTimer(DelayedActionTimer)
111   Возвращает FReply::Handled()
115 Объявляет — const float AmountToDelay = Delay.Get(0.0f);
116 Если (AmountToDelay > UE_KINDA_SMALL_NUMBER)
118   Объявляет — FTimerManagerTimerParameters Args;
119   Вызывает GEditor->GetTimerManager()->SetTimer(DelayedActionTimer, FTimerDelegate::CreateSP(this, &SDelayedActionButton::OnTimerExpired), AmountToDelay, Args)
121 Иначе
123   Вызывает OnActivateAction.ExecuteIfBound()
126 Возвращает FReply::Handled()
```

<a id="sym-126890"></a>

## SDelayedActionButton::GetButtonWidgetIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 129 · function

```
int SDelayedActionButton::GetButtonWidgetIndex() const
```

AST · строки 129–132

```
131 Возвращает DelayedActionTimer.IsValid() ? 1 : 0
```

<a id="sym-126891"></a>

## SDelayedActionButton::GetDelayProgress

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 134 · function

```
TOptional<float> SDelayedActionButton::GetDelayProgress() const
```

AST · строки 134–145

```
136 Если (DelayedActionTimer.IsValid())
139   Объявляет — const float TimeElapsed = GEditor->GetTimerManager()->GetTimerElapsed(DelayedActionTimer);
140   Объявляет — const float TimeRemaining = GEditor->GetTimerManager()->GetTimerRemaining(DelayedActionTimer);
141   Возвращает TimeElapsed / (TimeElapsed + TimeRemaining)
144 Возвращает TOptional<float>()
```

<a id="sym-126892"></a>

## SDelayedActionButton::GetProgressBarVisibility

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 147 · function

```
EVisibility SDelayedActionButton::GetProgressBarVisibility() const
```

AST · строки 147–150

```
149 Возвращает DelayedActionTimer.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-126893"></a>

## SDelayedActionButton::OnTimerExpired

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 152 · function

```
void SDelayedActionButton::OnTimerExpired()
```

AST · строки 152–157

```
155 Вызывает GEditor->GetTimerManager()->ClearTimer(DelayedActionTimer)
156 Вызывает OnActivateAction.ExecuteIfBound()
```

<a id="sym-126894"></a>

## FCompositePassColorKeyerCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 170 · function

```
TSharedRef<IDetailCustomization> FCompositePassColorKeyerCustomization::MakeInstance()
```

AST · строки 170–173

```
172 Возвращает MakeShared<FCompositePassColorKeyerCustomization>()
```

<a id="sym-126895"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 175 · function

```
void FCompositePassColorKeyerCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 175–182

```
177 Объявляет — UMaterial* CaptureCleanPlateMat = LoadObject<UMaterial>(nullptr, TEXT("/Composite/Materials/M_Composite_CleanPlateCapture.M_Composite_CleanPlateCapture"));
178 Записывает в CaptureCleanPlateMID значение TStrongObjectPtr<UMaterialInstanceDynamic>(UMaterialInstanceDynamic::Create(CaptureCleanPlateMat, nullptr))
180 Записывает в CachedDetailBuilder значение DetailBuilder
181 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-126896"></a>

## FKeyerColorStructCustomization::CustomizeHeader

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 191 · function

```
void FKeyerColorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 191–201

```
194 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
195 Если (SelectedObjects.Num() > 0)
197   Записывает в Keyer значение Cast<UCompositePassColorKeyer>(SelectedObjects[0])
200 Вызывает FColorStructCustomization::CustomizeHeader(PropertyHandle, HeaderRow, CustomizationUtils)
```

<a id="sym-126897"></a>

## FKeyerColorStructCustomization::MakeHeaderRow

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 203 · function

```
void FKeyerColorStructCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 203–240

```
205 Объявляет — TSharedPtr<SWidget> ColorWidget;
206 Объявляет — float ContentWidth = 125.0f;
208 Объявляет — TWeakPtr<IPropertyHandle> StructWeakHandlePtr = StructPropertyHandle;
209 Записывает в ColorWidget значение CreateColorWidget(StructWeakHandlePtr)
211 Объявляет — SColorPicker::FEyeDropperButtonArgs ButtonArgs;
212 Вызывает ButtonArgs.OnBegin.BindSP(this, &FKeyerColorStructCustomization::OnBeginEyeDropper)
213 Вызывает ButtonArgs.OnComplete.BindSP(this, &FKeyerColorStructCustomization::OnEndEyeDropper)
214 Вызывает ButtonArgs.OnValueChanged.BindSP(this, &FKeyerColorStructCustomization::OnSetColorFromColorPicker)
216 Объявляет — TSharedRef<SButton> EyeDropperButton = SColorPicker::CreateStandaloneEyeDropperButton(ButtonArgs);
217 Вызывает EyeDropperButton->SetButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("NoBorder"))
219 Операция — Row.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(ContentWidth) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ColorWidget.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ EyeDropperButton ] ]
```

<a id="sym-126898"></a>

## FKeyerColorStructCustomization::CreateColorWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 246 · function

```
TSharedRef<SWidget> FKeyerColorStructCustomization::CreateColorWidget(TWeakPtr<IPropertyHandle> StructWeakHandlePtr)
```

AST · строки 246–290

```
248 Возвращает SNew(SBox) .Padding(FMargin(0,0,4.0f,0.0f)) .VAlign(VAlign_Center) [ SAssignNew(ColorWidgetBackgroundBorder, SBorder) .Padding(1) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedSolidBackground")) .BorderBackgroundColor(this, &FKeyerColorStructCustomization::GetColorWidgetBorderColor) .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SAssignNew(ColorPickerParentWidget, SColorBlock) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .Color(this, &FKeyerColorStructCustomization::OnGetColorForColorBlock) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(bIgnoreAlpha ? EColorBlockAlphaDisplayMode::Ignore : EColorBlockAlphaDisplayMode::Separate) .OnMouseButtonDown(this, &FKeyerColorStructCustomization::OnMouseButtonDownColorBlock) .Size(FVector2D(70.0f, 20.0f)) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f)) .IsEnabled(this, &FKeyerColorStructCustomization::IsValueEnabled, StructWeakHandlePtr) ] + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility(this, &FKeyerColorStructCustomization::GetMultipleValuesTextVisibility) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.MultipleValuesBackground")) .VAlign(VAlign_Center) .ForegroundColor(FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").ForegroundColor) .Padding(FMargin(12.0f, 2.0f)) [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-126899"></a>

## FKeyerColorStructCustomization::OnMouseButtonDownColorBlock

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 292 · function

```
FReply FKeyerColorStructCustomization::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 292–310

```
294 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
296   Возвращает FReply::Unhandled()
299 Объявляет — bool CanShowColorPicker = true;
300 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->GetProperty() != nullptr)
302   Записывает в CanShowColorPicker значение !StructPropertyHandle->IsEditConst()
304 Если (CanShowColorPicker)
306   Вызывает CreateColorPicker(true /*bUseAlpha*/)
309 Возвращает FReply::Handled()
```

<a id="sym-126900"></a>

## FKeyerColorStructCustomization::CreateColorPicker

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 312 · function

```
void FKeyerColorStructCustomization::CreateColorPicker(bool bUseAlpha)
```

AST · строки 312–356

```
314 Записывает в TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("SetColorProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName()))
316 Вызывает GatherSavedPreColorPickerColors()
318 Объявляет — FLinearColor InitialColor;
319 Вызывает GetColorAsLinear(InitialColor)
321 Объявляет — const bool bRefreshOnlyOnOk = bDontUpdateWhileEditing || StructPropertyHandle->HasMetaData("DontUpdateWhileEditing");
322 Объявляет — const bool bOnlyRefreshOnMouseUp = StructPropertyHandle->HasMetaData("OnlyUpdateOnInteractionEnd");
324 Объявляет — FColorPickerArgs PickerArgs;
326 Записывает в PickerArgs.bUseAlpha значение !bIgnoreAlpha
327 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение bOnlyRefreshOnMouseUp
328 Записывает в PickerArgs.bOnlyRefreshOnOk значение bRefreshOnlyOnOk
329 Записывает в PickerArgs.sRGBOverride значение sRGBOverride
330 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
331 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FKeyerColorStructCustomization::OnSetColorFromColorPicker)
332 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FKeyerColorStructCustomization::OnColorPickerCancelled)
333 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &FKeyerColorStructCustomization::OnColorPickerWindowClosed)
334 Записывает в PickerArgs.OnInteractivePickBegin значение FSimpleDelegate::CreateSP(this, &FKeyerColorStructCustomization::OnColorPickerInteractiveBegin)
335 Записывает в PickerArgs.OnInteractivePickEnd значение FSimpleDelegate::CreateSP(this, &FKeyerColorStructCustomization::OnColorPickerInteractiveEnd)
336 Записывает в PickerArgs.InitialColor значение InitialColor
337 Записывает в PickerArgs.ParentWidget значение ColorPickerParentWidget
338 Записывает в PickerArgs.OptionalOwningDetailsView значение ColorPickerParentWidget
339 Объявляет — FWidgetPath ParentWidgetPath;
340 Если (FSlateApplication::Get().FindPathToWidget(ColorPickerParentWidget.ToSharedRef(), ParentWidgetPath))
342   Записывает в PickerArgs.bOpenAsMenu значение FSlateApplication::Get().FindMenuInWidgetPath(ParentWidgetPath).IsValid()
346 Если (OpenColorPicker(PickerArgs))
348   Если (TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyer.Pin())
350     Если (ACompositeActor* CompositeActor = PinnedKeyer->GetTypedOuter<ACompositeActor>())
352       Вызывает CompositeActor->ShowPlatePreview(PinnedKeyer.Get())
```

<a id="sym-126901"></a>

## FKeyerColorStructCustomization::OnColorPickerWindowClosed

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 358 · function

```
void FKeyerColorStructCustomization::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 358–376

```
361 Если (!LastPickerColorString.IsEmpty())
363   Вызывает StructPropertyHandle->SetValueFromFormattedString(LastPickerColorString)
366 Вызывает GEditor->EndTransaction()
367 Вызывает TransactionIndex.Reset()
369 Если (TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyer.Pin())
371   Если (ACompositeActor* CompositeActor = PinnedKeyer->GetTypedOuter<ACompositeActor>())
373     Вызывает CompositeActor->HidePlatePreview()
```

<a id="sym-126902"></a>

## FKeyerColorStructCustomization::OnBeginEyeDropper

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 379 · function

```
void FKeyerColorStructCustomization::OnBeginEyeDropper()
```

AST · строки 379–390

```
381 Записывает в TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("SetColorProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName()))
383 Если (TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyer.Pin())
385   Если (ACompositeActor* CompositeActor = PinnedKeyer->GetTypedOuter<ACompositeActor>())
387     Вызывает CompositeActor->ShowPlatePreview(PinnedKeyer.Get())
```

<a id="sym-126903"></a>

## FKeyerColorStructCustomization::OnEndEyeDropper

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 393 · function

```
void FKeyerColorStructCustomization::OnEndEyeDropper(bool bCancelled)
```

AST · строки 393–413

```
395 Если (!bCancelled)
397   Вызывает GEditor->EndTransaction()
398   Вызывает TransactionIndex.Reset()
400 Иначе
402   Вызывает GEditor->CancelTransaction(0)
403   Вызывает TransactionIndex.Reset()
406 Если (TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyer.Pin())
408   Если (ACompositeActor* CompositeActor = PinnedKeyer->GetTypedOuter<ACompositeActor>())
410     Вызывает CompositeActor->HidePlatePreview()
```

<a id="sym-126904"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 420 · function

```
void FCompositePassColorKeyerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 420–499

```
422 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( NAME_LinearColor, FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FKeyerColorStructCustomization>(); }))
429 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory("Composite", UCompositePassColorKeyer::StaticClass()->GetDisplayNameText());
432 Вызывает DefaultCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, DisplayName), UCompositePassBase::StaticClass()))
433 Вызывает CustomizeIsEnabledProperty(DetailBuilder, false)
434 Вызывает DefaultCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, ScreenType)))
436 Записывает в KeyerSourceHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, KeyerSource))
439 Объявляет — IDetailGroup& KeyerSettingsGroup = DefaultCategory.AddGroup(TEXT("KeyerSettings"), LOCTEXT("KeyerSettingsGroupName", "Keyer Settings"), false, true);
440 Вызывает KeyerSettingsGroup.AddPropertyRow(KeyerSourceHandle.ToSharedRef())
441 Вызывает KeyerSettingsGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, KeyColor)))
443 Объявляет — TSharedRef<IPropertyHandle> CleanPlateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, CleanPlate));
444 Объявляет — IDetailPropertyRow& CleanPlateRow = KeyerSettingsGroup.AddPropertyRow(CleanPlateHandle);
445 Операция — CleanPlateRow.CustomWidget() .NameContent() [ CleanPlateHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(CleanPlateHandle) .ThumbnailPool(CachedDetailBuilder.IsValid() ? CachedDetailBuilder.Pin()->GetThumbnailPool() : nullptr) .AllowedClass(UTexture::StaticClass()) .OnShouldFilterAsset_Lambda([Handle = CleanPlateHandle](const FAssetData& AssetData) { return CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle); }) ]
462 Записывает в PreviewSizeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, PlateTexturePreviewSize))
463 Вызывает KeyerSettingsGroup.AddPropertyRow(PreviewSizeHandle.ToSharedRef())
464 Вызывает PreviewSizeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCompositePassColorKeyerCustomization::OnPreviewSizeChanged))
466 Записывает в CountdownHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, CleanPlateCountdown))
467 Вызывает KeyerSettingsGroup.AddPropertyRow(CountdownHandle.ToSharedRef())
470 Вызывает KeyerSettingsGroup.AddWidgetRow() .WholeRowContent() [ CreateCaptureButtonWidget() ] .Visibility(TAttribute<EVisibility>::CreateSP(this, &FCompositePassColorKeyerCustomization::GetCaptureButtonVisibility))
477 Записывает в RedWeightHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, RedWeight))
478 Записывает в GreenWeightHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, GreenWeight))
479 Записывает в BlueWeightHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, BlueWeight))
482 Объявляет — FText ColorWeightGroupName = LOCTEXT("ColorWeightsGroupName", "Weights");
483 Объявляет — IDetailGroup& ColorWeightGroup = DefaultCategory.AddGroup(TEXT("ColorWeights"), ColorWeightGroupName);
484 Операция — ColorWeightGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ColorWeightGroupName) ] .ValueContent() [ CreateRGBNumericEntryWidget() ]
496 Вызывает ColorWeightGroup.AddPropertyRow(RedWeightHandle.ToSharedRef())
497 Вызывает ColorWeightGroup.AddPropertyRow(GreenWeightHandle.ToSharedRef())
498 Вызывает ColorWeightGroup.AddPropertyRow(BlueWeightHandle.ToSharedRef())
```

<a id="sym-126905"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails::__anona95d02540102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 425 · function

```
FCompositePassColorKeyerCustomization::CustomizeDetails::__anona95d02540102
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — []
426 Возвращает MakeShared<FKeyerColorStructCustomization>()
```

<a id="sym-126906"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails::__anona95d02540202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 457 · function

```
FCompositePassColorKeyerCustomization::CustomizeDetails::__anona95d02540202(const FAssetData& AssetData)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [Handle = CleanPlateHandle]
458 Возвращает CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle)
```

<a id="sym-126907"></a>

## FCompositePassColorKeyerCustomization::CaptureMediaTexture

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 501 · function

```
void FCompositePassColorKeyerCustomization::CaptureMediaTexture()
```

AST · строки 501–616

```
503 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
504 Если (!DetailBuilder.IsValid())
506   Завершает вызов без значения
509 Объявляет — TArray<TWeakObjectPtr<UCompositePassColorKeyer>> Keyers = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositePassColorKeyer>();
510 Если (Keyers.Num() != 1)
512   Завершает вызов без значения
515 Объявляет — TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyers[0].Pin();
516 Если (!PinnedKeyer.IsValid())
518   Завершает вызов без значения
521 Объявляет — UCompositeLayerPlate* ParentPlate = PinnedKeyer->GetTypedOuter<UCompositeLayerPlate>();
522 Если (!ParentPlate)
524   Завершает вызов без значения
527 Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(ParentPlate->Texture);
528 Если (!MediaTexture)
530   Завершает вызов без значения
534 Вызывает CaptureCleanPlateMID->SetTextureParameterValue(TEXT("MediaTexture"), MediaTexture)
537 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>();
538 Вызывает RenderTarget->InitCustomFormat(MediaTexture->GetWidth(), MediaTexture->GetHeight(), PF_FloatRGBA, true)
540 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(PinnedKeyer.Get(), RenderTarget, FLinearColor::Black)
541 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(PinnedKeyer.Get(), RenderTarget, CaptureCleanPlateMID.Get())
542 Вызывает RenderTarget->UpdateResourceImmediate(false)
545 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
546 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
548 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
549 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveCleanPlateDialogTitle", "Save as Clean Plate Texture")
550 Записывает в SaveAssetDialogConfig.DefaultPath значение CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game")
551 Записывает в SaveAssetDialogConfig.DefaultAssetName значение TEXT("NewCleanPlate")
552 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
553 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UTexture2D::StaticClass()->GetClassPathName())
555 Объявляет — FString TextureAssetPath = ContentBrowser.CreateModalSaveAssetDialog(SaveAssetDialogConfig);
556 Если (!TextureAssetPath.IsEmpty())
558   Объявляет — const FString RequestedName = FPaths::GetBaseFilename(TextureAssetPath, true);
559   Объявляет — const FString RequestedPath = FPaths::GetPath(TextureAssetPath);
560   Объявляет — const FString RequestedFullPath = FPaths::Combine(RequestedPath, RequestedName);
563   Объявляет — UTexture2D* CleanPlate = nullptr;
564   Если (UEditorAssetLibrary::DoesAssetExist(RequestedFullPath))
566     Записывает в CleanPlate значение Cast<UTexture2D>(UEditorAssetLibrary::LoadAsset(RequestedFullPath))
567     Если (CleanPlate)
569       Если (!RenderTarget->UpdateTexture(CleanPlate))
571         Записывает в CleanPlate значение nullptr
574     Иначе
577       Вызывает UE_LOGF(LogCompositeEditor, Display, "Could not overwrite %ls with clean plate as it is not a valid texture asset", *RequestedFullPath)
578       Завершает вызов без значения
581   Иначе
583     Объявляет — FString FinalPackageName, FinalAssetName;
584     Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
585     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FPaths::Combine(RequestedPath, RequestedName), TEXT(""), FinalPackageName, FinalAssetName)
587     Объявляет — UPackage* NewPackage = CreatePackage(*FinalPackageName);
588     Записывает в CleanPlate значение RenderTarget->ConstructTexture2D(NewPackage, RequestedName, RF_Public | RF_Standalone | RF_Transactional)
590     Вызывает FAssetRegistryModule::AssetCreated(CleanPlate)
593   Если (!CleanPlate)
595     Вызывает UE_LOGF(LogCompositeEditor, Display, "Failed to create texture asset for clean plate at %ls", *RequestedFullPath)
596     Завершает вызов без значения
599   Вызывает CleanPlate->UpdateResource()
600   Вызывает CleanPlate->MarkPackageDirty()
603   Если (UEditorLoadingAndSavingUtils::SavePackages({ CleanPlate->GetPackage() }, true))
605     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCleanPlateTransaction", "Set Clean Plate"));
606     Вызывает PinnedKeyer->Modify()
608     Объявляет — FProperty* CleanPlateProperty = FindFProperty<FProperty>(UCompositePassColorKeyer::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositePassColorKeyer, CleanPlate));
609     Вызывает PinnedKeyer->PreEditChange(CleanPlateProperty)
610     Записывает в PinnedKeyer->CleanPlate значение CleanPlate
612     Объявляет — FPropertyChangedEvent ChangedEvent(CleanPlateProperty, EPropertyChangeType::ValueSet, { PinnedKeyer.Get() });
613     Вызывает PinnedKeyer->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-126908"></a>

## FCompositePassColorKeyerCustomization::OnPreviewSizeChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 618 · function

```
void FCompositePassColorKeyerCustomization::OnPreviewSizeChanged()
```

AST · строки 618–655

```
620 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
621 Если (!DetailBuilder.IsValid())
623   Завершает вызов без значения
626 Объявляет — TArray<TWeakObjectPtr<UCompositePassColorKeyer>> Keyers = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositePassColorKeyer>();
627 Если (Keyers.Num() != 1)
629   Завершает вызов без значения
632 Объявляет — TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyers[0].Pin();
633 Если (!PinnedKeyer.IsValid())
635   Завершает вызов без значения
638 Объявляет — ACompositeActor* CompositeActor = PinnedKeyer->GetTypedOuter<ACompositeActor>();
639 Если (!CompositeActor)
641   Завершает вызов без значения
644 Если (CompositeActor->IsPlatePreviewActive())
646   Объявляет — float PreviewSize;
647   Если (PreviewSizeHandle->GetValue(PreviewSize) == FPropertyAccess::Success)
649     Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
651       Записывает в ViewportSettings->CameraPreviewSize значение FMath::Clamp(PreviewSize, 1.0f, 10.0f)
```

<a id="sym-126909"></a>

## FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 657 · function

```
TSharedRef<SWidget> FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget()
```

AST · строки 657–695

```
659 Объявляет — auto CreateNumericEntryBox = [this](const TSharedPtr<IPropertyHandle>& InPropertyHandle, FLinearColor InLabelColor) { return SNew(SNumericEntryBox<float>) .Value(this, &FCompositePassColorKeyerCustomization::GetRGBWeightValue, InPropertyHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) .IsEnabled(this, &FCompositePassColorKeyerCustomization::IsRGBWeightEditable, InPropertyHandle) .OnValueChanged(this, &FCompositePassColorKeyerCustomization::ChangeRGBWeightValue, InPropertyHandle) .OnValueCommitted(this, &FCompositePassColorKeyerCustomization::CommitRGBWeightValue, InPropertyHandle) .MinValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMin, InPropertyHandle) .MinSliderValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMin, InPropertyHandle) .MaxValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMax, InPropertyHandle) .MaxSliderValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMax, InPropertyHandle) .LabelPadding(FMargin(3.f)) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(InLabelColor) ]; };
680 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ CreateNumericEntryBox(RedWeightHandle, AxisDisplayInfo::GetAxisColor(EAxisList::X)) ] +SHorizontalBox::Slot() [ CreateNumericEntryBox(GreenWeightHandle, AxisDisplayInfo::GetAxisColor(EAxisList::Y)) ] +SHorizontalBox::Slot() [ CreateNumericEntryBox(BlueWeightHandle, AxisDisplayInfo::GetAxisColor(EAxisList::Z)) ]
```

<a id="sym-126910"></a>

## FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget::__anona95d02540302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 660 · function

```
FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget::__anona95d02540302(const TSharedPtr<IPropertyHandle>& InPropertyHandle, FLinearColor InLabelColor)
```

Лямбда AST · строки 660–678

```
659 Захват лямбды — [this]
661 Возвращает SNew(SNumericEntryBox<float>) .Value(this, &FCompositePassColorKeyerCustomization::GetRGBWeightValue, InPropertyHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) .IsEnabled(this, &FCompositePassColorKeyerCustomization::IsRGBWeightEditable, InPropertyHandle) .OnValueChanged(this, &FCompositePassColorKeyerCustomization::ChangeRGBWeightValue, InPropertyHandle) .OnValueCommitted(this, &FCompositePassColorKeyerCustomization::CommitRGBWeightValue, InPropertyHandle) .MinValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMin, InPropertyHandle) .MinSliderValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMin, InPropertyHandle) .MaxValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMax, InPropertyHandle) .MaxSliderValue(this, &FCompositePassColorKeyerCustomization::GetRGBWeightMax, InPropertyHandle) .LabelPadding(FMargin(3.f)) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(InLabelColor) ]
```

<a id="sym-126911"></a>

## FCompositePassColorKeyerCustomization::CreateCaptureButtonWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 697 · function

```
TSharedRef<SWidget> FCompositePassColorKeyerCustomization::CreateCaptureButtonWidget()
```

AST · строки 697–760

```
699 Возвращает SNew(SDelayedActionButton) .IsEnabled(this, &FCompositePassColorKeyerCustomization::IsCaptureButtonEnabled) .ButtonContent() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .Image(FCompositeEditorStyle::Get().GetBrush("CompositeEditor.CaptureCleanPlate")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CaptureButtonLabel", "Capture Clean Plate Texture")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] .CancelContent() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .Image(FCompositeEditorStyle::Get().GetBrush("CompositeEditor.CancelCapture")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CancelCaptureButtonLabel", "Cancel Capture")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] .Delay(this, &FCompositePassColorKeyerCustomization::GetCaptureCountdown) .OnActivateAction(this, &FCompositePassColorKeyerCustomization::CaptureMediaTexture)
```

<a id="sym-126912"></a>

## FCompositePassColorKeyerCustomization::GetCaptureCountdown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 762 · function

```
float FCompositePassColorKeyerCustomization::GetCaptureCountdown() const
```

AST · строки 762–775

```
764 Если (CountdownHandle.IsValid())
766   Объявляет — float Countdown;
767   Объявляет — FPropertyAccess::Result Result = CountdownHandle->GetValue(Countdown);
768   Если (Result == FPropertyAccess::Success)
770     Возвращает Countdown
774 Возвращает 0.0
```

<a id="sym-126913"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 777 · function

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightValue(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 777–790

```
779 Если (InPropertyHandle.IsValid())
781   Объявляет — float Value;
782   Объявляет — FPropertyAccess::Result Result = InPropertyHandle->GetValue(Value);
783   Если (Result == FPropertyAccess::Success)
785     Возвращает Value
789 Возвращает TOptional<float>()
```

<a id="sym-126914"></a>

## FCompositePassColorKeyerCustomization::ChangeRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 792 · function

```
void FCompositePassColorKeyerCustomization::ChangeRGBWeightValue(float InNewValue,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 792–798

```
794 Если (InPropertyHandle.IsValid())
796   Вызывает InPropertyHandle->SetValue(InNewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-126915"></a>

## FCompositePassColorKeyerCustomization::CommitRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 800 · function

```
void FCompositePassColorKeyerCustomization::CommitRGBWeightValue(float InNewValue,ETextCommit::Type InCommitType,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 800–806

```
802 Если (InPropertyHandle.IsValid())
804   Вызывает InPropertyHandle->SetValue(InNewValue)
```

<a id="sym-126916"></a>

## FCompositePassColorKeyerCustomization::IsRGBWeightEditable

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 808 · function

```
bool FCompositePassColorKeyerCustomization::IsRGBWeightEditable(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 808–816

```
810 Если (InPropertyHandle.IsValid())
812   Возвращает InPropertyHandle->IsEditable()
815 Возвращает false
```

<a id="sym-126917"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightMin

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 818 · function

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightMin(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 818–822

```
820 Объявляет — TNumericPropertyParams<float> NumericPropertyParams(InPropertyHandle->GetProperty(), nullptr);
821 Возвращает NumericPropertyParams.MinSliderValue
```

<a id="sym-126918"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightMax

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 824 · function

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightMax(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 824–828

```
826 Объявляет — TNumericPropertyParams<float> NumericPropertyParams(InPropertyHandle->GetProperty(), nullptr);
827 Возвращает NumericPropertyParams.MaxSliderValue
```

<a id="sym-126919"></a>

## FCompositePassColorKeyerCustomization::GetCaptureButtonVisibility

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 830 · function

```
EVisibility FCompositePassColorKeyerCustomization::GetCaptureButtonVisibility() const
```

AST · строки 830–842

```
832 Если (KeyerSourceHandle.IsValid() && KeyerSourceHandle->IsValidHandle())
834   Объявляет — uint8 KeyerSource;
835   Если (KeyerSourceHandle->GetValue(KeyerSource) == FPropertyAccess::Success)
837     Возвращает KeyerSource == (uint8)ECompositeKeyerSource::CleanPlate ? EVisibility::Visible : EVisibility::Collapsed
841 Возвращает EVisibility::Collapsed
```

<a id="sym-126920"></a>

## FCompositePassColorKeyerCustomization::IsCaptureButtonEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.cpp, строка 844 · function

```
bool FCompositePassColorKeyerCustomization::IsCaptureButtonEnabled() const
```

AST · строки 844–877

```
846 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin();
847 Если (!DetailBuilder.IsValid())
849   Возвращает false
852 Объявляет — TArray<TWeakObjectPtr<UCompositePassColorKeyer>> Keyers = DetailBuilder->GetObjectsOfTypeBeingCustomized<UCompositePassColorKeyer>();
853 Если (Keyers.Num() != 1)
855   Возвращает false
858 Объявляет — TStrongObjectPtr<UCompositePassColorKeyer> PinnedKeyer = Keyers[0].Pin();
859 Если (!PinnedKeyer.IsValid())
861   Возвращает false
864 Объявляет — UCompositeLayerPlate* ParentPlate = PinnedKeyer->GetTypedOuter<UCompositeLayerPlate>();
865 Если (!ParentPlate)
867   Возвращает false
870 Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(ParentPlate->Texture);
871 Если (!MediaTexture)
873   Возвращает false
876 Возвращает true
```

<a id="sym-126921"></a>

## FCompositePassColorKeyerCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FCompositePassColorKeyerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126894)

<a id="sym-126922"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 22 · prototype

```
void FCompositePassColorKeyerCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126895)

<a id="sym-126923"></a>

## FCompositePassColorKeyerCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 23 · prototype

```
void FCompositePassColorKeyerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126904)

<a id="sym-126924"></a>

## FCompositePassColorKeyerCustomization::CaptureMediaTexture

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 26 · prototype

```
void FCompositePassColorKeyerCustomization::CaptureMediaTexture()
```

[Разбор связанной реализации](symbols-0127.md#sym-126907)

<a id="sym-126925"></a>

## FCompositePassColorKeyerCustomization::OnPreviewSizeChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 29 · prototype

```
void FCompositePassColorKeyerCustomization::OnPreviewSizeChanged()
```

[Разбор связанной реализации](symbols-0127.md#sym-126908)

Комментарий исходника

```
Raised when the PlateTexturePreviewSize property changes values
```

<a id="sym-126926"></a>

## FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 32 · prototype

```
TSharedRef<SWidget> FCompositePassColorKeyerCustomization::CreateRGBNumericEntryWidget()
```

[Разбор связанной реализации](symbols-0127.md#sym-126909)

Комментарий исходника

```
Creates the custom RGB single row widget, which contains color-coded numeric spinners for each component
```

<a id="sym-126927"></a>

## FCompositePassColorKeyerCustomization::CreateCaptureButtonWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 35 · prototype

```
TSharedRef<SWidget> FCompositePassColorKeyerCustomization::CreateCaptureButtonWidget()
```

[Разбор связанной реализации](symbols-0127.md#sym-126911)

Комментарий исходника

```
Creates the clean plate capture button widget
```

<a id="sym-126928"></a>

## FCompositePassColorKeyerCustomization::GetCaptureCountdown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 38 · prototype

```
float FCompositePassColorKeyerCustomization::GetCaptureCountdown() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126912)

Комментарий исходника

```
Gets the capture countdown property value on the UCompositePassColorKeyer objects being customized
```

<a id="sym-126929"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 41 · prototype

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightValue(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126913)

Комментарий исходника

```
Gets the RGB weight value for the specified component of the RGB property
```

<a id="sym-126930"></a>

## FCompositePassColorKeyerCustomization::ChangeRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 44 · prototype

```
void FCompositePassColorKeyerCustomization::ChangeRGBWeightValue(float InNewValue,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0127.md#sym-126914)

Комментарий исходника

```
Sets the RGB weight value for the specified component of the RGB property
```

<a id="sym-126931"></a>

## FCompositePassColorKeyerCustomization::CommitRGBWeightValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 47 · prototype

```
void FCompositePassColorKeyerCustomization::CommitRGBWeightValue(float InNewValue,ETextCommit::Type InCommitType,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0127.md#sym-126915)

Комментарий исходника

```
Commits the RGB weight value for the specified component of the RGB property
```

<a id="sym-126932"></a>

## FCompositePassColorKeyerCustomization::IsRGBWeightEditable

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 50 · prototype

```
bool FCompositePassColorKeyerCustomization::IsRGBWeightEditable(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126916)

Комментарий исходника

```
Gets whether the RGB weight is editable for the  specified component of the RGB property
```

<a id="sym-126933"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightMin

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 53 · prototype

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightMin(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126917)

Комментарий исходника

```
Gets the minimum RGB weight from the property metadata for the  specified component of the RGB property
```

<a id="sym-126934"></a>

## FCompositePassColorKeyerCustomization::GetRGBWeightMax

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 56 · prototype

```
TOptional<float> FCompositePassColorKeyerCustomization::GetRGBWeightMax(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126918)

Комментарий исходника

```
Gets the maximum RGB weight from the property metadata for the  specified component of the RGB property
```

<a id="sym-126935"></a>

## FCompositePassColorKeyerCustomization::GetCaptureButtonVisibility

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 59 · prototype

```
EVisibility FCompositePassColorKeyerCustomization::GetCaptureButtonVisibility() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126919)

Комментарий исходника

```
Gets the visibility state of the 'Capture Clean Plate' button
```

<a id="sym-126936"></a>

## FCompositePassColorKeyerCustomization::IsCaptureButtonEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassColorKeyerCustomization.h, строка 62 · prototype

```
bool FCompositePassColorKeyerCustomization::IsCaptureButtonEnabled() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126920)

Комментарий исходника

```
Gets whether the 'Capture Clean Plate' button is enabled or not
```

<a id="sym-126937"></a>

## FCompositePassMaskingCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositePassMaskingCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositePassMaskingCustomization>()
```

<a id="sym-126938"></a>

## FCompositePassMaskingCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.cpp, строка 21 · function

```
void FCompositePassMaskingCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 21–25

```
23 Записывает в CachedDetailBuilder значение DetailBuilder
24 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-126939"></a>

## FCompositePassMaskingCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.cpp, строка 27 · function

```
void FCompositePassMaskingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 27–40

```
29 Вызывает FCompositePassBaseCustomization::CustomizeDetails(DetailLayout)
31 Объявляет — IDetailCategoryBuilder& CompositeCategory = DetailLayout.EditCategory("Composite", DetailLayout.GetBaseClass()->GetDisplayNameText());
33 Объявляет — const FName MaskTexturePropertyName = GET_MEMBER_NAME_CHECKED(UCompositePassMasking, MaskTexture);
35 Объявляет — TSharedRef<IPropertyHandle> MaskTextureHandle = DetailLayout.GetProperty(MaskTexturePropertyName);
36 Вызывает DetailLayout.HideProperty(MaskTextureHandle)
38 Объявляет — IDetailPropertyRow& MaskTextureRow = CompositeCategory.AddProperty(MaskTextureHandle);
39 Вызывает CustomizeMaskTexturePropertyRow(MaskTextureHandle, MaskTextureRow)
```

<a id="sym-126940"></a>

## FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.cpp, строка 42 · function

```
void FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow(const TSharedPtr<IPropertyHandle> & InPropertyHandle,IDetailPropertyRow & InPropertyRow)
```

AST · строки 42–63

```
44 Объявляет — const TSharedPtr<IDetailLayoutBuilder> PinnedDetailBuilder = CachedDetailBuilder.Pin();
45 Объявляет — const TSharedPtr<FAssetThumbnailPool> ThumbnailPool = PinnedDetailBuilder.IsValid() ? PinnedDetailBuilder->GetThumbnailPool() : nullptr;
47 Операция — InPropertyRow.CustomWidget() .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(InPropertyHandle) .ThumbnailPool(ThumbnailPool) .AllowedClass(UTexture::StaticClass()) .OnShouldFilterAsset_Lambda([Handle = InPropertyHandle.ToSharedRef()](const FAssetData& AssetData) { return CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle); }) ]
```

<a id="sym-126941"></a>

## FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow::__anon161f56bf0102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.cpp, строка 59 · function

```
FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow::__anon161f56bf0102(const FAssetData& AssetData)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [Handle = InPropertyHandle.ToSharedRef()]
60 Возвращает CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle)
```

<a id="sym-126942"></a>

## FCompositePassMaskingCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCompositePassMaskingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126937)

<a id="sym-126943"></a>

## FCompositePassMaskingCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.h, строка 18 · prototype

```
void FCompositePassMaskingCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126938)

<a id="sym-126944"></a>

## FCompositePassMaskingCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.h, строка 19 · prototype

```
void FCompositePassMaskingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126939)

<a id="sym-126945"></a>

## FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositePassMaskingCustomization.h, строка 22 · prototype

```
void FCompositePassMaskingCustomization::CustomizeMaskTexturePropertyRow(const TSharedPtr<IPropertyHandle> & InPropertyHandle,IDetailPropertyRow & InPropertyRow)
```

[Разбор связанной реализации](symbols-0127.md#sym-126940)

<a id="sym-126946"></a>

## FResolutionTypeCustomization::CustomizeHeader

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 23 · function

```
void FResolutionTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 23–77

```
25 Записывает в PropertyHandle значение InPropertyHandle
27 Записывает в XPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, X))
28 Записывает в YPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, Y))
30 Объявляет — FIntPoint InitialResolution = FIntPoint::ZeroValue;
31 Объявляет — FPropertyAccess::Result XResult = XPropertyHandle->GetValue(InitialResolution.X);
32 Объявляет — FPropertyAccess::Result YResult = YPropertyHandle->GetValue(InitialResolution.Y);
34 Объявляет — int32 InitialResolutionIndex = NamedResolutions.IndexOfByPredicate([&InitialResolution](const FNamedResolutionPtr& NamedResolution) { return NamedResolution->Resolution == InitialResolution; });
39 Если (InitialResolutionIndex == INDEX_NONE)
41   Записывает в InitialResolutionIndex значение NamedResolutions.Num() - 1
44 Операция — InHeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(ResolutionComboBox, SComboBox<FNamedResolutionPtr>) .OptionsSource(&NamedResolutions) .OnGenerateWidget_Lambda([](FNamedResolutionPtr InItem) { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InItem->Name) .ToolTipText(InItem->ToolTip); }) .OnSelectionChanged(this, &FResolutionTypeCustomization::SetResolution) .InitiallySelectedItem(NamedResolutions[InitialResolutionIndex]) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FResolutionTypeCustomization::GetResolutionText) ] ]
69 Вызывает InHeaderRow.OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle>) { return ResolutionComboBox->GetSelectedItem() != NamedResolutions[0]; }), FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle>) { ResolutionComboBox->SetSelectedItem(NamedResolutions[0]); })))
```

<a id="sym-126947"></a>

## FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 35 · function

```
FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990102(const FNamedResolutionPtr& NamedResolution)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&InitialResolution]
36 Возвращает NamedResolution->Resolution == InitialResolution
```

<a id="sym-126948"></a>

## FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 54 · function

```
FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990202(FNamedResolutionPtr InItem)
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — []
55 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InItem->Name) .ToolTipText(InItem->ToolTip)
```

<a id="sym-126949"></a>

## FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 71 · function

```
FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990302(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Возвращает ResolutionComboBox->GetSelectedItem() != NamedResolutions[0]
```

<a id="sym-126950"></a>

## FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 74 · function

```
FResolutionTypeCustomization::CustomizeHeader::__anonffd21b990402(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Вызывает ResolutionComboBox->SetSelectedItem(NamedResolutions[0])
```

<a id="sym-126951"></a>

## FResolutionTypeCustomization::CustomizeChildren

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 79 · function

```
void FResolutionTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 79–168

```
81 Операция — InChildBuilder.AddCustomRow(InPropertyHandle->GetPropertyDisplayName()) .NameContent() [ XPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ XPropertyHandle->CreatePropertyValueWidget() ] .ExtensionContent() [ SNew(SButton) .OnClicked_Lambda([this]() { if (LockedAspectRatio.IsSet()) { LockedAspectRatio.Reset(); } else { double AspectRatio; if (GetAspectRatio(AspectRatio)) { LockedAspectRatio = AspectRatio; } } return FReply::Handled(); }) .ContentPadding(FMargin(0, 0, 4, 0)) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this] { return LockedAspectRatio.IsSet() ? FAppStyle::GetBrush(TEXT("Icons.Link")) : FAppStyle::GetBrush(TEXT("Icons.Unlink")); }) .ToolTipText_Lambda([this] { return LockedAspectRatio.IsSet() ? FText::Format(LOCTEXT("LockedAspectRatioTooltipFormat", "Click to unlock Aspect Ratio ({0})"), FText::AsNumber(LockedAspectRatio.GetValue())) : LOCTEXT("UnlockedAspectRatioTooltip", "Click to lock the Aspect Ratio"); }) ] ]
128 Операция — InChildBuilder.AddCustomRow(InPropertyHandle->GetPropertyDisplayName()) .NameContent() [ YPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ YPropertyHandle->CreatePropertyValueWidget() ]
138 Вызывает XPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this] { if (!bSettingNamedResolution) { ResolutionComboBox->SetSelectedItem(NamedResolutions.Last()); } if (LockedAspectRatio.IsSet()) { const double AspectRatio = LockedAspectRatio.GetValue(); if (AspectRatio > UE_SMALL_NUMBER) { SetDimensionFromAspectRatio(XPropertyHandle, YPropertyHandle, 1.0 / AspectRatio); } } }))
156 Вызывает YPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this] { if (!bSettingNamedResolution) { ResolutionComboBox->SetSelectedItem(NamedResolutions.Last()); } if (LockedAspectRatio.IsSet()) { SetDimensionFromAspectRatio(YPropertyHandle, XPropertyHandle, LockedAspectRatio.GetValue()); } }))
```

<a id="sym-126952"></a>

## FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 94 · function

```
FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990502()
```

Лямбда AST · строки 94–109

```
93 Захват лямбды — [this]
95 Если (LockedAspectRatio.IsSet())
97   Вызывает LockedAspectRatio.Reset()
99 Иначе
101   Объявляет — double AspectRatio;
102   Если (GetAspectRatio(AspectRatio))
104     Записывает в LockedAspectRatio значение AspectRatio
108 Возвращает FReply::Handled()
```

<a id="sym-126953"></a>

## FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 116 · function

```
FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990602
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Возвращает LockedAspectRatio.IsSet() ? FAppStyle::GetBrush(TEXT("Icons.Link")) : FAppStyle::GetBrush(TEXT("Icons.Unlink"))
```

<a id="sym-126954"></a>

## FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 120 · function

```
FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990702
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [this]
121 Возвращает LockedAspectRatio.IsSet() ? FText::Format(LOCTEXT("LockedAspectRatioTooltipFormat", "Click to unlock Aspect Ratio ({0})"), FText::AsNumber(LockedAspectRatio.GetValue())) : LOCTEXT("UnlockedAspectRatioTooltip", "Click to lock the Aspect Ratio")
```

<a id="sym-126955"></a>

## FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 139 · function

```
FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990802
```

Лямбда AST · строки 139–154

```
138 Захват лямбды — [this]
140 Если (!bSettingNamedResolution)
142   Вызывает ResolutionComboBox->SetSelectedItem(NamedResolutions.Last())
145 Если (LockedAspectRatio.IsSet())
147   Объявляет — const double AspectRatio = LockedAspectRatio.GetValue();
149   Если (AspectRatio > UE_SMALL_NUMBER)
151     Вызывает SetDimensionFromAspectRatio(XPropertyHandle, YPropertyHandle, 1.0 / AspectRatio)
```

<a id="sym-126956"></a>

## FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990902

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 157 · function

```
FResolutionTypeCustomization::CustomizeChildren::__anonffd21b990902
```

Лямбда AST · строки 157–167

```
156 Захват лямбды — [this]
158 Если (!bSettingNamedResolution)
160   Вызывает ResolutionComboBox->SetSelectedItem(NamedResolutions.Last())
163 Если (LockedAspectRatio.IsSet())
165   Вызывает SetDimensionFromAspectRatio(YPropertyHandle, XPropertyHandle, LockedAspectRatio.GetValue())
```

<a id="sym-126957"></a>

## FResolutionTypeCustomization::GetResolutionText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 170 · function

```
FText FResolutionTypeCustomization::GetResolutionText() const
```

AST · строки 170–197

```
172 Объявляет — FIntPoint Resolution;
173 Объявляет — FPropertyAccess::Result XResult = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, X))->GetValue(Resolution.X);
174 Объявляет — FPropertyAccess::Result YResult = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, Y))->GetValue(Resolution.Y);
176 Если (XResult == FPropertyAccess::Fail || YResult == FPropertyAccess::Fail)
178   Возвращает FText::GetEmpty()
181 Если (XResult == FPropertyAccess::MultipleValues || YResult == FPropertyAccess::MultipleValues)
183   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
186 Объявляет — FNamedResolutionPtr SelectedResolution = ResolutionComboBox->GetSelectedItem();
187 Если (SelectedResolution->Resolution != FIntPoint::ZeroValue)
189   Возвращает SelectedResolution->Name
192 Объявляет — FNumberFormattingOptions FormattingOptions;
193 Записывает в FormattingOptions.UseGrouping значение false
194 Возвращает FText::Format(LOCTEXT("CustomResolutionTextFormat", "Custom - {0}x{1}"), FText::AsNumber(Resolution.X, &FormattingOptions), FText::AsNumber(Resolution.Y, &FormattingOptions))
```

<a id="sym-126958"></a>

## FResolutionTypeCustomization::SetResolution

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 199 · function

```
void FResolutionTypeCustomization::SetResolution(FNamedResolutionPtr InNamedResolution,ESelectInfo::Type SelectInfo)
```

AST · строки 199–207

```
201 Если (InNamedResolution->Resolution != FIntPoint::ZeroValue)
203   Объявляет — TGuardValue<bool> SettingNamedResolution(bSettingNamedResolution, true);
204   Вызывает PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, X))->SetValue(InNamedResolution->Resolution.X)
205   Вызывает PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, Y))->SetValue(InNamedResolution->Resolution.Y)
```

<a id="sym-126959"></a>

## FResolutionTypeCustomization::GetAspectRatio

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 209 · function

```
bool FResolutionTypeCustomization::GetAspectRatio(double & OutAspectRatio) const
```

AST · строки 209–231

```
211 Объявляет — int32 X = 0;
212 Объявляет — int32 Y = 0;
214 Если (XPropertyHandle->GetValue(X) != FPropertyAccess::Success)
216   Возвращает false
219 Если (YPropertyHandle->GetValue(Y) != FPropertyAccess::Success)
221   Возвращает false
224 Если (Y == 0)
226   Возвращает false
229 Записывает в OutAspectRatio значение (double)X / (double)Y
230 Возвращает true
```

<a id="sym-126960"></a>

## FResolutionTypeCustomization::SetDimensionFromAspectRatio

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.cpp, строка 233 · function

```
void FResolutionTypeCustomization::SetDimensionFromAspectRatio(const TSharedPtr<IPropertyHandle> & SrcDimHandle,const TSharedPtr<IPropertyHandle> & DestDimHandle,double AspectRatio)
```

AST · строки 233–254

```
235 Если (bAspectRatioRecursionGuard)
237   Завершает вызов без значения
240 Объявляет — TGuardValue<bool> RecursionGuard(bAspectRatioRecursionGuard, true);
242 Объявляет — int32 SrcDim;
243 Если (SrcDimHandle->GetValue(SrcDim) != FPropertyAccess::Success)
245   Завершает вызов без значения
248 Объявляет — const double ScaledSrcDim = SrcDim * AspectRatio;
251 Объявляет — const int32 DestDim = FMath::RoundToInt(ScaledSrcDim / 2.0) * 2;
253 Вызывает DestDimHandle->SetValue(DestDim)
```

<a id="sym-126961"></a>

## FResolutionTypeCustomization::FNamedResolution::FNamedResolution

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 23 · function

```
FResolutionTypeCustomization::FNamedResolution::FNamedResolution(const FText & InName,const FIntPoint & InResolution,const FText & InToolTip)
```

AST · строки 23–27

```
24 Инициализирует — : Name(InName) , Resolution(InResolution) , ToolTip(InToolTip)
27 Пустое тело функции.
```

<a id="sym-126962"></a>

## FResolutionTypeCustomization::CustomizeHeader

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 33 · prototype

```
void FResolutionTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0127.md#sym-126946)

<a id="sym-126963"></a>

## FResolutionTypeCustomization::CustomizeChildren

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 34 · prototype

```
void FResolutionTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0127.md#sym-126951)

<a id="sym-126964"></a>

## FResolutionTypeCustomization::GetResolutionText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 37 · prototype

```
FText FResolutionTypeCustomization::GetResolutionText() const
```

[Разбор связанной реализации](symbols-0127.md#sym-126957)

<a id="sym-126965"></a>

## FResolutionTypeCustomization::SetResolution

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 38 · prototype

```
void FResolutionTypeCustomization::SetResolution(FNamedResolutionPtr InNamedResolution,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0127.md#sym-126958)

<a id="sym-126966"></a>

## FResolutionTypeCustomization::GetAspectRatio

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 39 · prototype

```
bool FResolutionTypeCustomization::GetAspectRatio(double & OutAspectRatio) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126959)

<a id="sym-126967"></a>

## FResolutionTypeCustomization::SetDimensionFromAspectRatio

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 40 · prototype

```
void FResolutionTypeCustomization::SetDimensionFromAspectRatio(const TSharedPtr<IPropertyHandle> & SrcDimHandle,const TSharedPtr<IPropertyHandle> & DestDimHandle,double AspectRatio)
```

[Разбор связанной реализации](symbols-0127.md#sym-126960)

<a id="sym-126968"></a>

## FResolutionPropertyIdentifier::IsPropertyTypeCustomized

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeRenderTargetResolutionCustomization.h, строка 62 · function

```
bool FResolutionPropertyIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 62–65

```
64 Возвращает PropertyHandle.GetProperty()->GetNameCPP() == TEXT("RenderTargetResolution")
```

<a id="sym-126969"></a>

## FCompositeSkySphereActorCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCompositeSkySphereActorCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCompositeSkySphereActorCustomization>()
```

<a id="sym-126970"></a>

## FCompositeSkySphereActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.cpp, строка 21 · function

```
void FCompositeSkySphereActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 21–25

```
23 Записывает в CachedDetailBuilder значение DetailBuilder
24 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-126971"></a>

## FCompositeSkySphereActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.cpp, строка 27 · function

```
void FCompositeSkySphereActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 27–57

```
29 Вызывает CustomizeSections()
32 Объявляет — IDetailCategoryBuilder& TextureCategory = DetailLayout.EditCategory( TEXT("Texture"), FText::GetEmpty(), ECategoryPriority::Important);
36 Объявляет — TSharedRef<IPropertyHandle> TextureHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, Texture));
38 Операция — TextureCategory.AddProperty(TextureHandle).CustomWidget() .NameContent() [ TextureHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(TextureHandle) .ThumbnailPool(CachedDetailBuilder.IsValid() ? CachedDetailBuilder.Pin()->GetThumbnailPool() : nullptr) .AllowedClass(UTexture::StaticClass()) .OnShouldFilterAsset_Lambda([Handle = TextureHandle](const FAssetData& AssetData) { return CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle); }) ]
55 Вызывает TextureCategory.AddProperty( DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, TextureParameterName)))
```

<a id="sym-126972"></a>

## FCompositeSkySphereActorCustomization::CustomizeDetails::__anon3f6f16750102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.cpp, строка 50 · function

```
FCompositeSkySphereActorCustomization::CustomizeDetails::__anon3f6f16750102(const FAssetData& AssetData)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [Handle = TextureHandle]
51 Возвращает CompositeCustomizationHelpers::ShouldFilterAssetByAllowedClasses(AssetData, Handle)
```

<a id="sym-126973"></a>

## FCompositeSkySphereActorCustomization::CustomizeSections

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.cpp, строка 59 · function

```
void FCompositeSkySphereActorCustomization::CustomizeSections()
```

AST · строки 59–158

```
61 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
63 Объявляет — const FName ClassName = ACompositeSkySphereActor::StaticClass()->GetFName();
67 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("General"), LOCTEXT("SectionGeneral", "General"));
69 Вызывает Section->AddCategory(TEXT("Texture"))
70 Вызывает Section->AddCategory(TEXT("Ray Tracing"))
73 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Light"), LOCTEXT("SectionLight", "Light"));
75 Вызывает Section->AddCategory(TEXT("Light"))
78 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Materials"), LOCTEXT("SectionMaterials", "Materials"));
80 Вызывает Section->AddCategory(TEXT("Materials"))
83 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Ray Tracing"), LOCTEXT("SectionRayTracing", "Ray Tracing"));
85 Вызывает Section->AddCategory(TEXT("Ray Tracing"))
88 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Static Mesh"), LOCTEXT("SectionStaticMesh", "Static Mesh"));
90 Вызывает Section->AddCategory(TEXT("Static Mesh"))
93 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Texture"), LOCTEXT("SectionTexture", "Texture"));
95 Вызывает Section->AddCategory(TEXT("Texture"))
102 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Actor"), LOCTEXT("SectionActorSuppress", "Actor"));
104 Вызывает Section->RemoveCategory(TEXT("Actor"))
107 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Misc"), LOCTEXT("SectionMiscSuppress", "Misc"));
109 Вызывает Section->RemoveCategory(TEXT("Asset User Data"))
110 Вызывает Section->RemoveCategory(TEXT("Cooking"))
111 Вызывает Section->RemoveCategory(TEXT("Input"))
112 Вызывает Section->RemoveCategory(TEXT("Navigation"))
113 Вызывает Section->RemoveCategory(TEXT("Performance"))
114 Вызывает Section->RemoveCategory(TEXT("Replication"))
115 Вызывает Section->RemoveCategory(TEXT("Tags"))
118 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Streaming"), LOCTEXT("SectionStreamingSuppress", "Streaming"));
120 Вызывает Section->RemoveCategory(TEXT("Data Layers"))
121 Вызывает Section->RemoveCategory(TEXT("HLOD"))
122 Вызывает Section->RemoveCategory(TEXT("World Partition"))
126 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Rendering"), LOCTEXT("SectionRenderingSuppress", "Rendering"));
128 Вызывает Section->RemoveCategory(TEXT("Lighting"))
129 Вызывает Section->RemoveCategory(TEXT("Lightmass"))
130 Вызывает Section->RemoveCategory(TEXT("Materials"))
131 Вызывает Section->RemoveCategory(TEXT("Mobile"))
132 Вызывает Section->RemoveCategory(TEXT("Ray Tracing"))
133 Вызывает Section->RemoveCategory(TEXT("Path Tracing"))
134 Вызывает Section->RemoveCategory(TEXT("Rendering"))
135 Вызывает Section->RemoveCategory(TEXT("Texture Streaming"))
136 Вызывает Section->RemoveCategory(TEXT("Virtual Texture"))
137 Вызывает Section->RemoveCategory(TEXT("Material Parameters"))
138 Вызывает Section->RemoveCategory(TEXT("Mesh Painting"))
140 Вызывает Section->RemoveCategory(TEXT("Light"))
141 Вызывает Section->RemoveCategory(TEXT("Atmosphere and Cloud"))
142 Вызывает Section->RemoveCategory(TEXT("Distance Field Ambient Occlusion"))
146 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("LOD"), LOCTEXT("SectionLODSuppress", "LOD"));
148 Вызывает Section->RemoveCategory(TEXT("HLOD"))
149 Вызывает Section->RemoveCategory(TEXT("LOD"))
153 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection( ClassName, TEXT("Physics"), LOCTEXT("SectionPhysicsSuppress", "Physics"));
155 Вызывает Section->RemoveCategory(TEXT("Collision"))
156 Вызывает Section->RemoveCategory(TEXT("Physics"))
```

<a id="sym-126974"></a>

## FCompositeSkySphereActorCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FCompositeSkySphereActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126969)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126975"></a>

## FCompositeSkySphereActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.h, строка 27 · prototype

```
void FCompositeSkySphereActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0127.md#sym-126970)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-126976"></a>

## FCompositeSkySphereActorCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.h, строка 28 · prototype

```
void FCompositeSkySphereActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126971)

<a id="sym-126977"></a>

## FCompositeSkySphereActorCustomization::CustomizeSections

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeSkySphereActorCustomization.h, строка 33 · prototype

```
void FCompositeSkySphereActorCustomization::CustomizeSections()
```

[Разбор связанной реализации](symbols-0127.md#sym-126973)

Комментарий исходника

```
Registers section filter pills via FPropertyEditorModule::FindOrCreateSection.
```

<a id="sym-126978"></a>

## FCompositeViewProjectionComponentCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeViewProjectionComponentCustomization.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FCompositeViewProjectionComponentCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FCompositeViewProjectionComponentCustomization>()
```

<a id="sym-126979"></a>

## FCompositeViewProjectionComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeViewProjectionComponentCustomization.cpp, строка 16 · function

```
void FCompositeViewProjectionComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 16–20

```
18 Объявляет — TSharedPtr<IPropertyHandle> CameraActorHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCompositeViewProjectionComponent, CameraActor));
19 Вызывает CompositeCustomizationHelpers::CustomizeCameraActorProperty(DetailLayout, CameraActorHandle)
```

<a id="sym-126980"></a>

## FCompositeViewProjectionComponentCustomization::MakeInstance

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeViewProjectionComponentCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FCompositeViewProjectionComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0127.md#sym-126978)

Комментарий исходника

```
Makes a new instance of the details customization
```

<a id="sym-126981"></a>

## FCompositeViewProjectionComponentCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Customizations/CompositeViewProjectionComponentCustomization.h, строка 17 · prototype

```
void FCompositeViewProjectionComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0127.md#sym-126979)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-126982"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetParentObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 23 · function

```
UObject * UE::Sequencer::FCompositeActorObjectSchema::GetParentObject(UObject * Object) const
```

AST · строки 23–49

```
25 Если (!Object)
27   Возвращает nullptr
31 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
33   Возвращает Component->GetOwner()
37 Если (Object->IsA<UCompositeLayerBase>())
39   Возвращает Object->GetTypedOuter<ACompositeActor>()
43 Если (Object->IsA<UCompositePassBase>())
45   Возвращает Object->GetTypedOuter<UCompositeLayerBase>()
48 Возвращает nullptr
```

<a id="sym-126983"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetRelevancy

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 51 · function

```
FObjectSchemaRelevancy UE::Sequencer::FCompositeActorObjectSchema::GetRelevancy(const UObject * InObject) const
```

AST · строки 51–85

```
53 Если (!InObject)
55   Возвращает FObjectSchemaRelevancy()
60 Если (InObject->IsA<ACompositeActor>())
62   Возвращает FObjectSchemaRelevancy(ACompositeActor::StaticClass())
66 Если (const UActorComponent* Component = Cast<UActorComponent>(InObject))
68   Если (Component->GetOwner() && Component->GetOwner()->IsA<ACompositeActor>())
70     Возвращает FObjectSchemaRelevancy(UActorComponent::StaticClass(), 1)
74 Если (InObject->IsA<UCompositeLayerBase>())
76   Возвращает FObjectSchemaRelevancy(UCompositeLayerBase::StaticClass(), 1)
79 Если (InObject->IsA<UCompositePassBase>())
81   Возвращает FObjectSchemaRelevancy(UCompositePassBase::StaticClass(), 1)
84 Возвращает FObjectSchemaRelevancy()
```

<a id="sym-126984"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetPrettyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 87 · function

```
FText UE::Sequencer::FCompositeActorObjectSchema::GetPrettyName(const UObject * Object) const
```

AST · строки 87–110

```
89 Если (!Object)
91   Возвращает FText::GetEmpty()
94 Если (const AActor* Actor = Cast<AActor>(Object))
96   Возвращает FText::FromString(Actor->GetActorLabel())
100 Если (const UCompositePassBase* Pass = Cast<UCompositePassBase>(Object))
102   Объявляет — const FString Name = Pass->GetDisplayName();
103   Если (!Name.IsEmpty())
105     Возвращает FText::FromString(Name)
109 Возвращает Object->GetClass()->GetDisplayNameText()
```

<a id="sym-126985"></a>

## UE::Sequencer::FCompositeActorObjectSchema::ExtendObjectBindingMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 112 · function

```
TSharedPtr<FExtender> UE::Sequencer::FCompositeActorObjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> CommandList,TWeakPtr<ISequencer> WeakSequencer,TArrayView<UObject * const> ContextSensitiveObjects) const
```

AST · строки 112–162

```
118 Объявляет — TArray<ACompositeActor*> Actors;
119 Перебор — for (UObject* Object : ContextSensitiveObjects)
121   Если (ACompositeActor* Actor = Cast<ACompositeActor>(Object))
123     Вызывает Actors.Add(Actor)
127 Если (Actors.Num() > 0)
129   Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
130   Вызывает Extender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FCompositeActorObjectSchema::HandleActorTrackMenu, WeakSequencer, Actors))
136   Возвращает Extender
140 Объявляет — TArray<UCompositeLayerBase*> Layers;
141 Перебор — for (UObject* Object : ContextSensitiveObjects)
143   Если (UCompositeLayerBase* Layer = Cast<UCompositeLayerBase>(Object))
145     Вызывает Layers.Add(Layer)
149 Если (Layers.Num() > 0)
151   Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
152   Вызывает Extender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FCompositeActorObjectSchema::HandleLayerTrackMenu, WeakSequencer, Layers))
158   Возвращает Extender
161 Возвращает nullptr
```

<a id="sym-126986"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 164 · function

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu(FMenuBuilder & MenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<ACompositeActor * > Actors) const
```

AST · строки 164–267

```
169 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
170 Если (!Sequencer)
172   Завершает вызов без значения
176 Вызывает MenuBuilder.BeginSection("CompositeLayers", LOCTEXT("CompositeLayersSection", "Composite Layers"))
178 Перебор — for (ACompositeActor* Actor : Actors)
180   Объявляет — TArray<UCompositeLayerBase*> Layers = Actor->GetCompositeLayers();
181   Перебор — for (UCompositeLayerBase* Layer : Layers)
183     Если (!Layer)
185       Переходит к следующей итерации — continue;
188     Если (Sequencer->GetHandleToObject(Layer, false).IsValid())
190       Переходит к следующей итерации — continue;
193     Объявляет — FText DisplayName;
194     Объявляет — const FString LayerName = Layer->GetDisplayName();
195     Если (!LayerName.IsEmpty())
197       Записывает в DisplayName значение FText::FromString(LayerName)
199     Иначе
201       Записывает в DisplayName значение Layer->GetClass()->GetDisplayNameText()
204     Объявляет — FUIAction Action(FExecuteAction::CreateRaw( this, &FCompositeActorObjectSchema::HandleAddLayerExecute, TWeakObjectPtr<UCompositeLayerBase>(Layer), WeakSequencer));
208     Вызывает MenuBuilder.AddMenuEntry( DisplayName, FText::Format(LOCTEXT("AddLayerTooltip", "Add {0} to Sequencer"), DisplayName), FSlateIcon(), Action)
216 Вызывает MenuBuilder.EndSection()
219 Вызывает MenuBuilder.BeginSection("Components", LOCTEXT("ComponentsSection", "Components"))
221 Операция — struct FComponentEntry { FString DisplayString; UActorComponent* Component; }
227 Объявляет — TArray<FComponentEntry> ComponentEntries;
229 Перебор — for (ACompositeActor* Actor : Actors)
231   Перебор — for (UActorComponent* Component : Actor->GetComponents())
233     Если (!Component || Component->IsVisualizationComponent())
235       Переходит к следующей итерации — continue;
238     Если (Sequencer->GetHandleToObject(Component, false).IsValid())
240       Переходит к следующей итерации — continue;
243     Вызывает ComponentEntries.Add({ Component->GetName(), Component })
247 Вызывает ComponentEntries.Sort([](const FComponentEntry& A, const FComponentEntry& B) { return A.DisplayString < B.DisplayString; })
252 Перебор — for (const FComponentEntry& Entry : ComponentEntries)
254   Объявляет — FUIAction Action(FExecuteAction::CreateRaw( this, &FCompositeActorObjectSchema::HandleAddComponentExecute, TWeakObjectPtr<UActorComponent>(Entry.Component), WeakSequencer));
258   Объявляет — FText Label = FText::FromString(Entry.DisplayString);
259   Вызывает MenuBuilder.AddMenuEntry( Label, FText::Format(LOCTEXT("AddComponentTooltip", "Add {0}"), Label), FSlateIcon(), Action)
266 Вызывает MenuBuilder.EndSection()
```

<a id="sym-126987"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu::__anona4bbb4850102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 248 · function

```
UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu::__anona4bbb4850102(const FComponentEntry& A, const FComponentEntry& B)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — []
249 Возвращает A.DisplayString < B.DisplayString
```

<a id="sym-126988"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleLayerTrackMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 269 · function

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleLayerTrackMenu(FMenuBuilder & MenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<UCompositeLayerBase * > Layers) const
```

AST · строки 269–341

```
274 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
275 Если (!Sequencer)
277   Завершает вызов без значения
280 Вызывает MenuBuilder.BeginSection("CompositePasses", LOCTEXT("CompositePassesSection", "Composite Passes"))
282 Перебор — for (UCompositeLayerBase* Layer : Layers)
284   Цикл — for (TFieldIterator<FArrayProperty> PropIt(Layer->GetClass()); PropIt; ++PropIt)
286     Объявляет — FArrayProperty* ArrayProp = *PropIt;
287     Объявляет — FObjectPropertyBase* InnerProp = CastField<FObjectPropertyBase>(ArrayProp->Inner);
289     Если (!InnerProp || !InnerProp->PropertyClass->IsChildOf(UCompositePassBase::StaticClass()))
291       Переходит к следующей итерации — continue;
294     Если (InnerProp->PropertyClass->IsChildOf(UCompositeLayerBase::StaticClass()))
296       Переходит к следующей итерации — continue;
299     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(Layer));
301     Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
303       Объявляет — UObject* Element = InnerProp->GetObjectPropertyValue(ArrayHelper.GetElementPtr(Index));
304       Объявляет — UCompositePassBase* Pass = Cast<UCompositePassBase>(Element);
306       Если (!Pass || Pass->IsA<UCompositeLayerBase>())
308         Переходит к следующей итерации — continue;
311       Если (Sequencer->GetHandleToObject(Pass, false).IsValid())
313         Переходит к следующей итерации — continue;
316       Объявляет — FText DisplayName;
317       Объявляет — const FString PassName = Pass->GetDisplayName();
318       Если (!PassName.IsEmpty())
320         Записывает в DisplayName значение FText::FromString(PassName)
322       Иначе
324         Записывает в DisplayName значение Pass->GetClass()->GetDisplayNameText()
327       Объявляет — FUIAction Action(FExecuteAction::CreateRaw( this, &FCompositeActorObjectSchema::HandleAddPassExecute, TWeakObjectPtr<UCompositePassBase>(Pass), WeakSequencer));
331       Вызывает MenuBuilder.AddMenuEntry( DisplayName, FText::Format(LOCTEXT("AddPassTooltip", "Add {0} to Sequencer"), DisplayName), FSlateIcon(), Action)
340 Вызывает MenuBuilder.EndSection()
```

<a id="sym-126989"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddLayerExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 343 · function

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddLayerExecute(TWeakObjectPtr<UCompositeLayerBase> Layer,TWeakPtr<ISequencer> WeakSequencer) const
```

AST · строки 343–355

```
347 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
348 Если (!Sequencer || !Layer.IsValid())
350   Завершает вызов без значения
353 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCompositeLayer", "Add Composite Layer"));
354 Вызывает Sequencer->GetHandleToObject(Layer.Get())
```

<a id="sym-126990"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddPassExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 357 · function

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddPassExecute(TWeakObjectPtr<UCompositePassBase> Pass,TWeakPtr<ISequencer> WeakSequencer) const
```

AST · строки 357–369

```
361 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
362 Если (!Sequencer || !Pass.IsValid())
364   Завершает вызов без значения
367 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCompositePass", "Add Composite Pass"));
368 Вызывает Sequencer->GetHandleToObject(Pass.Get())
```

<a id="sym-126991"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddComponentExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.cpp, строка 371 · function

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddComponentExecute(TWeakObjectPtr<UActorComponent> Component,TWeakPtr<ISequencer> WeakSequencer) const
```

AST · строки 371–383

```
375 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
376 Если (!Sequencer || !Component.IsValid())
378   Завершает вызов без значения
381 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddComponent", "Add Component"));
382 Вызывает Sequencer->GetHandleToObject(Component.Get())
```

<a id="sym-126992"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetParentObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 29 · prototype

```
UObject * UE::Sequencer::FCompositeActorObjectSchema::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126982)

Комментарий исходника

```
~ Begin IObjectSchema
```

<a id="sym-126993"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetRelevancy

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 30 · prototype

```
FObjectSchemaRelevancy UE::Sequencer::FCompositeActorObjectSchema::GetRelevancy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126983)

<a id="sym-126994"></a>

## UE::Sequencer::FCompositeActorObjectSchema::ExtendObjectBindingMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 31 · prototype

```
TSharedPtr<FExtender> UE::Sequencer::FCompositeActorObjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> CommandList,TWeakPtr<ISequencer> WeakSequencer,TArrayView<UObject * const> ContextSensitiveObjects) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126985)

<a id="sym-126995"></a>

## UE::Sequencer::FCompositeActorObjectSchema::GetPrettyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 32 · prototype

```
FText UE::Sequencer::FCompositeActorObjectSchema::GetPrettyName(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126984)

<a id="sym-126996"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 37 · prototype

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleActorTrackMenu(FMenuBuilder & MenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<ACompositeActor * > Actors) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126986)

Комментарий исходника

```
Populates the actor-level track menu with composite layers and actor components not yet bound in Sequencer.
```

<a id="sym-126997"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleLayerTrackMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 40 · prototype

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleLayerTrackMenu(FMenuBuilder & MenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<UCompositeLayerBase * > Layers) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126988)

Комментарий исходника

```
Populates the layer-level track menu with composite passes (from all pass arrays) not yet bound in Sequencer.
```

<a id="sym-126998"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddLayerExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 43 · prototype

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddLayerExecute(TWeakObjectPtr<UCompositeLayerBase> Layer,TWeakPtr<ISequencer> WeakSequencer) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126989)

Комментарий исходника

```
Creates a possessable binding for a composite layer in a scoped undo transaction.
```

<a id="sym-126999"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddPassExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 46 · prototype

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddPassExecute(TWeakObjectPtr<UCompositePassBase> Pass,TWeakPtr<ISequencer> WeakSequencer) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126990)

Комментарий исходника

```
Creates a possessable binding for a composite pass in a scoped undo transaction.
```

<a id="sym-127000"></a>

## UE::Sequencer::FCompositeActorObjectSchema::HandleAddComponentExecute

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeActorObjectSchema.h, строка 49 · prototype

```
void UE::Sequencer::FCompositeActorObjectSchema::HandleAddComponentExecute(TWeakObjectPtr<UActorComponent> Component,TWeakPtr<ISequencer> WeakSequencer) const
```

[Разбор связанной реализации](symbols-0127.md#sym-126991)

Комментарий исходника

```
Creates a possessable binding for an actor component in a scoped undo transaction.
```

