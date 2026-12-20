# Записи 829001–830000

[По модулям](README.md) · [Предыдущий том](symbols-0829.md) · [Следующий том](symbols-0831.md)

<a id="sym-829001"></a>

## UE::Avalanche::FTickerSceneProxy::DrawArrowElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 164 · function

```
void UE::Avalanche::FTickerSceneProxy::DrawArrowElement(FMeshElementCollector & InCollector,int32 InViewIndex,const FMatrix & InLocalToWorld,FMaterialRenderProxy * InMaterialRenderProxy) const
```

AST · строки 164–197

```
166 Объявляет — FMeshBatch& Mesh = InCollector.AllocateMesh();
167 Записывает в Mesh.bWireframe значение false
168 Записывает в Mesh.VertexFactory значение &ArrowVertexFactory
169 Записывает в Mesh.MaterialRenderProxy значение InMaterialRenderProxy
170 Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
171 Записывает в Mesh.Type значение PT_TriangleList
172 Записывает в Mesh.DepthPriorityGroup значение SDPG_World
173 Записывает в Mesh.bCanApplyViewModeOverrides значение false
175 Объявляет — constexpr bool bShouldReceiveDecals = false;
176 Объявляет — constexpr bool bHasPrecomputedVolumetricLightmap = false;
178 Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = InCollector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
179 Вызывает DynamicPrimitiveUniformBuffer.Set(InCollector.GetRHICommandList() , InLocalToWorld , InLocalToWorld , GetBounds() , GetLocalBounds() , bShouldReceiveDecals , bHasPrecomputedVolumetricLightmap , AlwaysHasVelocity())
188 Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
189 Записывает в BatchElement.IndexBuffer значение &ArrowIndexBuffer
190 Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
191 Записывает в BatchElement.FirstIndex значение 0
192 Записывает в BatchElement.NumPrimitives значение ArrowIndexBuffer.Indices.Num() / 3
193 Записывает в BatchElement.MinVertexIndex значение 0
194 Записывает в BatchElement.MaxVertexIndex значение ArrowVertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
196 Вызывает InCollector.AddMesh(InViewIndex, Mesh)
```

<a id="sym-829002"></a>

## UE::Avalanche::FTickerSceneProxy::DrawEndPlaneElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 199 · function

```
void UE::Avalanche::FTickerSceneProxy::DrawEndPlaneElement(FMeshElementCollector & InCollector,int32 InViewIndex,const FMatrix & InLocalToWorld,FMaterialRenderProxy * InMaterialRenderProxy) const
```

AST · строки 199–232

```
201 Объявляет — FMeshBatch& Mesh = InCollector.AllocateMesh();
202 Записывает в Mesh.bWireframe значение true
203 Записывает в Mesh.VertexFactory значение &EndPlaneVertexFactory
204 Записывает в Mesh.MaterialRenderProxy значение InMaterialRenderProxy
205 Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
206 Записывает в Mesh.Type значение PT_TriangleList
207 Записывает в Mesh.DepthPriorityGroup значение SDPG_World
208 Записывает в Mesh.bCanApplyViewModeOverrides значение false
210 Объявляет — constexpr bool bShouldReceiveDecals = false;
211 Объявляет — constexpr bool bHasPrecomputedVolumetricLightmap = false;
213 Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = InCollector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
214 Вызывает DynamicPrimitiveUniformBuffer.Set(InCollector.GetRHICommandList() , InLocalToWorld , InLocalToWorld , GetBounds() , GetLocalBounds() , bShouldReceiveDecals , bHasPrecomputedVolumetricLightmap , AlwaysHasVelocity())
223 Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
224 Записывает в BatchElement.IndexBuffer значение &EndPlaneIndexBuffer
225 Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
226 Записывает в BatchElement.FirstIndex значение 0
227 Записывает в BatchElement.NumPrimitives значение EndPlaneIndexBuffer.Indices.Num() / 3
228 Записывает в BatchElement.MinVertexIndex значение 0
229 Записывает в BatchElement.MaxVertexIndex значение EndPlaneVertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
231 Вызывает InCollector.AddMesh(InViewIndex, Mesh)
```

<a id="sym-829003"></a>

## UE::Avalanche::FTickerSceneProxy::FTickerSceneProxy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 18 · prototype

```
UE::Avalanche::FTickerSceneProxy::FTickerSceneProxy(UAvaTickerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0829.md#sym-828992)

<a id="sym-829004"></a>

## UE::Avalanche::FTickerSceneProxy::GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 23 · prototype

```
SIZE_T UE::Avalanche::FTickerSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828994)

Комментарий исходника

```
~ Begin FPrimitiveSceneProxy
```

<a id="sym-829005"></a>

## UE::Avalanche::FTickerSceneProxy::GetDynamicMeshElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 24 · prototype

```
void UE::Avalanche::FTickerSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & InViews,const FSceneViewFamily & InViewFamily,uint32 InVisibilityMap,FMeshElementCollector & InCollector) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828995)

<a id="sym-829006"></a>

## UE::Avalanche::FTickerSceneProxy::GetViewRelevance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 25 · prototype

```
FPrimitiveViewRelevance UE::Avalanche::FTickerSceneProxy::GetViewRelevance(const FSceneView * InView) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828996)

<a id="sym-829007"></a>

## UE::Avalanche::FTickerSceneProxy::GetMemoryFootprint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 26 · prototype

```
uint32 UE::Avalanche::FTickerSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828997)

<a id="sym-829008"></a>

## UE::Avalanche::FTickerSceneProxy::GetAllocatedSize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 27 · prototype

```
uint32 UE::Avalanche::FTickerSceneProxy::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828998)

<a id="sym-829009"></a>

## UE::Avalanche::FTickerSceneProxy::BuildArrowMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 31 · prototype

```
void UE::Avalanche::FTickerSceneProxy::BuildArrowMesh()
```

[Разбор связанной реализации](symbols-0829.md#sym-828999)

<a id="sym-829010"></a>

## UE::Avalanche::FTickerSceneProxy::BuildEndPlaneMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 33 · prototype

```
void UE::Avalanche::FTickerSceneProxy::BuildEndPlaneMesh()
```

[Разбор связанной реализации](symbols-0829.md#sym-829000)

<a id="sym-829011"></a>

## UE::Avalanche::FTickerSceneProxy::DrawArrowElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 36 · prototype

```
void UE::Avalanche::FTickerSceneProxy::DrawArrowElement(FMeshElementCollector & InCollector,int32 InViewIndex,const FMatrix & InLocalToWorld,FMaterialRenderProxy * InMaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829001)

Комментарий исходника

```
Gets the dynamic mesh element for the start arrow
```

<a id="sym-829012"></a>

## UE::Avalanche::FTickerSceneProxy::DrawEndPlaneElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.h, строка 39 · prototype

```
void UE::Avalanche::FTickerSceneProxy::DrawEndPlaneElement(FMeshElementCollector & InCollector,int32 InViewIndex,const FMatrix & InLocalToWorld,FMaterialRenderProxy * InMaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829002)

Комментарий исходника

```
Gets the dynamic mesh element for the ending plane
```

<a id="sym-829013"></a>

## UE::Ava::MaterialHasParameter

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Materials/AvaMaterialUtils.cpp, строка 10 · function

```
bool UE::Ava::MaterialHasParameter(const UMaterialInterface & InMaterial,const FName InParameterName,const EMaterialParameterType InParameterType)
```

Границы Ctags · строки 10–34

```
12 Объявляет — FMaterialParameterMetadata Unused;
14 Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
15 Объявляет — TArray<FGuid> ParameterIds;
16 Вызывает InMaterial.GetAllParameterInfoOfType(InParameterType, ParameterInfos, ParameterIds)
18 Если (ParameterInfos.IsEmpty())
20   Возвращает false
23 Объявляет — const int32 FoundParameterIdx = ParameterInfos.IndexOfByPredicate([InParameterName](const FMaterialParameterInfo& InParameterInfo) { return InParameterInfo.Name == InParameterName; });
28 Если (ParameterIds.IsValidIndex(FoundParameterIdx))
30   Возвращает ParameterIds[FoundParameterIdx].IsValid()
33 Возвращает false
```

<a id="sym-829014"></a>

## UE::Ava::MaterialHasParameter::__anon02ec30bb0102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Materials/AvaMaterialUtils.cpp, строка 24 · function

```
UE::Ava::MaterialHasParameter::__anon02ec30bb0102(const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [InParameterName]
25 Возвращает InParameterInfo.Name == InParameterName
```

<a id="sym-829015"></a>

## UE::Ava::MaterialHasParameters

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Materials/AvaMaterialUtils.cpp, строка 36 · function

```
bool UE::Ava::MaterialHasParameters(const UMaterialInterface & InMaterial,const TConstArrayView<TPair<FName,EMaterialParameterType>> InParameters,TArray<FString> & OutMissingParameters)
```

Границы Ctags · строки 36–51

```
38 Вызывает OutMissingParameters.Reserve(InParameters.Num())
40 Объявляет — bool bHasAllRequiredParameters = true;
41 Перебор — for (const TPair<FName, EMaterialParameterType>& Parameter : InParameters)
43   Если (!MaterialHasParameter(InMaterial, Parameter.Key, Parameter.Value))
45     Записывает в bHasAllRequiredParameters значение false
46     Вызывает OutMissingParameters.Add(Parameter.Key.ToString())
50 Возвращает bHasAllRequiredParameters
```

<a id="sym-829016"></a>

## UAvaRCSequenceBehaviorNode::UAvaRCSequenceBehaviorNode

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/RemoteControl/AvaRCSequenceBehaviorNode.cpp, строка 13 · function

```
UAvaRCSequenceBehaviorNode::UAvaRCSequenceBehaviorNode()
```

AST · строки 13–17

```
15 Записывает в DisplayName значение LOCTEXT("DisplayName", "Motion Design Sequence")
16 Записывает в BehaviorDescription значение LOCTEXT("Description", "Performs a specified action to Motion Design Sequences (Play, Stop, etc)")
```

<a id="sym-829017"></a>

## UAvaRCSequenceBehaviorNode::Execute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/RemoteControl/AvaRCSequenceBehaviorNode.cpp, строка 19 · function

```
bool UAvaRCSequenceBehaviorNode::Execute(URCBehaviour * InBehavior) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-829018"></a>

## UAvaRCSequenceBehaviorNode::IsSupported

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/RemoteControl/AvaRCSequenceBehaviorNode.cpp, строка 24 · function

```
bool UAvaRCSequenceBehaviorNode::IsSupported(URCBehaviour * InBehavior) const
```

AST · строки 24–30

```
27 Возвращает InBehavior && InBehavior->IsA<UAvaRCSequenceBehavior>() && InBehavior->GetTypedOuter<ULevel>()
```

<a id="sym-829019"></a>

## UAvaRCSequenceBehaviorNode::OnPassed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/RemoteControl/AvaRCSequenceBehaviorNode.cpp, строка 32 · function

```
void UAvaRCSequenceBehaviorNode::OnPassed(URCBehaviour * InBehavior) const
```

AST с фрагментами · строки 32–77

```
34 Объявляет — ULevel* const Level = InBehavior ? InBehavior->GetTypedOuter<ULevel>() : nullptr;
35 Если (!Level)
37   Вызывает UE_LOGF(LogAva, Error, "Sequence behavior failed. Behavior node %ls could not find a valid outer level.", *GetFullName())
41 Объявляет — const UAvaSequenceSubsystem* const SequenceSubsystem = UAvaSequenceSubsystem::Get(Level);
42 Если (!SequenceSubsystem)
44   Вызывает UE_LOGF(LogAva, Error, "Sequence behavior failed. Behavior node %ls could not find a valid sequence subsystem.", *GetFullName())
48 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = SequenceSubsystem->FindPlaybackObject(Level);
49 Если (!PlaybackObject)
51   Вызывает UE_LOGF(LogAva, Error, "Sequence behavior failed. Behavior node %ls could not find a valid playback object.", *GetFullName())
52   Завершает вызов без значения
55 Выбор ветви — switch (SequenceAction)
57   Ветка EAvaSequenceActionType::Play
58     Вызывает PlaybackObject->PlaySequencesByLabel(SequenceName.Name, PlaySettings)
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EAvaSequenceActionType::Continue
62     Вызывает PlaybackObject->ContinueSequencesByLabel(SequenceName.Name)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка EAvaSequenceActionType::Pause
66     Вызывает PlaybackObject->PauseSequencesByLabel(SequenceName.Name)
67     Выходит из ближайшего цикла или switch — break;
69   Ветка EAvaSequenceActionType::Stop
70     Вызывает PlaybackObject->StopSequencesByLabel(SequenceName.Name)
71     Выходит из ближайшего цикла или switch — break;
73   Ветка default
74     Вызывает UE_LOGF(LogAva, Error, "Sequence behavior failed. Behavior node %ls does not have a valid sequence action.", *GetFullName())
```

<a id="sym-829020"></a>

## UAvaRCSequenceBehaviorNode::GetBehaviourClass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/RemoteControl/AvaRCSequenceBehaviorNode.cpp, строка 79 · function

```
UClass * UAvaRCSequenceBehaviorNode::GetBehaviourClass() const
```

Возвращает результат UAvaRCSequenceBehavior::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает UAvaRCSequenceBehavior::StaticClass()
```

<a id="sym-829021"></a>

## FindOrAddGizmoComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 14 · function

```
UAvaGizmoComponent * FindOrAddGizmoComponent(AActor * InActor)
```

AST · строки 14–31

```
16 Объявляет — UAvaGizmoComponent* Component = InActor->GetComponentByClass<UAvaGizmoComponent>();
17 Если (!Component)
19   Записывает в Component значение NewObject<UAvaGizmoComponent>( InActor , UAvaGizmoComponent::StaticClass() , MakeUniqueObjectName(InActor, UAvaGizmoComponent::StaticClass()) , RF_Transactional)
25   Вызывает InActor->AddInstanceComponent(Component)
26   Вызывает Component->OnComponentCreated()
27   Вызывает Component->RegisterComponent()
30 Возвращает Component
```

<a id="sym-829022"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 33 · prototype

```
END_DEFINE_SPEC(FAvalancheGizmoComponentSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-829023"></a>

## FAvalancheGizmoComponentSpec::Define

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 35 · function

```
void FAvalancheGizmoComponentSpec::Define()
```

AST · строки 35–145

```
37 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors })
44 Вызывает AfterEach([this] { TestUtils->Destroy(); })
49 Вызывает Describe("When a non-mesh Actor has an AvaGizmoComponent added to it", [this] { It("Logs a warning that the owning actor has no supported components", [this] { AActor* EmptyActor = TestUtils->SpawnActor<AActor>(); AddExpectedMessage(TEXT("doesn't contain any components applicable"), ELogVerbosity::Warning); FindOrAddGizmoComponent(EmptyActor); }); })
61 Вызывает Describe("When a mesh Actor has an AvaGizmoComponent added to it", [this] { Describe("When HiddenInGame == true, bIsGizmoEnabled == true", [this] { It("SMC HiddenInGame is true", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); }); Describe("When HiddenInGame == true, bIsGizmoEnabled == false", [this] { It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); GizmoComponent->SetGizmoEnabled(false); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); }); })
95 Вызывает Describe("When a mesh Actor has an AvaGizmoComponent removed from it", [this] { Describe("When HiddenInGame == true, bIsGizmoEnabled == true", [this] { It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); StaticMeshActor->RemoveInstanceComponent(GizmoComponent); GizmoComponent->DestroyComponent(); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); }); })
118 Вызывает Describe("When a mesh Actor is destroyed that had an AvaGizmoComponent added to it", [this] { Describe("When bIsGizmoEnabled == true", [this] { It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); FindOrAddGizmoComponent(StaticMeshActor); StaticMeshActor->Destroy(); }); }); Describe("When bIsGizmoEnabled == false", [this] { It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetGizmoEnabled(false); StaticMeshActor->Destroy(); }); }); })
```

<a id="sym-829024"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 38 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0102
```

Лямбда AST · строки 38–42

```
37 Захват лямбды — [this]
39 Вызывает TestUtils->Init()
```

<a id="sym-829025"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0202

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 45 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0202
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Вызывает TestUtils->Destroy()
```

<a id="sym-829026"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0302

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 50 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0302
```

Лямбда AST · строки 50–59

```
49 Захват лямбды — [this]
51 Вызывает It("Logs a warning that the owning actor has no supported components", [this] { AActor* EmptyActor = TestUtils->SpawnActor<AActor>(); AddExpectedMessage(TEXT("doesn't contain any components applicable"), ELogVerbosity::Warning); FindOrAddGizmoComponent(EmptyActor); })
```

<a id="sym-829027"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0302::__anondce59c1e0402

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 52 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0302::__anondce59c1e0402
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [this]
53 Объявляет — AActor* EmptyActor = TestUtils->SpawnActor<AActor>();
55 Вызывает AddExpectedMessage(TEXT("doesn't contain any components applicable"), ELogVerbosity::Warning)
57 Вызывает FindOrAddGizmoComponent(EmptyActor)
```

<a id="sym-829028"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 62 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502
```

Лямбда AST · строки 62–93

```
61 Захват лямбды — [this]
63 Вызывает Describe("When HiddenInGame == true, bIsGizmoEnabled == true", [this] { It("SMC HiddenInGame is true", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); })
78 Вызывает Describe("When HiddenInGame == true, bIsGizmoEnabled == false", [this] { It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); GizmoComponent->SetGizmoEnabled(false); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); })
```

<a id="sym-829029"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0602

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 64 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0602
```

Лямбда AST · строки 64–76

```
63 Захват лямбды — [this]
65 Вызывает It("SMC HiddenInGame is true", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); })
```

<a id="sym-829030"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0602::__anondce59c1e0702

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 66 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0602::__anondce59c1e0702
```

Лямбда AST · строки 66–75

```
65 Захват лямбды — [this]
67 Объявляет — AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>();
68 Объявляет — const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
70 Объявляет — UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor);
72 Вызывает GizmoComponent->SetHiddenInGame(true)
74 Вызывает TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame)
```

<a id="sym-829031"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0802

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 79 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0802
```

Лямбда AST · строки 79–92

```
78 Захват лямбды — [this]
80 Вызывает It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); GizmoComponent->SetGizmoEnabled(false); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); })
```

<a id="sym-829032"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0802::__anondce59c1e0902

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 81 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0502::__anondce59c1e0802::__anondce59c1e0902
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [this]
82 Объявляет — AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>();
83 Объявляет — const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
85 Объявляет — UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor);
87 Вызывает GizmoComponent->SetHiddenInGame(true)
88 Вызывает GizmoComponent->SetGizmoEnabled(false)
90 Вызывает TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame)
```

<a id="sym-829033"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 96 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02
```

Лямбда AST · строки 96–116

```
95 Захват лямбды — [this]
97 Вызывает Describe("When HiddenInGame == true, bIsGizmoEnabled == true", [this] { It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); StaticMeshActor->RemoveInstanceComponent(GizmoComponent); GizmoComponent->DestroyComponent(); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); }); })
```

<a id="sym-829034"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02::__anondce59c1e0b02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 98 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02::__anondce59c1e0b02
```

Лямбда AST · строки 98–115

```
97 Захват лямбды — [this]
99 Вызывает It("SMC HiddenInGame is false", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetHiddenInGame(true); TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); StaticMeshActor->RemoveInstanceComponent(GizmoComponent); GizmoComponent->DestroyComponent(); TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame); })
```

<a id="sym-829035"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02::__anondce59c1e0b02::__anondce59c1e0c02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 100 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0a02::__anondce59c1e0b02::__anondce59c1e0c02
```

Лямбда AST · строки 100–114

```
99 Захват лямбды — [this]
101 Объявляет — AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>();
102 Объявляет — const UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
104 Объявляет — UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor);
106 Вызывает GizmoComponent->SetHiddenInGame(true)
108 Вызывает TestTrue(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame)
110 Вызывает StaticMeshActor->RemoveInstanceComponent(GizmoComponent)
111 Вызывает GizmoComponent->DestroyComponent()
113 Вызывает TestFalse(TEXT("Hidden in game"), StaticMeshComponent->bHiddenInGame)
```

<a id="sym-829036"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 119 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02
```

Лямбда AST · строки 119–144

```
118 Захват лямбды — [this]
120 Вызывает Describe("When bIsGizmoEnabled == true", [this] { It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); FindOrAddGizmoComponent(StaticMeshActor); StaticMeshActor->Destroy(); }); })
132 Вызывает Describe("When bIsGizmoEnabled == false", [this] { It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetGizmoEnabled(false); StaticMeshActor->Destroy(); }); })
```

<a id="sym-829037"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e0e02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 121 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e0e02
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [this]
122 Вызывает It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); FindOrAddGizmoComponent(StaticMeshActor); StaticMeshActor->Destroy(); })
```

<a id="sym-829038"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e0e02::__anondce59c1e0f02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 123 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e0e02::__anondce59c1e0f02
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [this]
124 Объявляет — AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>();
126 Вызывает FindOrAddGizmoComponent(StaticMeshActor)
128 Вызывает StaticMeshActor->Destroy()
```

<a id="sym-829039"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e1002

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 133 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e1002
```

Лямбда AST · строки 133–143

```
132 Захват лямбды — [this]
134 Вызывает It("Nothing goes wrong", [this] { AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>(); UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor); GizmoComponent->SetGizmoEnabled(false); StaticMeshActor->Destroy(); })
```

<a id="sym-829040"></a>

## FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e1002::__anondce59c1e1102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/AvaGizmoComponent.Spec.cpp, строка 135 · function

```
FAvalancheGizmoComponentSpec::Define::__anondce59c1e0d02::__anondce59c1e1002::__anondce59c1e1102
```

Лямбда AST · строки 135–142

```
134 Захват лямбды — [this]
136 Объявляет — AStaticMeshActor* StaticMeshActor = TestUtils->SpawnActor<AStaticMeshActor>();
138 Объявляет — UAvaGizmoComponent* GizmoComponent = FindOrAddGizmoComponent(StaticMeshActor);
139 Вызывает GizmoComponent->SetGizmoEnabled(false)
141 Вызывает StaticMeshActor->Destroy()
```

<a id="sym-829041"></a>

## AAvaTestDynamicMeshActor::AAvaTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestDynamicMeshActor.cpp, строка 13 · function

```
AAvaTestDynamicMeshActor::AAvaTestDynamicMeshActor()
```

AST · строки 13–17

```
15 Записывает в ShapeDynamicMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("DynamicMeshComponent"))
16 Вызывает SetRootComponent(ShapeDynamicMeshComponent)
```

<a id="sym-829042"></a>

## AAvaTestStaticMeshActor::AAvaTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestStaticMeshActor.cpp, строка 12 · function

```
AAvaTestStaticMeshActor::AAvaTestStaticMeshActor()
```

AST · строки 12–20

```
14 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("StaticMeshComponent"))
15 Вызывает SetRootComponent(StaticMeshComponent)
17 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> StaticMeshCube( TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cube.Cube'"));
19 Вызывает StaticMeshComponent->SetStaticMesh(StaticMeshCube.Object)
```

<a id="sym-829043"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
General Motion Design unit test log
```

<a id="sym-829044"></a>

## FAvaTestUtils::Init

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 17 · function

```
void FAvaTestUtils::Init()
```

AST · строки 17–22

```
20 Вызывает ensureAlways(!WorldWeak.IsValid())
21 Записывает в WorldWeak значение CreateWorld()
```

<a id="sym-829045"></a>

## FAvaTestUtils::Destroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 24 · function

```
void FAvaTestUtils::Destroy()
```

AST · строки 24–34

```
26 Если (UWorld* World = WorldWeak.Get())
28   Вызывает GEngine->DestroyWorldContext(World)
29   Вызывает World->DestroyWorld(true)
30   Вызывает World->MarkAsGarbage()
31   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
32   Вызывает WorldWeak.Reset()
```

<a id="sym-829046"></a>

## FAvaTestUtils::CreateWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 36 · function

```
UWorld * FAvaTestUtils::CreateWorld()
```

AST · строки 36–43

```
38 Объявляет — constexpr EWorldType::Type WorldType = EWorldType::Editor;
39 Объявляет — UWorld* const World = UWorld::CreateWorld(WorldType, false, FName(TEXT("AvaTestWorld")));
40 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(WorldType);
41 Вызывает WorldContext.SetCurrentWorld(World)
42 Возвращает World
```

<a id="sym-829047"></a>

## FAvaTestUtils::SpawnTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 45 · function

```
AAvaTestDynamicMeshActor * FAvaTestUtils::SpawnTestDynamicMeshActor(const FTransform & InTransform)
```

AST · строки 45–48

```
47 Возвращает SpawnActor<AAvaTestDynamicMeshActor>(InTransform)
```

<a id="sym-829048"></a>

## FAvaTestUtils::SpawnTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 50 · function

```
AAvaTestStaticMeshActor * FAvaTestUtils::SpawnTestStaticMeshActor()
```

AST · строки 50–53

```
52 Возвращает SpawnActor<AAvaTestStaticMeshActor>()
```

<a id="sym-829049"></a>

## FAvaTestUtils::SpawnTestDynamicMeshActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 55 · function

```
TArray<AAvaTestDynamicMeshActor * > FAvaTestUtils::SpawnTestDynamicMeshActors(int32 InNumberOfActors,AAvaTestDynamicMeshActor * InParentActor)
```

AST · строки 55–72

```
59 Объявляет — TArray<AAvaTestDynamicMeshActor*> GeneratedActors;
60 Цикл — for (int32 ActorIdx = 0; ActorIdx < InNumberOfActors; ++ActorIdx)
62   Объявляет — AAvaTestDynamicMeshActor* NewDynamicMeshActor = SpawnTestDynamicMeshActor();
63   Если (InParentActor)
65     Вызывает NewDynamicMeshActor->AttachToActor(InParentActor, FAttachmentTransformRules::KeepRelativeTransform)
68   Вызывает GeneratedActors.Add(NewDynamicMeshActor)
71 Возвращает GeneratedActors
```

<a id="sym-829050"></a>

## FAvaTestUtils::GenerateRectangleForDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 74 · function

```
void FAvaTestUtils::GenerateRectangleForDynamicMesh(AAvaTestDynamicMeshActor * InDynamicMeshActor,double InHeight,double InWidth)
```

AST · строки 74–112

```
79 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = InDynamicMeshActor->FindComponentByClass<UDynamicMeshComponent>();
80 Если (!DynamicMeshComponent)
82   Завершает вызов без значения
85 Объявляет — UDynamicMesh* DynamicMesh = DynamicMeshComponent->GetDynamicMesh();
86 Если (!DynamicMesh)
88   Завершает вызов без значения
91 Вызывает DynamicMesh->EditMesh([InHeight, InWidth](FDynamicMesh3& InMesh) { InMesh.Clear(); InMesh.EnableTriangleGroups(); InMesh.EnableAttributes(); InMesh.Attributes()->EnableMaterialID(); InMesh.Attributes()->EnableTangents(); InMesh.Attributes()->SetNumPolygroupLayers(1); InMesh.Attributes()->SetNumUVLayers(1); InMesh.Attributes()->EnablePrimaryColors(); // 1 - 3 // 0 - 2 const int32 LowerRight = InMesh.AppendVertex(FVector3d(0, 0, 0)); // 0 const int32 UpperRight = InMesh.AppendVertex(FVector3d(0, 0, InHeight)); // 1 const int32 LowerLeft = InMesh.AppendVertex(FVector3d(0, InWidth, 0)); // 2 const int32 UpperLeft = InMesh.AppendVertex(FVector3d(0, InWidth, InHeight)); // 3 InMesh.AppendTriangle(LowerRight, UpperRight, LowerLeft); InMesh.AppendTriangle(UpperLeft, LowerLeft, UpperRight); })
```

<a id="sym-829051"></a>

## FAvaTestUtils::GenerateRectangleForDynamicMesh::__anon6c68ca5a0102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 92 · function

```
FAvaTestUtils::GenerateRectangleForDynamicMesh::__anon6c68ca5a0102(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 92–111

```
91 Захват лямбды — [InHeight, InWidth]
93 Вызывает InMesh.Clear()
94 Вызывает InMesh.EnableTriangleGroups()
95 Вызывает InMesh.EnableAttributes()
96 Вызывает InMesh.Attributes()->EnableMaterialID()
97 Вызывает InMesh.Attributes()->EnableTangents()
98 Вызывает InMesh.Attributes()->SetNumPolygroupLayers(1)
99 Вызывает InMesh.Attributes()->SetNumUVLayers(1)
100 Вызывает InMesh.Attributes()->EnablePrimaryColors()
104 Объявляет — const int32 LowerRight = InMesh.AppendVertex(FVector3d(0, 0, 0));
105 Объявляет — const int32 UpperRight = InMesh.AppendVertex(FVector3d(0, 0, InHeight));
106 Объявляет — const int32 LowerLeft = InMesh.AppendVertex(FVector3d(0, InWidth, 0));
107 Объявляет — const int32 UpperLeft = InMesh.AppendVertex(FVector3d(0, InWidth, InHeight));
109 Вызывает InMesh.AppendTriangle(LowerRight, UpperRight, LowerLeft)
110 Вызывает InMesh.AppendTriangle(UpperLeft, LowerLeft, UpperRight)
```

<a id="sym-829052"></a>

## FAvaTestUtils::LogActorLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Tests/Framework/AvaTestUtils.cpp, строка 114 · function

```
void FAvaTestUtils::LogActorLocation(AActor * InActor)
```

AST · строки 114–118

```
116 Вызывает UE_LOGF(LogAvaTest, Error, "CHILD %ls LOCATION : %ls", *InActor->GetActorNameOrLabel(), *InActor->GetActorTransform().GetLocation().ToString())
```

<a id="sym-829053"></a>

## UE::Ava::Private::GetAttributeContainer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 17 · function

```
UAvaAttributeContainer * UE::Ava::Private::GetAttributeContainer(UObject * InTransitionNode)
```

AST · строки 17–42

```
19 Объявляет — const IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InTransitionNode);
20 Если (!NodeInterface)
22   Возвращает nullptr
25 Объявляет — const FAvaTransitionContext* TransitionContext = NodeInterface->GetBehaviorInstanceCache().GetTransitionContext();
26 Если (!TransitionContext)
28   Возвращает nullptr
31 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext->GetTransitionScene();
32 Если (!TransitionScene)
34   Возвращает nullptr
37 Если (IAvaSceneInterface* SceneInterface = UAvaSceneSubsystem::FindSceneInterface(TransitionScene->GetLevel()))
39   Возвращает SceneInterface->GetAttributeContainer()
41 Возвращает nullptr
```

<a id="sym-829054"></a>

## UAvaTransitionAttributeLibrary::AddTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 45 · function

```
bool UAvaTransitionAttributeLibrary::AddTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

AST · строки 45–52

```
47 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
49   Возвращает AttributeContainer->AddTagAttribute(InTagHandle)
51 Возвращает false
```

<a id="sym-829055"></a>

## UAvaTransitionAttributeLibrary::RemoveTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 54 · function

```
bool UAvaTransitionAttributeLibrary::RemoveTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

AST · строки 54–61

```
56 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
58   Возвращает AttributeContainer->RemoveTagAttribute(InTagHandle)
60 Возвращает false
```

<a id="sym-829056"></a>

## UAvaTransitionAttributeLibrary::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 63 · function

```
bool UAvaTransitionAttributeLibrary::ContainsTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

AST · строки 63–70

```
65 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
67   Возвращает AttributeContainer->ContainsTagAttribute(InTagHandle)
69 Возвращает false
```

<a id="sym-829057"></a>

## UAvaTransitionAttributeLibrary::AddNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 72 · function

```
bool UAvaTransitionAttributeLibrary::AddNameAttribute(UObject * InTransitionNode,FName InName)
```

AST · строки 72–79

```
74 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
76   Возвращает AttributeContainer->AddNameAttribute(InName)
78 Возвращает false
```

<a id="sym-829058"></a>

## UAvaTransitionAttributeLibrary::RemoveNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 81 · function

```
bool UAvaTransitionAttributeLibrary::RemoveNameAttribute(UObject * InTransitionNode,FName InName)
```

AST · строки 81–88

```
83 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
85   Возвращает AttributeContainer->RemoveNameAttribute(InName)
87 Возвращает false
```

<a id="sym-829059"></a>

## UAvaTransitionAttributeLibrary::ContainsNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.cpp, строка 90 · function

```
bool UAvaTransitionAttributeLibrary::ContainsNameAttribute(UObject * InTransitionNode,FName InName)
```

AST · строки 90–97

```
92 Если (UAvaAttributeContainer* AttributeContainer = UE::Ava::Private::GetAttributeContainer(InTransitionNode))
94   Возвращает AttributeContainer->ContainsNameAttribute(InName)
96 Возвращает false
```

<a id="sym-829060"></a>

## UAvaTransitionAttributeLibrary::AddTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 20 · prototype

```
bool UAvaTransitionAttributeLibrary::AddTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829054)

<a id="sym-829061"></a>

## UAvaTransitionAttributeLibrary::RemoveTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 23 · prototype

```
bool UAvaTransitionAttributeLibrary::RemoveTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829055)

<a id="sym-829062"></a>

## UAvaTransitionAttributeLibrary::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 26 · prototype

```
bool UAvaTransitionAttributeLibrary::ContainsTagAttribute(UObject * InTransitionNode,const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829056)

<a id="sym-829063"></a>

## UAvaTransitionAttributeLibrary::AddNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 29 · prototype

```
bool UAvaTransitionAttributeLibrary::AddNameAttribute(UObject * InTransitionNode,FName InName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829057)

<a id="sym-829064"></a>

## UAvaTransitionAttributeLibrary::RemoveNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 32 · prototype

```
bool UAvaTransitionAttributeLibrary::RemoveNameAttribute(UObject * InTransitionNode,FName InName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829058)

<a id="sym-829065"></a>

## UAvaTransitionAttributeLibrary::ContainsNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionAttributeLibrary.h, строка 35 · prototype

```
bool UAvaTransitionAttributeLibrary::ContainsNameAttribute(UObject * InTransitionNode,FName InName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829059)

<a id="sym-829066"></a>

## UE::Ava::Private::GetController

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 22 · function

```
URCVirtualPropertyBase * UE::Ava::Private::GetController(const FAvaRCControllerId & InControllerId,const UAvaSceneSubsystem & InSceneSubsystem,ULevel * InLevel)
```

AST · строки 22–36

```
24 Объявляет — IAvaSceneInterface* SceneInterface = InSceneSubsystem.GetSceneInterface(InLevel);
25 Если (!SceneInterface)
27   Возвращает nullptr
30 Если (URemoteControlPreset* RemoteControlPreset = SceneInterface->GetRemoteControlPreset())
32   Возвращает InControllerId.FindController(RemoteControlPreset)
35 Возвращает nullptr
```

<a id="sym-829067"></a>

## UAvaTransitionRCLibrary::CompareRCControllerValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 39 · function

```
bool UAvaTransitionRCLibrary::CompareRCControllerValues(const FAvaTransitionContext & InTransitionContext,const FAvaRCControllerId & InControllerId,EAvaTransitionComparisonResult InValueComparisonType)
```

AST · строки 39–118

```
41 Объявляет — const FAvaTransitionScene* TransitionScene = InTransitionContext.GetTransitionScene();
42 Если (!TransitionScene)
44   Возвращает false
47 Объявляет — ULevel* Level = TransitionScene->GetLevel();
48 Если (!Level || !Level->OwningWorld)
50   Возвращает false
53 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = Level->OwningWorld->GetSubsystem<UAvaTransitionSubsystem>();
54 Объявляет — UAvaSceneSubsystem* SceneSubsystem = Level->OwningWorld->GetSubsystem<UAvaSceneSubsystem>();
55 Если (!TransitionSubsystem || !SceneSubsystem)
57   Возвращает false
60 Объявляет — URCVirtualPropertyBase* Controller = UE::Ava::Private::GetController(InControllerId, *SceneSubsystem, Level);
61 Если (!Controller)
63   Возвращает false
67 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances;
69 Объявляет — FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(InTransitionContext, EAvaTransitionLayerCompareType::Same, FAvaTagHandle());
70 Записывает в BehaviorInstances значение FAvaTransitionLayerUtils::QueryBehaviorInstances(*TransitionSubsystem, Comparator)
73 Если (BehaviorInstances.IsEmpty())
75   Возвращает false
79 Объявляет — IAvaRCTransitionExtension* const RCTransitionExtension = TransitionScene->FindExtension<IAvaRCTransitionExtension>();
81 Перебор — for (const FAvaTransitionBehaviorInstance* BehaviorInstance : BehaviorInstances)
83   Вызывает check(BehaviorInstance)
85   Объявляет — const FAvaTransitionContext& OtherTransitionContext = BehaviorInstance->GetTransitionContext();
87   Объявляет — const FAvaTransitionScene* OtherTransitionScene = OtherTransitionContext.GetTransitionScene();
88   Если (!OtherTransitionScene)
90     Переходит к следующей итерации — continue;
93   Объявляет — EAvaTransitionComparisonResult Result;
94   Если (RCTransitionExtension)
96     Записывает в Result значение RCTransitionExtension->CompareControllers(Controller->Id , InTransitionContext , OtherTransitionContext)
100   Иначе
100     Если (URCVirtualPropertyBase* OtherController = UE::Ava::Private::GetController(InControllerId, *SceneSubsystem, OtherTransitionScene->GetLevel()))
102       Записывает в Result значение Controller->IsValueEqual(OtherController) ? EAvaTransitionComparisonResult::Same : EAvaTransitionComparisonResult::Different
106     Иначе
108       Записывает в Result значение EAvaTransitionComparisonResult::None
111   Если (InValueComparisonType == Result)
113     Возвращает true
117 Возвращает false
```

<a id="sym-829068"></a>

## UAvaTransitionRCLibrary::CompareRCControllerValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 120 · function

```
bool UAvaTransitionRCLibrary::CompareRCControllerValues(UObject * InTransitionNode,const FAvaRCControllerId & InControllerId,EAvaTransitionComparisonResult InValueComparisonType)
```

AST · строки 120–135

```
122 Объявляет — IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InTransitionNode);
123 Если (!NodeInterface)
125   Возвращает false
128 Объявляет — const FAvaTransitionContext* TransitionContext = NodeInterface->GetBehaviorInstanceCache().GetTransitionContext();
129 Если (!TransitionContext)
131   Возвращает false
134 Возвращает CompareRCControllerValues(*TransitionContext, InControllerId, InValueComparisonType)
```

<a id="sym-829069"></a>

## UAvaTransitionRCLibrary::GetChangedRCControllers

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 137 · function

```
TArray<URCVirtualPropertyBase * > UAvaTransitionRCLibrary::GetChangedRCControllers(UObject * InTransitionNode)
```

AST · строки 137–201

```
139 Объявляет — IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InTransitionNode);
140 Если (!NodeInterface)
142   Возвращает {}
145 Объявляет — const FAvaTransitionContext* TransitionContext = NodeInterface->GetBehaviorInstanceCache().GetTransitionContext();
146 Если (!TransitionContext)
148   Возвращает {}
151 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext->GetTransitionScene();
152 Если (!TransitionScene)
154   Возвращает {}
157 Объявляет — ULevel* Level = TransitionScene->GetLevel();
158 Если (!Level || !Level->OwningWorld)
160   Возвращает {}
163 Объявляет — UAvaSceneSubsystem* SceneSubsystem = Level->OwningWorld->GetSubsystem<UAvaSceneSubsystem>();
164 Если (!SceneSubsystem)
166   Возвращает {}
169 Объявляет — IAvaSceneInterface* SceneInterface = SceneSubsystem->GetSceneInterface(Level);
170 Если (!SceneInterface)
172   Возвращает {}
175 Объявляет — URemoteControlPreset* RemoteControlPreset = SceneInterface->GetRemoteControlPreset();
176 Если (!RemoteControlPreset)
178   Возвращает {}
181 Объявляет — TArray<URCVirtualPropertyBase*> Controllers = RemoteControlPreset->GetControllers();
184 Вызывает Controllers.RemoveAll( [TransitionContext](URCVirtualPropertyBase* InController) { if (!InController) { return true; } return !CompareRCControllerValues(*TransitionContext, FAvaRCControllerId(InController), EAvaTransitionComparisonResult::Different); })
194 Вызывает Controllers.StableSort( [](const URCVirtualPropertyBase& A, const URCVirtualPropertyBase& B) { return A.DisplayIndex < B.DisplayIndex; })
200 Возвращает Controllers
```

<a id="sym-829070"></a>

## UAvaTransitionRCLibrary::GetChangedRCControllers::__anon64c6cc390102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 186 · function

```
UAvaTransitionRCLibrary::GetChangedRCControllers::__anon64c6cc390102(URCVirtualPropertyBase* InController)
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — [TransitionContext]
187 Если (!InController)
189   Возвращает true
191 Возвращает !CompareRCControllerValues(*TransitionContext, FAvaRCControllerId(InController), EAvaTransitionComparisonResult::Different)
```

<a id="sym-829071"></a>

## UAvaTransitionRCLibrary::GetChangedRCControllers::__anon64c6cc390202

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.cpp, строка 196 · function

```
UAvaTransitionRCLibrary::GetChangedRCControllers::__anon64c6cc390202(const URCVirtualPropertyBase& A, const URCVirtualPropertyBase& B)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает A.DisplayIndex < B.DisplayIndex
```

<a id="sym-829072"></a>

## UAvaTransitionRCLibrary::CompareRCControllerValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.h, строка 22 · prototype

```
bool UAvaTransitionRCLibrary::CompareRCControllerValues(const FAvaTransitionContext & InTransitionContext,const FAvaRCControllerId & InControllerId,EAvaTransitionComparisonResult InValueComparisonType)
```

[Разбор связанной реализации](symbols-0830.md#sym-829067)

<a id="sym-829073"></a>

## UAvaTransitionRCLibrary::CompareRCControllerValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.h, строка 25 · prototype

```
bool UAvaTransitionRCLibrary::CompareRCControllerValues(UObject * InTransitionNode,const FAvaRCControllerId & InControllerId,EAvaTransitionComparisonResult InValueComparisonType=EAvaTransitionComparisonResult::Different)
```

[Разбор связанной реализации](symbols-0830.md#sym-829068)

<a id="sym-829074"></a>

## UAvaTransitionRCLibrary::GetChangedRCControllers

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/AvaTransitionRCLibrary.h, строка 28 · prototype

```
TArray<URCVirtualPropertyBase * > UAvaTransitionRCLibrary::GetChangedRCControllers(UObject * InTransitionNode)
```

[Разбор связанной реализации](symbols-0830.md#sym-829069)

<a id="sym-829075"></a>

## FAvaSceneContainsTagAttributeConditionBase::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaSceneContainsTagAttributeCondition.cpp, строка 18 · function

```
FText FAvaSceneContainsTagAttributeConditionBase::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 18–77

```
20 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
22 Объявляет — FFormatNamedArguments Arguments;
24 Выбор ветви — switch (InstanceData.SceneType)
26   Ветка EAvaTransitionSceneType::This
28     Если (InFormatting == EStateTreeNodeFormatting::RichText)
30       Вызывает Arguments.Add(TEXT("IndefinitePronoun"), FText::GetEmpty())
31       Вызывает Arguments.Add(TEXT("Scene"), LOCTEXT("ThisSceneRich", "<b>this</> <s>scene</>"))
32       Вызывает Arguments.Add(TEXT("Contains"), bInvertCondition ? LOCTEXT("ThisDoesntContainRich", "<s>does</> <b>not</> <s>contain</>") : LOCTEXT("ThisContainsRich", "<s>contains</>"))
34     Иначе
36       Вызывает Arguments.Add(TEXT("IndefinitePronoun"), FText::GetEmpty())
37       Вызывает Arguments.Add(TEXT("Scene"), LOCTEXT("ThisScene", "this scene"))
38       Вызывает Arguments.Add(TEXT("Contains"), bInvertCondition ? LOCTEXT("ThisDoesntContain", "does not contain") : LOCTEXT("ThisContains", "contains"))
41     Выходит из ближайшего цикла или switch — break;
43   Ветка EAvaTransitionSceneType::Other
45     Объявляет — FText LayerDesc;
47     Объявляет — FAvaTransitionLayerUtils::FLayerQueryTextParams Params;
48     Записывает в Params.LayerType значение InstanceData.LayerType
49     Записывает в Params.SpecificLayerName значение *InstanceData.SpecificLayers.ToString()
50     Записывает в Params.LayerTypePropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, LayerType)
51     Записывает в Params.SpecificLayerPropertyName значение GET_MEMBER_NAME_CHECKED(FInstanceDataType, SpecificLayers)
53     Записывает в LayerDesc значение FAvaTransitionLayerUtils::GetLayerQueryText(MoveTemp(Params), InId, InBindingLookup, InFormatting)
56     Если (InFormatting == EStateTreeNodeFormatting::RichText)
58       Вызывает Arguments.Add(TEXT("IndefinitePronoun"), bInvertCondition ? LOCTEXT("NoSceneRich", "<b>no</> ") : LOCTEXT("AnySceneRich", "<s>a</> "))
59       Вызывает Arguments.Add(TEXT("Scene"), FText::Format(LOCTEXT("OtherSceneRich", "<s>scene in</> {0}"), LayerDesc))
60       Вызывает Arguments.Add(TEXT("Contains"), LOCTEXT("OtherSceneContainsRich", "<s>contains</>"))
62     Иначе
64       Вызывает Arguments.Add(TEXT("IndefinitePronoun"), bInvertCondition ? LOCTEXT("NoScene", "no ") : LOCTEXT("AnyScene", "a "))
65       Вызывает Arguments.Add(TEXT("Scene"), FText::Format(LOCTEXT("OtherScene", "scene in {0}"), LayerDesc))
66       Вызывает Arguments.Add(TEXT("Contains"), LOCTEXT("OtherSceneContains", "contains"))
69     Выходит из ближайшего цикла или switch — break;
72 Вызывает Arguments.Add(TEXT("TagAttribute"), FText::FromName(InstanceData.TagAttribute.ToName()))
74 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "{IndefinitePronoun}{Scene} {Contains} <s>tag attribute</> <b>'{TagAttribute}'</>"), Arguments) : FText::Format(LOCTEXT("Desc", "{IndefinitePronoun}{Scene} {Contains} tag attribute '{TagAttribute}'"), Arguments)
```

<a id="sym-829076"></a>

## FAvaSceneContainsTagAttributeConditionBase::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaSceneContainsTagAttributeCondition.cpp, строка 80 · function

```
bool FAvaSceneContainsTagAttributeConditionBase::Link(FStateTreeLinker & InLinker)
```

AST · строки 80–85

```
82 Вызывает FAvaTransitionCondition::Link(InLinker)
83 Вызывает InLinker.LinkExternalData(SceneSubsystemHandle)
84 Возвращает true
```

<a id="sym-829077"></a>

## FAvaSceneContainsTagAttributeConditionBase::TestCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaSceneContainsTagAttributeCondition.cpp, строка 87 · function

```
bool FAvaSceneContainsTagAttributeConditionBase::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 87–90

```
89 Возвращает ContainsTagAttribute(InContext) ^ bInvertCondition
```

<a id="sym-829078"></a>

## FAvaSceneContainsTagAttributeConditionBase::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaSceneContainsTagAttributeCondition.cpp, строка 92 · function

```
bool FAvaSceneContainsTagAttributeConditionBase::ContainsTagAttribute(FStateTreeExecutionContext & InContext) const
```

AST · строки 92–124

```
94 Объявляет — TArray<const FAvaTransitionScene*> TransitionScenes = GetTransitionScenes(InContext);
95 Если (TransitionScenes.IsEmpty())
97   Возвращает false
100 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
101 Объявляет — const UAvaSceneSubsystem& SceneSubsystem = InContext.GetExternalData(SceneSubsystemHandle);
103 Перебор — for (const FAvaTransitionScene* TransitionScene : TransitionScenes)
105   Если (!TransitionScene)
107     Переходит к следующей итерации — continue;
110   Объявляет — const IAvaSceneInterface* Scene = SceneSubsystem.GetSceneInterface(TransitionScene->GetLevel());
111   Если (!Scene)
113     Переходит к следующей итерации — continue;
116   Объявляет — const UAvaAttributeContainer* AttributeContainer = Scene->GetAttributeContainer();
117   Если (AttributeContainer && AttributeContainer->ContainsTagAttribute(InstanceData.TagAttribute))
119     Возвращает true
123 Возвращает false
```

<a id="sym-829079"></a>

## FAvaSceneContainsTagAttributeConditionBase::GetTransitionScenes

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaSceneContainsTagAttributeCondition.cpp, строка 126 · function

```
TArray<const FAvaTransitionScene * > FAvaSceneContainsTagAttributeConditionBase::GetTransitionScenes(FStateTreeExecutionContext & InContext) const
```

AST · строки 126–166

```
128 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
129 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
131 Если (InstanceData.SceneType == EAvaTransitionSceneType::This)
133   Возвращает { TransitionContext.GetTransitionScene() }
136 Вызывает ensureMsgf(InstanceData.SceneType == EAvaTransitionSceneType::Other , TEXT("FAvaSceneContainsAttributeCondition::GetTargetSceneContexts did not recognize the provided transition scene type: %s") , *UEnum::GetValueAsString(InstanceData.SceneType))
141 Объявляет — TArray<const FAvaTransitionBehaviorInstance*> BehaviorInstances;
143 Объявляет — UAvaTransitionSubsystem& TransitionSubsystem = InContext.GetExternalData(TransitionSubsystemHandle);
145 Объявляет — FAvaTransitionLayerComparator Comparator = FAvaTransitionLayerUtils::BuildComparator(TransitionContext, InstanceData.LayerType, InstanceData.SpecificLayers);
147 Записывает в BehaviorInstances значение FAvaTransitionLayerUtils::QueryBehaviorInstances(TransitionSubsystem, Comparator)
150 Объявляет — TArray<const FAvaTransitionScene*> TransitionScenes;
151 Вызывает TransitionScenes.Reserve(BehaviorInstances.Num())
153 Перебор — for (const FAvaTransitionBehaviorInstance* BehaviorInstance : BehaviorInstances)
155   Объявляет — const FAvaTransitionContext& OtherTransitionContext = BehaviorInstance->GetTransitionContext();
156   Объявляет — const FAvaTransitionScene* TransitionScene = OtherTransitionContext.GetTransitionScene();
159   Если (TransitionScene && !TransitionScene->HasAllFlags(EAvaTransitionSceneFlags::NeedsDiscard))
161     Вызывает TransitionScenes.AddUnique(TransitionScene)
165 Возвращает TransitionScenes
```

<a id="sym-829080"></a>

## FAvaTransitionRCControllerMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaTransitionRCControllerMatchCondition.cpp, строка 15 · function

```
FText FAvaTransitionRCControllerMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 15–25

```
17 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
19 Объявляет — const FText ControllerIdText = InstanceData.ControllerId.ToText();
20 Объявляет — const FText ComparisonText = UEnum::GetDisplayValueAsText(InstanceData.ValueComparisonType).ToLower();
22 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", "'<b>{0}</>' <s>is</> <b>{1}</>"), ControllerIdText, ComparisonText) : FText::Format(LOCTEXT("Desc", "'{0}' is {1}"), ControllerIdText, ComparisonText)
```

<a id="sym-829081"></a>

## FAvaTransitionRCControllerMatchCondition::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaTransitionRCControllerMatchCondition.cpp, строка 28 · function

```
bool FAvaTransitionRCControllerMatchCondition::Link(FStateTreeLinker & InLinker)
```

AST · строки 28–33

```
30 Вызывает FAvaTransitionCondition::Link(InLinker)
31 Вызывает InLinker.LinkExternalData(SceneSubsystemHandle)
32 Возвращает true
```

<a id="sym-829082"></a>

## FAvaTransitionRCControllerMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Conditions/AvaTransitionRCControllerMatchCondition.cpp, строка 35 · function

```
bool FAvaTransitionRCControllerMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

AST · строки 35–42

```
37 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
39 Возвращает UAvaTransitionRCLibrary::CompareRCControllerValues(InContext.GetExternalData(TransitionContextHandle) , InstanceData.ControllerId , InstanceData.ValueComparisonType)
```

<a id="sym-829083"></a>

## FAvaSceneAddTagAttributeTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneAddTagAttributeTask.cpp, строка 11 · function

```
FText FAvaSceneAddTagAttributeTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 11–20

```
13 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
15 Объявляет — const FText TagAttributeDesc = FText::FromName(InstanceData.TagAttribute.ToName());
17 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", " <b>Add '{0}'</> <s>tag attribute to this scene</>"), TagAttributeDesc) : FText::Format(LOCTEXT("Desc", "Add '{0}' tag attribute to this scene"), TagAttributeDesc)
```

<a id="sym-829084"></a>

## FAvaSceneAddTagAttributeTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneAddTagAttributeTask.cpp, строка 23 · function

```
EStateTreeRunStatus FAvaSceneAddTagAttributeTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 23–44

```
25 Объявляет — IAvaSceneInterface* Scene = GetScene(InContext);
26 Если (!Scene)
28   Возвращает EStateTreeRunStatus::Failed
31 Объявляет — UAvaAttributeContainer* AttributeContainer = Scene->GetAttributeContainer();
32 Если (!AttributeContainer)
34   Возвращает EStateTreeRunStatus::Failed
37 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
38 Если (AttributeContainer->AddTagAttribute(InstanceData.TagAttribute))
40   Возвращает EStateTreeRunStatus::Succeeded
43 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-829085"></a>

## FAvaSceneRemoveTagAttributeTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneRemoveTagAttributeTask.cpp, строка 11 · function

```
FText FAvaSceneRemoveTagAttributeTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

AST · строки 11–20

```
13 Объявляет — const FInstanceDataType& InstanceData = InInstanceDataView.Get<FInstanceDataType>();
15 Объявляет — const FText TagAttributeDesc = FText::FromName(InstanceData.TagAttribute.ToName());
17 Возвращает InFormatting == EStateTreeNodeFormatting::RichText ? FText::Format(LOCTEXT("DescRich", " <b>Remove'{0}'</> <s>tag attribute from this scene</>"), TagAttributeDesc) : FText::Format(LOCTEXT("Desc", "Remove '{0}' tag attribute from this scene"), TagAttributeDesc)
```

<a id="sym-829086"></a>

## FAvaSceneRemoveTagAttributeTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneRemoveTagAttributeTask.cpp, строка 23 · function

```
EStateTreeRunStatus FAvaSceneRemoveTagAttributeTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 23–44

```
25 Объявляет — IAvaSceneInterface* Scene = GetScene(InContext);
26 Если (!Scene)
28   Возвращает EStateTreeRunStatus::Failed
31 Объявляет — UAvaAttributeContainer* AttributeContainer = Scene->GetAttributeContainer();
32 Если (!AttributeContainer)
34   Возвращает EStateTreeRunStatus::Failed
37 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
38 Если (AttributeContainer->RemoveTagAttribute(InstanceData.TagAttribute))
40   Возвращает EStateTreeRunStatus::Succeeded
43 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-829087"></a>

## FAvaSceneTask::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneTask.cpp, строка 10 · function

```
bool FAvaSceneTask::Link(FStateTreeLinker & InLinker)
```

AST · строки 10–15

```
12 Вызывает Super::Link(InLinker)
13 Вызывает InLinker.LinkExternalData(SceneSubsystemHandle)
14 Возвращает true
```

<a id="sym-829088"></a>

## FAvaSceneTask::GetScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Transition/Tasks/AvaSceneTask.cpp, строка 17 · function

```
IAvaSceneInterface * FAvaSceneTask::GetScene(FStateTreeExecutionContext & InContext) const
```

AST · строки 17–24

```
19 Объявляет — const UAvaSceneSubsystem& SceneSubsystem = InContext.GetExternalData(SceneSubsystemHandle);
20 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
21 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene();
23 Возвращает TransitionScene ? SceneSubsystem.GetSceneInterface(TransitionScene->GetLevel()) : nullptr
```

<a id="sym-829089"></a>

## AAvaCineCameraActor::AAvaCineCameraActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaCineCameraActor.cpp, строка 7 · function

```
AAvaCineCameraActor::AAvaCineCameraActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer) , DefaultCameraDistance(500.0f)
10 Пустое тело функции.
```

<a id="sym-829090"></a>

## AAvaCineCameraActor::Configure

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaCineCameraActor.cpp, строка 14 · function

```
void AAvaCineCameraActor::Configure(float InCameraDistance)
```

AST · строки 14–33

```
17 Записывает в DefaultCameraDistance значение InCameraDistance
19 Если (UCineCameraComponent* const CineCameraComp = GetCineCameraComponent())
21   Вызывает CineCameraComp->SetFieldOfView(90.0f)
24   Вызывает CineCameraComp->SetWorldScale3D(FVector(0.5f))
27   Записывает в CineCameraComp->FocusSettings.ManualFocusDistance значение DefaultCameraDistance
29   Объявляет — FVector CameraPosition = FVector::ZeroVector;
30   Записывает в CameraPosition.X значение -DefaultCameraDistance
31   Вызывает SetActorLocation(CameraPosition)
```

<a id="sym-829091"></a>

## AAvaPostProcessVolume::AAvaPostProcessVolume

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaPostProcessVolume.cpp, строка 5 · function

```
AAvaPostProcessVolume::AAvaPostProcessVolume()
```

AST · строки 5–30

```
7 Записывает в BlendWeight значение 1.f
8 Записывает в bUnbound значение true
10 Записывает в Settings.bOverride_AutoExposureBias значение 1
11 Записывает в Settings.AutoExposureBias значение 1.f
13 Записывает в Settings.bOverride_AutoExposureMinBrightness значение 1
14 Записывает в Settings.AutoExposureMinBrightness значение 1.f
16 Записывает в Settings.bOverride_AutoExposureMaxBrightness значение 1
17 Записывает в Settings.AutoExposureMaxBrightness значение 1.f
19 Записывает в Settings.bOverride_ExpandGamut значение 1
20 Записывает в Settings.ExpandGamut значение 0.f
22 Записывает в Settings.bOverride_ToneCurveAmount значение 1
23 Записывает в Settings.ToneCurveAmount значение 0.f
25 Записывает в Settings.bOverride_BlueCorrection значение 1
26 Записывает в Settings.BlueCorrection значение 0.f
28 Записывает в Settings.bOverride_VignetteIntensity значение 1
29 Записывает в Settings.VignetteIntensity значение 0.f
```

<a id="sym-829092"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 11 · function

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings()
```

AST · строки 11–14

```
13 Записывает в Features значение DefaultFeatures()
```

<a id="sym-829093"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 16 · function

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(ENoInit NoInit)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-829094"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 20 · function

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const bool bInUseAllFeatures)
```

AST · строки 20–23

```
22 Записывает в Features значение AllFeatures(bInUseAllFeatures)
```

<a id="sym-829095"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 25 · function

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const FEngineShowFlags & InShowFlags)
```

AST · строки 25–47

```
27 Записывает в Features значение DefaultFeatures()
29 Объявляет — TSet<FString> InvalidFeatureNames;
32 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : Features)
34   Объявляет — const int32 FeatureIndex = InShowFlags.FindIndexByName(*Feature.Name);
35   Если (FeatureIndex == INDEX_NONE)
37     Вызывает InvalidFeatureNames.Add(Feature.Name)
38     Переходит к следующей итерации — continue;
41   Записывает в Feature.bEnabled значение InShowFlags.GetSingleFlag(FeatureIndex)
44 Вызывает SortFeaturesByDisplayText()
46 Вызывает check(InvalidFeatureNames.IsEmpty())
```

<a id="sym-829096"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 49 · function

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

AST · строки 49–54

```
51 Записывает в Features значение InFeatures
53 Вызывает SortFeaturesByDisplayText()
```

<a id="sym-829097"></a>

## FAvaViewportQualitySettings::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 56 · function

```
bool FAvaViewportQualitySettings::operator ==(const FAvaViewportQualitySettings & InOther) const
```

AST · строки 56–69

```
59 Перебор — for (const FAvaViewportQualitySettingsFeature& Feature : Features)
61   Объявляет — const FAvaViewportQualitySettingsFeature* const FoundFeaturePtr = FindFeatureByName(InOther.Features, Feature.Name);
62   Если (!FoundFeaturePtr || FoundFeaturePtr->bEnabled != Feature.bEnabled)
64     Возвращает false
68 Возвращает true
```

<a id="sym-829098"></a>

## FAvaViewportQualitySettings::operator !=

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 71 · function

```
bool FAvaViewportQualitySettings::operator !=(const FAvaViewportQualitySettings & InOther) const
```

AST · строки 71–74

```
73 Возвращает !(*this == InOther)
```

<a id="sym-829099"></a>

## FAvaViewportQualitySettings::DefaultFeatures

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 76 · function

```
TArray<FAvaViewportQualitySettingsFeature> FAvaViewportQualitySettings::DefaultFeatures()
```

AST · строки 76–122

```
79 Объявляет — TArray<FAvaViewportQualitySettingsFeature> AllDefaultFeatures = { { "AntiAliasing", true }, { "TemporalAA", true }, { "AmbientCubemap", true }, { "EyeAdaptation", true }, { "LensFlares", true }, { "GlobalIllumination", true }, { "AmbientOcclusion", true }, { "DirectLighting", true }, { "DepthOfField", true }, { "MotionBlur", true }, { "SeparateTranslucency", false }, { "ReflectionEnvironment", true }, { "ScreenSpaceReflections", true }, { "LumenReflections", false }, { "ContactShadows", true }, { "RayTracedDistanceFieldShadows", true }, { "CapsuleShadows", true }, { "SubsurfaceScattering", true }, { "VolumetricLightmap", true }, { "IndirectLightingCache", true }, { "TexturedLightProfiles", true }, { "DynamicShadows", true }, { "Translucency", true }, { "LightShafts", true }, { "PrecomputedVisibility", true }, { "ScreenSpaceAO", true }, { "DistanceFieldAO", true }, { "LumenGlobalIllumination", false }, { "VolumetricFog", true }, { "DisableOcclusionQueries", true }, { "LumenDetailTraces", false }, { "LumenGlobalTraces", false }, { "LumenFarFieldTraces", false }, { "LumenSecondaryBounces", false }, { "LumenScreenSpaceDirectionalOcclusion", false }, { "LumenReuseShadowMaps", false } };
119 Вызывает SortFeaturesByDisplayText(AllDefaultFeatures)
121 Возвращает AllDefaultFeatures
```

<a id="sym-829100"></a>

## FAvaViewportQualitySettings::AllFeatures

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 124 · function

```
TArray<FAvaViewportQualitySettingsFeature> FAvaViewportQualitySettings::AllFeatures(const bool bUseAllFeatures)
```

AST · строки 124–136

```
126 Объявляет — TArray<FAvaViewportQualitySettingsFeature> AllDefaultFeatures = DefaultFeatures();
128 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : AllDefaultFeatures)
130   Записывает в Feature.bEnabled значение bUseAllFeatures
133 Вызывает SortFeaturesByDisplayText(AllDefaultFeatures)
135 Возвращает AllDefaultFeatures
```

<a id="sym-829101"></a>

## FAvaViewportQualitySettings::Default

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 138 · function

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::Default()
```

Возвращает результат FAvaViewportQualitySettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FAvaViewportQualitySettings()
```

<a id="sym-829102"></a>

## FAvaViewportQualitySettings::Preset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 143 · function

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::Preset(const FText & InPresetName)
```

AST · строки 143–182

```
145 Объявляет — FAvaViewportQualitySettings PresetSettings(true);
147 Если (InPresetName.EqualTo(FAvaViewportQualitySettingsPreset::NoLumen))
149   Вызывает PresetSettings.EnableFeaturesByName(false, { "LumenReflections", "LumenGlobalIllumination", "LumenScreenTraces", "LumenDetailTraces", "LumenGlobalTraces", "LumenFarFieldTraces", "LumenSecondaryBounces", "LumenScreenSpaceDirectionalOcclusion", "LumenReuseShadowMaps" })
162 Иначе
162   Если (InPresetName.EqualTo(FAvaViewportQualitySettingsPreset::Reduced))
164     Вызывает PresetSettings.EnableFeaturesByName(false, { "AmbientOcclusion", "AntiAliasing", "TemporalAA", "LumenReflections", "LumenGlobalIllumination", "LumenScreenTraces", "LumenDetailTraces", "LumenGlobalTraces", "LumenFarFieldTraces", "LumenSecondaryBounces", "LumenScreenSpaceDirectionalOcclusion", "LumenReuseShadowMaps" })
181 Возвращает PresetSettings
```

<a id="sym-829103"></a>

## FAvaViewportQualitySettings::All

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 184 · function

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::All(const bool bUseAllFeatures)
```

AST · строки 184–192

```
186 Объявляет — FAvaViewportQualitySettings DefaultSettings = Default();
187 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : DefaultSettings.Features)
189   Записывает в Feature.bEnabled значение bUseAllFeatures
191 Возвращает DefaultSettings
```

<a id="sym-829104"></a>

## FAvaViewportQualitySettings::Apply

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 194 · function

```
void FAvaViewportQualitySettings::Apply(FEngineShowFlags & InFlags)
```

AST · строки 194–206

```
196 Вызывает VerifyIntegrity(Features)
198 Перебор — for (const FAvaViewportQualitySettingsFeature& Feature : Features)
200   Объявляет — const int32 FeatureIndex = InFlags.FindIndexByName(*Feature.Name);
201   Если (FeatureIndex != INDEX_NONE)
203     Вызывает InFlags.SetSingleFlag(FeatureIndex, Feature.bEnabled)
```

<a id="sym-829105"></a>

## FAvaViewportQualitySettings::VerifyIntegrity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 208 · function

```
void FAvaViewportQualitySettings::VerifyIntegrity(TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

AST · строки 208–229

```
210 Объявляет — TArray<FAvaViewportQualitySettingsFeature> AllDefaultFeatures = DefaultFeatures();
213 Цикл — for (TArray<FAvaViewportQualitySettingsFeature>::TIterator FeatureIt(InFeatures); FeatureIt; ++FeatureIt)
215   Если (!AllDefaultFeatures.Contains(*FeatureIt))
217     Вызывает FeatureIt.RemoveCurrent()
222 Перебор — for (FAvaViewportQualitySettingsFeature& Feature : AllDefaultFeatures)
224   Если (!InFeatures.Contains(Feature))
226     Вызывает InFeatures.AddUnique(Feature)
```

<a id="sym-829106"></a>

## FAvaViewportQualitySettings::VerifyIntegrity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 231 · function

```
void FAvaViewportQualitySettings::VerifyIntegrity()
```

Передаёт управление VerifyIntegrity с аргументами Features. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает VerifyIntegrity(Features)
```

<a id="sym-829107"></a>

## FAvaViewportQualitySettings::SortFeaturesByDisplayText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 236 · function

```
void FAvaViewportQualitySettings::SortFeaturesByDisplayText(TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

AST · строки 236–250

```
238 Вызывает InFeatures.Sort([](const FAvaViewportQualitySettingsFeature& FeatureA, const FAvaViewportQualitySettingsFeature& FeatureB) { FText NameTextA; FText TooltipTextA; FeatureNameAndTooltipText(FeatureA.Name, NameTextA, TooltipTextA); FText NameTextB; FText TooltipTextB; FeatureNameAndTooltipText(FeatureB.Name, NameTextB, TooltipTextB); return NameTextA.CompareToCaseIgnored(NameTextB) < 0; })
```

<a id="sym-829108"></a>

## FAvaViewportQualitySettings::SortFeaturesByDisplayText::__anonb4c69d730102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 239 · function

```
FAvaViewportQualitySettings::SortFeaturesByDisplayText::__anonb4c69d730102(const FAvaViewportQualitySettingsFeature& FeatureA, const FAvaViewportQualitySettingsFeature& FeatureB)
```

Лямбда AST · строки 239–249

```
238 Захват лямбды — []
240 Объявляет — FText NameTextA;
241 Объявляет — FText TooltipTextA;
242 Вызывает FeatureNameAndTooltipText(FeatureA.Name, NameTextA, TooltipTextA)
244 Объявляет — FText NameTextB;
245 Объявляет — FText TooltipTextB;
246 Вызывает FeatureNameAndTooltipText(FeatureB.Name, NameTextB, TooltipTextB)
248 Возвращает NameTextA.CompareToCaseIgnored(NameTextB) < 0
```

<a id="sym-829109"></a>

## FAvaViewportQualitySettings::SortFeaturesByDisplayText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 251 · function

```
void FAvaViewportQualitySettings::SortFeaturesByDisplayText()
```

Передаёт управление SortFeaturesByDisplayText с аргументами Features. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает SortFeaturesByDisplayText(Features)
```

<a id="sym-829110"></a>

## FAvaViewportQualitySettings::EnableFeaturesByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 256 · function

```
void FAvaViewportQualitySettings::EnableFeaturesByName(const bool bInEnabled,const TArray<FString> & InFeatureNames)
```

AST · строки 256–271

```
258 Объявляет — TArray<FAvaViewportQualitySettingsFeature> AllDefaultFeatures = DefaultFeatures();
260 Перебор — for (const FString& FeatureName : InFeatureNames)
262   Объявляет — const FAvaViewportQualitySettingsFeature* DefaultFeature = FindFeatureByName(AllDefaultFeatures, FeatureName);
263   Если (DefaultFeature)
265     Если (FAvaViewportQualitySettingsFeature* Feature = FindFeatureByName(Features, FeatureName))
267       Записывает в Feature->bEnabled значение bInEnabled
```

<a id="sym-829111"></a>

## FAvaViewportQualitySettings::FindFeatureByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 273 · function

```
FAvaViewportQualitySettingsFeature * FAvaViewportQualitySettings::FindFeatureByName(TArray<FAvaViewportQualitySettingsFeature> & InFeatures,const FString & InFeatureName)
```

AST · строки 273–279

```
275 Возвращает InFeatures.FindByPredicate([&InFeatureName](FAvaViewportQualitySettingsFeature& InFeature) { return InFeature.Name.Equals(InFeatureName); })
```

<a id="sym-829112"></a>

## FAvaViewportQualitySettings::FindFeatureByName::__anonb4c69d730202

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 276 · function

```
FAvaViewportQualitySettings::FindFeatureByName::__anonb4c69d730202(FAvaViewportQualitySettingsFeature& InFeature)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [&InFeatureName]
277 Возвращает InFeature.Name.Equals(InFeatureName)
```

<a id="sym-829113"></a>

## FAvaViewportQualitySettings::FindFeatureByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 281 · function

```
const FAvaViewportQualitySettingsFeature * FAvaViewportQualitySettings::FindFeatureByName(const TArray<FAvaViewportQualitySettingsFeature> & InFeatures,const FString & InFeatureName)
```

AST · строки 281–287

```
283 Возвращает InFeatures.FindByPredicate([&InFeatureName](FAvaViewportQualitySettingsFeature& InFeature) { return InFeature.Name.Equals(InFeatureName); })
```

<a id="sym-829114"></a>

## FAvaViewportQualitySettings::FindFeatureByName::__anonb4c69d730302

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 284 · function

```
FAvaViewportQualitySettings::FindFeatureByName::__anonb4c69d730302(FAvaViewportQualitySettingsFeature& InFeature)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&InFeatureName]
285 Возвращает InFeature.Name.Equals(InFeatureName)
```

<a id="sym-829115"></a>

## FAvaViewportQualitySettings::FeatureNameAndTooltipText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/AvaViewportQualitySettings.cpp, строка 289 · function

```
void FAvaViewportQualitySettings::FeatureNameAndTooltipText(const FString & InFeatureName,FText & OutNameText,FText & OutTooltipText)
```

AST · строки 289–479

```
293 Если (InFeatureName.Equals("AntiAliasing", ESearchCase::IgnoreCase))
295   Записывает в OutNameText значение LOCTEXT("AntiAliasing_Name", "Anti Aliasing")
296   Записывает в OutTooltipText значение LOCTEXT("AntiAliasing_Tooltip", "Any Anti-aliasing e.g. FXAA, Temporal AA.")
298 Иначе
298   Если (InFeatureName.Equals("TemporalAA", ESearchCase::IgnoreCase))
300     Записывает в OutNameText значение LOCTEXT("TemporalAA_Name", "Temporal AA")
301     Записывает в OutTooltipText значение LOCTEXT("TemporalAA_Tooltip", "Only used if AntiAliasing is on, true:uses Temporal AA, otherwise FXAA.")
303   Иначе
303     Если (InFeatureName.Equals("AmbientCubemap", ESearchCase::IgnoreCase))
305       Записывает в OutNameText значение LOCTEXT("AmbientCubemap_Name", "Ambient Cubemap")
306       Записывает в OutTooltipText значение LOCTEXT("AmbientCubemap_Tooltip", "Ambient Cube Map")
308     Иначе
308       Если (InFeatureName.Equals("EyeAdaptation", ESearchCase::IgnoreCase))
310         Записывает в OutNameText значение LOCTEXT("EyeAdaptation_Name", "Auto Exposure")
311         Записывает в OutTooltipText значение LOCTEXT("EyeAdaptation_Tooltip", "Human like eye simulation to adapt to the brightness of the view.")
313       Иначе
313         Если (InFeatureName.Equals("LensFlares", ESearchCase::IgnoreCase))
315           Записывает в OutNameText значение LOCTEXT("LensFlares_Name", "Lens Flares")
316           Записывает в OutTooltipText значение LOCTEXT("LensFlares_Tooltip", "Image based lens flares (Simulate artifact of reflections within a camera system).")
318         Иначе
318           Если (InFeatureName.Equals("GlobalIllumination", ESearchCase::IgnoreCase))
320             Записывает в OutNameText значение LOCTEXT("GlobalIllumination_Name", "Global Illumination")
321             Записывает в OutTooltipText значение LOCTEXT("GlobalIllumination_Tooltip", "Show indirect lighting component.")
323           Иначе
323             Если (InFeatureName.Equals("AmbientOcclusion", ESearchCase::IgnoreCase))
325               Записывает в OutNameText значение LOCTEXT("AmbientOcclusion_Name", "Ambient Occlusion")
326               Записывает в OutTooltipText значение LOCTEXT("AmbientOcclusion_Tooltip", "Screen Space Ambient Occlusion")
328             Иначе
328               Если (InFeatureName.Equals("DirectLighting", ESearchCase::IgnoreCase))
330                 Записывает в OutNameText значение LOCTEXT("DirectLighting_Name", "Direct Lighting")
331                 Записывает в OutTooltipText значение LOCTEXT("DirectLighting_Tooltip", "Allows to disable all direct lighting (does not affect indirect light).")
333               Иначе
333                 Если (InFeatureName.Equals("DepthOfField", ESearchCase::IgnoreCase))
335                   Записывает в OutNameText значение LOCTEXT("DepthOfField_Name", "Depth Of Field")
336                   Записывает в OutTooltipText значение LOCTEXT("DepthOfField_Tooltip", "Depth of Field")
338                 Иначе
338                   Если (InFeatureName.Equals("MotionBlur", ESearchCase::IgnoreCase))
340                     Записывает в OutNameText значение LOCTEXT("MotionBlur_Name", "Motion Blur")
341                     Записывает в OutTooltipText значение LOCTEXT("MotionBlur_Tooltip", "MotionBlur, for now only camera motion blur.")
343                   Иначе
343                     Если (InFeatureName.Equals("SeparateTranslucency", ESearchCase::IgnoreCase))
345                       Записывает в OutNameText значение LOCTEXT("SeparateTranslucency_Name", "Separate Translucency")
346                       Записывает в OutTooltipText значение LOCTEXT("SeparateTranslucency_Tooltip", "If Translucency should be rendered into a separate RT and composited without DepthOfField.\n" "If this is false, it allows all translucent materials to be rendered in the same pass and produce a correct alpha channel for compositing (used as key).")
349                     Иначе
349                       Если (InFeatureName.Equals("ReflectionEnvironment", ESearchCase::IgnoreCase))
351                         Записывает в OutNameText значение LOCTEXT("ReflectionEnvironment_Name", "Reflection Environment")
352                         Записывает в OutTooltipText значение LOCTEXT("ReflectionEnvironment_Tooltip", "Whether to display the Reflection Environment feature, which has local reflections from Reflection Capture actors.")
354                       Иначе
354                         Если (InFeatureName.Equals("ScreenSpaceReflections", ESearchCase::IgnoreCase))
356                           Записывает в OutNameText значение LOCTEXT("ScreenSpaceReflections_Name", "Screen Space Reflections")
357                           Записывает в OutTooltipText значение LOCTEXT("ScreenSpaceReflections_Tooltip", "If screen space reflections are enabled.")
359                         Иначе
359                           Если (InFeatureName.Equals("LumenReflections", ESearchCase::IgnoreCase))
361                             Записывает в OutNameText значение LOCTEXT("LumenReflections_Name", "Lumen Reflections")
362                             Записывает в OutTooltipText значение LOCTEXT("LumenReflections_Tooltip", "Lumen Reflections")
364                           Иначе
364                             Если (InFeatureName.Equals("ContactShadows", ESearchCase::IgnoreCase))
366                               Записывает в OutNameText значение LOCTEXT("ContactShadows_Name", "Contact Shadows")
367                               Записывает в OutTooltipText значение LOCTEXT("ContactShadows_Tooltip", "If Screen space contact shadows are enabled.")
369                             Иначе
369                               Если (InFeatureName.Equals("RayTracedDistanceFieldShadows", ESearchCase::IgnoreCase))
371                                 Записывает в OutNameText значение LOCTEXT("RayTracedDistanceFieldShadows_Name", "Ray Traced Distance Field Shadows")
372                                 Записывает в OutTooltipText значение LOCTEXT("RayTracedDistanceFieldShadows_Tooltip", "If RTDF shadows are enabled.")
374                               Иначе
374                                 Если (InFeatureName.Equals("CapsuleShadows", ESearchCase::IgnoreCase))
376                                   Записывает в OutNameText значение LOCTEXT("CapsuleShadows_Name", "Capsule Shadows")
377                                   Записывает в OutTooltipText значение LOCTEXT("CapsuleShadows_Tooltip", "If Capsule shadows are enabled.")
379                                 Иначе
379                                   Если (InFeatureName.Equals("SubsurfaceScattering", ESearchCase::IgnoreCase))
381                                     Записывает в OutNameText значение LOCTEXT("SubsurfaceScattering_Name", "Subsurface Scattering")
382                                     Записывает в OutTooltipText значение LOCTEXT("SubsurfaceScattering_Tooltip", "If Screen Space Subsurface Scattering enabled.")
384                                   Иначе
384                                     Если (InFeatureName.Equals("VolumetricLightmap", ESearchCase::IgnoreCase))
386                                       Записывает в OutNameText значение LOCTEXT("VolumetricLightmap_Name", "Volumetric Lightmap")
387                                       Записывает в OutTooltipText значение LOCTEXT("VolumetricLightmap_Tooltip", "Whether to apply volumetric lightmap lighting, when present.")
389                                     Иначе
389                                       Если (InFeatureName.Equals("IndirectLightingCache", ESearchCase::IgnoreCase))
391                                         Записывает в OutNameText значение LOCTEXT("IndirectLightingCache_Name", "Indirect Lighting Cache")
392                                         Записывает в OutTooltipText значение LOCTEXT("IndirectLightingCache_Tooltip", "If the indirect lighting cache is enabled.")
394                                       Иначе
394                                         Если (InFeatureName.Equals("TexturedLightProfiles", ESearchCase::IgnoreCase))
396                                           Записывает в OutNameText значение LOCTEXT("TexturedLightProfiles_Name", "Textured Light Profiles")
397                                           Записывает в OutTooltipText значение LOCTEXT("TexturedLightProfiles_Tooltip", "LightProfiles, usually 1d textures to have a light (IES).")
399                                         Иначе
399                                           Если (InFeatureName.Equals("DynamicShadows", ESearchCase::IgnoreCase))
401                                             Записывает в OutNameText значение LOCTEXT("DynamicShadows_Name", "Dynamic Shadows")
402                                             Записывает в OutTooltipText значение LOCTEXT("DynamicShadows_Tooltip", "Non baked shadows.")
404                                           Иначе
404                                             Если (InFeatureName.Equals("Translucency", ESearchCase::IgnoreCase))
406                                               Записывает в OutNameText значение LOCTEXT("Translucency_Name", "Translucency")
407                                               Записывает в OutTooltipText значение LOCTEXT("Translucency_Tooltip", "Render translucency.")
409                                             Иначе
409                                               Если (InFeatureName.Equals("LightShafts", ESearchCase::IgnoreCase))
411                                                 Записывает в OutNameText значение LOCTEXT("LightShafts_Name", "Light Shafts")
412                                                 Записывает в OutTooltipText значение LOCTEXT("LightShafts_Tooltip", "Render LightShafts")
414                                               Иначе
414                                                 Если (InFeatureName.Equals("PrecomputedVisibility", ESearchCase::IgnoreCase))
416                                                   Записывает в OutNameText значение LOCTEXT("PrecomputedVisibility_Name", "Precomputed Visibility")
417                                                   Записывает в OutTooltipText значение LOCTEXT("PrecomputedVisibility_Tooltip", "To disable precomputed visibility.")
419                                                 Иначе
419                                                   Если (InFeatureName.Equals("ScreenSpaceAO", ESearchCase::IgnoreCase))
421                                                     Записывает в OutNameText значение LOCTEXT("ScreenSpaceAO_Name", "Screen Space AO")
422                                                     Записывает в OutTooltipText значение LOCTEXT("ScreenSpaceAO_Tooltip", "Screen space AO")
424                                                   Иначе
424                                                     Если (InFeatureName.Equals("DistanceFieldAO", ESearchCase::IgnoreCase))
426                                                       Записывает в OutNameText значение LOCTEXT("DistanceFieldAO_Name", "Distance Field AO")
427                                                       Записывает в OutTooltipText значение LOCTEXT("DistanceFieldAO_Tooltip", "Distance field AO")
429                                                     Иначе
429                                                       Если (InFeatureName.Equals("LumenGlobalIllumination", ESearchCase::IgnoreCase))
431                                                         Записывает в OutNameText значение LOCTEXT("LumenGlobalIllumination_Name", "Lumen Global Illumination")
432                                                         Записывает в OutTooltipText значение LOCTEXT("LumenGlobalIllumination_Tooltip", "Lumen Global Illumination")
434                                                       Иначе
434                                                         Если (InFeatureName.Equals("VolumetricFog", ESearchCase::IgnoreCase))
436                                                           Записывает в OutNameText значение LOCTEXT("VolumetricFog_Name", "Volumetric Fog")
437                                                           Записывает в OutTooltipText значение LOCTEXT("VolumetricFog_Tooltip", "Volumetric Fog")
439                                                         Иначе
439                                                           Если (InFeatureName.Equals("DisableOcclusionQueries", ESearchCase::IgnoreCase))
441                                                             Записывает в OutNameText значение LOCTEXT("DisableOcclusionQueries_Name", "Disable Occlusion Queries")
442                                                             Записывает в OutTooltipText значение LOCTEXT("DisableOcclusionQueries_Tooltip", "Disable hardware occlusion queries, similar to setting r.AllowOcclusionQueries=0, but just for this scene.")
444                                                           Иначе
444                                                             Если (InFeatureName.Equals("LumenScreenTraces", ESearchCase::IgnoreCase))
446                                                               Записывает в OutNameText значение LOCTEXT("LumenScreenTraces_Name", "Lumen Screen Traces")
447                                                               Записывает в OutTooltipText значение LOCTEXT("LumenScreenTraces_Tooltip", "Use screen space tracing in Lumen.")
449                                                             Иначе
449                                                               Если (InFeatureName.Equals("LumenDetailTraces", ESearchCase::IgnoreCase))
451                                                                 Записывает в OutNameText значение LOCTEXT("LumenDetailTraces_Name", "Lumen Detail Traces")
452                                                                 Записывает в OutTooltipText значение LOCTEXT("LumenDetailTraces_Tooltip", "Use detail tracing in Lumen.")
454                                                               Иначе
454                                                                 Если (InFeatureName.Equals("LumenGlobalTraces", ESearchCase::IgnoreCase))
456                                                                   Записывает в OutNameText значение LOCTEXT("LumenGlobalTraces_Name", "Lumen Global Traces")
457                                                                   Записывает в OutTooltipText значение LOCTEXT("LumenGlobalTraces_Tooltip", "Use global traces in Lumen.")
459                                                                 Иначе
459                                                                   Если (InFeatureName.Equals("LumenFarFieldTraces", ESearchCase::IgnoreCase))
461                                                                     Записывает в OutNameText значение LOCTEXT("LumenFarFieldTraces_Name", "Lumen Far Field Traces")
462                                                                     Записывает в OutTooltipText значение LOCTEXT("LumenFarFieldTraces_Tooltip", "Use far field traces in Lumen.")
464                                                                   Иначе
464                                                                     Если (InFeatureName.Equals("LumenSecondaryBounces", ESearchCase::IgnoreCase))
466                                                                       Записывает в OutNameText значение LOCTEXT("LumenSecondaryBounces_Name", "Lumen Secondary Bounces")
467                                                                       Записывает в OutTooltipText значение LOCTEXT("LumenSecondaryBounces_Tooltip", "Compute secondary bounces in Lumen.")
469                                                                     Иначе
469                                                                       Если (InFeatureName.Equals("LumenScreenSpaceDirectionalOcclusion", ESearchCase::IgnoreCase))
471                                                                         Записывает в OutNameText значение LOCTEXT("LumenScreenSpaceDirectionalOcclusion_Name", "Lumen Screen Space Directional Occlusion")
472                                                                         Записывает в OutTooltipText значение LOCTEXT("LumenScreenSpaceDirectionalOcclusion_Tooltip", "Compute screen space directional occlusion in Lumen.")
474                                                                       Иначе
474                                                                         Если (InFeatureName.Equals("LumenReuseShadowMaps", ESearchCase::IgnoreCase))
476                                                                           Записывает в OutNameText значение LOCTEXT("LumenReuseShadowMaps_Name", "Lumen Reuse Shadow Maps")
477                                                                           Записывает в OutTooltipText значение LOCTEXT("LumenReuseShadowMaps_Tooltip", "Whether to reuse shadowmaps when calculating shadowing. Can be disabled to debug view dependent lighting from shadowing technique mismatches.")
```

<a id="sym-829116"></a>

## FAvaSnapPoint::CreateScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 6 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors InAnchor,const FVector2f & InLocation)
```

AST · строки 6–11

```
8 Вызывает check(InAnchor != EAvaAnchors::Custom && InAnchor != EAvaAnchors::None)
10 Возвращает FAvaSnapPoint(nullptr, InAnchor, FVector(0.f, InLocation.X, InLocation.Y), INDEX_NONE)
```

<a id="sym-829117"></a>

## FAvaSnapPoint::CreateGuideSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 13 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateGuideSnapPoint(float Offset,EOrientation Orientation)
```

AST · строки 13–29

```
15 Объявляет — FVector Location = FVector::ZeroVector;
17 Если (Orientation == EOrientation::Orient_Horizontal)
19   Записывает в Location.Y значение 0
20   Записывает в Location.Z значение Offset
22 Иначе
24   Записывает в Location.Y значение Offset
25   Записывает в Location.Z значение 0
28 Возвращает FAvaSnapPoint(nullptr, EAvaAnchors::Custom, Location, INDEX_NONE)
```

<a id="sym-829118"></a>

## FAvaSnapPoint::CreateSelectionSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 31 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateSelectionSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 31–36

```
33 Вызывает check(InAnchor != EAvaAnchors::Custom && InAnchor != EAvaAnchors::None)
35 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829119"></a>

## FAvaSnapPoint::CreateActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 38 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 38–44

```
40 Вызывает check(InActor)
41 Вызывает check(InAnchor != EAvaAnchors::None && InAnchor != EAvaAnchors::Custom)
43 Возвращает FAvaSnapPoint(InActor, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829120"></a>

## FAvaSnapPoint::CreateActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 46 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorCustomSnapPoint(const AActor * InActor,const FVector & InLocation,int32 PointIndex)
```

AST · строки 46–51

```
48 Вызывает check(InActor)
50 Возвращает FAvaSnapPoint(InActor, EAvaAnchors::Custom, InLocation, PointIndex)
```

<a id="sym-829121"></a>

## FAvaSnapPoint::CreateActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 53 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorIndexedSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

AST · строки 53–60

```
55 Вызывает check(InActor)
56 Вызывает check(InAnchor != EAvaAnchors::Custom)
58 Возвращает FAvaSnapPoint(InActor, InAnchor, InLocation, PointIndex)
```

<a id="sym-829122"></a>

## FAvaSnapPoint::CreateLocalActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 62 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 62–67

```
64 Вызывает check(InAnchor != EAvaAnchors::None && InAnchor != EAvaAnchors::Custom)
66 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829123"></a>

## FAvaSnapPoint::CreateLocalActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 69 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorCustomSnapPoint(const FVector & InLocation,int32 PointIndex)
```

Возвращает результат FAvaSnapPoint с аргументами nullptr, EAvaAnchors::Custom, InLocation, PointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
71 Возвращает FAvaSnapPoint(nullptr, EAvaAnchors::Custom, InLocation, PointIndex)
```

<a id="sym-829124"></a>

## FAvaSnapPoint::CreateLocalActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 75 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

AST · строки 75–79

```
77 Вызывает check(InAnchor != EAvaAnchors::Custom)
78 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, PointIndex)
```

<a id="sym-829125"></a>

## FAvaSnapPoint::CreateComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 81 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 81–87

```
83 Вызывает check(InComponent)
84 Вызывает check(InAnchor != EAvaAnchors::None && InAnchor != EAvaAnchors::Custom)
86 Возвращает FAvaSnapPoint(InComponent, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829126"></a>

## FAvaSnapPoint::CreateComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 89 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentCustomSnapPoint(const USceneComponent * InComponent,const FVector & InLocation,int32 PointIndex)
```

AST · строки 89–94

```
91 Вызывает check(InComponent)
93 Возвращает FAvaSnapPoint(InComponent, EAvaAnchors::Custom, InLocation, PointIndex)
```

<a id="sym-829127"></a>

## FAvaSnapPoint::CreateComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 96 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentIndexedSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

AST · строки 96–103

```
98 Вызывает check(InComponent)
99 Вызывает check(InAnchor != EAvaAnchors::Custom)
101 Возвращает FAvaSnapPoint(InComponent, InAnchor, InLocation, PointIndex)
```

<a id="sym-829128"></a>

## FAvaSnapPoint::CreateLocalComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 105 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 105–110

```
107 Вызывает check(InAnchor != EAvaAnchors::None && InAnchor != EAvaAnchors::Custom)
109 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829129"></a>

## FAvaSnapPoint::CreateLocalComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 112 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentCustomSnapPoint(const FVector & InLocation,int32 PointIndex)
```

Возвращает результат FAvaSnapPoint с аргументами nullptr, EAvaAnchors::Custom, InLocation, PointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–116

```
114 Возвращает FAvaSnapPoint(nullptr, EAvaAnchors::Custom, InLocation, PointIndex)
```

<a id="sym-829130"></a>

## FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 118 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

AST · строки 118–122

```
120 Вызывает check(InAnchor != EAvaAnchors::Custom)
121 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, PointIndex)
```

<a id="sym-829131"></a>

## FAvaSnapPoint::CreateBoundsSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 124 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

AST · строки 124–129

```
126 Вызывает check(InAnchor != EAvaAnchors::None && InAnchor != EAvaAnchors::Custom)
128 Возвращает FAvaSnapPoint(nullptr, InAnchor, InLocation, static_cast<int32>(InDepth))
```

<a id="sym-829132"></a>

## FAvaSnapPoint::CreateNullSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 131 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateNullSnapPoint()
```

Возвращает результат FAvaSnapPoint с аргументами nullptr, EAvaAnchors::None, FVector::ZeroVector, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FAvaSnapPoint(nullptr, EAvaAnchors::None, FVector::ZeroVector, INDEX_NONE)
```

<a id="sym-829133"></a>

## FAvaSnapPoint::FAvaSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 136 · function

```
FAvaSnapPoint::FAvaSnapPoint(const UObject * InOuter,EAvaAnchors InAnchor,const FVector & InLocation,int32 InPointIndex)
```

AST · строки 136–142

```
137 Инициализирует — : Outer(InOuter) , Anchor(InAnchor) , Location(InLocation) , PointIndex(InPointIndex)
141 Пустое тело функции.
```

<a id="sym-829134"></a>

## FAvaSnapPoint::ToString

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 144 · function

```
FString FAvaSnapPoint::ToString() const
```

AST · строки 144–147

```
146 Возвращает FString::Printf(TEXT("Snap Point (%s) (%d) (%d) (%f,%f,%f)"), Outer != nullptr ? *Outer->GetName() : TEXT(""), (uint8)Anchor, PointIndex, Location.X, Location.Y, Location.Z)
```

<a id="sym-829135"></a>

## FAvaSnapPoint::IsScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 149 · function

```
bool FAvaSnapPoint::IsScreenSnapPoint() const
```

AST · строки 149–152

```
151 Возвращает Outer.IsExplicitlyNull() && Anchor != EAvaAnchors::Custom && Anchor != EAvaAnchors::None && PointIndex == INDEX_NONE
```

<a id="sym-829136"></a>

## FAvaSnapPoint::IsGuideSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 154 · function

```
bool FAvaSnapPoint::IsGuideSnapPoint() const
```

AST · строки 154–157

```
156 Возвращает Outer.IsExplicitlyNull() && Anchor == EAvaAnchors::Custom
```

<a id="sym-829137"></a>

## FAvaSnapPoint::IsSelectionSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 159 · function

```
bool FAvaSnapPoint::IsSelectionSnapPoint() const
```

AST · строки 159–162

```
161 Возвращает Outer.IsExplicitlyNull() && Anchor != EAvaAnchors::Custom && Anchor != EAvaAnchors::None && PointIndex != INDEX_NONE
```

<a id="sym-829138"></a>

## FAvaSnapPoint::IsActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Viewport/Interaction/AvaSnapPoint.cpp, строка 164 · function

```
bool FAvaSnapPoint::IsActorSnapPoint() const
```

AST · строки 164–167

```
166 Возвращает !Outer.IsExplicitlyNull()
```

<a id="sym-829139"></a>

## FAvaActorUtils::MakeOrientedBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaActorUtils.h, строка 17 · prototype

```
FOrientedBox FAvaActorUtils::MakeOrientedBox(const FBox & InLocalBox,const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-0829.md#sym-828776)

<a id="sym-829140"></a>

## FAvaActorUtils::GetActorLocalBoundingBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaActorUtils.h, строка 19 · prototype

```
FBox FAvaActorUtils::GetActorLocalBoundingBox(const AActor * InActor,bool bIncludeFromChildActors=false,bool bMustBeRegistered=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828777)

<a id="sym-829141"></a>

## FAvaActorUtils::GetComponentLocalBoundingBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaActorUtils.h, строка 21 · prototype

```
FBox FAvaActorUtils::GetComponentLocalBoundingBox(const USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0829.md#sym-828779)

<a id="sym-829142"></a>

## FAvaActorUtils::GetSceneInterfaceFromActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaActorUtils.h, строка 23 · prototype

```
IAvaSceneInterface * FAvaActorUtils::GetSceneInterfaceFromActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828780)

<a id="sym-829143"></a>

## UAvaAttributeContainer::Initialize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 24 · prototype

```
void UAvaAttributeContainer::Initialize(UAvaSceneSettings * InSceneSettings)
```

[Разбор связанной реализации](symbols-0829.md#sym-828781)

<a id="sym-829144"></a>

## UAvaAttributeContainer::AddTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 26 · prototype

```
UE_API bool UAvaAttributeContainer::AddTagAttribute(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0829.md#sym-828782)

<a id="sym-829145"></a>

## UAvaAttributeContainer::RemoveTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 27 · prototype

```
UE_API bool UAvaAttributeContainer::RemoveTagAttribute(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0829.md#sym-828783)

<a id="sym-829146"></a>

## UAvaAttributeContainer::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 28 · prototype

```
UE_API bool UAvaAttributeContainer::ContainsTagAttribute(const FAvaTagHandle & InTagHandle) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828784)

<a id="sym-829147"></a>

## UAvaAttributeContainer::AddNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 30 · prototype

```
UE_API bool UAvaAttributeContainer::AddNameAttribute(FName InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828786)

<a id="sym-829148"></a>

## UAvaAttributeContainer::RemoveNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 31 · prototype

```
UE_API bool UAvaAttributeContainer::RemoveNameAttribute(FName InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828787)

<a id="sym-829149"></a>

## UAvaAttributeContainer::ContainsNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaAttributeContainer.h, строка 32 · prototype

```
UE_API bool UAvaAttributeContainer::ContainsNameAttribute(FName InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828788)

<a id="sym-829150"></a>

## ToUnderlyingType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 69 · function

```
auto ToUnderlyingType(Enum Val)
```

AST · строки 69–72

```
71 Возвращает static_cast<std::underlying_type_t<Enum>>(Val)
```

<a id="sym-829151"></a>

## GetDAlignment

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 78 · function

```
EAvaDepthAlignment GetDAlignment(AvaAlignment InAlignment)
```

AST · строки 78–81

```
80 Возвращает static_cast<EAvaDepthAlignment>((0xFF & InAlignment) >> 0)
```

<a id="sym-829152"></a>

## GetHAlignment

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 85 · function

```
EAvaHorizontalAlignment GetHAlignment(AvaAlignment InAlignment)
```

AST · строки 85–88

```
87 Возвращает static_cast<EAvaHorizontalAlignment>((0xFF00 & InAlignment) >> 8)
```

<a id="sym-829153"></a>

## GetVAlignment

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 92 · function

```
EAvaVerticalAlignment GetVAlignment(AvaAlignment InAlignment)
```

AST · строки 92–95

```
94 Возвращает static_cast<EAvaVerticalAlignment>((0xFF0000 & InAlignment) >> 16)
```

<a id="sym-829154"></a>

## GetLocationFromAlignment

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 99 · function

```
FVector GetLocationFromAlignment(AvaAlignment InAlignment,FVector Size3D)
```

AST · строки 99–156

```
101 Объявляет — FVector AnchorLocation = FVector::ZeroVector;
104 Объявляет — const EAvaDepthAlignment Depth = GetDAlignment(InAlignment);
106 Выбор ветви — switch (Depth)
108   Ветка EAvaDepthAlignment::Back
109     Записывает в AnchorLocation.X значение -Size3D.X / 2.f
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EAvaDepthAlignment::Center
112     Записывает в AnchorLocation.X значение 0.f
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EAvaDepthAlignment::Front
115     Записывает в AnchorLocation.X значение Size3D.X / 2.f
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118     Возвращает FVector::ZeroVector
121 Объявляет — const EAvaHorizontalAlignment Horizontal = GetHAlignment(InAlignment);
123 Выбор ветви — switch (Horizontal)
125   Ветка EAvaHorizontalAlignment::Left
126     Записывает в AnchorLocation.Y значение -Size3D.Y / 2.f
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EAvaHorizontalAlignment::Center
129     Записывает в AnchorLocation.Y значение 0.f
130     Выходит из ближайшего цикла или switch — break;
131   Ветка EAvaHorizontalAlignment::Right
132     Записывает в AnchorLocation.Y значение Size3D.Y / 2.f
133     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Возвращает FVector::ZeroVector
138 Объявляет — const EAvaVerticalAlignment Vertical = GetVAlignment(InAlignment);
140 Выбор ветви — switch (Vertical)
142   Ветка EAvaVerticalAlignment::Bottom
143     Записывает в AnchorLocation.Z значение -Size3D.Z / 2.f
144     Выходит из ближайшего цикла или switch — break;
145   Ветка EAvaVerticalAlignment::Center
146     Записывает в AnchorLocation.Z значение 0.f
147     Выходит из ближайшего цикла или switch — break;
148   Ветка EAvaVerticalAlignment::Top
149     Записывает в AnchorLocation.Z значение Size3D.Z / 2.f
150     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Возвращает FVector::ZeroVector
155 Возвращает AnchorLocation
```

<a id="sym-829155"></a>

## MakeAlignment

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 159 · function

```
AvaAlignment MakeAlignment(EAvaDepthAlignment Depth,EAvaHorizontalAlignment Horizontal,EAvaVerticalAlignment Vertical)
```

AST · строки 159–162

```
161 Возвращает AvaAlignment(static_cast<uint8>(Vertical) << 16 | static_cast<uint8>(Horizontal) << 8 | static_cast<uint8>(Depth) << 0)
```

<a id="sym-829156"></a>

## FAvaColorChangeData::FAvaColorChangeData

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 189 · function

```
FAvaColorChangeData::FAvaColorChangeData()
```

AST · строки 189–192

```
190 Инициализирует — : ColorStyle(EAvaColorStyle::None), PrimaryColor(FLinearColor::White), SecondaryColor(FLinearColor::White), bIsUnlit(true)
191 Пустое тело функции.
```

<a id="sym-829157"></a>

## FAvaColorChangeData::FAvaColorChangeData

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 194 · function

```
FAvaColorChangeData::FAvaColorChangeData(EAvaColorStyle InColorStyle,const FLinearColor & InPrimaryColor,const FLinearColor & InSecondaryColor,bool bInIsUnlit)
```

AST · строки 194–197

```
195 Инициализирует — : ColorStyle(InColorStyle), PrimaryColor(InPrimaryColor), SecondaryColor(InSecondaryColor), bIsUnlit(bInIsUnlit)
196 Пустое тело функции.
```

<a id="sym-829158"></a>

## FAvaColorChangeData::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 199 · function

```
bool FAvaColorChangeData::operator ==(const FAvaColorChangeData & InOtherColorData) const
```

AST · строки 199–206

```
201 Возвращает ColorStyle == InOtherColorData.ColorStyle && PrimaryColor == InOtherColorData.PrimaryColor && SecondaryColor == InOtherColorData.SecondaryColor && bIsUnlit == InOtherColorData.bIsUnlit
```

<a id="sym-829159"></a>

## FAvaColorChangeData::operator !=

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaDefs.h, строка 208 · function

```
bool FAvaColorChangeData::operator !=(const FAvaColorChangeData & InOtherColorData) const
```

AST · строки 208–211

```
210 Возвращает !operator==(InOtherColorData)
```

<a id="sym-829160"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAva,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-829161"></a>

## FAvaOutlinerUtils::EditorGetOutliner

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaOutlinerUtils.h, строка 19 · prototype

```
TSharedPtr<IAvaOutliner> FAvaOutlinerUtils::EditorGetOutliner(const UWorld * const InWorld)
```

[Разбор связанной реализации](symbols-0829.md#sym-828814)

Комментарий исходника

```
Returns the Motion Design outliner from the outliner module at runtime in the editor.
```

<a id="sym-829162"></a>

## FAvaOutlinerUtils::EditorOutlinerChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaOutlinerUtils.h, строка 22 · prototype

```
TArray<AActor * > FAvaOutlinerUtils::EditorOutlinerChildActors(TSharedPtr<IAvaOutliner> InOutliner,AActor * const InParentActor=nullptr)
```

[Разбор связанной реализации](symbols-0829.md#sym-828816)

Комментарий исходника

```
Returns an array of direct child actors attached to a parent actor or all root level actors if the parent actor is null.
```

<a id="sym-829163"></a>

## FAvaOutlinerUtils::EditorOutlinerItemsToActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaOutlinerUtils.h, строка 28 · prototype

```
bool FAvaOutlinerUtils::EditorOutlinerItemsToActors(const TArray<FAvaOutlinerItemPtr> & InItems,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0829.md#sym-828815)

Комментарий исходника

```
Gets an array of actors from an array of outliner items while maintaining index ordering (for actor outliner items only).
Returns false and an empty OutActors if any outliner items are invalid or any actor objects they represent are invalid.
```

<a id="sym-829164"></a>

## AAvaScene::NotifySceneEvent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 39 · prototype

```
void AAvaScene::NotifySceneEvent(ESceneAction InAction)
```

[Разбор связанной реализации](symbols-0829.md#sym-828818)

<a id="sym-829165"></a>

## AAvaScene::GetScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 42 · prototype

```
AAvaScene * AAvaScene::GetScene(ULevel * InLevel,bool bInCreateSceneIfNotFound)
```

[Разбор связанной реализации](symbols-0829.md#sym-828819)

<a id="sym-829166"></a>

## AAvaScene::AAvaScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 44 · prototype

```
AAvaScene::AAvaScene()
```

[Разбор связанной реализации](symbols-0829.md#sym-828820)

<a id="sym-829167"></a>

## AAvaScene::GetScenePlayback

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 46 · prototype

```
IAvaSequencePlaybackObject * AAvaScene::GetScenePlayback() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828821)

<a id="sym-829168"></a>

## AAvaScene::ShouldAutoStartMode

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 49 · function

```
bool AAvaScene::ShouldAutoStartMode() const
```

AST · строки 49–52

```
51 Возвращает bAutoStartMode
```

<a id="sym-829169"></a>

## AAvaScene::SetAutoStartMode

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 54 · prototype

```
void AAvaScene::SetAutoStartMode(bool bInAutoStartMode)
```

[Разбор связанной реализации](symbols-0829.md#sym-828822)

<a id="sym-829170"></a>

## AAvaScene::GetOutlinerData

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 56 · function

```
TArray<uint8> & AAvaScene::GetOutlinerData()
```

Границы Ctags · строки 56–56

```
56 Возвращает OutlinerData
```

<a id="sym-829171"></a>

## AAvaScene::OnWorldRenamed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 58 · prototype

```
void AAvaScene::OnWorldRenamed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0829.md#sym-828823)

<a id="sym-829172"></a>

## AAvaScene::OnGetWorldTags

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 60 · prototype

```
void AAvaScene::OnGetWorldTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828824)

<a id="sym-829173"></a>

## AAvaScene::GetSceneLevel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 64 · prototype

```
ULevel * AAvaScene::GetSceneLevel() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828825)

Комментарий исходника

```
~ Begin IAvaSceneInterface
```

<a id="sym-829174"></a>

## AAvaScene::GetSceneSettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 65 · function

```
UAvaSceneSettings * AAvaScene::GetSceneSettings() const
```

AST · строки 65–65

```
65 Возвращает SceneSettings
```

<a id="sym-829175"></a>

## AAvaScene::GetAttributeContainer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 66 · function

```
UAvaAttributeContainer * AAvaScene::GetAttributeContainer() const
```

AST · строки 66–66

```
66 Возвращает AttributeContainer
```

<a id="sym-829176"></a>

## AAvaScene::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 67 · function

```
FAvaSceneTree & AAvaScene::GetSceneTree()
```

Границы Ctags · строки 67–67

```
67 Возвращает SceneTree
```

<a id="sym-829177"></a>

## AAvaScene::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 68 · function

```
const FAvaSceneTree & AAvaScene::GetSceneTree() const
```

Границы Ctags · строки 68–68

```
68 Возвращает SceneTree
```

<a id="sym-829178"></a>

## AAvaScene::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 69 · prototype

```
IAvaSequencePlaybackObject * AAvaScene::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828826)

<a id="sym-829179"></a>

## AAvaScene::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 70 · function

```
IAvaSequenceProvider * AAvaScene::GetSequenceProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 70–70

```
70 Возвращает this
```

<a id="sym-829180"></a>

## AAvaScene::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 71 · function

```
const IAvaSequenceProvider * AAvaScene::GetSequenceProvider() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 71–71

```
71 Возвращает this
```

<a id="sym-829181"></a>

## AAvaScene::GetOrCreateRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 72 · prototype

```
URemoteControlPreset * AAvaScene::GetOrCreateRemoteControlPreset(bool bInCallModify=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828827)

<a id="sym-829182"></a>

## AAvaScene::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 73 · prototype

```
URemoteControlPreset * AAvaScene::GetRemoteControlPreset() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828828)

<a id="sym-829183"></a>

## AAvaScene::DestroyRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 74 · prototype

```
void AAvaScene::DestroyRemoteControlPreset(bool bInCallModify=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828829)

<a id="sym-829184"></a>

## AAvaScene::IsRemoteControlPresetExpectedToBePresent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 75 · prototype

```
bool AAvaScene::IsRemoteControlPresetExpectedToBePresent() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828830)

<a id="sym-829185"></a>

## AAvaScene::GetNavigationToolSaveState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 77 · function

```
FNavigationToolSaveState & AAvaScene::GetNavigationToolSaveState()
```

Границы Ctags · строки 77–77

```
77 Возвращает NavigationToolState
```

<a id="sym-829186"></a>

## AAvaScene::ToUObject

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 82 · prototype

```
UObject * AAvaScene::ToUObject()
```

[Разбор связанной реализации](symbols-0829.md#sym-828831)

Комментарий исходника

```
~ Begin IAvaSequenceProvider
```

<a id="sym-829187"></a>

## AAvaScene::GetContextWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 83 · prototype

```
UWorld * AAvaScene::GetContextWorld() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828832)

<a id="sym-829188"></a>

## AAvaScene::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 84 · prototype

```
bool AAvaScene::CreateDirectorInstance(UAvaSequence & InSequence,IMovieScenePlayer & InPlayer,const FMovieSceneSequenceID & InSequenceID,UObject * & OutDirectorInstance)
```

[Разбор связанной реализации](symbols-0829.md#sym-828833)

<a id="sym-829189"></a>

## AAvaScene::AddSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 85 · prototype

```
bool AAvaScene::AddSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0829.md#sym-828834)

<a id="sym-829190"></a>

## AAvaScene::AddSequences

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 86 · prototype

```
uint32 AAvaScene::AddSequences(TConstArrayView<UAvaSequence * > InSequences)
```

[Разбор связанной реализации](symbols-0829.md#sym-828835)

<a id="sym-829191"></a>

## AAvaScene::RemoveSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 87 · prototype

```
void AAvaScene::RemoveSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0829.md#sym-828836)

<a id="sym-829192"></a>

## AAvaScene::SetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 88 · prototype

```
void AAvaScene::SetDefaultSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0829.md#sym-828837)

<a id="sym-829193"></a>

## AAvaScene::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 89 · prototype

```
UAvaSequence * AAvaScene::GetDefaultSequence() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828838)

<a id="sym-829194"></a>

## AAvaScene::GetSequences

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 90 · function

```
const TArray<TObjectPtr<UAvaSequence>> & AAvaScene::GetSequences() const
```

Границы Ctags · строки 90–90

```
90 Возвращает Animations
```

<a id="sym-829195"></a>

## AAvaScene::GetRootSequences

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 91 · function

```
const TArray<TWeakObjectPtr<UAvaSequence>> & AAvaScene::GetRootSequences() const
```

Границы Ctags · строки 91–91

```
91 Возвращает RootAnimations
```

<a id="sym-829196"></a>

## AAvaScene::GetRootSequencesMutable

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 92 · function

```
TArray<TWeakObjectPtr<UAvaSequence>> & AAvaScene::GetRootSequencesMutable()
```

Границы Ctags · строки 92–92

```
92 Возвращает RootAnimations
```

<a id="sym-829197"></a>

## AAvaScene::GetSequenceProviderDebugName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 93 · prototype

```
FName AAvaScene::GetSequenceProviderDebugName() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828839)

<a id="sym-829198"></a>

## AAvaScene::GetEditorSequencer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 95 · function

```
TSharedPtr<ISequencer> AAvaScene::GetEditorSequencer() const
```

Возвращает результат EditorSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает EditorSequencer.Pin()
```

<a id="sym-829199"></a>

## AAvaScene::OnEditorSequencerCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 96 · prototype

```
void AAvaScene::OnEditorSequencerCreated(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0829.md#sym-828840)

<a id="sym-829200"></a>

## AAvaScene::GetDirectorBlueprint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 97 · function

```
bool AAvaScene::GetDirectorBlueprint(UAvaSequence & InSequence,UBlueprint * & OutBlueprint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-829201"></a>

## AAvaScene::GetOnSequenceTreeRebuilt

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 99 · function

```
FSimpleMulticastDelegate & AAvaScene::GetOnSequenceTreeRebuilt()
```

Границы Ctags · строки 99–99

```
99 Возвращает OnTreeAnimationRebuilt
```

<a id="sym-829202"></a>

## AAvaScene::ScheduleRebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 100 · prototype

```
void AAvaScene::ScheduleRebuildSequenceTree()
```

[Разбор связанной реализации](symbols-0829.md#sym-828841)

<a id="sym-829203"></a>

## AAvaScene::RebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 101 · prototype

```
void AAvaScene::RebuildSequenceTree()
```

[Разбор связанной реализации](symbols-0829.md#sym-828843)

<a id="sym-829204"></a>

## AAvaScene::OnValuesApplied_Implementation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 105 · prototype

```
void AAvaScene::OnValuesApplied_Implementation()
```

[Разбор связанной реализации](symbols-0829.md#sym-828844)

Комментарий исходника

```
~ Begin IAvaRemoteControlInterface
```

<a id="sym-829205"></a>

## AAvaScene::PostActorCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 109 · prototype

```
void AAvaScene::PostActorCreated()
```

[Разбор связанной реализации](symbols-0829.md#sym-828845)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-829206"></a>

## AAvaScene::PreInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 110 · prototype

```
void AAvaScene::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-0829.md#sym-828846)

<a id="sym-829207"></a>

## AAvaScene::BeginPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 111 · prototype

```
void AAvaScene::BeginPlay()
```

[Разбор связанной реализации](symbols-0829.md#sym-828847)

<a id="sym-829208"></a>

## AAvaScene::EndPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 112 · prototype

```
void AAvaScene::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828848)

<a id="sym-829209"></a>

## AAvaScene::IsSelectable

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 114 · function

```
bool AAvaScene::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-829210"></a>

## AAvaScene::SupportsExternalPackaging

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 115 · function

```
bool AAvaScene::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-829211"></a>

## AAvaScene::PostLoad

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 120 · prototype

```
void AAvaScene::PostLoad()
```

[Разбор связанной реализации](symbols-0829.md#sym-828849)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-829212"></a>

## AAvaScene::PostInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 121 · prototype

```
void AAvaScene::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0829.md#sym-828850)

<a id="sym-829213"></a>

## AAvaScene::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 122 · prototype

```
void AAvaScene::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

[Разбор связанной реализации](symbols-0829.md#sym-828851)

<a id="sym-829214"></a>

## AAvaScene::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 123 · prototype

```
void AAvaScene::PostEditImport()
```

[Разбор связанной реализации](symbols-0829.md#sym-828852)

<a id="sym-829215"></a>

## AAvaScene::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 125 · prototype

```
void AAvaScene::PostEditUndo()
```

[Разбор связанной реализации](symbols-0829.md#sym-828853)

<a id="sym-829216"></a>

## AAvaScene::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 127 · prototype

```
void AAvaScene::BeginDestroy()
```

[Разбор связанной реализации](symbols-0829.md#sym-828854)

<a id="sym-829217"></a>

## AAvaScene::RegisterObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 130 · prototype

```
void AAvaScene::RegisterObjects()
```

[Разбор связанной реализации](symbols-0829.md#sym-828855)

<a id="sym-829218"></a>

## AAvaScene::UnregisterObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaScene.h, строка 131 · prototype

```
void AAvaScene::UnregisterObjects()
```

[Разбор связанной реализации](symbols-0829.md#sym-828856)

<a id="sym-829219"></a>

## UAvaSceneSettings::GetSceneAttributesPropertyName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSettings.h, строка 19 · function

```
FName UAvaSceneSettings::GetSceneAttributesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAvaSceneSettings, SceneAttributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GET_MEMBER_NAME_CHECKED(UAvaSceneSettings, SceneAttributes)
```

<a id="sym-829220"></a>

## UAvaSceneSettings::GetSceneRigPropertyName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSettings.h, строка 24 · function

```
FName UAvaSceneSettings::GetSceneRigPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAvaSceneSettings, SceneRig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GET_MEMBER_NAME_CHECKED(UAvaSceneSettings, SceneRig)
```

<a id="sym-829221"></a>

## UAvaSceneSettings::GetSceneAttributes

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSettings.h, строка 29 · function

```
TConstArrayView<TObjectPtr<UAvaAttribute>> UAvaSceneSettings::GetSceneAttributes() const
```

AST · строки 29–32

```
31 Возвращает SceneAttributes
```

<a id="sym-829222"></a>

## UAvaSceneSettings::GetSceneRig

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSettings.h, строка 34 · function

```
FSoftObjectPath UAvaSceneSettings::GetSceneRig() const
```

AST · строки 34–37

```
36 Возвращает SceneRig
```

<a id="sym-829223"></a>

## UAvaSceneSettings::SetSceneRig

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSettings.h, строка 39 · function

```
void UAvaSceneSettings::SetSceneRig(const FSoftObjectPath & InSceneRig)
```

Выполняет присваивание SceneRig из InSceneRig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в SceneRig значение InSceneRig
```

<a id="sym-829224"></a>

## UAvaSceneSubsystem::RegisterSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 23 · prototype

```
void UAvaSceneSubsystem::RegisterSceneInterface(ULevel * InLevel,IAvaSceneInterface * InSceneInterface)
```

[Разбор связанной реализации](symbols-0829.md#sym-828858)

<a id="sym-829225"></a>

## UAvaSceneSubsystem::GetTicker

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 25 · prototype

```
UE_API FTSTicker & UAvaSceneSubsystem::GetTicker()
```

[Разбор связанной реализации](symbols-0829.md#sym-828859)

<a id="sym-829226"></a>

## UAvaSceneSubsystem::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 28 · prototype

```
UE_API IAvaSceneInterface * UAvaSceneSubsystem::GetSceneInterface() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828860)

Комментарий исходника

```
Gets the Scene Interface for the World's Persistent Level
```

<a id="sym-829227"></a>

## UAvaSceneSubsystem::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 31 · prototype

```
UE_API IAvaSceneInterface * UAvaSceneSubsystem::GetSceneInterface(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828861)

Комментарий исходника

```
Gets the Scene Interface for the provided Level
```

<a id="sym-829228"></a>

## UAvaSceneSubsystem::FindSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 34 · prototype

```
UE_API IAvaSceneInterface * UAvaSceneSubsystem::FindSceneInterface(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0829.md#sym-828862)

Комментарий исходника

```
Returns the first interface found in the given Level, if any
```

<a id="sym-829229"></a>

## UAvaSceneSubsystem::IsReadyToPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 38 · prototype

```
UE_API bool UAvaSceneSubsystem::IsReadyToPlay(const UObject * InContextObject) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828863)

Комментарий исходника

```
Determines whether the motion design is ready for play
```

<a id="sym-829230"></a>

## UAvaSceneSubsystem::FlushBuilds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 42 · prototype

```
UE_API void UAvaSceneSubsystem::FlushBuilds()
```

[Разбор связанной реализации](symbols-0829.md#sym-828864)

Комментарий исходника

```
Completes all pending work from Motion Design build systems (e.g. Text3D)
```

<a id="sym-829231"></a>

## UAvaSceneSubsystem::GatherSceneTreeActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 51 · prototype

```
UE_API TArray<AActor * > UAvaSceneSubsystem::GatherSceneTreeActors(const UObject * InContextObject,const AActor * InParentActor=nullptr,bool bInIncludeDescendants=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828865)

Комментарий исходника

```
Gathers actors in order of their appearance in the tree 
@param InContextObject the context object to get the level from
@param InParentActor if specified, only the children (and optionally including descendants) of this actor will be considered. If not specified, all the actors in the context level will be used.
@param bInIncludeDescendants if specified, descendants of the given parent actor will also be considered.
```

<a id="sym-829232"></a>

## UAvaSceneSubsystem::PostInitialize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 55 · prototype

```
UE_API void UAvaSceneSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0829.md#sym-828867)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-829233"></a>

## UAvaSceneSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 56 · prototype

```
UE_API bool UAvaSceneSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828868)

<a id="sym-829234"></a>

## UAvaSceneSubsystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 60 · prototype

```
UE_API bool UAvaSceneSubsystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828869)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-829235"></a>

## UAvaSceneSubsystem::Tick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 61 · prototype

```
UE_API void UAvaSceneSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0829.md#sym-828870)

<a id="sym-829236"></a>

## UAvaSceneSubsystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/AvaSceneSubsystem.h, строка 62 · prototype

```
UE_API TStatId UAvaSceneSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828871)

<a id="sym-829237"></a>

## UAvaGameInstance::UAvaGameInstance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 33 · prototype

```
UE_API UAvaGameInstance::UAvaGameInstance()
```

[Разбор связанной реализации](symbols-0829.md#sym-828876)

<a id="sym-829238"></a>

## UAvaGameInstance::Create

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 39 · prototype

```
UE_API UAvaGameInstance * UAvaGameInstance::Create(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0829.md#sym-828877)

Комментарий исходника

```
Creates a new Motion Design Game instance from the given Motion Design Template Asset.
Supported asset types: UWorld (Level).
```

<a id="sym-829239"></a>

## UAvaGameInstance::CreateWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 42 · prototype

```
UE_INTERNAL UE_API bool UAvaGameInstance::CreateWorld()
```

Комментарий исходника

```
Create the game world
```

<a id="sym-829240"></a>

## UAvaGameInstance::IsWorldCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 44 · function

```
bool UAvaGameInstance::IsWorldCreated() const
```

AST · строки 44–44

```
44 Возвращает bWorldCreated
```

<a id="sym-829241"></a>

## UAvaGameInstance::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 46 · function

```
UWorld * UAvaGameInstance::GetPlayWorld() const
```

Возвращает результат PlayWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает PlayWorld.Get()
```

<a id="sym-829242"></a>

## UAvaGameInstance::BeginPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 48 · prototype

```
UE_API bool UAvaGameInstance::BeginPlayWorld(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

[Разбор связанной реализации](symbols-0829.md#sym-828879)

<a id="sym-829243"></a>

## UAvaGameInstance::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 56 · prototype

```
UE_API void UAvaGameInstance::RequestEndPlayWorld(bool bForceImmediate)
```

[Разбор связанной реализации](symbols-0829.md#sym-828880)

Комментарий исходника

```
The end play is normally requested to be done on the next Tick(). This is to
avoid having the world destroyed while within the Tick() of that world.
However, when shutting down, we need to force the end play to be done immediately because
there will not a be a next Tick().
```

<a id="sym-829244"></a>

## UAvaGameInstance::RequestUnloadWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 58 · prototype

```
UE_API void UAvaGameInstance::RequestUnloadWorld(bool bForceImmediate)
```

[Разбор связанной реализации](symbols-0829.md#sym-828881)

<a id="sym-829245"></a>

## UAvaGameInstance::IsWorldPlaying

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 60 · function

```
bool UAvaGameInstance::IsWorldPlaying() const
```

AST · строки 60–60

```
60 Возвращает bWorldPlaying
```

<a id="sym-829246"></a>

## UAvaGameInstance::CancelWorldRequests

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 65 · prototype

```
UE_API void UAvaGameInstance::CancelWorldRequests()
```

[Разбор связанной реализации](symbols-0829.md#sym-828882)

Комментарий исходника

```
Cancel any pending EndPlayWorld or UnloadWorld requests.
```

<a id="sym-829247"></a>

## UAvaGameInstance::UpdateSceneViewportSize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 71 · prototype

```
UE_API void UAvaGameInstance::UpdateSceneViewportSize(const FIntPoint & InViewportSize)
```

[Разбор связанной реализации](symbols-0829.md#sym-828885)

Комментарий исходника

```
The output channels can be resized during playback, if this happens, the
scene viewport needs to be updated to reflect the change.
```

<a id="sym-829248"></a>

## UAvaGameInstance::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 73 · prototype

```
UE_API void UAvaGameInstance::UpdateRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0829.md#sym-828883)

<a id="sym-829249"></a>

## UAvaGameInstance::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 75 · prototype

```
UE_API UTextureRenderTarget2D * UAvaGameInstance::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828884)

<a id="sym-829250"></a>

## UAvaGameInstance::IsRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 80 · function

```
bool UAvaGameInstance::IsRenderTargetReady() const
```

AST · строки 80–80

```
80 Возвращает bIsRenderTargetReady
```

<a id="sym-829251"></a>

## UAvaGameInstance::ResetRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 85 · function

```
void UAvaGameInstance::ResetRenderTargetReady()
```

Выполняет присваивание bIsRenderTargetReady из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bIsRenderTargetReady значение false
```

<a id="sym-829252"></a>

## UAvaGameInstance::GetSceneViewport

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 91 · function

```
TSharedPtr<FSceneViewport> UAvaGameInstance::GetSceneViewport() const
```

AST · строки 91–91

```
91 Возвращает Viewport
```

<a id="sym-829253"></a>

## UAvaGameInstance::GetAvaGameViewportClient

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 97 · function

```
UAvaGameViewportClient * UAvaGameInstance::GetAvaGameViewportClient() const
```

AST · строки 97–97

```
97 Возвращает ViewportClient
```

<a id="sym-829254"></a>

## UAvaGameInstance::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 99 · prototype

```
UAvaGameInstance::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAvaGameInstanceEvent,UAvaGameInstance *,FName)
```

Явное объявление · строки 99–99

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaGameInstanceEvent,UAvaGameInstance *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-829255"></a>

## UAvaGameInstance::GetOnEndPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 102 · function

```
FOnAvaGameInstanceEvent & UAvaGameInstance::GetOnEndPlay()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnEndPlay
```

<a id="sym-829256"></a>

## UAvaGameInstance::GetOnRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 105 · function

```
FOnAvaGameInstanceEvent & UAvaGameInstance::GetOnRenderTargetReady()
```

Границы Ctags · строки 105–105

```
105 Возвращает OnRenderTargetReady
```

<a id="sym-829257"></a>

## UAvaGameInstance::EditorTick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 109 · prototype

```
void UAvaGameInstance::EditorTick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0829.md#sym-828886)

<a id="sym-829258"></a>

## UAvaGameInstance::TickInternal

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 112 · prototype

```
void UAvaGameInstance::TickInternal(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0829.md#sym-828887)

<a id="sym-829259"></a>

## UAvaGameInstance::UnloadWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 114 · prototype

```
UE_API void UAvaGameInstance::UnloadWorld(bool bInShutdown)
```

[Разбор связанной реализации](symbols-0829.md#sym-828888)

<a id="sym-829260"></a>

## UAvaGameInstance::EndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 115 · prototype

```
UE_API void UAvaGameInstance::EndPlayWorld()
```

[Разбор связанной реализации](symbols-0829.md#sym-828889)

<a id="sym-829261"></a>

## UAvaGameInstance::OnEndFrameTick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 116 · prototype

```
UE_API void UAvaGameInstance::OnEndFrameTick()
```

[Разбор связанной реализации](symbols-0829.md#sym-828890)

<a id="sym-829262"></a>

## UAvaGameInstance::OnEnginePreExit

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 117 · prototype

```
UE_API void UAvaGameInstance::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0829.md#sym-828891)

<a id="sym-829263"></a>

## UAvaGameInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 120 · prototype

```
UE_API void UAvaGameInstance::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0829.md#sym-828892)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-829264"></a>

## UAvaGameInstance::GetStatId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 121 · prototype

```
UE_API TStatId UAvaGameInstance::GetStatId() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828893)

<a id="sym-829265"></a>

## UAvaGameInstance::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 125 · prototype

```
UE_API bool UAvaGameInstance::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828894)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-829266"></a>

## UAvaGameInstance::GetTickableGameObjectWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 126 · prototype

```
UE_API UWorld * UAvaGameInstance::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828895)

<a id="sym-829267"></a>

## UAvaGameInstance::CreateInitialPlayer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 130 · prototype

```
UE_API ULocalPlayer * UAvaGameInstance::CreateInitialPlayer(FString & OutError)
```

[Разбор связанной реализации](symbols-0829.md#sym-828896)

Комментарий исходника

```
~ Begin UGameInstance
```

<a id="sym-829268"></a>

## UAvaGameInstance::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameInstance.h, строка 134 · prototype

```
UE_API void UAvaGameInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0829.md#sym-828897)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-829269"></a>

## UAvaGameViewportClient::Draw

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameViewportClient.h, строка 21 · prototype

```
void UAvaGameViewportClient::Draw(FViewport * InViewport,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0829.md#sym-828899)

Комментарий исходника

```
~ Begin FViewportClient
```

<a id="sym-829270"></a>

## UAvaGameViewportClient::IsStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameViewportClient.h, строка 22 · prototype

```
bool UAvaGameViewportClient::IsStatEnabled(const FString & InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828900)

<a id="sym-829271"></a>

## UAvaGameViewportClient::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameViewportClient.h, строка 25 · prototype

```
void UAvaGameViewportClient::AddReferencedObjects(UObject * InThis,FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0829.md#sym-828901)

<a id="sym-829272"></a>

## UAvaGameViewportClient::SetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameViewportClient.h, строка 27 · prototype

```
void UAvaGameViewportClient::SetRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0829.md#sym-828902)

<a id="sym-829273"></a>

## UAvaGameViewportClient::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGameViewportClient.h, строка 29 · function

```
UTextureRenderTarget2D * UAvaGameViewportClient::GetRenderTarget() const
```

Возвращает результат RenderTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает RenderTarget.Get()
```

<a id="sym-829274"></a>

## UAvaGizmoComponent::UAvaGizmoComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 90 · prototype

```
UAvaGizmoComponent::UAvaGizmoComponent()
```

[Разбор связанной реализации](symbols-0829.md#sym-828903)

<a id="sym-829275"></a>

## UAvaGizmoComponent::PostLoad

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 92 · prototype

```
void UAvaGizmoComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0829.md#sym-828904)

<a id="sym-829276"></a>

## UAvaGizmoComponent::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 95 · prototype

```
void UAvaGizmoComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0829.md#sym-828905)

<a id="sym-829277"></a>

## UAvaGizmoComponent::OnRegister

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 98 · prototype

```
void UAvaGizmoComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0829.md#sym-828906)

<a id="sym-829278"></a>

## UAvaGizmoComponent::OnUnregister

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 99 · prototype

```
void UAvaGizmoComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0829.md#sym-828907)

<a id="sym-829279"></a>

## UAvaGizmoComponent::OnComponentCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 101 · prototype

```
void UAvaGizmoComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0829.md#sym-828908)

<a id="sym-829280"></a>

## UAvaGizmoComponent::OnComponentDestroyed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 102 · prototype

```
void UAvaGizmoComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0829.md#sym-828909)

<a id="sym-829281"></a>

## UAvaGizmoComponent::ApplyGizmoValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 105 · prototype

```
void UAvaGizmoComponent::ApplyGizmoValues()
```

[Разбор связанной реализации](symbols-0829.md#sym-828910)

Комментарий исходника

```
Applies the gizmo values to all primitive components in the parent actor.
```

<a id="sym-829282"></a>

## UAvaGizmoComponent::RestoreComponentValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 108 · prototype

```
void UAvaGizmoComponent::RestoreComponentValues()
```

[Разбор связанной реализации](symbols-0829.md#sym-828912)

Комментарий исходника

```
Applies the original (visibility etc) property values to the Actor. Use prior to component removal.
```

<a id="sym-829283"></a>

## UAvaGizmoComponent::IsGizmoEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 112 · function

```
const bool UAvaGizmoComponent::IsGizmoEnabled() const
```

AST · строки 112–112

```
112 Возвращает bIsGizmoEnabled
```

<a id="sym-829284"></a>

## UAvaGizmoComponent::SetGizmoEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 115 · prototype

```
void UAvaGizmoComponent::SetGizmoEnabled(const bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0829.md#sym-828913)

Комментарий исходника

```
Sets whether "gizmo mode" is enabled.
```

<a id="sym-829285"></a>

## UAvaGizmoComponent::AppliesToChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 118 · prototype

```
bool UAvaGizmoComponent::AppliesToChildActors() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828914)

Комментарий исходника

```
Whether the settings apply to child actors or not.
```

<a id="sym-829286"></a>

## UAvaGizmoComponent::SetApplyToChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 121 · prototype

```
void UAvaGizmoComponent::SetApplyToChildActors(bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828915)

Комментарий исходника

```
Sets whether the settings apply to child actors or not.
```

<a id="sym-829287"></a>

## UAvaGizmoComponent::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 124 · prototype

```
UMaterialInterface * UAvaGizmoComponent::GetMaterial() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828916)

Комментарий исходника

```
The (optional) material to use.
```

<a id="sym-829288"></a>

## UAvaGizmoComponent::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 127 · prototype

```
void UAvaGizmoComponent::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0829.md#sym-828917)

Комментарий исходника

```
Set the material to use.
```

<a id="sym-829289"></a>

## UAvaGizmoComponent::SetMaterialToDefault

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 130 · prototype

```
void UAvaGizmoComponent::SetMaterialToDefault()
```

[Разбор связанной реализации](symbols-0829.md#sym-828919)

Комментарий исходника

```
Sets the material to engine default.
```

<a id="sym-829290"></a>

## UAvaGizmoComponent::SetMaterialToSeeThrough

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 134 · prototype

```
void UAvaGizmoComponent::SetMaterialToSeeThrough()
```

[Разбор связанной реализации](symbols-0829.md#sym-828920)

Комментарий исходника

```
Set the material to a see through one.
```

<a id="sym-829291"></a>

## UAvaGizmoComponent::CastsShadow

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 137 · prototype

```
bool UAvaGizmoComponent::CastsShadow() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828921)

Комментарий исходника

```
Whether the primitive component should cast a shadow or not.
```

<a id="sym-829292"></a>

## UAvaGizmoComponent::SetCastShadow

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 140 · prototype

```
void UAvaGizmoComponent::SetCastShadow(bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828922)

Комментарий исходника

```
Controls whether the primitive component should cast a shadow or not.
```

<a id="sym-829293"></a>

## UAvaGizmoComponent::IsVisibleInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 143 · prototype

```
bool UAvaGizmoComponent::IsVisibleInEditor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828924)

Комментарий исходника

```
Whether to completely draw the primitive; if false, the primitive is not drawn, does not cast a shadow.
```

<a id="sym-829294"></a>

## UAvaGizmoComponent::SetVisibleInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 146 · prototype

```
void UAvaGizmoComponent::SetVisibleInEditor(bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828925)

Комментарий исходника

```
Whether to completely draw the primitive; if false, the primitive is not drawn, does not cast a shadow.
```

<a id="sym-829295"></a>

## UAvaGizmoComponent::IsHiddenInGame

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 149 · prototype

```
bool UAvaGizmoComponent::IsHiddenInGame() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828927)

Комментарий исходника

```
Whether to hide the primitive in game, if the primitive is Visible.
```

<a id="sym-829296"></a>

## UAvaGizmoComponent::SetHiddenInGame

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 152 · prototype

```
void UAvaGizmoComponent::SetHiddenInGame(bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828928)

Комментарий исходника

```
Whether to hide the primitive in game, if the primitive is Visible.
```

<a id="sym-829297"></a>

## UAvaGizmoComponent::RendersInMainPass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 155 · prototype

```
bool UAvaGizmoComponent::RendersInMainPass() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828930)

Комментарий исходника

```
Whether to render in the main pass.
```

<a id="sym-829298"></a>

## UAvaGizmoComponent::SetRenderInMainPass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 158 · prototype

```
void UAvaGizmoComponent::SetRenderInMainPass(const bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828931)

Комментарий исходника

```
Sets whether to render in the main pass.
```

<a id="sym-829299"></a>

## UAvaGizmoComponent::RendersDepth

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 161 · prototype

```
bool UAvaGizmoComponent::RendersDepth() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828933)

Комментарий исходника

```
Whether to render to the depth buffer.
```

<a id="sym-829300"></a>

## UAvaGizmoComponent::SetRenderDepth

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 164 · prototype

```
void UAvaGizmoComponent::SetRenderDepth(const bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828934)

Комментарий исходника

```
Sets whether to render to the depth buffer.
```

<a id="sym-829301"></a>

## UAvaGizmoComponent::ShowsWireframe

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 167 · prototype

```
bool UAvaGizmoComponent::ShowsWireframe() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828936)

Комментарий исходника

```
Whether to draw the mesh wireframe, currently only applicable to Dynamic Meshes.
```

<a id="sym-829302"></a>

## UAvaGizmoComponent::SetShowWireframe

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 170 · prototype

```
void UAvaGizmoComponent::SetShowWireframe(bool bInValue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828937)

Комментарий исходника

```
Whether to draw the mesh wireframe, currently only applicable to Dynamic Meshes.
```

<a id="sym-829303"></a>

## UAvaGizmoComponent::SetWireframeColor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 173 · prototype

```
void UAvaGizmoComponent::SetWireframeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828939)

Комментарий исходника

```
The color of the wireframe when drawn.
```

<a id="sym-829304"></a>

## UAvaGizmoComponent::SetsStencil

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 176 · prototype

```
bool UAvaGizmoComponent::SetsStencil() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828941)

Комментарий исходника

```
Whether to render to the custom depth/stencil buffer.
```

<a id="sym-829305"></a>

## UAvaGizmoComponent::SetsStencil

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 179 · prototype

```
void UAvaGizmoComponent::SetsStencil(const bool bInSetStencil)
```

[Разбор связанной реализации](symbols-0829.md#sym-828942)

Комментарий исходника

```
Sets whether to render to the custom depth/stencil buffer.
```

<a id="sym-829306"></a>

## UAvaGizmoComponent::GetStencilId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 182 · prototype

```
const uint8 UAvaGizmoComponent::GetStencilId() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828944)

Комментарий исходника

```
The custom stencil id, if applicable.
```

<a id="sym-829307"></a>

## UAvaGizmoComponent::SetStencilId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 185 · prototype

```
void UAvaGizmoComponent::SetStencilId(const uint8 InStencilId)
```

[Разбор связанной реализации](symbols-0829.md#sym-828945)

Комментарий исходника

```
Sets the custom stencil id, if applicable.
```

<a id="sym-829308"></a>

## UAvaGizmoComponent::StoreComponentValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 189 · prototype

```
void UAvaGizmoComponent::StoreComponentValues()
```

[Разбор связанной реализации](symbols-0829.md#sym-828947)

Комментарий исходника

```
Stores all primitive component values (that this overrides). Call before applying gizmo values.
```

<a id="sym-829309"></a>

## UAvaGizmoComponent::OnPostRegisterParentComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 191 · prototype

```
void UAvaGizmoComponent::OnPostRegisterParentComponents(AActor * InActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828950)

<a id="sym-829310"></a>

## UAvaGizmoComponent::ForEachPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 193 · prototype

```
void UAvaGizmoComponent::ForEachPrimitiveComponent(TFunctionRef<void (UPrimitiveComponent *)> InFunc)
```

[Разбор связанной реализации](symbols-0829.md#sym-828952)

<a id="sym-829311"></a>

## UAvaGizmoComponent::ApplyToEachPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaGizmoComponent.h, строка 196 · prototype

```
void UAvaGizmoComponent::ApplyToEachPrimitiveComponent(TFunctionRef<void (UPrimitiveComponent *)> InFunc)
```

[Разбор связанной реализации](symbols-0829.md#sym-828953)

Комментарий исходника

```
Variation of ForEachPrimitiveComponent that checks various flags.
```

<a id="sym-829312"></a>

## AAvaNullActor::AAvaNullActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaNullActor.h, строка 22 · prototype

```
AAvaNullActor::AAvaNullActor()
```

[Разбор связанной реализации](symbols-0829.md#sym-828954)

<a id="sym-829313"></a>

## AAvaNullActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaNullActor.h, строка 26 · prototype

```
FString AAvaNullActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828955)

Комментарий исходника

```
~ Begin AActor
```

<a id="sym-829314"></a>

## UAvaNullComponent::UAvaNullComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaNullComponent.h, строка 14 · prototype

```
UAvaNullComponent::UAvaNullComponent()
```

[Разбор связанной реализации](symbols-0829.md#sym-828956)

<a id="sym-829315"></a>

## FAvaSoftAssetPath::IsNull

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 22 · function

```
bool FAvaSoftAssetPath::IsNull() const
```

Возвращает результат AssetPath.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает AssetPath.IsNull()
```

<a id="sym-829316"></a>

## FAvaSoftAssetPath::ToSoftObjectPath

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 23 · function

```
const FSoftObjectPath & FAvaSoftAssetPath::ToSoftObjectPath() const
```

Границы Ctags · строки 23–23

```
23 Возвращает AssetPath
```

<a id="sym-829317"></a>

## FAvaSoftAssetPath::GetAssetType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 24 · function

```
EMotionDesignAssetType FAvaSoftAssetPath::GetAssetType(bool bInLoadIfUnknown=true) const
```

Возвращает результат GetAssetTypeFromClass с аргументами AssetClassPath, bInLoadIfUnknown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetAssetTypeFromClass(AssetClassPath, bInLoadIfUnknown)
```

<a id="sym-829318"></a>

## FAvaSoftAssetPath::GetAssetTypeFromClass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 26 · prototype

```
EMotionDesignAssetType FAvaSoftAssetPath::GetAssetTypeFromClass(const FSoftClassPath & InAssetClassPath,bool bInLoadIfUnknown=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828957)

<a id="sym-829319"></a>

## FAvaSoftAssetPtr::IsNull

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 43 · function

```
bool FAvaSoftAssetPtr::IsNull() const
```

Возвращает результат AssetPtr.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает AssetPtr.IsNull()
```

<a id="sym-829320"></a>

## FAvaSoftAssetPtr::ToSoftObjectPath

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 45 · function

```
const FSoftObjectPath & FAvaSoftAssetPtr::ToSoftObjectPath() const
```

Возвращает результат AssetPtr.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–45

```
45 Возвращает AssetPtr.ToSoftObjectPath()
```

<a id="sym-829321"></a>

## FAvaSoftAssetPtr::GetAssetType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 52 · prototype

```
EMotionDesignAssetType FAvaSoftAssetPtr::GetAssetType(bool bInLoadIfUnknown=true) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828958)

Комментарий исходника

```
@brief Determines the asset type from the given class path or by loading the object.
@param bInLoadIfUnknown If the type can't be determined by the class path, the object is loaded to check it's type.
@return One of the recognized asset types for Motion Design playables.
```

<a id="sym-829322"></a>

## FAvaSoftAssetPtr::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/AvaSoftAssetPtr.h, строка 54 · function

```
bool FAvaSoftAssetPtr::operator ==(const FAvaSoftAssetPtr & Rhs) const
```

AST · строки 54–57

```
56 Возвращает AssetClassPath == Rhs.AssetClassPath && AssetPtr == Rhs.AssetPtr
```

<a id="sym-829323"></a>

## AAvaTickerActor::AAvaTickerActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerActor.h, строка 16 · prototype

```
AAvaTickerActor::AAvaTickerActor()
```

[Разбор связанной реализации](symbols-0829.md#sym-828960)

<a id="sym-829324"></a>

## AAvaTickerActor::GetTickerComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerActor.h, строка 18 · function

```
UAvaTickerComponent * AAvaTickerActor::GetTickerComponent() const
```

AST · строки 18–21

```
20 Возвращает TickerComponent
```

<a id="sym-829325"></a>

## AAvaTickerActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerActor.h, строка 25 · prototype

```
FString AAvaTickerActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828961)

<a id="sym-829326"></a>

## FAvaTickerElement::FAvaTickerElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 27 · prototype

```
FAvaTickerElement::FAvaTickerElement()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829327"></a>

## FAvaTickerElement::FAvaTickerElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 29 · prototype

```
UE_API FAvaTickerElement::FAvaTickerElement(AActor * InActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828963)

<a id="sym-829328"></a>

## FAvaTickerElement::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 31 · prototype

```
UE_API bool FAvaTickerElement::operator ==(const FAvaTickerElement & InOther) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828964)

<a id="sym-829329"></a>

## FAvaTickerElement::IsValid

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 34 · prototype

```
bool FAvaTickerElement::IsValid() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828965)

Комментарий исходника

```
Whether the element is a valid element
```

<a id="sym-829330"></a>

## FAvaTickerElement::SetVisibility

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 37 · prototype

```
void FAvaTickerElement::SetVisibility(bool bInVisible)
```

[Разбор связанной реализации](symbols-0829.md#sym-828966)

Комментарий исходника

```
Sets the game and editor visibility of the element
```

<a id="sym-829331"></a>

## FAvaTickerElement::GetElementLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 40 · prototype

```
FVector FAvaTickerElement::GetElementLocation() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828967)

Комментарий исходника

```
Retrieves the world space location of the element
```

<a id="sym-829332"></a>

## FAvaTickerElement::SetLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 43 · prototype

```
void FAvaTickerElement::SetLocation(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0829.md#sym-828968)

Комментарий исходника

```
Moves the given element to the given world space location
```

<a id="sym-829333"></a>

## FAvaTickerElement::Displace

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 46 · prototype

```
void FAvaTickerElement::Displace(const FVector & InDisplacement)
```

[Разбор связанной реализации](symbols-0829.md#sym-828969)

Комментарий исходника

```
Moves the given element by the given displacement vector
```

<a id="sym-829334"></a>

## FAvaTickerElement::Destroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 49 · prototype

```
void FAvaTickerElement::Destroy()
```

[Разбор связанной реализации](symbols-0829.md#sym-828970)

Комментарий исходника

```
Destroys the element
```

<a id="sym-829335"></a>

## FAvaTickerElement::GetBounds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 52 · prototype

```
void FAvaTickerElement::GetBounds(FVector & OutOrigin,FVector & OutExtents) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828971)

Комментарий исходника

```
Gets the bounds for the element
```

<a id="sym-829336"></a>

## UAvaTickerComponent::UAvaTickerComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 65 · prototype

```
UE_API UAvaTickerComponent::UAvaTickerComponent()
```

[Разбор связанной реализации](symbols-0829.md#sym-828972)

<a id="sym-829337"></a>

## UAvaTickerComponent::CanQueueElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 69 · prototype

```
bool UAvaTickerComponent::CanQueueElements() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828973)

Комментарий исходника

```
Returns whether the queue can be added to
```

<a id="sym-829338"></a>

## UAvaTickerComponent::QueueActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 78 · prototype

```
UE_API bool UAvaTickerComponent::QueueActor(AActor * InActor,bool bInDestroyOnFailure=true)
```

[Разбор связанной реализации](symbols-0829.md#sym-828974)

Комментарий исходника

```
Adds the given actor to the queue
@param InActor the actor to queue
@param bInDestroyOnFailure whether to destroy the actor if it failed to be queued
@return true if the actor was successfully queued
```

<a id="sym-829339"></a>

## UAvaTickerComponent::GetStartLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 81 · function

```
FVector UAvaTickerComponent::GetStartLocation() const
```

AST · строки 81–84

```
83 Возвращает StartLocation
```

<a id="sym-829340"></a>

## UAvaTickerComponent::SetStartLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 87 · prototype

```
UE_API void UAvaTickerComponent::SetStartLocation(const FVector & InStartLocation)
```

[Разбор связанной реализации](symbols-0829.md#sym-828975)

<a id="sym-829341"></a>

## UAvaTickerComponent::GetDestroyDistance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 90 · function

```
double UAvaTickerComponent::GetDestroyDistance() const
```

AST · строки 90–93

```
92 Возвращает DestroyDistance
```

<a id="sym-829342"></a>

## UAvaTickerComponent::SetDestroyDistance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 96 · prototype

```
UE_API void UAvaTickerComponent::SetDestroyDistance(double InDestroyDistance)
```

[Разбор связанной реализации](symbols-0829.md#sym-828976)

<a id="sym-829343"></a>

## UAvaTickerComponent::GetVelocity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 99 · function

```
FVector UAvaTickerComponent::GetVelocity() const
```

AST · строки 99–102

```
101 Возвращает Velocity
```

<a id="sym-829344"></a>

## UAvaTickerComponent::SetVelocity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 105 · prototype

```
UE_API void UAvaTickerComponent::SetVelocity(const FVector & InVelocity)
```

[Разбор связанной реализации](symbols-0829.md#sym-828977)

<a id="sym-829345"></a>

## UAvaTickerComponent::GetPadding

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 108 · function

```
double UAvaTickerComponent::GetPadding() const
```

AST · строки 108–111

```
110 Возвращает Padding
```

<a id="sym-829346"></a>

## UAvaTickerComponent::SetPadding

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 114 · prototype

```
UE_API void UAvaTickerComponent::SetPadding(double InPadding)
```

[Разбор связанной реализации](symbols-0829.md#sym-828978)

<a id="sym-829347"></a>

## UAvaTickerComponent::ShouldLimitQueue

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 117 · function

```
bool UAvaTickerComponent::ShouldLimitQueue() const
```

AST · строки 117–120

```
119 Возвращает bLimitQueue
```

<a id="sym-829348"></a>

## UAvaTickerComponent::SetLimitQueue

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 123 · prototype

```
UE_API void UAvaTickerComponent::SetLimitQueue(bool bInLimitQueue)
```

[Разбор связанной реализации](symbols-0829.md#sym-828979)

<a id="sym-829349"></a>

## UAvaTickerComponent::GetQueueLimitCount

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 126 · function

```
int32 UAvaTickerComponent::GetQueueLimitCount() const
```

AST · строки 126–129

```
128 Возвращает QueueLimitCount
```

<a id="sym-829350"></a>

## UAvaTickerComponent::SetQueueLimitCount

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 132 · prototype

```
UE_API void UAvaTickerComponent::SetQueueLimitCount(int32 InQueueLimitCount)
```

[Разбор связанной реализации](symbols-0829.md#sym-828980)

<a id="sym-829351"></a>

## UAvaTickerComponent::GetQueueLimitType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 135 · function

```
EAvaTickerQueueLimitType UAvaTickerComponent::GetQueueLimitType() const
```

AST · строки 135–138

```
137 Возвращает QueueLimitType
```

<a id="sym-829352"></a>

## UAvaTickerComponent::SetQueueLimitType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 141 · prototype

```
UE_API void UAvaTickerComponent::SetQueueLimitType(EAvaTickerQueueLimitType InQueueLimitType)
```

[Разбор связанной реализации](symbols-0829.md#sym-828981)

<a id="sym-829353"></a>

## UAvaTickerComponent::CreateSceneProxy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 144 · prototype

```
UE_API FPrimitiveSceneProxy * UAvaTickerComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0829.md#sym-828982)

Комментарий исходника

```
~ Begin UPrimitiveComponent
```

<a id="sym-829354"></a>

## UAvaTickerComponent::CalcBounds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 148 · prototype

```
UE_API FBoxSphereBounds UAvaTickerComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828983)

Комментарий исходника

```
~ Begin USceneComponent
```

<a id="sym-829355"></a>

## UAvaTickerComponent::TickComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 152 · prototype

```
UE_API void UAvaTickerComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

[Разбор связанной реализации](symbols-0829.md#sym-828984)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-829356"></a>

## UAvaTickerComponent::IsQueueFull

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 156 · prototype

```
bool UAvaTickerComponent::IsQueueFull() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828985)

<a id="sym-829357"></a>

## UAvaTickerComponent::QueueElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 159 · prototype

```
bool UAvaTickerComponent::QueueElement(FAvaTickerElement && InElement,bool bInDestroyOnFailure)
```

[Разбор связанной реализации](symbols-0829.md#sym-828986)

Комментарий исходника

```
Adds the given element to the queue
```

<a id="sym-829358"></a>

## UAvaTickerComponent::GetWorldStartLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 162 · prototype

```
FVector UAvaTickerComponent::GetWorldStartLocation() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828987)

Комментарий исходника

```
Retrieves the start location transformed to World Space
```

<a id="sym-829359"></a>

## UAvaTickerComponent::GetWorldDestroyDisplacement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 165 · prototype

```
FVector UAvaTickerComponent::GetWorldDestroyDisplacement() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828988)

Комментарий исходника

```
Retrieves the destroy displacement transformed to World Space
```

<a id="sym-829360"></a>

## UAvaTickerComponent::GetWorldVelocity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 168 · prototype

```
FVector UAvaTickerComponent::GetWorldVelocity() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828989)

Комментарий исходника

```
Retrieves the velocity transformed to World Space
```

<a id="sym-829361"></a>

## UAvaTickerComponent::TryDequeueElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 171 · prototype

```
void UAvaTickerComponent::TryDequeueElement()
```

[Разбор связанной реализации](symbols-0829.md#sym-828990)

Комментарий исходника

```
Removes the first element from the queue and activates it if the last active element isn't on the way
```

<a id="sym-829362"></a>

## UAvaTickerComponent::UpdateActiveElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Framework/Ticker/AvaTickerComponent.h, строка 174 · prototype

```
void UAvaTickerComponent::UpdateActiveElements(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0829.md#sym-828991)

Комментарий исходника

```
Updates the active elements to move with the given velocity
```

<a id="sym-829363"></a>

## IAvaModule::Get

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 12 · function

```
IAvaModule & IAvaModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IAvaModule>(TEXT("Avalanche"))
```

<a id="sym-829364"></a>

## IAvaModule::SetRuntimeStatProcessingEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 21 · prototype

```
bool IAvaModule::SetRuntimeStatProcessingEnabled(bool bEnabled)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829365"></a>

## IAvaModule::IsRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 26 · prototype

```
bool IAvaModule::IsRuntimeStatEnabled(const FString & InName) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829366"></a>

## IAvaModule::SetRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 32 · prototype

```
int32 IAvaModule::SetRuntimeStatEnabled(const TCHAR * InName,const bool bInEnabled)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829367"></a>

## IAvaModule::ShouldShowRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 37 · prototype

```
bool IAvaModule::ShouldShowRuntimeStats() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829368"></a>

## IAvaModule::GetEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 42 · prototype

```
TArray<FString> IAvaModule::GetEnabledRuntimeStats() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829369"></a>

## IAvaModule::OverwriteEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaModule.h, строка 47 · prototype

```
void IAvaModule::OverwriteEnabledRuntimeStats(const TArray<FString> & InEnabledStats)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829370"></a>

## IAvaSceneInterface::GetSceneLevel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 35 · prototype

```
ULevel * IAvaSceneInterface::GetSceneLevel() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829371"></a>

## IAvaSceneInterface::GetSceneSettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 37 · prototype

```
UAvaSceneSettings * IAvaSceneInterface::GetSceneSettings() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829372"></a>

## IAvaSceneInterface::GetAttributeContainer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 39 · prototype

```
UAvaAttributeContainer * IAvaSceneInterface::GetAttributeContainer() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829373"></a>

## IAvaSceneInterface::GetSceneState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 42 · function

```
UAvaAttributeContainer * IAvaSceneInterface::GetSceneState() const
```

Возвращает результат GetAttributeContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetAttributeContainer()
```

<a id="sym-829374"></a>

## IAvaSceneInterface::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 47 · prototype

```
const FAvaSceneTree & IAvaSceneInterface::GetSceneTree() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829375"></a>

## IAvaSceneInterface::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 49 · prototype

```
FAvaSceneTree & IAvaSceneInterface::GetSceneTree()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829376"></a>

## IAvaSceneInterface::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 51 · prototype

```
IAvaSequenceProvider * IAvaSceneInterface::GetSequenceProvider()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829377"></a>

## IAvaSceneInterface::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 53 · prototype

```
const IAvaSequenceProvider * IAvaSceneInterface::GetSequenceProvider() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829378"></a>

## IAvaSceneInterface::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 55 · prototype

```
IAvaSequencePlaybackObject * IAvaSceneInterface::GetPlaybackObject() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829379"></a>

## IAvaSceneInterface::GetOrCreateRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 58 · prototype

```
URemoteControlPreset * IAvaSceneInterface::GetOrCreateRemoteControlPreset(bool bInCallModify=true)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829380"></a>

## IAvaSceneInterface::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 61 · prototype

```
URemoteControlPreset * IAvaSceneInterface::GetRemoteControlPreset() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829381"></a>

## IAvaSceneInterface::DestroyRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 65 · prototype

```
UE_EXPERIMENTAL (5.8,"Destroying the Remote Control Preset in Motion Design Scenes is experimental.")void IAvaSceneInterface::DestroyRemoteControlPreset(bool bInCallModify=true)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829382"></a>

## IAvaSceneInterface::IsRemoteControlPresetExpectedToBePresent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 68 · prototype

```
bool IAvaSceneInterface::IsRemoteControlPresetExpectedToBePresent() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829383"></a>

## IAvaSceneInterface::GetNavigationToolSaveState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/IAvaSceneInterface.h, строка 71 · prototype

```
FNavigationToolSaveState & IAvaSceneInterface::GetNavigationToolSaveState()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829384"></a>

## UE::Ava::MaterialHasParameter

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Materials/AvaMaterialUtils.h, строка 15 · prototype

```
bool UE::Ava::MaterialHasParameter(const UMaterialInterface & InMaterial,const FName InParameterName,const EMaterialParameterType InParameterType)
```

[Разбор связанной реализации](symbols-0830.md#sym-829013)

Комментарий исходника

```
Checks for the presence of a named parameter in the given material.
```

<a id="sym-829385"></a>

## UE::Ava::MaterialHasParameters

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Materials/AvaMaterialUtils.h, строка 18 · prototype

```
bool UE::Ava::MaterialHasParameters(const UMaterialInterface & InMaterial,const TConstArrayView<TPair<FName,EMaterialParameterType>> InParameters,TArray<FString> & OutMissingParameters)
```

[Разбор связанной реализации](symbols-0830.md#sym-829015)

Комментарий исходника

```
Checks for the presence of a series of named parameters in the given material.
```

<a id="sym-829386"></a>

## UAvaRCSequenceBehaviorNode::UAvaRCSequenceBehaviorNode

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/RemoteControl/AvaRCSequenceBehaviorNode.h, строка 17 · prototype

```
UAvaRCSequenceBehaviorNode::UAvaRCSequenceBehaviorNode()
```

[Разбор связанной реализации](symbols-0830.md#sym-829016)

<a id="sym-829387"></a>

## UAvaRCSequenceBehaviorNode::Execute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/RemoteControl/AvaRCSequenceBehaviorNode.h, строка 21 · prototype

```
bool UAvaRCSequenceBehaviorNode::Execute(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829017)

Комментарий исходника

```
~ Begin URCBehaviourNode
```

<a id="sym-829388"></a>

## UAvaRCSequenceBehaviorNode::IsSupported

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/RemoteControl/AvaRCSequenceBehaviorNode.h, строка 22 · prototype

```
bool UAvaRCSequenceBehaviorNode::IsSupported(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829018)

<a id="sym-829389"></a>

## UAvaRCSequenceBehaviorNode::OnPassed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/RemoteControl/AvaRCSequenceBehaviorNode.h, строка 23 · prototype

```
void UAvaRCSequenceBehaviorNode::OnPassed(URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829019)

<a id="sym-829390"></a>

## UAvaRCSequenceBehaviorNode::GetBehaviourClass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/RemoteControl/AvaRCSequenceBehaviorNode.h, строка 24 · prototype

```
UClass * UAvaRCSequenceBehaviorNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829020)

<a id="sym-829391"></a>

## FAvaSceneContainsTagAttributeConditionBase::FAvaSceneContainsTagAttributeConditionBase

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 43 · prototype

```
FAvaSceneContainsTagAttributeConditionBase::FAvaSceneContainsTagAttributeConditionBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829392"></a>

## FAvaSceneContainsTagAttributeConditionBase::FAvaSceneContainsTagAttributeConditionBase

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 45 · function

```
FAvaSceneContainsTagAttributeConditionBase::FAvaSceneContainsTagAttributeConditionBase(bool bInInvertCondition)
```

AST · строки 45–48

```
46 Инициализирует — : bInvertCondition(bInInvertCondition)
47 Пустое тело функции.
```

<a id="sym-829393"></a>

## FAvaSceneContainsTagAttributeConditionBase::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 52 · prototype

```
FText FAvaSceneContainsTagAttributeConditionBase::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829075)

<a id="sym-829394"></a>

## FAvaSceneContainsTagAttributeConditionBase::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 54 · function

```
const UStruct * FAvaSceneContainsTagAttributeConditionBase::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-829395"></a>

## FAvaSceneContainsTagAttributeConditionBase::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 55 · prototype

```
bool FAvaSceneContainsTagAttributeConditionBase::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0830.md#sym-829076)

<a id="sym-829396"></a>

## FAvaSceneContainsTagAttributeConditionBase::TestCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 59 · prototype

```
bool FAvaSceneContainsTagAttributeConditionBase::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829077)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-829397"></a>

## FAvaSceneContainsTagAttributeConditionBase::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 62 · prototype

```
bool FAvaSceneContainsTagAttributeConditionBase::ContainsTagAttribute(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829078)

<a id="sym-829398"></a>

## FAvaSceneContainsTagAttributeConditionBase::GetTransitionScenes

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 64 · prototype

```
TArray<const FAvaTransitionScene * > FAvaSceneContainsTagAttributeConditionBase::GetTransitionScenes(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829079)

<a id="sym-829399"></a>

## FAvaSceneContainsTagAttributeCondition::FAvaSceneContainsTagAttributeCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 77 · function

```
FAvaSceneContainsTagAttributeCondition::FAvaSceneContainsTagAttributeCondition()
```

AST · строки 77–80

```
78 Инициализирует — : FAvaSceneContainsTagAttributeConditionBase(/*bInvertCondition*/false)
79 Пустое тело функции.
```

<a id="sym-829400"></a>

## FAvaNoSceneContainsTagAttributeCondition::FAvaNoSceneContainsTagAttributeCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaSceneContainsTagAttributeCondition.h, строка 88 · function

```
FAvaNoSceneContainsTagAttributeCondition::FAvaNoSceneContainsTagAttributeCondition()
```

AST · строки 88–91

```
89 Инициализирует — : FAvaSceneContainsTagAttributeConditionBase(/*bInvertCondition*/true)
90 Пустое тело функции.
```

<a id="sym-829401"></a>

## FAvaTransitionRCControllerMatchCondition::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaTransitionRCControllerMatchCondition.h, строка 35 · prototype

```
FText FAvaTransitionRCControllerMatchCondition::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829080)

<a id="sym-829402"></a>

## FAvaTransitionRCControllerMatchCondition::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaTransitionRCControllerMatchCondition.h, строка 37 · function

```
const UStruct * FAvaTransitionRCControllerMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-829403"></a>

## FAvaTransitionRCControllerMatchCondition::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaTransitionRCControllerMatchCondition.h, строка 38 · prototype

```
bool FAvaTransitionRCControllerMatchCondition::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0830.md#sym-829081)

<a id="sym-829404"></a>

## FAvaTransitionRCControllerMatchCondition::TestCondition

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Conditions/AvaTransitionRCControllerMatchCondition.h, строка 42 · prototype

```
bool FAvaTransitionRCControllerMatchCondition::TestCondition(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829082)

Комментарий исходника

```
~ Begin FStateTreeConditionBase
```

<a id="sym-829405"></a>

## IAvaRCTransitionExtension::CompareControllers

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Extensions/IAvaTransitionRCExtension.h, строка 25 · prototype

```
EAvaTransitionComparisonResult IAvaRCTransitionExtension::CompareControllers(const FGuid & InControllerId,const FAvaTransitionContext & InMyContext,const FAvaTransitionContext & InOtherContext) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829406"></a>

## FAvaSceneAddTagAttributeTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneAddTagAttributeTask.h, строка 15 · prototype

```
FText FAvaSceneAddTagAttributeTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829083)

<a id="sym-829407"></a>

## FAvaSceneAddTagAttributeTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneAddTagAttributeTask.h, строка 20 · prototype

```
EStateTreeRunStatus FAvaSceneAddTagAttributeTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829084)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-829408"></a>

## FAvaSceneRemoveTagAttributeTask::GetDescription

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneRemoveTagAttributeTask.h, строка 15 · prototype

```
FText FAvaSceneRemoveTagAttributeTask::GetDescription(const FGuid & InId,FStateTreeDataView InInstanceDataView,const IStateTreeBindingLookup & InBindingLookup,EStateTreeNodeFormatting InFormatting) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829085)

<a id="sym-829409"></a>

## FAvaSceneRemoveTagAttributeTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneRemoveTagAttributeTask.h, строка 20 · prototype

```
EStateTreeRunStatus FAvaSceneRemoveTagAttributeTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829086)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-829410"></a>

## FAvaSceneTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneTask.h, строка 29 · function

```
const UStruct * FAvaSceneTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-829411"></a>

## FAvaSceneTask::Link

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneTask.h, строка 30 · prototype

```
bool FAvaSceneTask::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0830.md#sym-829087)

<a id="sym-829412"></a>

## FAvaSceneTask::GetScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Transition/Tasks/AvaSceneTask.h, строка 33 · prototype

```
IAvaSceneInterface * FAvaSceneTask::GetScene(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829088)

<a id="sym-829413"></a>

## AAvaCineCameraActor::AAvaCineCameraActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaCineCameraActor.h, строка 23 · prototype

```
AAvaCineCameraActor::AAvaCineCameraActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0830.md#sym-829089)

<a id="sym-829414"></a>

## AAvaCineCameraActor::Configure

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaCineCameraActor.h, строка 29 · prototype

```
void AAvaCineCameraActor::Configure(float InCameraDistance)
```

[Разбор связанной реализации](symbols-0830.md#sym-829090)

Комментарий исходника

```
Initialize the camera with Motion Design scene default values: field of view, camera position, focus distance.
@param InCameraDistance: camera distance value, used to initialize camera position and manual focus distance
```

<a id="sym-829415"></a>

## AAvaPostProcessVolume::AAvaPostProcessVolume

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaPostProcessVolume.h, строка 19 · prototype

```
AAvaPostProcessVolume::AAvaPostProcessVolume()
```

[Разбор связанной реализации](symbols-0830.md#sym-829091)

<a id="sym-829416"></a>

## FAvaViewportQualitySettingsFeature::FAvaViewportQualitySettingsFeature

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 16 · function

```
FAvaViewportQualitySettingsFeature::FAvaViewportQualitySettingsFeature()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-829417"></a>

## FAvaViewportQualitySettingsFeature::FAvaViewportQualitySettingsFeature

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 17 · function

```
FAvaViewportQualitySettingsFeature::FAvaViewportQualitySettingsFeature(const FString & InName,const bool bInEnabled)
```

AST · строки 17–19

```
18 Инициализирует — : Name(InName), bEnabled(bInEnabled)
19 Пустое тело функции.
```

<a id="sym-829418"></a>

## FAvaViewportQualitySettingsFeature::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 21 · function

```
bool FAvaViewportQualitySettingsFeature::operator ==(const FAvaViewportQualitySettingsFeature & InOther) const
```

Возвращает результат Name.Equals с аргументами InOther.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Name.Equals(InOther.Name)
```

<a id="sym-829419"></a>

## FAvaViewportQualitySettings::DefaultFeatures

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 47 · prototype

```
TArray<FAvaViewportQualitySettingsFeature> FAvaViewportQualitySettings::DefaultFeatures()
```

[Разбор связанной реализации](symbols-0830.md#sym-829099)

<a id="sym-829420"></a>

## FAvaViewportQualitySettings::AllFeatures

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 48 · prototype

```
TArray<FAvaViewportQualitySettingsFeature> FAvaViewportQualitySettings::AllFeatures(const bool bUseAllFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829100)

<a id="sym-829421"></a>

## FAvaViewportQualitySettings::Default

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 50 · prototype

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::Default()
```

[Разбор связанной реализации](symbols-0830.md#sym-829101)

<a id="sym-829422"></a>

## FAvaViewportQualitySettings::Preset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 51 · prototype

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::Preset(const FText & InPresetName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829102)

<a id="sym-829423"></a>

## FAvaViewportQualitySettings::All

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 52 · prototype

```
FAvaViewportQualitySettings FAvaViewportQualitySettings::All(const bool bUseAllFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829103)

<a id="sym-829424"></a>

## FAvaViewportQualitySettings::FeatureNameAndTooltipText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 54 · prototype

```
void FAvaViewportQualitySettings::FeatureNameAndTooltipText(const FString & InFeatureName,FText & OutNameText,FText & OutTooltipText)
```

[Разбор связанной реализации](symbols-0830.md#sym-829115)

<a id="sym-829425"></a>

## FAvaViewportQualitySettings::FindFeatureByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 56 · prototype

```
FAvaViewportQualitySettingsFeature * FAvaViewportQualitySettings::FindFeatureByName(TArray<FAvaViewportQualitySettingsFeature> & InFeatures,const FString & InFeatureName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829111)

<a id="sym-829426"></a>

## FAvaViewportQualitySettings::FindFeatureByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 57 · prototype

```
const FAvaViewportQualitySettingsFeature * FAvaViewportQualitySettings::FindFeatureByName(const TArray<FAvaViewportQualitySettingsFeature> & InFeatures,const FString & InFeatureName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829113)

<a id="sym-829427"></a>

## FAvaViewportQualitySettings::VerifyIntegrity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 59 · prototype

```
void FAvaViewportQualitySettings::VerifyIntegrity(TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829105)

<a id="sym-829428"></a>

## FAvaViewportQualitySettings::SortFeaturesByDisplayText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 61 · prototype

```
void FAvaViewportQualitySettings::SortFeaturesByDisplayText(TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829107)

<a id="sym-829429"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 63 · prototype

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings()
```

[Разбор связанной реализации](symbols-0830.md#sym-829092)

<a id="sym-829430"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 64 · prototype

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(ENoInit NoInit)
```

[Разбор связанной реализации](symbols-0830.md#sym-829093)

<a id="sym-829431"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 65 · prototype

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const bool bInUseAllFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829094)

<a id="sym-829432"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 66 · prototype

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const FEngineShowFlags & InShowFlags)
```

[Разбор связанной реализации](symbols-0830.md#sym-829095)

<a id="sym-829433"></a>

## FAvaViewportQualitySettings::FAvaViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 67 · prototype

```
FAvaViewportQualitySettings::FAvaViewportQualitySettings(const TArray<FAvaViewportQualitySettingsFeature> & InFeatures)
```

[Разбор связанной реализации](symbols-0830.md#sym-829096)

<a id="sym-829434"></a>

## FAvaViewportQualitySettings::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 69 · prototype

```
bool FAvaViewportQualitySettings::operator ==(const FAvaViewportQualitySettings & InOther) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829097)

<a id="sym-829435"></a>

## FAvaViewportQualitySettings::operator !=

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 70 · prototype

```
bool FAvaViewportQualitySettings::operator !=(const FAvaViewportQualitySettings & InOther) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829098)

<a id="sym-829436"></a>

## FAvaViewportQualitySettings::Apply

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 73 · prototype

```
void FAvaViewportQualitySettings::Apply(FEngineShowFlags & InFlags)
```

[Разбор связанной реализации](symbols-0830.md#sym-829104)

Комментарий исходника

```
Applies the settings to the FEngineShowFlags structure provided.
```

<a id="sym-829437"></a>

## FAvaViewportQualitySettings::EnableFeaturesByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 75 · prototype

```
void FAvaViewportQualitySettings::EnableFeaturesByName(const bool bInEnabled,const TArray<FString> & InFeatureNames)
```

[Разбор связанной реализации](symbols-0830.md#sym-829110)

<a id="sym-829438"></a>

## FAvaViewportQualitySettings::VerifyIntegrity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 77 · prototype

```
void FAvaViewportQualitySettings::VerifyIntegrity()
```

[Разбор связанной реализации](symbols-0830.md#sym-829106)

<a id="sym-829439"></a>

## FAvaViewportQualitySettings::SortFeaturesByDisplayText

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 79 · prototype

```
void FAvaViewportQualitySettings::SortFeaturesByDisplayText()
```

[Разбор связанной реализации](symbols-0830.md#sym-829109)

<a id="sym-829440"></a>

## FAvaViewportQualitySettingsPreset::FAvaViewportQualitySettingsPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 94 · function

```
FAvaViewportQualitySettingsPreset::FAvaViewportQualitySettingsPreset()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-829441"></a>

## FAvaViewportQualitySettingsPreset::FAvaViewportQualitySettingsPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 95 · function

```
FAvaViewportQualitySettingsPreset::FAvaViewportQualitySettingsPreset(const FText & InPresetName,const FAvaViewportQualitySettings & InQualitySettings)
```

AST · строки 95–97

```
96 Инициализирует — : PresetName(InPresetName), QualitySettings(InQualitySettings)
97 Пустое тело функции.
```

<a id="sym-829442"></a>

## FAvaViewportQualitySettingsPreset::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/AvaViewportQualitySettings.h, строка 99 · function

```
bool FAvaViewportQualitySettingsPreset::operator ==(const FAvaViewportQualitySettingsPreset & InOther) const
```

Возвращает результат PresetName.EqualTo с аргументами InOther.PresetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает PresetName.EqualTo(InOther.PresetName)
```

<a id="sym-829443"></a>

## FAvaSnapPoint::FAvaSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 11 · prototype

```
FAvaSnapPoint::FAvaSnapPoint(const UObject * InOuter,EAvaAnchors InAnchor,const FVector & InLocation,int32 InPointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829133)

<a id="sym-829444"></a>

## FAvaSnapPoint::CreateScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 14 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors InAnchor,const FVector2f & InLocation)
```

[Разбор связанной реализации](symbols-0830.md#sym-829116)

<a id="sym-829445"></a>

## FAvaSnapPoint::CreateGuideSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 15 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateGuideSnapPoint(float Offset,EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0830.md#sym-829117)

<a id="sym-829446"></a>

## FAvaSnapPoint::CreateSelectionSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 16 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateSelectionSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829118)

<a id="sym-829447"></a>

## FAvaSnapPoint::CreateActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 17 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateActorSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829119)

<a id="sym-829448"></a>

## FAvaSnapPoint::CreateActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 18 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateActorCustomSnapPoint(const AActor * InActor,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829120)

<a id="sym-829449"></a>

## FAvaSnapPoint::CreateActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 19 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateActorIndexedSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829121)

<a id="sym-829450"></a>

## FAvaSnapPoint::CreateLocalActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 20 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829122)

<a id="sym-829451"></a>

## FAvaSnapPoint::CreateLocalActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 21 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorCustomSnapPoint(const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829123)

<a id="sym-829452"></a>

## FAvaSnapPoint::CreateLocalActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 22 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829124)

<a id="sym-829453"></a>

## FAvaSnapPoint::CreateComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 23 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829125)

<a id="sym-829454"></a>

## FAvaSnapPoint::CreateComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 24 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentCustomSnapPoint(const USceneComponent * InComponent,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829126)

<a id="sym-829455"></a>

## FAvaSnapPoint::CreateComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 25 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentIndexedSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829127)

<a id="sym-829456"></a>

## FAvaSnapPoint::CreateLocalComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 26 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829128)

<a id="sym-829457"></a>

## FAvaSnapPoint::CreateLocalComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 27 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentCustomSnapPoint(const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829129)

<a id="sym-829458"></a>

## FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 28 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0830.md#sym-829130)

<a id="sym-829459"></a>

## FAvaSnapPoint::CreateBoundsSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 29 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors InAnchor,const FVector & InLocation,EAvaDepthAlignment InDepth)
```

[Разбор связанной реализации](symbols-0830.md#sym-829131)

<a id="sym-829460"></a>

## FAvaSnapPoint::CreateNullSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 30 · prototype

```
FAvaSnapPoint FAvaSnapPoint::CreateNullSnapPoint()
```

[Разбор связанной реализации](symbols-0830.md#sym-829132)

<a id="sym-829461"></a>

## FAvaSnapPoint::CreateActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 32 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector2D & InLocation)
```

AST · строки 32–35

```
34 Возвращает CreateActorSnapPoint(InActor, InAnchor, FVector(0.f, InLocation.X, InLocation.Y), EAvaDepthAlignment::Front)
```

<a id="sym-829462"></a>

## FAvaSnapPoint::CreateActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 37 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorCustomSnapPoint(const AActor * InActor,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 37–40

```
39 Возвращает CreateActorCustomSnapPoint(InActor, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829463"></a>

## FAvaSnapPoint::CreateActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 42 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateActorIndexedSnapPoint(const AActor * InActor,EAvaAnchors InAnchor,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 42–45

```
44 Возвращает CreateActorIndexedSnapPoint(InActor, InAnchor, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829464"></a>

## FAvaSnapPoint::CreateLocalActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 47 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorSnapPoint(EAvaAnchors InAnchor,const FVector2D & InLocation)
```

AST · строки 47–50

```
49 Возвращает CreateLocalActorSnapPoint(InAnchor, FVector(0.f, InLocation.X, InLocation.Y), EAvaDepthAlignment::Front)
```

<a id="sym-829465"></a>

## FAvaSnapPoint::CreateLocalActorCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 52 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorCustomSnapPoint(const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 52–55

```
54 Возвращает CreateLocalActorCustomSnapPoint(FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829466"></a>

## FAvaSnapPoint::CreateLocalActorIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 57 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors InAnchor,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 57–60

```
59 Возвращает CreateLocalActorIndexedSnapPoint(InAnchor, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829467"></a>

## FAvaSnapPoint::CreateComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 62 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector2D & InLocation)
```

AST · строки 62–65

```
64 Возвращает CreateComponentSnapPoint(InComponent, InAnchor, FVector(0.f, InLocation.X, InLocation.Y), EAvaDepthAlignment::Front)
```

<a id="sym-829468"></a>

## FAvaSnapPoint::CreateComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 67 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentCustomSnapPoint(const USceneComponent * InComponent,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 67–70

```
69 Возвращает CreateComponentCustomSnapPoint(InComponent, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829469"></a>

## FAvaSnapPoint::CreateComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 72 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateComponentIndexedSnapPoint(const USceneComponent * InComponent,EAvaAnchors InAnchor,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 72–75

```
74 Возвращает CreateComponentIndexedSnapPoint(InComponent, InAnchor, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829470"></a>

## FAvaSnapPoint::CreateLocalComponentSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 77 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentSnapPoint(EAvaAnchors InAnchor,const FVector2D & InLocation)
```

AST · строки 77–80

```
79 Возвращает CreateLocalComponentSnapPoint(InAnchor, FVector(0.f, InLocation.X, InLocation.Y), EAvaDepthAlignment::Front)
```

<a id="sym-829471"></a>

## FAvaSnapPoint::CreateLocalComponentCustomSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 82 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentCustomSnapPoint(const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 82–85

```
84 Возвращает CreateLocalComponentCustomSnapPoint(FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829472"></a>

## FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 87 · function

```
FAvaSnapPoint FAvaSnapPoint::CreateLocalComponentIndexedSnapPoint(EAvaAnchors InAnchor,const FVector2D & InLocation,int32 PointIndex)
```

AST · строки 87–90

```
89 Возвращает CreateLocalComponentIndexedSnapPoint(InAnchor, FVector(0.f, InLocation.X, InLocation.Y), PointIndex)
```

<a id="sym-829473"></a>

## FAvaSnapPoint::ToString

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 97 · prototype

```
FString FAvaSnapPoint::ToString() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829134)

<a id="sym-829474"></a>

## FAvaSnapPoint::IsScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 99 · prototype

```
bool FAvaSnapPoint::IsScreenSnapPoint() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829135)

<a id="sym-829475"></a>

## FAvaSnapPoint::IsGuideSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 101 · prototype

```
bool FAvaSnapPoint::IsGuideSnapPoint() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829136)

<a id="sym-829476"></a>

## FAvaSnapPoint::IsSelectionSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 103 · prototype

```
bool FAvaSnapPoint::IsSelectionSnapPoint() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829137)

<a id="sym-829477"></a>

## FAvaSnapPoint::IsActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/AvaSnapPoint.h, строка 105 · prototype

```
bool FAvaSnapPoint::IsActorSnapPoint() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829138)

<a id="sym-829478"></a>

## IAvaGizmoObjectInterface::ToggleGizmo

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/IAvaGizmoObject.h, строка 29 · prototype

```
void IAvaGizmoObjectInterface::ToggleGizmo(const UAvaGizmoComponent * InGizmoComponent,const bool bShowAsGizmo=true)
```

Явное объявление · строки 29–29

```
29 Событие IAvaGizmoObjectInterface::ToggleGizmo допускает переопределение в Blueprint. Нативная точка реализации — ToggleGizmo_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-829479"></a>

## IAvaSnapPointGenerator::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Public/Viewport/Interaction/IAvaSnapPointGenerator.h, строка 20 · prototype

```
TArray<FAvaSnapPoint> IAvaSnapPointGenerator::GetLocalSnapPoints() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829480"></a>

## UAvaNameAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/AvaNameAttribute.cpp, строка 7 · function

```
FText UAvaNameAttribute::GetDisplayName() const
```

AST · строки 7–10

```
9 Возвращает FText::Format(LOCTEXT("DisplayName", "Name: {0}"), FText::FromName(Name))
```

<a id="sym-829481"></a>

## UAvaNameAttribute::SetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/AvaNameAttribute.cpp, строка 12 · function

```
void UAvaNameAttribute::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Name значение InName
```

<a id="sym-829482"></a>

## UAvaTagAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagAttribute.cpp, строка 7 · function

```
FText UAvaTagAttribute::GetDisplayName() const
```

AST · строки 7–10

```
9 Возвращает FText::Format(LOCTEXT("DisplayName", "Tag Attribute: {0}"), FText::FromName(Tag.ToName()))
```

<a id="sym-829483"></a>

## UAvaTagAttribute::SetTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagAttribute.cpp, строка 12 · function

```
bool UAvaTagAttribute::SetTagHandle(const FAvaTagHandle & InTagHandle)
```

AST · строки 12–21

```
14 Если (Tag.MatchesExact(InTagHandle))
16   Возвращает false
19 Записывает в Tag значение InTagHandle
20 Возвращает true
```

<a id="sym-829484"></a>

## UAvaTagAttribute::ClearTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagAttribute.cpp, строка 23 · function

```
bool UAvaTagAttribute::ClearTagHandle(const FAvaTagHandle & InTagHandle)
```

AST · строки 23–31

```
25 Если (Tag.MatchesExact(InTagHandle))
27   Записывает в Tag значение FAvaTagHandle()
28   Возвращает true
30 Возвращает false
```

<a id="sym-829485"></a>

## UAvaTagAttribute::ContainsTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagAttribute.cpp, строка 33 · function

```
bool UAvaTagAttribute::ContainsTag(const FAvaTagHandle & InTagHandle) const
```

Возвращает результат Tag.Overlaps с аргументами InTagHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Tag.Overlaps(InTagHandle)
```

<a id="sym-829486"></a>

## UAvaTagAttribute::HasValidTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagAttribute.cpp, строка 38 · function

```
bool UAvaTagAttribute::HasValidTagHandle() const
```

Возвращает результат Tag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Tag.IsValid()
```

<a id="sym-829487"></a>

## UAvaTagContainerAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 7 · function

```
FText UAvaTagContainerAttribute::GetDisplayName() const
```

AST · строки 7–10

```
9 Возвращает FText::Format(LOCTEXT("DisplayName", "Tag Container Attribute: {0}"), FText::FromString(TagContainer.ToString()))
```

<a id="sym-829488"></a>

## UAvaTagContainerAttribute::SetTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 12 · function

```
bool UAvaTagContainerAttribute::SetTagHandle(const FAvaTagHandle & InTagHandle)
```

Возвращает результат TagContainer.AddTagHandle с аргументами InTagHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TagContainer.AddTagHandle(InTagHandle)
```

<a id="sym-829489"></a>

## UAvaTagContainerAttribute::ClearTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 17 · function

```
bool UAvaTagContainerAttribute::ClearTagHandle(const FAvaTagHandle & InTagHandle)
```

Возвращает результат TagContainer.RemoveTagHandle с аргументами InTagHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TagContainer.RemoveTagHandle(InTagHandle)
```

<a id="sym-829490"></a>

## UAvaTagContainerAttribute::ContainsTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 22 · function

```
bool UAvaTagContainerAttribute::ContainsTag(const FAvaTagHandle & InTagHandle) const
```

Возвращает результат TagContainer.ContainsTag с аргументами InTagHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TagContainer.ContainsTag(InTagHandle)
```

<a id="sym-829491"></a>

## UAvaTagContainerAttribute::HasValidTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 27 · function

```
bool UAvaTagContainerAttribute::HasValidTagHandle() const
```

AST · строки 27–34

```
29 Возвращает TagContainer.GetTagIds().ContainsByPredicate( [](const FAvaTagId& InTagId) { return InTagId.IsValid(); })
```

<a id="sym-829492"></a>

## UAvaTagContainerAttribute::HasValidTagHandle::__anond30e3ecf0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 31 · function

```
UAvaTagContainerAttribute::HasValidTagHandle::__anond30e3ecf0102(const FAvaTagId& InTagId)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает InTagId.IsValid()
```

<a id="sym-829493"></a>

## UAvaTagContainerAttribute::SetTagContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Private/Tags/AvaTagContainerAttribute.cpp, строка 36 · function

```
void UAvaTagContainerAttribute::SetTagContainer(const FAvaTagHandleContainer & InTagContainer)
```

Выполняет присваивание TagContainer из InTagContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в TagContainer значение InTagContainer
```

<a id="sym-829494"></a>

## UAvaAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/AvaAttribute.h, строка 16 · function

```
FText UAvaAttribute::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FText::GetEmpty()
```

<a id="sym-829495"></a>

## UAvaNameAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/AvaNameAttribute.h, строка 16 · prototype

```
FText UAvaNameAttribute::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829480)

Комментарий исходника

```
~ Begin UAvaAttribute
```

<a id="sym-829496"></a>

## UAvaNameAttribute::SetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/AvaNameAttribute.h, строка 20 · prototype

```
void UAvaNameAttribute::SetName(FName InName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829481)

<a id="sym-829497"></a>

## UAvaTagAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 17 · prototype

```
FText UAvaTagAttribute::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829482)

Комментарий исходника

```
~ Begin UAvaAttribute
```

<a id="sym-829498"></a>

## UAvaTagAttribute::SetTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 21 · prototype

```
bool UAvaTagAttribute::SetTagHandle(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829483)

Комментарий исходника

```
~ Begin UAvaTagAttributeBase
```

<a id="sym-829499"></a>

## UAvaTagAttribute::ClearTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 22 · prototype

```
bool UAvaTagAttribute::ClearTagHandle(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829484)

<a id="sym-829500"></a>

## UAvaTagAttribute::ContainsTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 23 · prototype

```
bool UAvaTagAttribute::ContainsTag(const FAvaTagHandle & InTagHandle) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829485)

<a id="sym-829501"></a>

## UAvaTagAttribute::HasValidTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 24 · prototype

```
bool UAvaTagAttribute::HasValidTagHandle() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829486)

<a id="sym-829502"></a>

## UAvaTagAttribute::SetTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttribute.h, строка 28 · function

```
void UAvaTagAttribute::SetTag(const FAvaTagHandle & InTag)
```

Выполняет присваивание Tag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в Tag значение InTag
```

<a id="sym-829503"></a>

## UAvaTagAttributeBase::SetTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttributeBase.h, строка 22 · function

```
bool UAvaTagAttributeBase::SetTagHandle(const FAvaTagHandle & InTagHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-829504"></a>

## UAvaTagAttributeBase::ClearTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttributeBase.h, строка 32 · function

```
bool UAvaTagAttributeBase::ClearTagHandle(const FAvaTagHandle & InTagHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-829505"></a>

## UAvaTagAttributeBase::ContainsTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttributeBase.h, строка 42 · function

```
bool UAvaTagAttributeBase::ContainsTag(const FAvaTagHandle & InTagHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-829506"></a>

## UAvaTagAttributeBase::HasValidTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagAttributeBase.h, строка 51 · function

```
bool UAvaTagAttributeBase::HasValidTagHandle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-829507"></a>

## UAvaTagContainerAttribute::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 17 · prototype

```
FText UAvaTagContainerAttribute::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829487)

Комментарий исходника

```
~ Begin UAvaAttribute
```

<a id="sym-829508"></a>

## UAvaTagContainerAttribute::SetTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 21 · prototype

```
bool UAvaTagContainerAttribute::SetTagHandle(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829488)

Комментарий исходника

```
~ Begin UAvaTagAttributeBase
```

<a id="sym-829509"></a>

## UAvaTagContainerAttribute::ClearTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 22 · prototype

```
bool UAvaTagContainerAttribute::ClearTagHandle(const FAvaTagHandle & InTagHandle)
```

[Разбор связанной реализации](symbols-0830.md#sym-829489)

<a id="sym-829510"></a>

## UAvaTagContainerAttribute::ContainsTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 23 · prototype

```
bool UAvaTagContainerAttribute::ContainsTag(const FAvaTagHandle & InTagHandle) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829490)

<a id="sym-829511"></a>

## UAvaTagContainerAttribute::HasValidTagHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 24 · prototype

```
bool UAvaTagContainerAttribute::HasValidTagHandle() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829491)

<a id="sym-829512"></a>

## UAvaTagContainerAttribute::SetTagContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/Public/Tags/AvaTagContainerAttribute.h, строка 28 · prototype

```
void UAvaTagContainerAttribute::SetTagContainer(const FAvaTagHandleContainer & InTagContainer)
```

[Разбор связанной реализации](symbols-0830.md#sym-829493)

<a id="sym-829513"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/AvaAttributeEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FAvaAttributeEditorModule,AvalancheAttributeEditor)
```

Границы Ctags · строки 11–52

```
15 Вызывает InAttributesHandle->MarkHiddenByCustomization()
17 Объявляет — IDetailCategoryBuilder& AttributesCategory = InDetailBuilder.EditCategory(InAttributesHandle->GetDefaultCategoryName());
19 Объявляет — TSharedRef<SWidget> HeaderContentWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(AttributesCategory.GetDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ InAttributesHandle->CreateDefaultPropertyButtonWidgets() ];
36 Вызывает AttributesCategory.HeaderContent(HeaderContentWidget, /*bWholeRowContent*/true)
38 Объявляет — TSharedRef<FDetailArrayBuilder> AttributeArrayBuilder = MakeShared<FDetailArrayBuilder>(InAttributesHandle , /*GenerateHeader*/false , /*DisplayResetToDefault*/false , /*bDisplayElementNum*/false);
43 Объявляет — TWeakPtr<IPropertyUtilities> PropertyUtilitiesWeak = InDetailBuilder.GetPropertyUtilities();
45 Вызывает AttributeArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [PropertyUtilitiesWeak](TSharedRef<IPropertyHandle> InAttributeHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder) { InChildrenBuilder.AddCustomBuilder(MakeShared<FAvaAttributeNodeBuilder>(InAttributeHandle, PropertyUtilitiesWeak)); }))
51 Вызывает AttributesCategory.AddCustomBuilder(AttributeArrayBuilder)
```

<a id="sym-829514"></a>

## IMPLEMENT_MODULE::__anon1185ee860102

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/AvaAttributeEditorModule.cpp, строка 47 · function

```
IMPLEMENT_MODULE::__anon1185ee860102(TSharedRef<IPropertyHandle> InAttributeHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [PropertyUtilitiesWeak]
48 Вызывает InChildrenBuilder.AddCustomBuilder(MakeShared<FAvaAttributeNodeBuilder>(InAttributeHandle, PropertyUtilitiesWeak))
```

<a id="sym-829515"></a>

## FAvaAttributeEditorModule::CustomizeAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/AvaAttributeEditorModule.h, строка 11 · prototype

```
void FAvaAttributeEditorModule::CustomizeAttributes(const TSharedRef<IPropertyHandle> & InAttributesHandle,IDetailLayoutBuilder & InDetailBuilder)
```

Комментарий исходника

```
~ Begin IAvaAttributeEditorModule
```

<a id="sym-829516"></a>

## FAvaAttributeNodeBuilder::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.cpp, строка 10 · function

```
FName FAvaAttributeNodeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "FAvaAttributeNodeBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("FAvaAttributeNodeBuilder")
```

<a id="sym-829517"></a>

## FAvaAttributeNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.cpp, строка 15 · function

```
void FAvaAttributeNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 15–41

```
17 Объявляет — TSharedRef<SWidget> WholeRowContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) [ SNew(SAvaAttributePicker, AttributeHandle) ] + SHorizontalBox::Slot() .AutoWidth() [ AttributeHandle->CreateDefaultPropertyButtonWidgets() ];
30 Операция — InNodeRow.WholeRowContent() .HAlign(HAlign_Left) [ SNew(SBox) .MinDesiredWidth(250.f) [ WholeRowContent ] ]
40 Вызывает InNodeRow.DragDropHandler(MakeShared<FAvaArrayItemDragDropHandler>(AttributeHandle, WholeRowContent, PropertyUtilitiesWeak))
```

<a id="sym-829518"></a>

## FAvaAttributeNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.cpp, строка 43 · function

```
void FAvaAttributeNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 43–46

```
45 Вызывает GenerateChildContentRecursive(AttributeHandle, InChildrenBuilder, TEXT("Attributes"))
```

<a id="sym-829519"></a>

## FAvaAttributeNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.cpp, строка 48 · function

```
TSharedPtr<IPropertyHandle> FAvaAttributeNodeBuilder::GetPropertyHandle() const
```

AST · строки 48–51

```
50 Возвращает AttributeHandle
```

<a id="sym-829520"></a>

## FAvaAttributeNodeBuilder::GenerateChildContentRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.cpp, строка 53 · function

```
void FAvaAttributeNodeBuilder::GenerateChildContentRecursive(const TSharedRef<IPropertyHandle> & InParentHandle,IDetailChildrenBuilder & InChildrenBuilder,FName InDefaultCategoryName)
```

AST · строки 53–101

```
55 Объявляет — uint32 NumChildren = 0;
56 Вызывает InParentHandle->GetNumChildren(NumChildren)
58 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
60   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InParentHandle->GetChildHandle(ChildIndex);
61   Если (!ChildHandle.IsValid())
63     Завершает вызов без значения
66   Если (ChildHandle->GetProperty())
68     Вызывает InChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
69     Переходит к следующей итерации — continue;
73   Если (ChildHandle->IsCategoryHandle())
75     Объявляет — TOptional<FName> CategoryName;
77     Объявляет — uint32 NumGrandChildren = 0;
78     Вызывает ChildHandle->GetNumChildren(NumGrandChildren)
80     Цикл — for (uint32 GrandChildIndex = 0; GrandChildIndex < NumGrandChildren; ++GrandChildIndex)
82       Объявляет — TSharedPtr<IPropertyHandle> GrandChildHandle = ChildHandle->GetChildHandle(GrandChildIndex);
83       Если (FProperty* Property = GrandChildHandle->GetProperty())
85         Записывает в CategoryName значение FObjectEditorUtils::GetCategoryFName(Property)
86         Выходит из ближайшего цикла или switch — break;
91     Если (CategoryName.IsSet() && *CategoryName != InDefaultCategoryName)
93       Вызывает InChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
94       Переходит к следующей итерации — continue;
99   Вызывает GenerateChildContentRecursive(ChildHandle.ToSharedRef(), InChildrenBuilder, InDefaultCategoryName)
```

<a id="sym-829521"></a>

## FAvaAttributeNodeBuilder::FAvaAttributeNodeBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 14 · function

```
FAvaAttributeNodeBuilder::FAvaAttributeNodeBuilder(const TSharedRef<IPropertyHandle> & InAttributeHandle,const TWeakPtr<IPropertyUtilities> & InPropertyUtilitiesWeak)
```

AST · строки 14–18

```
15 Инициализирует — : AttributeHandle(InAttributeHandle) , PropertyUtilitiesWeak(InPropertyUtilitiesWeak)
17 Пустое тело функции.
```

<a id="sym-829522"></a>

## FAvaAttributeNodeBuilder::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 22 · prototype

```
FName FAvaAttributeNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829516)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-829523"></a>

## FAvaAttributeNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 23 · prototype

```
void FAvaAttributeNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0830.md#sym-829517)

<a id="sym-829524"></a>

## FAvaAttributeNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 24 · prototype

```
void FAvaAttributeNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0830.md#sym-829518)

<a id="sym-829525"></a>

## FAvaAttributeNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 25 · prototype

```
TSharedPtr<IPropertyHandle> FAvaAttributeNodeBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829519)

<a id="sym-829526"></a>

## FAvaAttributeNodeBuilder::GenerateChildContentRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Customizations/AvaAttributeNodeBuilder.h, строка 28 · prototype

```
void FAvaAttributeNodeBuilder::GenerateChildContentRecursive(const TSharedRef<IPropertyHandle> & InParentHandle,IDetailChildrenBuilder & InChildrenBuilder,FName InDefaultCategoryName)
```

[Разбор связанной реализации](symbols-0830.md#sym-829520)

<a id="sym-829527"></a>

## UE::AvaEditor::Private::CalculateTargetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 14 · function

```
int32 UE::AvaEditor::Private::CalculateTargetIndex(int32 InSourceIndex,int32 InTargetIndex,EItemDropZone DropZone)
```

AST · строки 14–29

```
16 Если (DropZone == EItemDropZone::BelowItem)
19   Операция — InTargetIndex++
22 Если (InSourceIndex < InTargetIndex)
25   Операция — InTargetIndex--
28 Возвращает ensure(InTargetIndex >= 0) ? InTargetIndex : 0
```

<a id="sym-829528"></a>

## UE::AvaEditor::Private::IsValidDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 31 · function

```
bool UE::AvaEditor::Private::IsValidDrop(const TSharedPtr<IPropertyHandle> & InTargetItemHandle,const TSharedPtr<IPropertyHandle> & InDraggedItemHandle,EItemDropZone InDropZone)
```

AST · строки 31–54

```
34 Если (InDropZone == EItemDropZone::OntoItem || InTargetItemHandle == InDraggedItemHandle)
36   Возвращает false
39 Объявляет — const int32 SourceIndex = InDraggedItemHandle->GetIndexInArray();
40 Объявляет — const int32 TargetIndex = CalculateTargetIndex(SourceIndex, InTargetItemHandle->GetArrayIndex(), InDropZone);
42 Если (SourceIndex != TargetIndex)
44   Объявляет — TSharedPtr<IPropertyHandle> TargetParentHandle = InTargetItemHandle->GetParentHandle();
45   Объявляет — TSharedPtr<IPropertyHandle> DraggedParentHandle = InDraggedItemHandle->GetParentHandle();
48   Возвращает TargetParentHandle.IsValid() && DraggedParentHandle.IsValid() && TargetParentHandle->IsSamePropertyNode(DraggedParentHandle) && TargetParentHandle->AsArray().IsValid()
53 Возвращает false
```

<a id="sym-829529"></a>

## FAvaArrayItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 60 · function

```
FAvaArrayItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaAttributeElementDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 60–66

```
64 Записывает в ArrayItemHandleWeak значение InArrayItemHandleWeak
65 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-829530"></a>

## FAvaArrayItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 68 · function

```
void FAvaArrayItemDragDropOp::Init()
```

AST · строки 68–73

```
70 Вызывает SetValidDrop(false)
71 Вызывает SetupDefaults()
72 Вызывает Construct()
```

<a id="sym-829531"></a>

## FAvaArrayItemDragDropOp::SetValidDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 75 · function

```
void FAvaArrayItemDragDropOp::SetValidDrop(bool bIsValidDrop)
```

AST · строки 75–87

```
77 Если (bIsValidDrop)
79   Записывает в CurrentHoverText значение LOCTEXT("PlaceRowHere", "Place Row Here")
80   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
82 Иначе
84   Записывает в CurrentHoverText значение LOCTEXT("CannotPlaceRowHere", "Cannot Place Row Here")
85   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-829532"></a>

## FAvaArrayItemDragDropHandler::FAvaArrayItemDragDropHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 92 · function

```
FAvaArrayItemDragDropHandler::FAvaArrayItemDragDropHandler(const TSharedRef<IPropertyHandle> & InArrayItemHandle,const TSharedRef<SWidget> & InRowWidget,const TWeakPtr<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 92–97

```
93 Инициализирует — : ArrayItemHandleWeak(InArrayItemHandle) , RowWidgetWeak(InRowWidget) , PropertyUtilitiesWeak(InPropertyUtilities)
96 Пустое тело функции.
```

<a id="sym-829533"></a>

## FAvaArrayItemDragDropHandler::CreateDragDropOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 99 · function

```
TSharedPtr<FDragDropOperation> FAvaArrayItemDragDropHandler::CreateDragDropOperation() const
```

AST · строки 99–102

```
101 Возвращает MakeShared<FAvaArrayItemDragDropOp>(ArrayItemHandleWeak)
```

<a id="sym-829534"></a>

## FAvaArrayItemDragDropHandler::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 104 · function

```
TOptional<EItemDropZone> FAvaArrayItemDragDropHandler::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone) const
```

AST · строки 104–136

```
106 Объявляет — TSharedPtr<FAvaArrayItemDragDropOp> ArrayItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaArrayItemDragDropOp>();
107 Объявляет — TSharedPtr<IPropertyHandle> ArrayItemHandle = ArrayItemHandleWeak.Pin();
108 Объявляет — TSharedPtr<SWidget> RowWidget = RowWidgetWeak.Pin();
110 Если (!RowWidget.IsValid() || !ArrayItemHandle.IsValid() || !ArrayItemDragDropOp.IsValid())
112   Возвращает TOptional<EItemDropZone>()
115 Объявляет — TSharedPtr<IPropertyHandle> DraggedArrayItemHandle = ArrayItemDragDropOp->ArrayItemHandleWeak.Pin();
116 Если (!DraggedArrayItemHandle.IsValid())
118   Возвращает TOptional<EItemDropZone>()
121 Объявляет — const FGeometry& Geometry = RowWidget->GetTickSpaceGeometry();
122 Объявляет — const float LocalPointerY = Geometry.AbsoluteToLocal(InDragDropEvent.GetScreenSpacePosition()).Y;
124 Объявляет — const EItemDropZone OverrideDropZone = LocalPointerY < Geometry.GetLocalSize().Y * 0.5f ? EItemDropZone::AboveItem : EItemDropZone::BelowItem;
128 Если (!UE::AvaEditor::Private::IsValidDrop(ArrayItemHandle, DraggedArrayItemHandle, OverrideDropZone))
130   Вызывает ArrayItemDragDropOp->SetValidDrop(false)
131   Возвращает TOptional<EItemDropZone>()
134 Вызывает ArrayItemDragDropOp->SetValidDrop(true)
135 Возвращает OverrideDropZone
```

<a id="sym-829535"></a>

## FAvaArrayItemDragDropHandler::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.cpp, строка 138 · function

```
bool FAvaArrayItemDragDropHandler::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone) const
```

AST · строки 138–182

```
140 Объявляет — TSharedPtr<FAvaArrayItemDragDropOp> ArrayItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaArrayItemDragDropOp>();
141 Объявляет — TSharedPtr<IPropertyHandle> ArrayItemHandle = ArrayItemHandleWeak.Pin();
142 Объявляет — TSharedPtr<SWidget> RowWidget = RowWidgetWeak.Pin();
144 Если (!RowWidget.IsValid() || !ArrayItemHandle.IsValid() || !ArrayItemDragDropOp.IsValid())
146   Возвращает false
149 Объявляет — TSharedPtr<IPropertyHandle> DraggedArrayItemHandle = ArrayItemDragDropOp->ArrayItemHandleWeak.Pin();
150 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = ArrayItemHandle->GetParentHandle();
152 Если (!DraggedArrayItemHandle.IsValid() || !ParentHandle.IsValid())
154   Возвращает false
157 Объявляет — TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
159 Если (!ParentArrayHandle.IsValid())
161   Возвращает false
164 Объявляет — const int32 SourceIndex = DraggedArrayItemHandle->GetArrayIndex();
165 Объявляет — const int32 TargetIndex = UE::AvaEditor::Private::CalculateTargetIndex(SourceIndex, ArrayItemHandle->GetArrayIndex(), InDropZone);
167 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveRow", "Move Row"));
169 Вызывает ParentHandle->NotifyPreChange()
170 Вызывает ParentArrayHandle->MoveElementTo(SourceIndex, TargetIndex)
171 Вызывает ParentHandle->NotifyPostChange(EPropertyChangeType::ArrayMove)
175 Если (TSharedPtr<IPropertyUtilities> PropertyUtilities = PropertyUtilitiesWeak.Pin())
177   Объявляет — FPropertyChangedEvent MoveEvent(ParentHandle->GetProperty(), EPropertyChangeType::ArrayMove);
178   Вызывает PropertyUtilities->NotifyFinishedChangingProperties(MoveEvent)
181 Возвращает true
```

<a id="sym-829536"></a>

## FAvaArrayItemDragDropHandler::FAvaArrayItemDragDropHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.h, строка 25 · prototype

```
FAvaArrayItemDragDropHandler::FAvaArrayItemDragDropHandler(const TSharedRef<IPropertyHandle> & InArrayItemHandle,const TSharedRef<SWidget> & InRowWidget,const TWeakPtr<IPropertyUtilities> & InPropertyUtilities)
```

[Разбор связанной реализации](symbols-0830.md#sym-829532)

<a id="sym-829537"></a>

## FAvaArrayItemDragDropHandler::CreateDragDropOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.h, строка 28 · prototype

```
TSharedPtr<FDragDropOperation> FAvaArrayItemDragDropHandler::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829533)

Комментарий исходника

```
~ Begin IDetailDragDropHandler
```

<a id="sym-829538"></a>

## FAvaArrayItemDragDropHandler::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.h, строка 29 · prototype

```
TOptional<EItemDropZone> FAvaArrayItemDragDropHandler::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829534)

<a id="sym-829539"></a>

## FAvaArrayItemDragDropHandler::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/DragDrop/AvaArrayItemDragDropHandler.h, строка 30 · prototype

```
bool FAvaArrayItemDragDropHandler::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829535)

<a id="sym-829540"></a>

## FAvaAttributeClassFilter::IsClassAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 25 · function

```
bool FAvaAttributeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions &,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs>)
```

AST · строки 25–30

```
27 Возвращает InClass && InClass->IsChildOf<UAvaAttribute>() && !InClass->HasAnyClassFlags(DisallowedClassFlags)
```

<a id="sym-829541"></a>

## FAvaAttributeClassFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 31 · function

```
bool FAvaAttributeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions &,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs>)
```

AST · строки 31–35

```
33 Возвращает InUnloadedClassData->IsChildOf(UAvaAttribute::StaticClass()) && !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags)
```

<a id="sym-829542"></a>

## SAvaAttributePicker::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 39 · function

```
void SAvaAttributePicker::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InAttributeHandle)
```

AST · строки 39–104

```
41 Записывает в AttributeHandle значение InAttributeHandle
43 Объявляет — int32 ArrayIndex = InAttributeHandle->GetArrayIndex();
45 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(INVTEXT("[")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .Padding(3.f, 0.f, 3.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(ArrayIndex)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(INVTEXT("]")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .Padding(5.f, 0.f, 0.f, 0.f) .FillWidth(1.f) .VAlign(VAlign_Center) [ SAssignNew(PickerComboButton, SComboButton) .IsEnabled(this, &SAvaAttributePicker::IsPropertyEnabled) .ContentPadding(1) .OnGetMenuContent(this, &SAvaAttributePicker::GenerateClassPicker) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SAvaAttributePicker::GetIcon) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaAttributePicker::GetDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-829543"></a>

## SAvaAttributePicker::IsPropertyEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 106 · function

```
bool SAvaAttributePicker::IsPropertyEnabled() const
```

AST · строки 106–109

```
108 Возвращает !AttributeHandle->IsEditConst()
```

<a id="sym-829544"></a>

## SAvaAttributePicker::GetAttribute

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 111 · function

```
UAvaAttribute * SAvaAttributePicker::GetAttribute() const
```

AST · строки 111–119

```
113 Объявляет — UObject* Object = nullptr;
114 Если (AttributeHandle->GetValue(Object) == FPropertyAccess::Success)
116   Возвращает Cast<UAvaAttribute>(Object)
118 Возвращает nullptr
```

<a id="sym-829545"></a>

## SAvaAttributePicker::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 121 · function

```
FText SAvaAttributePicker::GetDisplayName() const
```

AST · строки 121–133

```
123 Если (UAvaAttribute* Attribute = GetAttribute())
125   Объявляет — FText DisplayName = Attribute->GetDisplayName();
126   Если (!DisplayName.IsEmpty())
128     Возвращает DisplayName
130   Возвращает Attribute->GetClass()->GetDisplayNameText()
132 Возвращает FText::GetEmpty()
```

<a id="sym-829546"></a>

## SAvaAttributePicker::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 135 · function

```
const FSlateBrush * SAvaAttributePicker::GetIcon() const
```

AST · строки 135–142

```
137 Если (UAvaAttribute* Attribute = GetAttribute())
139   Возвращает FSlateIconFinder::FindIconBrushForClass(Attribute->GetClass())
141 Возвращает nullptr
```

<a id="sym-829547"></a>

## SAvaAttributePicker::GenerateClassPicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 144 · function

```
TSharedRef<SWidget> SAvaAttributePicker::GenerateClassPicker()
```

AST · строки 144–156

```
146 Объявляет — FClassViewerInitializationOptions Options;
147 Записывает в Options.PropertyHandle значение AttributeHandle
148 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
149 Записывает в Options.bShowBackgroundBorder значение false
150 Записывает в Options.bShowUnloadedBlueprints значение true
151 Вызывает Options.ClassFilters.Add(MakeShared<FAvaAttributeClassFilter>())
152 Записывает в Options.bShowNoneOption значение true
154 Объявляет — FOnClassPicked OnClassPicked(FOnClassPicked::CreateSP(this, &SAvaAttributePicker::OnClassPicked));
155 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnClassPicked)
```

<a id="sym-829548"></a>

## SAvaAttributePicker::OnClassPicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 158 · function

```
void SAvaAttributePicker::OnClassPicked(UClass * InClassPicked)
```

AST · строки 158–201

```
161 Если (!ensure(!InClassPicked || InClassPicked->IsChildOf<UAvaAttribute>()))
163   Завершает вызов без значения
167 Объявляет — TArray<FString> PreviousValues;
168 Если (FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(AttributeHandle->GetProperty()))
170   Если (ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
172     Вызывает AttributeHandle->GetPerObjectValues(PreviousValues)
176 Объявляет — TArray<FString> NewValues = GenerateNewValues(PreviousValues, InClassPicked);
177 Вызывает ensure(PreviousValues.IsEmpty() || PreviousValues.Num() == NewValues.Num())
181 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetAttributeClass", "Set Attribute Class"));
183 Вызывает AttributeHandle->SetPerObjectValues(NewValues)
185 Цикл — for (int32 ValueIndex = 0; ValueIndex < PreviousValues.Num(); ++ValueIndex)
187   Объявляет — FString& PreviousValue = PreviousValues[ValueIndex];
188   Если (!PreviousValue.IsEmpty() && PreviousValue != NewValues[ValueIndex])
191     Вызывает ConstructorHelpers::StripObjectClass(PreviousValue)
192     Если (UObject* SubObject = StaticFindObject(UObject::StaticClass(), nullptr, *PreviousValue))
194       Вызывает SubObject->Rename(nullptr, GetTransientOuterForRename(SubObject->GetClass()), REN_DontCreateRedirectors)
199 Вызывает AttributeHandle->RequestRebuildChildren()
200 Вызывает PickerComboButton->SetIsOpen(false)
```

<a id="sym-829549"></a>

## SAvaAttributePicker::GenerateNewValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.cpp, строка 203 · function

```
TArray<FString> SAvaAttributePicker::GenerateNewValues(TConstArrayView<FString> InCurrentValues,UClass * InClassPicked) const
```

AST · строки 203–262

```
205 Объявляет — const FString NoneString = FName(NAME_None).ToString();
207 Объявляет — TArray<FString> NewValues;
209 Если (!InClassPicked)
211   Объявляет — int32 PerObjectValueCount = AttributeHandle->GetNumPerObjectValues();
212   Вызывает NewValues.Init(NoneString, PerObjectValueCount)
213   Возвращает NewValues
216 Объявляет — const FString ClassPath = InClassPicked->GetClassPathName().ToString();
218 Объявляет — TArray<UObject*> Outers;
219 Вызывает AttributeHandle->GetOuterObjects(Outers)
221 Вызывает NewValues.Reserve(Outers.Num())
223 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Outers.Num(); ++ObjectIndex)
225   Объявляет — FString& NewValue = NewValues.Emplace_GetRef();
226   Объявляет — const FString* CurrentValue = nullptr;
228   Если (InCurrentValues.IsValidIndex(ObjectIndex))
230     Записывает в CurrentValue значение &InCurrentValues[ObjectIndex]
233   Объявляет — FStringView CurrentClassName;
234   Объявляет — int32 ClassEndIndex;
235   Если (CurrentValue && *CurrentValue != NoneString && CurrentValue->FindChar(TEXT('\''), ClassEndIndex))
237     Записывает в CurrentClassName значение FStringView(*CurrentValue).Left(ClassEndIndex)
241   Если (CurrentValue && ClassPath == CurrentClassName)
243     Записывает в NewValue значение *CurrentValue
245   Иначе
247     Объявляет — UObject* Outer = Outers[ObjectIndex];
248     Объявляет — EObjectFlags MaskedOuterFlags = Outer->GetMaskedFlags(RF_PropagateToSubObjects);
250     Объявляет — UObject* InstancedObject = NewObject<UObject>(Outer, InClassPicked, NAME_None, MaskedOuterFlags);
257     Записывает в NewValue значение FString::Printf(TEXT("\"%s\""), *InstancedObject->GetPathName().ReplaceQuotesWithEscapedQuotes())
261 Возвращает NewValues
```

<a id="sym-829550"></a>

## SAvaAttributePicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 20 · function

```
SAvaAttributePicker::SLATE_BEGIN_ARGS(SAvaAttributePicker)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-829551"></a>

## SAvaAttributePicker::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 21 · prototype

```
SAvaAttributePicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-829552"></a>

## SAvaAttributePicker::IsPropertyEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 26 · prototype

```
bool SAvaAttributePicker::IsPropertyEnabled() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829543)

<a id="sym-829553"></a>

## SAvaAttributePicker::GetAttribute

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 28 · prototype

```
UAvaAttribute * SAvaAttributePicker::GetAttribute() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829544)

<a id="sym-829554"></a>

## SAvaAttributePicker::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 30 · prototype

```
FText SAvaAttributePicker::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829545)

<a id="sym-829555"></a>

## SAvaAttributePicker::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 32 · prototype

```
const FSlateBrush * SAvaAttributePicker::GetIcon() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829546)

<a id="sym-829556"></a>

## SAvaAttributePicker::GenerateClassPicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 34 · prototype

```
TSharedRef<SWidget> SAvaAttributePicker::GenerateClassPicker()
```

[Разбор связанной реализации](symbols-0830.md#sym-829547)

<a id="sym-829557"></a>

## SAvaAttributePicker::OnClassPicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 36 · prototype

```
void SAvaAttributePicker::OnClassPicked(UClass * InClassPicked)
```

[Разбор связанной реализации](symbols-0830.md#sym-829548)

<a id="sym-829558"></a>

## SAvaAttributePicker::GenerateNewValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Private/Widgets/SAvaAttributePicker.h, строка 38 · prototype

```
TArray<FString> SAvaAttributePicker::GenerateNewValues(TConstArrayView<FString> InCurrentValues,UClass * InClassPicked) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829549)

<a id="sym-829559"></a>

## IAvaAttributeEditorModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Public/IAvaAttributeEditorModule.h, строка 16 · function

```
bool IAvaAttributeEditorModule::IsLoaded()
```

AST · строки 16–19

```
18 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-829560"></a>

## IAvaAttributeEditorModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Public/IAvaAttributeEditorModule.h, строка 21 · function

```
IAvaAttributeEditorModule & IAvaAttributeEditorModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::Get().LoadModuleChecked<IAvaAttributeEditorModule>(ModuleName)
```

<a id="sym-829561"></a>

## IAvaAttributeEditorModule::CustomizeAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/Public/IAvaAttributeEditorModule.h, строка 26 · prototype

```
void IAvaAttributeEditorModule::CustomizeAttributes(const TSharedRef<IPropertyHandle> & InAttributesHandle,IDetailLayoutBuilder & InDetailBuilder)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829562"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AvalancheCamera)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-829563"></a>

## UAvaCameraPriorityModifier::UAvaCameraPriorityModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraPriorityModifier.cpp, строка 12 · function

```
UAvaCameraPriorityModifier::UAvaCameraPriorityModifier()
```

Выполняет присваивание TransitionParams.bLockOutgoing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в TransitionParams.bLockOutgoing значение true
```

<a id="sym-829564"></a>

## UAvaCameraPriorityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraPriorityModifier.cpp, строка 17 · function

```
void UAvaCameraPriorityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 17–33

```
19 Вызывает Super::OnModifierCDOSetup(InMetadata)
21 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor && InActor->FindComponentByClass<UCameraComponent>(); })
26 Вызывает InMetadata.SetName(TEXT("CameraPriority"))
27 Вызывает InMetadata.SetCategory(TEXT("Camera"))
28 Ветка препроцессора — #if WITH_EDITOR
29   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Camera Priority"))
30   Вызывает InMetadata.SetIcon(FSlateIconFinder::FindIconForClass(UCameraComponent::StaticClass()))
31   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Camera Priority information for Motion Design Scenes"))
```

<a id="sym-829565"></a>

## UAvaCameraPriorityModifier::OnModifierCDOSetup::__anon6d878f8d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraPriorityModifier.cpp, строка 22 · function

```
bool UAvaCameraPriorityModifier::OnModifierCDOSetup::__anon6d878f8d0102(const AActor* InActor)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает InActor && InActor->FindComponentByClass<UCameraComponent>()
```

<a id="sym-829566"></a>

## UAvaCameraPriorityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraPriorityModifier.cpp, строка 35 · function

```
void UAvaCameraPriorityModifier::Apply()
```

Передаёт управление Next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–39

```
38 Вызывает Next()
```

<a id="sym-829567"></a>

## FAvaViewTarget::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 24 · function

```
bool FAvaViewTarget::IsValid() const
```

AST · строки 24–27

```
26 Возвращает ::IsValid(Actor)
```

<a id="sym-829568"></a>

## FAvaViewTarget::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 29 · function

```
int32 FAvaViewTarget::GetPriority() const
```

AST · строки 29–36

```
31 Если (::IsValid(CameraPriorityModifier))
33   Возвращает CameraPriorityModifier->GetPriority()
35 Возвращает 0
```

<a id="sym-829569"></a>

## FAvaViewTarget::GetTransitionParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 38 · function

```
const FViewTargetTransitionParams & FAvaViewTarget::GetTransitionParams() const
```

Границы Ctags · строки 38–47

```
40 Если (::IsValid(CameraPriorityModifier))
42   Возвращает CameraPriorityModifier->GetTransitionParams()
45 Объявляет — static const FViewTargetTransitionParams DefaultTransitionParams;
46 Возвращает DefaultTransitionParams
```

<a id="sym-829570"></a>

## UAvaCameraSubsystem::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 49 · function

```
UAvaCameraSubsystem * UAvaCameraSubsystem::Get(const UObject * InObject)
```

AST · строки 49–63

```
51 Если (!InObject)
53   Возвращает nullptr
56 Объявляет — const UWorld* World = InObject->GetWorld();
57 Если (!World)
59   Возвращает nullptr
62 Возвращает World->GetSubsystem<UAvaCameraSubsystem>()
```

<a id="sym-829571"></a>

## UAvaCameraSubsystem::RegisterScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 65 · function

```
void UAvaCameraSubsystem::RegisterScene(const ULevel * InSceneLevel)
```

AST · строки 65–107

```
67 Если (!InSceneLevel)
69   Завершает вызов без значения
72 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
73 Если (!ModifierSubsystem)
75   Завершает вызов без значения
78 Перебор — for (AActor* Actor : InSceneLevel->Actors)
80   Если (!Actor)
82     Переходит к следующей итерации — continue;
85   Объявляет — const UActorModifierCoreStack* ModifierStack = ModifierSubsystem->GetActorModifierStack(Actor);
87   Объявляет — const UAvaCameraPriorityModifier* CameraPriorityModifier = ModifierStack ? ModifierStack->GetClassModifier<UAvaCameraPriorityModifier>() : nullptr;
91   Если (CameraPriorityModifier)
93     Объявляет — FAvaViewTarget& Entry = ViewTargets.AddDefaulted_GetRef();
94     Записывает в Entry.Actor значение Actor
95     Записывает в Entry.CameraPriorityModifier значение CameraPriorityModifier
98   Иначе
98     Если (Actor->FindComponentByClass<UCameraComponent>())
100       Объявляет — FAvaViewTarget& Entry = ViewTargets.AddDefaulted_GetRef();
101       Записывает в Entry.Actor значение Actor
102       Записывает в Entry.CameraPriorityModifier значение nullptr
106 Вызывает ConditionallyUpdateViewTarget(InSceneLevel)
```

<a id="sym-829572"></a>

## UAvaCameraSubsystem::UnregisterScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 109 · function

```
void UAvaCameraSubsystem::UnregisterScene(const ULevel * InSceneLevel)
```

AST · строки 109–124

```
111 Если (!InSceneLevel)
113   Завершает вызов без значения
117 Вызывает ViewTargets.RemoveAll( [InSceneLevel](const FAvaViewTarget& InViewTarget) { return !InViewTarget.IsValid() || InViewTarget.Actor->GetLevel() == InSceneLevel; })
123 Вызывает ConditionallyUpdateViewTarget(InSceneLevel)
```

<a id="sym-829573"></a>

## UAvaCameraSubsystem::UnregisterScene::__anon1964f14b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 119 · function

```
UAvaCameraSubsystem::UnregisterScene::__anon1964f14b0102(const FAvaViewTarget& InViewTarget)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [InSceneLevel]
120 Возвращает !InViewTarget.IsValid() || InViewTarget.Actor->GetLevel() == InSceneLevel
```

<a id="sym-829574"></a>

## UAvaCameraSubsystem::IsBlendingToViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 126 · function

```
bool UAvaCameraSubsystem::IsBlendingToViewTarget(const ULevel * InSceneLevel) const
```

AST · строки 126–136

```
128 Если (InSceneLevel && PlayerController && PlayerController->PlayerCameraManager)
130   Возвращает PlayerController->PlayerCameraManager->BlendTimeToGo > 0.f && PlayerController->PlayerCameraManager->ViewTarget.Target && PlayerController->PlayerCameraManager->ViewTarget.Target->GetLevel() == InSceneLevel
135 Возвращает false
```

<a id="sym-829575"></a>

## UAvaCameraSubsystem::UpdatePlayerControllerViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 138 · function

```
void UAvaCameraSubsystem::UpdatePlayerControllerViewTarget(const FViewTargetTransitionParams * InOverrideTransitionParams)
```

AST · строки 138–175

```
140 Если (!IsValid(PlayerController) || ViewTargets.IsEmpty() || !CVarEnableMotionDesignCameraSubsystem.GetValueOnGameThread())
142   Завершает вызов без значения
146 Вызывает ViewTargets.RemoveAll([](const FAvaViewTarget& InViewTarget) { return !InViewTarget.IsValid(); })
153 Вызывает ViewTargets.StableSort( [](const FAvaViewTarget& A, const FAvaViewTarget& B) { return A.GetPriority() < B.GetPriority(); })
159 Объявляет — const FAvaViewTarget& DesiredViewTarget = ViewTargets.Last();
162 Вызывает check(DesiredViewTarget.Actor)
165 Если (DesiredViewTarget.Actor == PlayerController->GetViewTarget())
167   Завершает вызов без значения
170 Объявляет — const FViewTargetTransitionParams* ViewTargetTransitionParams = InOverrideTransitionParams ? InOverrideTransitionParams : &DesiredViewTarget.GetTransitionParams();
174 Вызывает PlayerController->SetViewTarget(DesiredViewTarget.Actor, *ViewTargetTransitionParams)
```

<a id="sym-829576"></a>

## UAvaCameraSubsystem::UpdatePlayerControllerViewTarget::__anon1964f14b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 147 · function

```
UAvaCameraSubsystem::UpdatePlayerControllerViewTarget::__anon1964f14b0202(const FAvaViewTarget& InViewTarget)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает !InViewTarget.IsValid()
```

<a id="sym-829577"></a>

## UAvaCameraSubsystem::UpdatePlayerControllerViewTarget::__anon1964f14b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 155 · function

```
UAvaCameraSubsystem::UpdatePlayerControllerViewTarget::__anon1964f14b0302(const FAvaViewTarget& A, const FAvaViewTarget& B)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает A.GetPriority() < B.GetPriority()
```

<a id="sym-829578"></a>

## UAvaCameraSubsystem::ConditionallyUpdateViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 177 · function

```
bool UAvaCameraSubsystem::ConditionallyUpdateViewTarget(const ULevel * InSceneLevel)
```

AST · строки 177–185

```
179 Если (!HasCustomViewTargetting(InSceneLevel))
181   Вызывает UpdatePlayerControllerViewTarget()
182   Возвращает true
184 Возвращает false
```

<a id="sym-829579"></a>

## UAvaCameraSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 187 · function

```
bool UAvaCameraSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 187–192

```
189 Возвращает InWorldType == EWorldType::GamePreview || InWorldType == EWorldType::Game || InWorldType == EWorldType::PIE
```

<a id="sym-829580"></a>

## UAvaCameraSubsystem::OnWorldBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 194 · function

```
void UAvaCameraSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 194–198

```
196 Вызывает Super::OnWorldBeginPlay(InWorld)
197 Записывает в PlayerController значение InWorld.GetFirstPlayerController()
```

<a id="sym-829581"></a>

## UAvaCameraSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 200 · function

```
void UAvaCameraSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 200–204

```
202 Вызывает Super::Initialize(InCollection)
203 Вызывает IAvaTransitionExecutor::GetOnTransitionStart().AddUObject(this, &UAvaCameraSubsystem::OnTransitionStart)
```

<a id="sym-829582"></a>

## UAvaCameraSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 206 · function

```
void UAvaCameraSubsystem::Deinitialize()
```

AST · строки 206–210

```
208 Вызывает Super::Deinitialize()
209 Вызывает IAvaTransitionExecutor::GetOnTransitionStart().RemoveAll(this)
```

<a id="sym-829583"></a>

## UAvaCameraSubsystem::OnTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 212 · function

```
void UAvaCameraSubsystem::OnTransitionStart(const IAvaTransitionExecutor & InExecutor)
```

AST · строки 212–232

```
215 Вызывает InExecutor.ForEachBehaviorInstance( [this](const FAvaTransitionBehaviorInstance& InInstance) { const FAvaTransitionScene* TransitionScene = InInstance.GetTransitionContext().GetTransitionScene(); if (!TransitionScene || !TransitionScene->HasAnyFlags(EAvaTransitionSceneFlags::NeedsDiscard)) { return; } const ULevel* Level = TransitionScene->GetLevel(); if (!Level) { return; } UnregisterScene(Level); })
```

<a id="sym-829584"></a>

## UAvaCameraSubsystem::OnTransitionStart::__anon1964f14b0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 217 · function

```
UAvaCameraSubsystem::OnTransitionStart::__anon1964f14b0402(const FAvaTransitionBehaviorInstance& InInstance)
```

Лямбда AST · строки 217–231

```
216 Захват лямбды — [this]
218 Объявляет — const FAvaTransitionScene* TransitionScene = InInstance.GetTransitionContext().GetTransitionScene();
219 Если (!TransitionScene || !TransitionScene->HasAnyFlags(EAvaTransitionSceneFlags::NeedsDiscard))
221   Завершает вызов без значения
224 Объявляет — const ULevel* Level = TransitionScene->GetLevel();
225 Если (!Level)
227   Завершает вызов без значения
230 Вызывает UnregisterScene(Level)
```

<a id="sym-829585"></a>

## UAvaCameraSubsystem::HasCustomViewTargetting

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/AvaCameraSubsystem.cpp, строка 234 · function

```
bool UAvaCameraSubsystem::HasCustomViewTargetting(const ULevel * InSceneLevel) const
```

AST · строки 234–260

```
236 Если (!InSceneLevel)
238   Возвращает false
241 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = InSceneLevel->OwningWorld->GetSubsystem<UAvaTransitionSubsystem>();
242 Если (!TransitionSubsystem)
244   Возвращает false
247 Объявляет — IAvaTransitionBehavior* TransitionBehavior = TransitionSubsystem->GetTransitionBehavior(InSceneLevel);
248 Если (!TransitionBehavior)
250   Возвращает false
253 Объявляет — UAvaTransitionTree* TransitionTree = TransitionBehavior->GetTransitionTree();
254 Если (!TransitionTree)
256   Возвращает false
259 Возвращает TransitionTree->ContainsTask<FAvaCameraBlendTask>()
```

<a id="sym-829586"></a>

## UAvaTransitionCameraLibrary::ConditionallyUpdateViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/AvaTransitionCameraLibrary.cpp, строка 10 · function

```
bool UAvaTransitionCameraLibrary::ConditionallyUpdateViewTarget(UObject * InTransitionNode)
```

AST · строки 10–39

```
12 Объявляет — IAvaTransitionNodeInterface* NodeInterface = Cast<IAvaTransitionNodeInterface>(InTransitionNode);
13 Если (!NodeInterface)
15   Возвращает false
18 Объявляет — const FAvaTransitionContext* TransitionContext = NodeInterface->GetBehaviorInstanceCache().GetTransitionContext();
19 Если (!TransitionContext)
21   Возвращает false
24 Объявляет — const FAvaTransitionScene* TransitionScene = TransitionContext->GetTransitionScene();
25 Если (!TransitionScene)
27   Возвращает false
30 Объявляет — const ULevel* SceneLevel = TransitionScene->GetLevel();
32 Объявляет — UAvaCameraSubsystem* CameraSubsystem = UAvaCameraSubsystem::Get(SceneLevel);
33 Если (!CameraSubsystem)
35   Возвращает false
38 Возвращает CameraSubsystem->ConditionallyUpdateViewTarget(SceneLevel)
```

<a id="sym-829587"></a>

## UAvaTransitionCameraLibrary::ConditionallyUpdateViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/AvaTransitionCameraLibrary.h, строка 15 · prototype

```
bool UAvaTransitionCameraLibrary::ConditionallyUpdateViewTarget(UObject * InTransitionNode)
```

[Разбор связанной реализации](symbols-0830.md#sym-829586)

<a id="sym-829588"></a>

## FAvaCameraBlendInstanceData::FAvaCameraBlendInstanceData

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/Tasks/AvaCameraBlendTask.cpp, строка 9 · function

```
FAvaCameraBlendInstanceData::FAvaCameraBlendInstanceData()
```

Выполняет присваивание TransitionParams.bLockOutgoing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в TransitionParams.bLockOutgoing значение true
```

<a id="sym-829589"></a>

## FAvaCameraBlendTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/Tasks/AvaCameraBlendTask.cpp, строка 14 · function

```
bool FAvaCameraBlendTask::Link(FStateTreeLinker & InLinker)
```

AST · строки 14–19

```
16 Вызывает Super::Link(InLinker)
17 Вызывает InLinker.LinkExternalData(CameraSubsystemHandle)
18 Возвращает true
```

<a id="sym-829590"></a>

## FAvaCameraBlendTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/Tasks/AvaCameraBlendTask.cpp, строка 21 · function

```
EStateTreeRunStatus FAvaCameraBlendTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

AST · строки 21–44

```
23 Объявляет — const ULevel* TransitionLevel = GetTransitionLevel(InContext);
24 Если (!TransitionLevel)
26   Возвращает EStateTreeRunStatus::Failed
29 Объявляет — const FInstanceDataType& InstanceData = InContext.GetInstanceData(*this);
31 Объявляет — UAvaCameraSubsystem& CameraSubsystem = InContext.GetExternalData(CameraSubsystemHandle);
33 Объявляет — const FViewTargetTransitionParams* TransitionParams = nullptr;
34 Если (InstanceData.bOverrideTransitionParams)
36   Записывает в TransitionParams значение &InstanceData.TransitionParams
39 Вызывает CameraSubsystem.UpdatePlayerControllerViewTarget(TransitionParams)
41 Возвращает CameraSubsystem.IsBlendingToViewTarget(TransitionLevel) ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded
```

<a id="sym-829591"></a>

## FAvaCameraBlendTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/Tasks/AvaCameraBlendTask.cpp, строка 46 · function

```
EStateTreeRunStatus FAvaCameraBlendTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

AST · строки 46–59

```
48 Объявляет — const ULevel* TransitionLevel = GetTransitionLevel(InContext);
49 Если (!TransitionLevel)
51   Возвращает EStateTreeRunStatus::Failed
54 Объявляет — const UAvaCameraSubsystem& CameraSubsystem = InContext.GetExternalData(CameraSubsystemHandle);
56 Возвращает CameraSubsystem.IsBlendingToViewTarget(TransitionLevel) ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Running
```

<a id="sym-829592"></a>

## FAvaCameraBlendTask::GetTransitionLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Private/Transition/Tasks/AvaCameraBlendTask.cpp, строка 61 · function

```
const ULevel * FAvaCameraBlendTask::GetTransitionLevel(FStateTreeExecutionContext & InContext) const
```

AST · строки 61–71

```
63 Объявляет — const FAvaTransitionContext& TransitionContext = InContext.GetExternalData(TransitionContextHandle);
65 Если (const FAvaTransitionScene* TransitionScene = TransitionContext.GetTransitionScene())
67   Возвращает TransitionScene->GetLevel()
70 Возвращает nullptr
```

<a id="sym-829593"></a>

## UAvaCameraPriorityModifier::UAvaCameraPriorityModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraPriorityModifier.h, строка 15 · prototype

```
UAvaCameraPriorityModifier::UAvaCameraPriorityModifier()
```

[Разбор связанной реализации](symbols-0830.md#sym-829563)

<a id="sym-829594"></a>

## UAvaCameraPriorityModifier::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraPriorityModifier.h, строка 17 · function

```
int32 UAvaCameraPriorityModifier::GetPriority() const
```

AST · строки 17–20

```
19 Возвращает Priority
```

<a id="sym-829595"></a>

## UAvaCameraPriorityModifier::GetTransitionParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraPriorityModifier.h, строка 22 · function

```
const FViewTargetTransitionParams & UAvaCameraPriorityModifier::GetTransitionParams() const
```

Границы Ctags · строки 22–25

```
24 Возвращает TransitionParams
```

<a id="sym-829596"></a>

## UAvaCameraPriorityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraPriorityModifier.h, строка 29 · prototype

```
void UAvaCameraPriorityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0830.md#sym-829564)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-829597"></a>

## UAvaCameraPriorityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraPriorityModifier.h, строка 30 · prototype

```
void UAvaCameraPriorityModifier::Apply()
```

[Разбор связанной реализации](symbols-0830.md#sym-829566)

<a id="sym-829598"></a>

## FAvaViewTarget::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 21 · prototype

```
bool FAvaViewTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829567)

Комментарий исходника

```
returns true if the View Target Actor is valid
```

<a id="sym-829599"></a>

## FAvaViewTarget::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 24 · prototype

```
int32 FAvaViewTarget::GetPriority() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829568)

Комментарий исходника

```
Returns the priority of the camera priority modifier of the actor, or 0 if the priority modifier doesn't exist
```

<a id="sym-829600"></a>

## FAvaViewTarget::GetTransitionParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 27 · prototype

```
const FViewTargetTransitionParams & FAvaViewTarget::GetTransitionParams() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829569)

Комментарий исходника

```
Returns the Transition Params of the camera priority modifier of the actor, or default transition params if the modifier doesn't exist
```

<a id="sym-829601"></a>

## UAvaCameraSubsystem::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 44 · prototype

```
UAvaCameraSubsystem * UAvaCameraSubsystem::Get(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0830.md#sym-829570)

<a id="sym-829602"></a>

## UAvaCameraSubsystem::RegisterScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 46 · prototype

```
void UAvaCameraSubsystem::RegisterScene(const ULevel * InSceneLevel)
```

[Разбор связанной реализации](symbols-0830.md#sym-829571)

<a id="sym-829603"></a>

## UAvaCameraSubsystem::UnregisterScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 47 · prototype

```
void UAvaCameraSubsystem::UnregisterScene(const ULevel * InSceneLevel)
```

[Разбор связанной реализации](symbols-0830.md#sym-829572)

<a id="sym-829604"></a>

## UAvaCameraSubsystem::IsBlendingToViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 49 · prototype

```
bool UAvaCameraSubsystem::IsBlendingToViewTarget(const ULevel * InSceneLevel) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829574)

<a id="sym-829605"></a>

## UAvaCameraSubsystem::UpdatePlayerControllerViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 51 · prototype

```
void UAvaCameraSubsystem::UpdatePlayerControllerViewTarget(const FViewTargetTransitionParams * InOverrideTransitionParams=nullptr)
```

[Разбор связанной реализации](symbols-0830.md#sym-829575)

<a id="sym-829606"></a>

## UAvaCameraSubsystem::ConditionallyUpdateViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 53 · prototype

```
bool UAvaCameraSubsystem::ConditionallyUpdateViewTarget(const ULevel * InSceneLevel)
```

[Разбор связанной реализации](symbols-0830.md#sym-829578)

<a id="sym-829607"></a>

## UAvaCameraSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 57 · prototype

```
bool UAvaCameraSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829579)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-829608"></a>

## UAvaCameraSubsystem::OnWorldBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 58 · prototype

```
void UAvaCameraSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0830.md#sym-829580)

<a id="sym-829609"></a>

## UAvaCameraSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 62 · prototype

```
void UAvaCameraSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0830.md#sym-829581)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-829610"></a>

## UAvaCameraSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 63 · prototype

```
void UAvaCameraSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0830.md#sym-829582)

<a id="sym-829611"></a>

## UAvaCameraSubsystem::OnTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 67 · prototype

```
void UAvaCameraSubsystem::OnTransitionStart(const IAvaTransitionExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0830.md#sym-829583)

<a id="sym-829612"></a>

## UAvaCameraSubsystem::HasCustomViewTargetting

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/AvaCameraSubsystem.h, строка 69 · prototype

```
bool UAvaCameraSubsystem::HasCustomViewTargetting(const ULevel * InSceneLevel) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829585)

<a id="sym-829613"></a>

## FAvaCameraBlendInstanceData::FAvaCameraBlendInstanceData

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 16 · prototype

```
FAvaCameraBlendInstanceData::FAvaCameraBlendInstanceData()
```

[Разбор связанной реализации](symbols-0830.md#sym-829588)

<a id="sym-829614"></a>

## FAvaCameraBlendTask::GetInstanceDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 33 · function

```
const UStruct * FAvaCameraBlendTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-829615"></a>

## FAvaCameraBlendTask::Link

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 34 · prototype

```
bool FAvaCameraBlendTask::Link(FStateTreeLinker & InLinker)
```

[Разбор связанной реализации](symbols-0830.md#sym-829589)

<a id="sym-829616"></a>

## FAvaCameraBlendTask::EnterState

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 38 · prototype

```
EStateTreeRunStatus FAvaCameraBlendTask::EnterState(FStateTreeExecutionContext & InContext,const FStateTreeTransitionResult & InTransition) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829590)

Комментарий исходника

```
~ Begin FStateTreeTaskBase
```

<a id="sym-829617"></a>

## FAvaCameraBlendTask::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 39 · prototype

```
EStateTreeRunStatus FAvaCameraBlendTask::Tick(FStateTreeExecutionContext & InContext,const float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829591)

<a id="sym-829618"></a>

## FAvaCameraBlendTask::GetTransitionLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/Public/Transition/Tasks/AvaCameraBlendTask.h, строка 43 · prototype

```
const ULevel * FAvaCameraBlendTask::GetTransitionLevel(FStateTreeExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829592)

<a id="sym-829619"></a>

## UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer::FAvaViewportClientAndVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 16 · function

```
UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer::FAvaViewportClientAndVisualizer(const UAvaComponentVisualizersEdMode * InEdMode)
```

AST · строки 16–24

```
18 Записывает в ActiveVisualizer значение UAvaComponentVisualizersEdMode::GetActiveVisualizer()
20 Если (const FEditorModeTools* ModeManager = InEdMode->GetModeManager())
22   Записывает в EditorViewportClient значение ModeManager->GetFocusedViewportClient()
```

<a id="sym-829620"></a>

## UAvaComponentVisualizersEdMode::GetActiveVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 35 · function

```
TSharedPtr<FAvaVisualizerBase> UAvaComponentVisualizersEdMode::GetActiveVisualizer()
```

Возвращает результат ActiveVisualizerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ActiveVisualizerWeak.Pin()
```

<a id="sym-829621"></a>

## UAvaComponentVisualizersEdMode::OnVisualizerActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 40 · function

```
void UAvaComponentVisualizersEdMode::OnVisualizerActivated(TSharedPtr<FAvaVisualizerBase> InVisualizer)
```

AST · строки 40–54

```
42 Записывает в ActiveVisualizerWeak значение InVisualizer
44 Если (InVisualizer.IsValid())
46   Если (FEditorViewportClient* ViewportClient = InVisualizer->GetLastUsedViewportClient())
48     Если (FEditorModeTools* ModeTools = ViewportClient->GetModeTools())
50       Вызывает ModeTools->ActivateMode(UAvaComponentVisualizersEdMode::EM_AvaComponentVisualizersEdModeId)
```

<a id="sym-829622"></a>

## UAvaComponentVisualizersEdMode::OnVisualizerDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 56 · function

```
void UAvaComponentVisualizersEdMode::OnVisualizerDeactivated(TSharedPtr<FAvaVisualizerBase> InVisualizer)
```

AST · строки 56–74

```
58 Записывает в ActiveVisualizerWeak значение nullptr
60 Если (InVisualizer.IsValid())
62   Если (FEditorViewportClient* ViewportClient = InVisualizer->GetLastUsedViewportClient())
65     Если (FAvaViewportUtils::GetAsEditorViewportClient(ViewportClient->Viewport))
67       Если (FEditorModeTools* ModeTools = ViewportClient->GetModeTools())
69         Вызывает ModeTools->DeactivateMode(UAvaComponentVisualizersEdMode::EM_AvaComponentVisualizersEdModeId)
```

<a id="sym-829623"></a>

## UAvaComponentVisualizersEdMode::UAvaComponentVisualizersEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 76 · function

```
UAvaComponentVisualizersEdMode::UAvaComponentVisualizersEdMode()
```

AST · строки 76–82

```
78 Записывает в Info значение FEditorModeInfo(UAvaComponentVisualizersEdMode::EM_AvaComponentVisualizersEdModeId, LOCTEXT("AvaComponentVisualizersEdModeName", "Motion Design Visualizer"), FSlateIcon(), false)
```

<a id="sym-829624"></a>

## UAvaComponentVisualizersEdMode::ModeTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 93 · function

```
void UAvaComponentVisualizersEdMode::ModeTick(float DeltaTime)
```

AST · строки 93–138

```
95 Вызывает Super::ModeTick(DeltaTime)
97 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VisualizerAndClient(this);
99 Если (VisualizerAndClient.ActiveVisualizer.IsValid())
101   Если (VisualizerAndClient.EditorViewportClient && !VisualizerAndClient.EditorViewportClient->IsTracking() && VisualizerAndClient.ActiveVisualizer->IsTracking())
104     Вызывает VisualizerAndClient.ActiveVisualizer->TrackingStopped(VisualizerAndClient.EditorViewportClient, /* bDidMove */ true)
107   Объявляет — FEditorModeTools* ModeManager = GetModeManager();
108   Объявляет — const UE::Widget::EWidgetMode CurrentModeStart = ModeManager->GetWidgetMode();
109   Объявляет — UE::Widget::EWidgetMode CurrentModeModified = ModeManager->GetWidgetMode();
111   Если (VisualizerAndClient.ActiveVisualizer->GetWidgetMode(VisualizerAndClient.EditorViewportClient, CurrentModeModified))
113     Если (CurrentModeStart == CurrentModeModified)
115       Завершает вызов без значения
119   Перебор — for (UE::Widget::EWidgetMode WidgetMode : UE::AvaComponentVisualizers::Private::WidgetModes)
121     Если (WidgetMode == CurrentModeStart)
123       Переходит к следующей итерации — continue;
126     Записывает в CurrentModeModified значение WidgetMode
128     Если (VisualizerAndClient.ActiveVisualizer->GetWidgetMode(VisualizerAndClient.EditorViewportClient, CurrentModeModified))
130       Если (WidgetMode == CurrentModeModified)
132         Вызывает ModeManager->SetWidgetMode(WidgetMode)
133         Завершает вызов без значения
```

<a id="sym-829625"></a>

## UAvaComponentVisualizersEdMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 140 · function

```
void UAvaComponentVisualizersEdMode::Exit()
```

AST · строки 140–145

```
142 Вызывает Super::Exit()
144 Вызывает ActiveVisualizerWeak.Reset()
```

<a id="sym-829626"></a>

## UAvaComponentVisualizersEdMode::GetWidgetAxisToDraw

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 147 · function

```
EAxisList::Type UAvaComponentVisualizersEdMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 147–159

```
149 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
151 Объявляет — EAxisList::Type AxisList = EAxisList::XYZ;
153 Если (VCnV.EditorViewportClient && VCnV.ActiveVisualizer.IsValid())
155   Вызывает VCnV.ActiveVisualizer->GetWidgetAxisList(VCnV.EditorViewportClient, InWidgetMode, AxisList)
158 Возвращает AxisList
```

<a id="sym-829627"></a>

## UAvaComponentVisualizersEdMode::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 161 · function

```
FVector UAvaComponentVisualizersEdMode::GetWidgetLocation() const
```

AST · строки 161–173

```
163 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
165 Объявляет — FVector WidgetLocation = FVector::ZeroVector;
167 Если (VCnV.ActiveVisualizer)
169   Вызывает VCnV.ActiveVisualizer->GetWidgetLocation(VCnV.EditorViewportClient, WidgetLocation)
172 Возвращает WidgetLocation
```

<a id="sym-829628"></a>

## UAvaComponentVisualizersEdMode::UsesTransformWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 175 · function

```
bool UAvaComponentVisualizersEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 175–191

```
177 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
179 Если (VCnV.ActiveVisualizer)
181   Объявляет — UE::Widget::EWidgetMode ToCheck = CheckMode;
183   Если (VCnV.ActiveVisualizer->GetWidgetMode(VCnV.EditorViewportClient, CheckMode))
186     Возвращает CheckMode == ToCheck
190 Возвращает true
```

<a id="sym-829629"></a>

## UAvaComponentVisualizersEdMode::GetWidgetNormalFromCurrentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 193 · function

```
FVector UAvaComponentVisualizersEdMode::GetWidgetNormalFromCurrentAxis(void * InData)
```

AST · строки 193–240

```
195 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
197 Объявляет — FVector WidgetNormal = FVector::ZeroVector;
198 Объявляет — UE::Widget::EWidgetMode WidgetMode;
200 Если (VCnV.ActiveVisualizer && VCnV.ActiveVisualizer->GetWidgetMode(VCnV.EditorViewportClient, WidgetMode))
202   Объявляет — EAxisList::Type AxisList = EAxisList::XYZ;
203   Объявляет — bool bValidAxisList = false;
205   Если (VCnV.EditorViewportClient && VCnV.EditorViewportClient->bWidgetAxisControlledByDrag)
207     Записывает в bValidAxisList значение VCnV.ActiveVisualizer->GetWidgetAxisListDragOverride(VCnV.EditorViewportClient, WidgetMode, AxisList)
210   Если (!bValidAxisList)
212     Записывает в bValidAxisList значение VCnV.ActiveVisualizer->GetWidgetAxisList(VCnV.EditorViewportClient, WidgetMode, AxisList)
215   Если (bValidAxisList)
217     Объявляет — FMatrix WidgetMatrix;
219     Если (VCnV.ActiveVisualizer->GetCustomInputCoordinateSystem(VCnV.EditorViewportClient, WidgetMatrix))
221       Объявляет — FVector BaseNormal(1, 0, 0);
223       Выбор ветви — switch (AxisList)
225         Ветка EAxisList::Y
225           Записывает в BaseNormal значение FVector(0, 1, 0)
225           Выходит из ближайшего цикла или switch — break;
226         Ветка EAxisList::Z
226           Записывает в BaseNormal значение FVector(0, 0, 1)
226           Выходит из ближайшего цикла или switch — break;
227         Ветка EAxisList::XY
227           Записывает в BaseNormal значение FVector(1, 1, 0)
227           Выходит из ближайшего цикла или switch — break;
228         Ветка EAxisList::XZ
228           Записывает в BaseNormal значение FVector(1, 0, 1)
228           Выходит из ближайшего цикла или switch — break;
229         Ветка EAxisList::YZ
229           Записывает в BaseNormal значение FVector(0, 1, 1)
229           Выходит из ближайшего цикла или switch — break;
230         Ветка EAxisList::XYZ
230           Записывает в BaseNormal значение FVector(1, 1, 1)
230           Выходит из ближайшего цикла или switch — break;
234       Возвращает WidgetMatrix.TransformVector(BaseNormal)
239 Возвращает WidgetNormal
```

<a id="sym-829630"></a>

## UAvaComponentVisualizersEdMode::SetCurrentWidgetAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 242 · function

```
void UAvaComponentVisualizersEdMode::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

AST · строки 242–245

```
243 Пустое тело функции.
```

<a id="sym-829631"></a>

## UAvaComponentVisualizersEdMode::GetCurrentWidgetAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 247 · function

```
EAxisList::Type UAvaComponentVisualizersEdMode::GetCurrentWidgetAxis() const
```

AST · строки 247–274

```
249 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
251 Объявляет — EAxisList::Type AxisList = EAxisList::XYZ;
253 Если (VCnV.ActiveVisualizer)
255   Объявляет — UE::Widget::EWidgetMode WidgetMode;
257   Если (VCnV.ActiveVisualizer->GetWidgetMode(VCnV.EditorViewportClient, WidgetMode))
259     Объявляет — bool bValidAxisList = false;
261     Если (VCnV.EditorViewportClient && VCnV.EditorViewportClient->bWidgetAxisControlledByDrag)
263       Записывает в bValidAxisList значение VCnV.ActiveVisualizer->GetWidgetAxisListDragOverride(VCnV.EditorViewportClient, WidgetMode, AxisList)
266     Если (!bValidAxisList)
268       Записывает в bValidAxisList значение VCnV.ActiveVisualizer->GetWidgetAxisList(VCnV.EditorViewportClient, WidgetMode, AxisList)
273 Возвращает AxisList
```

<a id="sym-829632"></a>

## UAvaComponentVisualizersEdMode::UsesPropertyWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 276 · function

```
bool UAvaComponentVisualizersEdMode::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 276–279

```
278 Возвращает true
```

<a id="sym-829633"></a>

## UAvaComponentVisualizersEdMode::GetCustomDrawingCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 281 · function

```
bool UAvaComponentVisualizersEdMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 281–286

```
283 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
285 Возвращает VCnV.ActiveVisualizer && VCnV.ActiveVisualizer->GetCustomInputCoordinateSystem(VCnV.EditorViewportClient, OutMatrix)
```

<a id="sym-829634"></a>

## UAvaComponentVisualizersEdMode::GetCustomInputCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.cpp, строка 288 · function

```
bool UAvaComponentVisualizersEdMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 288–293

```
290 Объявляет — UE::AvaComponentVisualizers::Private::FAvaViewportClientAndVisualizer VCnV(this);
292 Возвращает VCnV.ActiveVisualizer && VCnV.ActiveVisualizer->GetCustomInputCoordinateSystem(VCnV.EditorViewportClient, OutMatrix)
```

<a id="sym-829635"></a>

## UAvaComponentVisualizersEdMode::GetActiveVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 19 · prototype

```
TSharedPtr<FAvaVisualizerBase> UAvaComponentVisualizersEdMode::GetActiveVisualizer()
```

[Разбор связанной реализации](symbols-0830.md#sym-829620)

<a id="sym-829636"></a>

## UAvaComponentVisualizersEdMode::OnVisualizerActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 20 · prototype

```
void UAvaComponentVisualizersEdMode::OnVisualizerActivated(TSharedPtr<FAvaVisualizerBase> InVisualizer)
```

[Разбор связанной реализации](symbols-0830.md#sym-829621)

<a id="sym-829637"></a>

## UAvaComponentVisualizersEdMode::OnVisualizerDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 21 · prototype

```
void UAvaComponentVisualizersEdMode::OnVisualizerDeactivated(TSharedPtr<FAvaVisualizerBase> InVisualizer)
```

[Разбор связанной реализации](symbols-0830.md#sym-829622)

<a id="sym-829638"></a>

## UAvaComponentVisualizersEdMode::UAvaComponentVisualizersEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 23 · prototype

```
UAvaComponentVisualizersEdMode::UAvaComponentVisualizersEdMode()
```

[Разбор связанной реализации](symbols-0830.md#sym-829623)

<a id="sym-829639"></a>

## UAvaComponentVisualizersEdMode::~UAvaComponentVisualizersEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 24 · prototype

```
UAvaComponentVisualizersEdMode::~UAvaComponentVisualizersEdMode()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829640"></a>

## UAvaComponentVisualizersEdMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 27 · function

```
bool UAvaComponentVisualizersEdMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-829641"></a>

## UAvaComponentVisualizersEdMode::UsesToolkits

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 28 · function

```
bool UAvaComponentVisualizersEdMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-829642"></a>

## UAvaComponentVisualizersEdMode::ModeTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 29 · prototype

```
void UAvaComponentVisualizersEdMode::ModeTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0830.md#sym-829624)

<a id="sym-829643"></a>

## UAvaComponentVisualizersEdMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 30 · prototype

```
void UAvaComponentVisualizersEdMode::Exit()
```

[Разбор связанной реализации](symbols-0830.md#sym-829625)

<a id="sym-829644"></a>

## UAvaComponentVisualizersEdMode::AllowWidgetMove

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 34 · function

```
bool UAvaComponentVisualizersEdMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-829645"></a>

## UAvaComponentVisualizersEdMode::CanCycleWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 35 · function

```
bool UAvaComponentVisualizersEdMode::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-829646"></a>

## UAvaComponentVisualizersEdMode::ShowModeWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 36 · function

```
bool UAvaComponentVisualizersEdMode::ShowModeWidgets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-829647"></a>

## UAvaComponentVisualizersEdMode::GetWidgetAxisToDraw

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 37 · prototype

```
EAxisList::Type UAvaComponentVisualizersEdMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829626)

<a id="sym-829648"></a>

## UAvaComponentVisualizersEdMode::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 38 · prototype

```
FVector UAvaComponentVisualizersEdMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829627)

<a id="sym-829649"></a>

## UAvaComponentVisualizersEdMode::ShouldDrawWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 39 · function

```
bool UAvaComponentVisualizersEdMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-829650"></a>

## UAvaComponentVisualizersEdMode::UsesTransformWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 40 · function

```
bool UAvaComponentVisualizersEdMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-829651"></a>

## UAvaComponentVisualizersEdMode::UsesTransformWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 41 · prototype

```
bool UAvaComponentVisualizersEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829628)

<a id="sym-829652"></a>

## UAvaComponentVisualizersEdMode::GetWidgetNormalFromCurrentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 42 · prototype

```
FVector UAvaComponentVisualizersEdMode::GetWidgetNormalFromCurrentAxis(void * InData)
```

[Разбор связанной реализации](symbols-0830.md#sym-829629)

<a id="sym-829653"></a>

## UAvaComponentVisualizersEdMode::SetCurrentWidgetAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 43 · prototype

```
void UAvaComponentVisualizersEdMode::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

[Разбор связанной реализации](symbols-0830.md#sym-829630)

<a id="sym-829654"></a>

## UAvaComponentVisualizersEdMode::GetCurrentWidgetAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 44 · prototype

```
EAxisList::Type UAvaComponentVisualizersEdMode::GetCurrentWidgetAxis() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829631)

<a id="sym-829655"></a>

## UAvaComponentVisualizersEdMode::UsesPropertyWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 45 · prototype

```
bool UAvaComponentVisualizersEdMode::UsesPropertyWidgets() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829632)

<a id="sym-829656"></a>

## UAvaComponentVisualizersEdMode::GetCustomDrawingCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 46 · prototype

```
bool UAvaComponentVisualizersEdMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0830.md#sym-829633)

<a id="sym-829657"></a>

## UAvaComponentVisualizersEdMode::GetCustomInputCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersEdMode.h, строка 47 · prototype

```
bool UAvaComponentVisualizersEdMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0830.md#sym-829634)

<a id="sym-829658"></a>

## UAvaComponentVisualizersSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 7 · function

```
UAvaComponentVisualizersSettings * UAvaComponentVisualizersSettings::Get()
```

AST · строки 7–10

```
9 Возвращает GetMutableDefault<UAvaComponentVisualizersSettings>()
```

<a id="sym-829659"></a>

## UAvaComponentVisualizersSettings::UAvaComponentVisualizersSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 12 · function

```
UAvaComponentVisualizersSettings::UAvaComponentVisualizersSettings()
```

AST · строки 12–18

```
14 Записывает в CategoryName значение TEXT("Motion Design")
15 Записывает в SectionName значение TEXT("Visualizers")
17 Записывает в SpriteSize значение 10.f
```

<a id="sym-829660"></a>

## UAvaComponentVisualizersSettings::GetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 20 · function

```
float UAvaComponentVisualizersSettings::GetSpriteSize() const
```

AST · строки 20–23

```
22 Возвращает SpriteSize
```

<a id="sym-829661"></a>

## UAvaComponentVisualizersSettings::SetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 25 · function

```
void UAvaComponentVisualizersSettings::SetSpriteSize(float InSpriteSize)
```

Выполняет присваивание SpriteSize из InSpriteSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в SpriteSize значение InSpriteSize
```

<a id="sym-829662"></a>

## UAvaComponentVisualizersSettings::GetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 30 · function

```
UTexture2D * UAvaComponentVisualizersSettings::GetVisualizerSprite(FName InName) const
```

AST · строки 30–38

```
32 Если (const TSoftObjectPtr<UTexture2D>* SpritePtr = VisualizerSprites.Find(InName))
34   Возвращает SpritePtr->LoadSynchronous()
37 Возвращает nullptr
```

<a id="sym-829663"></a>

## UAvaComponentVisualizersSettings::SetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 40 · function

```
void UAvaComponentVisualizersSettings::SetVisualizerSprite(FName InName,UTexture2D * InTexture)
```

AST · строки 40–48

```
42 Если (InName.IsNone() || !IsValid(InTexture))
44   Завершает вызов без значения
47 Записывает в VisualizerSprites.FindOrAdd(InName) значение TSoftObjectPtr<UTexture2D>(InTexture)
```

<a id="sym-829664"></a>

## UAvaComponentVisualizersSettings::SetDefaultVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 50 · function

```
void UAvaComponentVisualizersSettings::SetDefaultVisualizerSprite(FName InName,UTexture2D * InTexture)
```

AST · строки 50–58

```
52 Если (VisualizerSprites.Contains(InName))
54   Завершает вызов без значения
57 Вызывает SetVisualizerSprite(InName, InTexture)
```

<a id="sym-829665"></a>

## UAvaComponentVisualizersSettings::SaveSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.cpp, строка 60 · function

```
void UAvaComponentVisualizersSettings::SaveSettings()
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает SaveConfig()
```

<a id="sym-829666"></a>

## UAvaComponentVisualizersSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 15 · prototype

```
UAvaComponentVisualizersSettings * UAvaComponentVisualizersSettings::Get()
```

[Разбор связанной реализации](symbols-0830.md#sym-829658)

<a id="sym-829667"></a>

## UAvaComponentVisualizersSettings::UAvaComponentVisualizersSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 17 · prototype

```
UAvaComponentVisualizersSettings::UAvaComponentVisualizersSettings()
```

[Разбор связанной реализации](symbols-0830.md#sym-829659)

<a id="sym-829668"></a>

## UAvaComponentVisualizersSettings::GetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 30 · prototype

```
float UAvaComponentVisualizersSettings::GetSpriteSize() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829660)

Комментарий исходника

```
~ Begin IAvaComponentVisualizersSettings
```

<a id="sym-829669"></a>

## UAvaComponentVisualizersSettings::SetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 31 · prototype

```
void UAvaComponentVisualizersSettings::SetSpriteSize(float InSpriteSize)
```

[Разбор связанной реализации](symbols-0830.md#sym-829661)

<a id="sym-829670"></a>

## UAvaComponentVisualizersSettings::GetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 32 · prototype

```
UTexture2D * UAvaComponentVisualizersSettings::GetVisualizerSprite(FName InName) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829662)

<a id="sym-829671"></a>

## UAvaComponentVisualizersSettings::SetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 33 · prototype

```
void UAvaComponentVisualizersSettings::SetVisualizerSprite(FName InName,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0830.md#sym-829663)

<a id="sym-829672"></a>

## UAvaComponentVisualizersSettings::SetDefaultVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 34 · prototype

```
void UAvaComponentVisualizersSettings::SetDefaultVisualizerSprite(FName InName,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0830.md#sym-829664)

<a id="sym-829673"></a>

## UAvaComponentVisualizersSettings::SaveSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersSettings.h, строка 35 · prototype

```
void UAvaComponentVisualizersSettings::SaveSettings()
```

[Разбор связанной реализации](symbols-0830.md#sym-829665)

<a id="sym-829674"></a>

## UE::AvaComponentVisualizers::Private::CreateDraggableDetailsWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 27 · function

```
TSharedRef<SWidget> UE::AvaComponentVisualizers::Private::CreateDraggableDetailsWidget(const FSlateBrush * InActorBrush,const FText & InActorName,const TSharedRef<SWidget> & InDetailsView)
```

AST · строки 27–86

```
29 Объявляет — static const FSlateColor BackgroundColor = FSlateColor(EStyleColor::Background).GetSpecifiedColor() * FLinearColor(1.f, 1.f, 1.f, 0.5f);
30 Объявляет — static const FSlateColor BorderColor = FSlateColor(EStyleColor::Background);
31 Объявляет — static const FSlateRoundedBoxBrush Background(BackgroundColor, 8.f, BorderColor, 1.f);
32 Объявляет — static const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 12);
34 Возвращает SNew(SAvaDraggableBoxOverlay) .Content() [ SNew(SBorder) .BorderImage(&Background) .Padding(2.f, 4.f, 2.f, 2.f) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SBox) .WidthOverride(250.f) .MaxDesiredHeight(150.f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f, 0.f, 4.f) .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SImage) .Image(InActorBrush) .DesiredSizeOverride(FVector2D(16.f)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.f, 0.f, 0.f, 0.f) .VAlign(EVerticalAlignment::VAlign_Bottom) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(TitleFont) .Text(InActorName) ] ] + SVerticalBox::Slot() .AutoHeight() [ InDetailsView ] ] ] ] ]
```

<a id="sym-829675"></a>

## UE::AvaComponentVisualizers::Private::CreateFullDetailsWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 88 · function

```
TSharedPtr<SWidget> UE::AvaComponentVisualizers::Private::CreateFullDetailsWidget(const TArray<UObject * > & InSelectedObjects)
```

AST · строки 88–175

```
90 Объявляет — FCustomDetailsViewArgs CustomDetailsViewArgs;
91 Записывает в CustomDetailsViewArgs.bShowCategories значение false
92 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Shape")
93 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Cloner")
94 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Effector")
95 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Text")
96 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Style")
97 Вызывает CustomDetailsViewArgs.CategoryAllowList.Allow("Layout")
98 Записывает в CustomDetailsViewArgs.TableBackgroundOpacity значение 0.0f
99 Записывает в CustomDetailsViewArgs.RowBackgroundOpacity значение 0.0f
101 Объявляет — TMap<UClass*, TArray<UObject*>> ClassMap;
102 Объявляет — TSet<UClass*> ActorClasses;
104 Объявляет — TSharedRef<SVerticalBox> DetailsViews = SNew(SVerticalBox);
106 Перебор — for (UObject* Object : InSelectedObjects)
108   Если (UActorComponent* Component = Cast<UActorComponent>(Object))
110     Если (AActor* Parent = Component->GetOwner())
112       Если (InSelectedObjects.Contains(Parent))
114         Переходит к следующей итерации — continue;
119   Объявляет — UClass* CurrentClass = Object->GetClass();
121   Если (CurrentClass->IsChildOf<AActor>())
123     Вызывает ActorClasses.Add(CurrentClass)
126   Если (ClassMap.Contains(CurrentClass))
128     Переходит к следующей итерации — continue;
131   Объявляет — TArray<UObject*> ObjectsOfClass;
132   Вызывает ObjectsOfClass.Reserve(InSelectedObjects.Num())
134   Перебор — for (UObject* ObjectIter : InSelectedObjects)
136     Если (ObjectIter->GetClass() == CurrentClass)
138       Вызывает ObjectsOfClass.Add(ObjectIter)
142   Вызывает ClassMap.Add(CurrentClass, ObjectsOfClass)
144   Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(CustomDetailsViewArgs);
145   Вызывает DetailsView->SetObjects(ObjectsOfClass)
147   Операция — DetailsViews->AddSlot() .AutoHeight() [ DetailsView ]
154 Объявляет — const FSlateBrush* ActorBrush = FClassIconFinder::FindIconForActor(Cast<AActor>(AActor::StaticClass()->GetDefaultObject()));
155 Объявляет — FText ActorName = LOCTEXT("ActorName", "Multiple Actors");
157 Если (ActorClasses.Num() == 1)
159   Объявляет — UClass* ActorClass = ActorClasses.Array()[0];
160   Объявляет — const TArray<UObject*>& ActorList = ClassMap[ActorClass];
161   Объявляет — AActor* Actor = Cast<AActor>(ActorList[0]);
163   Если (const FSlateBrush* SpecificBrush = FClassIconFinder::FindIconForActor(Actor))
165     Записывает в ActorBrush значение SpecificBrush
168   Если (ActorList.Num() == 1)
170     Записывает в ActorName значение FText::FromString(Actor->GetActorNameOrLabel())
174 Возвращает CreateDraggableDetailsWidget(ActorBrush, ActorName, DetailsViews)
```

<a id="sym-829676"></a>

## UE::AvaComponentVisualizers::Private::CreateComponentVisualizerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 177 · function

```
TSharedPtr<SWidget> UE::AvaComponentVisualizers::Private::CreateComponentVisualizerWidget(const TArray<UObject * > & InSelectedOjects)
```

AST · строки 177–305

```
182 Если (!GUnrealEd)
184   Возвращает nullptr
187 Объявляет — IAvalancheComponentVisualizersModule* VisualizerModule = IAvalancheComponentVisualizersModule::GetIfLoaded();
189 Если (!VisualizerModule)
191   Возвращает nullptr
194 Объявляет — TMap<UClass*, TArray<UObject*>> ClassMap;
195 Объявляет — TSet<UClass*> ActorClasses;
197 Перебор — for (UObject* Object : InSelectedOjects)
199   Если (IsValid(Object))
201     Объявляет — UClass* ObjectClass = Object->GetClass();
202     Вызывает ClassMap.FindOrAdd(ObjectClass).Add(Object)
204     Если (ObjectClass->IsChildOf<AActor>())
206       Вызывает ActorClasses.Add(ObjectClass)
211 Если (ClassMap.IsEmpty())
213   Возвращает nullptr
216 Объявляет — TMap<UClass*, TSet<UObject*>> ClassObjectMap;
217 Объявляет — TMap<UClass*, TSet<FProperty*>> ClassPropertyMap;
219 Перебор — for (const TPair<UClass*, TArray<UObject*>>& ObjectPair : ClassMap)
221   Если (TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(ObjectPair.Key))
223     Если (VisualizerModule->IsAvalancheVisualizer(Visualizer.ToSharedRef()))
225       Объявляет — TSharedRef<FAvaVisualizerBase> AvaVis = StaticCastSharedRef<FAvaVisualizerBase>(Visualizer.ToSharedRef());
227       Перебор — for (UObject* Object : ObjectPair.Value)
229         Объявляет — const TMap<UObject*, TArray<FProperty*>> PropertyMap = AvaVis->GatherEditableProperties(Object);
231         Перебор — for (const TPair<UObject*, TArray<FProperty*>>& PropertyPair : PropertyMap)
233           Если (IsValid(PropertyPair.Key))
235             Объявляет — UClass* Class = PropertyPair.Key->GetClass();
237             Вызывает ClassObjectMap.FindOrAdd(Class).Add(PropertyPair.Key)
238             Вызывает ClassPropertyMap.FindOrAdd(Class).Append(PropertyPair.Value)
246 Если (ClassObjectMap.IsEmpty())
248   Возвращает nullptr
251 Объявляет — TSharedRef<SVerticalBox> DetailsViews = SNew(SVerticalBox);
253 Перебор — for (const TPair<UClass*, TSet<UObject*>>& ObjectPair : ClassObjectMap)
255   Объявляет — const TSet<FProperty*>& Properties = ClassPropertyMap[ObjectPair.Key];
257   Если (Properties.IsEmpty())
259     Переходит к следующей итерации — continue;
262   Объявляет — FCustomDetailsViewArgs CustomDetailsViewArgs;
263   Записывает в CustomDetailsViewArgs.bShowCategories значение false
264   Записывает в CustomDetailsViewArgs.TableBackgroundOpacity значение 0.0f
265   Записывает в CustomDetailsViewArgs.RowBackgroundOpacity значение 0.0f
266   Записывает в CustomDetailsViewArgs.bAllowResetToDefault значение false
267   Записывает в CustomDetailsViewArgs.bAllowGlobalExtensions значение false
269   Перебор — for (FProperty* Property : Properties)
271     Вызывает CustomDetailsViewArgs.ItemAllowList.Allow(FCustomDetailsViewItemId::MakePropertyId(Property))
274   Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(CustomDetailsViewArgs);
275   Вызывает DetailsView->SetObjects(ObjectPair.Value.Array())
277   Операция — DetailsViews->AddSlot() .AutoHeight() [ DetailsView ]
284 Объявляет — const FSlateBrush* ActorBrush = FClassIconFinder::FindIconForActor(Cast<AActor>(AActor::StaticClass()->GetDefaultObject()));
285 Объявляет — FText ActorName = LOCTEXT("ActorName", "Multiple Actors");
287 Если (ActorClasses.Num() == 1)
289   Объявляет — UClass* ActorClass = ActorClasses.Array()[0];
290   Объявляет — const TArray<UObject*>& ActorList = ClassMap[ActorClass];
291   Объявляет — AActor* Actor = Cast<AActor>(ActorList[0]);
293   Если (const FSlateBrush* SpecificBrush = FClassIconFinder::FindIconForActor(Actor))
295     Записывает в ActorBrush значение SpecificBrush
298   Если (ActorList.Num() == 1)
300     Записывает в ActorName значение FText::FromString(Actor->GetActorNameOrLabel())
304 Возвращает CreateDraggableDetailsWidget(ActorBrush, ActorName, DetailsViews)
```

<a id="sym-829677"></a>

## FAvaComponentVisualizersViewportOverlay::AddWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 308 · function

```
void FAvaComponentVisualizersViewportOverlay::AddWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients,const TArray<UObject * > & InSelectedObjects)
```

AST · строки 308–357

```
311 Если (OverlayWidget.IsValid())
313   Вызывает RemoveWidget(InAvaViewportClients)
316 Объявляет — const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>();
318 Если (!ViewportSettings)
320   Завершает вызов без значения
323 Объявляет — using namespace UE::AvaComponentVisualizers::Private;
325 Выбор ветви — switch (ViewportSettings->ShapeEditorOverlayType)
327   Ветка default
328     Завершает вызов без значения
330   Ветка EAvaShapeEditorOverlayType::ComponentVisualizerOnly
331     Записывает в OverlayWidget значение CreateComponentVisualizerWidget(InSelectedObjects)
332     Выходит из ближайшего цикла или switch — break;
334   Ветка EAvaShapeEditorOverlayType::FullDetails
335     Записывает в OverlayWidget значение CreateFullDetailsWidget(InSelectedObjects)
336     Выходит из ближайшего цикла или switch — break;
339 Если (!OverlayWidget.IsValid())
341   Завершает вызов без значения
344 Перебор — for (TSharedPtr<IAvaViewportClient> AvaViewportClient : InAvaViewportClients)
346   Если (const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient())
348     Если (EditorViewportClient->IsLevelEditorClient())
350       Если (TSharedPtr<SEditorViewport> ViewportWidget = EditorViewportClient->GetEditorViewportWidget())
352         Вызывает StaticCastSharedPtr<SLevelViewport>(ViewportWidget)->AddOverlayWidget(OverlayWidget.ToSharedRef())
```

<a id="sym-829678"></a>

## FAvaComponentVisualizersViewportOverlay::RemoveWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 359 · function

```
void FAvaComponentVisualizersViewportOverlay::RemoveWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients)
```

AST · строки 359–381

```
361 Если (!OverlayWidget.IsValid())
363   Завершает вызов без значения
366 Перебор — for (TSharedPtr<IAvaViewportClient> AvaViewportClient : InAvaViewportClients)
368   Если (const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient())
370     Если (EditorViewportClient->IsLevelEditorClient())
372       Если (TSharedPtr<SEditorViewport> ViewportWidget = EditorViewportClient->GetEditorViewportWidget())
374         Вызывает StaticCastSharedPtr<SLevelViewport>(ViewportWidget)->RemoveOverlayWidget(OverlayWidget.ToSharedRef())
380 Вызывает OverlayWidget.Reset()
```

<a id="sym-829679"></a>

## FAvaComponentVisualizersViewportOverlay::IsWidgetActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.cpp, строка 383 · function

```
bool FAvaComponentVisualizersViewportOverlay::IsWidgetActive() const
```

Возвращает результат OverlayWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает OverlayWidget.IsValid()
```

<a id="sym-829680"></a>

## FAvaComponentVisualizersViewportOverlay::~FAvaComponentVisualizersViewportOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.h, строка 13 · prototype

```
FAvaComponentVisualizersViewportOverlay::~FAvaComponentVisualizersViewportOverlay()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829681"></a>

## FAvaComponentVisualizersViewportOverlay::AddWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.h, строка 16 · prototype

```
void FAvaComponentVisualizersViewportOverlay::AddWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients,const TArray<UObject * > & InSelectedObjects)
```

[Разбор связанной реализации](symbols-0830.md#sym-829677)

Комментарий исходника

```
~ Begin IAvaComponentVisualizersViewportOverlay
```

<a id="sym-829682"></a>

## FAvaComponentVisualizersViewportOverlay::RemoveWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.h, строка 17 · prototype

```
void FAvaComponentVisualizersViewportOverlay::RemoveWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients)
```

[Разбор связанной реализации](symbols-0830.md#sym-829678)

<a id="sym-829683"></a>

## FAvaComponentVisualizersViewportOverlay::IsWidgetActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaComponentVisualizersViewportOverlay.h, строка 18 · prototype

```
bool FAvaComponentVisualizersViewportOverlay::IsWidgetActive() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829679)

<a id="sym-829684"></a>

## IMPLEMENT_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 21 · prototype

```
IMPLEMENT_HIT_PROXY(HAvaHitProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-829685"></a>

## IMPLEMENT_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 22 · prototype

```
IMPLEMENT_HIT_PROXY(HAvaDirectHitProxy,HAvaHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-829686"></a>

## FAvaVisualizerBase::GetEditedSceneComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 30 · function

```
const USceneComponent * FAvaVisualizerBase::GetEditedSceneComponent(const UActorComponent * InComponent) const
```

AST · строки 30–33

```
32 Возвращает Cast<USceneComponent>(InComponent)
```

<a id="sym-829687"></a>

## FAvaVisualizerBase::GetCustomInputCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 35 · function

```
bool FAvaVisualizerBase::GetCustomInputCoordinateSystem(const FEditorViewportClient * InViewportClient,FMatrix & OutMatrix) const
```

AST · строки 35–44

```
37 Если (!GetEditedComponent() || !GetEditedComponent()->GetOwner())
39   Возвращает Super::GetCustomInputCoordinateSystem(InViewportClient, OutMatrix)
42 Записывает в OutMatrix значение FRotationMatrix::Make(GetEditedComponent()->GetOwner()->GetActorRotation())
43 Возвращает true
```

<a id="sym-829688"></a>

## FAvaVisualizerBase::HandleInputDelta

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 46 · function

```
bool FAvaVisualizerBase::HandleInputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDeltaTranslate,FRotator & InDeltaRotate,FVector & InDeltaScale)
```

AST · строки 46–98

```
49 Если (!GetEditedComponent() || !GetEditedComponent()->GetOwner())
51   Вызывает EndEditing()
52   Возвращает false
55 Объявляет — const USceneComponent* RootComponent = GetEditedComponent()->GetOwner()->GetRootComponent();
57 Если (!RootComponent)
59   Вызывает EndEditing()
60   Возвращает false
63 Если (!bTracking)
65   Вызывает TrackingStartedInternal(InViewportClient)
68 Объявляет — FVector RootComponentScale = RootComponent->GetComponentScale();
70 Если (RootComponentScale != FVector::OneVector)
72   Объявляет — const FRotator MeshComponentRotation = RootComponent->GetComponentRotation();
73   Записывает в RootComponentScale значение MeshComponentRotation.RotateVector(RootComponentScale)
76 Объявляет — FVector WidgetLocation;
77 Вызывает GetWidgetLocation(InViewportClient, WidgetLocation)
79 Если (!bHasInitialWidgetLocation)
81   Записывает в InitialWidgetLocation значение WidgetLocation
82   Записывает в bHasInitialWidgetLocation значение true
85 Обновляет WidgetLocation операцией -= с InitialWidgetLocation
86 Обновляет WidgetLocation операцией += с InDeltaTranslate
88 Записывает в AccumulatedTranslation значение GetLocalVector(InViewportClient, WidgetLocation / RootComponentScale)
89 Обновляет AccumulatedRotation операцией += с InDeltaRotate
90 Обновляет AccumulatedScale операцией += с InDeltaScale
92 Если (HandleInputDeltaInternal(InViewportClient, InViewport, AccumulatedTranslation, AccumulatedRotation, AccumulatedScale))
94   Возвращает true
97 Возвращает Super::HandleInputDelta(InViewportClient, InViewport, InDeltaTranslate, InDeltaRotate, InDeltaScale)
```

<a id="sym-829689"></a>

## FAvaVisualizerBase::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 100 · function

```
bool FAvaVisualizerBase::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

AST · строки 100–111

```
102 Если (InClick.IsAltDown() && !InClick.IsControlDown() && !InClick.IsShiftDown())
104   Если (ResetValue(InViewportClient, InHitProxy))
106     Возвращает true
110 Возвращает Super::HandleModifiedClick(InViewportClient, InHitProxy, InClick)
```

<a id="sym-829690"></a>

## FAvaVisualizerBase::StartTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 113 · function

```
void FAvaVisualizerBase::StartTransaction()
```

AST · строки 113–130

```
115 Объявляет — UActorComponent* EditedComponent = GetEditedComponent();
117 Если (!EditedComponent)
119   Завершает вызов без значения
122 Вызывает EditedComponent->SetFlags(RF_Transactional)
124 Объявляет — const FString OwnerLabel = EditedComponent->GetOwner() ? EditedComponent->GetOwner()->GetActorNameOrLabel() : TEXT("");
125 Записывает в TransactionIdx значение GEditor->BeginTransaction(FText::Format(LOCTEXT("VisualizerChange", "Edit {0} Visualizer Change"), FText::FromString(OwnerLabel)))
127 Вызывает EditedComponent->Modify()
129 Записывает в bHasBeenModified значение false
```

<a id="sym-829691"></a>

## FAvaVisualizerBase::EndTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 132 · function

```
void FAvaVisualizerBase::EndTransaction()
```

AST · строки 132–148

```
134 Если (TransactionIdx != INDEX_NONE)
136   Если (bHasBeenModified)
138     Вызывает GEditor->EndTransaction()
140   Иначе
142     Вызывает GEditor->CancelTransaction(TransactionIdx)
144   Записывает в TransactionIdx значение INDEX_NONE
147 Записывает в bHasBeenModified значение false
```

<a id="sym-829692"></a>

## FAvaVisualizerBase::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 150 · function

```
void FAvaVisualizerBase::StoreInitialValues()
```

AST · строки 150–156

```
152 Записывает в AccumulatedTranslation значение FVector::ZeroVector
153 Записывает в AccumulatedRotation значение FRotator::ZeroRotator
154 Записывает в AccumulatedScale значение FVector::ZeroVector
155 Записывает в bHasInitialWidgetLocation значение false
```

<a id="sym-829693"></a>

## FAvaVisualizerBase::StartEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 158 · function

```
void FAvaVisualizerBase::StartEditing(FEditorViewportClient * InViewportClient,UActorComponent * InEditedComponent)
```

AST · строки 158–170

```
160 Записывает в LastUsedViewportClient значение InViewportClient
163 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Editor.ComponentVisualizer.AutoSelectComponent")))
165   Записывает в bCVarAutoSelectComponent значение CVar->GetBool()
166   Вызывает CVar->Set(false)
169 Вызывает UAvaComponentVisualizersEdMode::OnVisualizerActivated(SharedThis(this))
```

<a id="sym-829694"></a>

## FAvaVisualizerBase::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 172 · function

```
void FAvaVisualizerBase::EndEditing()
```

AST · строки 172–186

```
174 Вызывает Super::EndEditing()
176 Вызывает EndTransaction()
177 Вызывает UAvaComponentVisualizersEdMode::OnVisualizerDeactivated(SharedThis(this))
179 Записывает в LastUsedViewportClient значение nullptr
182 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Editor.ComponentVisualizer.AutoSelectComponent")))
184   Вызывает CVar->Set(bCVarAutoSelectComponent)
```

<a id="sym-829695"></a>

## FAvaVisualizerBase::TrackingStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 188 · function

```
void FAvaVisualizerBase::TrackingStarted(FEditorViewportClient * InViewportClient)
```

Передаёт управление TrackingStartedInternal с аргументами InViewportClient. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает TrackingStartedInternal(InViewportClient)
```

<a id="sym-829696"></a>

## FAvaVisualizerBase::TrackingStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 193 · function

```
void FAvaVisualizerBase::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

Передаёт управление TrackingStoppedInternal с аргументами InViewportClient. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает TrackingStoppedInternal(InViewportClient)
```

<a id="sym-829697"></a>

## FAvaVisualizerBase::DrawVisualization

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 198 · function

```
void FAvaVisualizerBase::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

AST · строки 198–230

```
201 Вызывает Super::DrawVisualization(InComponent, InView, InPDI)
203 Если (!InComponent)
205   Завершает вызов без значения
208 Объявляет — const USceneComponent* SceneComponent = GetEditedSceneComponent(InComponent);
210 Если (!SceneComponent)
212   Завершает вызов без значения
215 Если (!CalcIconLocation(SceneComponent, InView))
217   Завершает вызов без значения
220 Объявляет — int32 IconIndex = 0;
222 Если (IsEditing())
224   Вызывает DrawVisualizationEditing(InComponent, InView, InPDI, IconIndex)
226 Иначе
228   Вызывает DrawVisualizationNotEditing(InComponent, InView, InPDI, IconIndex)
```

<a id="sym-829698"></a>

## FAvaVisualizerBase::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 232 · function

```
FBox FAvaVisualizerBase::GetComponentBounds(const UActorComponent * InComponent) const
```

AST · строки 232–242

```
234 Объявляет — const USceneComponent* SceneComp = Cast<USceneComponent>(InComponent);
236 Если (!SceneComp || !SceneComp->GetOwner())
238   Возвращает FBox(ForceInit)
241 Возвращает FAvaActorUtils::GetActorLocalBoundingBox(SceneComp->GetOwner())
```

<a id="sym-829699"></a>

## FAvaVisualizerBase::GetComponentTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 244 · function

```
FTransform FAvaVisualizerBase::GetComponentTransform(const UActorComponent * InComponent) const
```

AST · строки 244–254

```
246 Объявляет — const USceneComponent* SceneComp = Cast<USceneComponent>(InComponent);
248 Если (!SceneComp || !SceneComp->GetOwner())
250   Возвращает FTransform::Identity
253 Возвращает SceneComp->GetComponentTransform()
```

<a id="sym-829700"></a>

## FAvaVisualizerBase::CalcIconLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 256 · function

```
bool FAvaVisualizerBase::CalcIconLocation(const USceneComponent * InComponent,const FSceneView * InView)
```

AST · строки 256–331

```
258 Если (!InComponent)
260   Возвращает false
263 Если (InView->UnconstrainedViewRect.Height() == 0 || InView->UnconstrainedViewRect.Width() == 0)
265   Возвращает false
268 Объявляет — FBox Bounds = GetComponentBounds(InComponent);
269 Объявляет — const FTransform ShapeTransform = GetComponentTransform(InComponent);
270 Объявляет — const FVector2f ScreenSize = FVector2f(InView->UnconstrainedViewRect.Width(), InView->UnconstrainedViewRect.Height());
271 Объявляет — const FVector2f ScreenMiddle = ScreenSize * 0.5f;
273 Объявляет — auto LocalToWorld = [&](const FVector& Point)->FVector { return ShapeTransform.TransformPositionNoScale(Point); };
278 Объявляет — auto WorldToScreen = [&](const FVector& Point)->FVector2f { const FPlane ScreenPlane = InView->Project(Point); FVector2f ScreenPosition; ScreenPosition.X = ScreenMiddle.X + ScreenMiddle.X * ScreenPlane.X; ScreenPosition.Y = ScreenMiddle.Y - ScreenMiddle.Y * ScreenPlane.Y; ScreenPosition.X += InView->UnconstrainedViewRect.Min.X; ScreenPosition.Y += InView->UnconstrainedViewRect.Min.Y; return ScreenPosition; };
290 Объявляет — const FVector World = LocalToWorld({Bounds.Min.X, Bounds.Min.Y, Bounds.Max.Z});
291 Объявляет — FVector2f ScreenPosition = WorldToScreen(World);
293 Объявляет — auto CheckPoint = [&](const FVector& Point)->void { const FVector2f Camera = WorldToScreen(LocalToWorld(Point)); if (Camera.X < ScreenPosition.X) { ScreenPosition.X = Camera.X; } if (Camera.Y < ScreenPosition.Y) { ScreenPosition.Y = Camera.Y; } };
309 Вызывает CheckPoint({Bounds.Min.X, Bounds.Max.Y, Bounds.Max.Z})
312 Вызывает CheckPoint({Bounds.Min.X, Bounds.Min.Y, Bounds.Min.Z})
315 Вызывает CheckPoint({Bounds.Min.X, Bounds.Max.Y, Bounds.Min.Z})
317 Если (Bounds.Min.X != Bounds.Max.X)
319   Вызывает CheckPoint({Bounds.Max.X, Bounds.Min.Y, Bounds.Max.Z})
320   Вызывает CheckPoint({Bounds.Max.X, Bounds.Max.Y, Bounds.Max.Z})
321   Вызывает CheckPoint({Bounds.Max.X, Bounds.Min.Y, Bounds.Min.Z})
322   Вызывает CheckPoint({Bounds.Max.X, Bounds.Max.Y, Bounds.Min.Z})
325 Объявляет — FVector WorldPosition;
326 Объявляет — FVector WorldDirection;
327 Вызывает InView->DeprojectFVector2D(static_cast<FVector2D>(ScreenPosition), WorldPosition, WorldDirection)
328 Записывает в IconStartPosition значение WorldPosition + WorldDirection * (InView->ViewLocation - ShapeTransform.GetLocation()).Size()
330 Возвращает true
```

<a id="sym-829701"></a>

## FAvaVisualizerBase::CalcIconLocation::__anonb408542b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 274 · function

```
FVector FAvaVisualizerBase::CalcIconLocation::__anonb408542b0102(const FVector& Point)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [&]
275 Возвращает ShapeTransform.TransformPositionNoScale(Point)
```

<a id="sym-829702"></a>

## FAvaVisualizerBase::CalcIconLocation::__anonb408542b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 279 · function

```
FVector2f FAvaVisualizerBase::CalcIconLocation::__anonb408542b0202(const FVector& Point)
```

Лямбда AST · строки 279–287

```
278 Захват лямбды — [&]
280 Объявляет — const FPlane ScreenPlane = InView->Project(Point);
281 Объявляет — FVector2f ScreenPosition;
282 Записывает в ScreenPosition.X значение ScreenMiddle.X + ScreenMiddle.X * ScreenPlane.X
283 Записывает в ScreenPosition.Y значение ScreenMiddle.Y - ScreenMiddle.Y * ScreenPlane.Y
284 Обновляет ScreenPosition.X операцией += с InView->UnconstrainedViewRect.Min.X
285 Обновляет ScreenPosition.Y операцией += с InView->UnconstrainedViewRect.Min.Y
286 Возвращает ScreenPosition
```

<a id="sym-829703"></a>

## FAvaVisualizerBase::CalcIconLocation::__anonb408542b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 294 · function

```
void FAvaVisualizerBase::CalcIconLocation::__anonb408542b0302(const FVector& Point)
```

Лямбда AST · строки 294–306

```
293 Захват лямбды — [&]
295 Объявляет — const FVector2f Camera = WorldToScreen(LocalToWorld(Point));
297 Если (Camera.X < ScreenPosition.X)
299   Записывает в ScreenPosition.X значение Camera.X
302 Если (Camera.Y < ScreenPosition.Y)
304   Записывает в ScreenPosition.Y значение Camera.Y
```

<a id="sym-829704"></a>

## FAvaVisualizerBase::GetIconSizeScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 333 · function

```
float FAvaVisualizerBase::GetIconSizeScale(const FSceneView * InView,const FVector & InWorldPosition)
```

AST · строки 333–358

```
336 Объявляет — static constexpr float SizeMultiplier = 4.f / 9.f;
337 Объявляет — static constexpr float Inflection = 500.f;
338 Объявляет — static constexpr float InverseInflection = 1.f / Inflection;
339 Объявляет — float Distance = Inflection;
341 Если (InView)
343   Записывает в Distance значение (InView->ViewLocation - InWorldPosition).Size()
346 Объявляет — static constexpr float DefaultSize = 12.f;
347 Объявляет — float Size = DefaultSize;
349 Если (const UAvaComponentVisualizersSettings* Settings = UAvaComponentVisualizersSettings::Get())
351   Если (Settings->SpriteSize > 0)
353     Записывает в Size значение Settings->SpriteSize
357 Возвращает Size * FMath::Min(Distance, Inflection) * InverseInflection * SizeMultiplier
```

<a id="sym-829705"></a>

## FAvaVisualizerBase::GetIconMetrics

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 360 · function

```
void FAvaVisualizerBase::GetIconMetrics(const FSceneView * InView,int32 InIconIndex,FVector & InOutPosition,float & InOutSize) const
```

AST · строки 360–375

```
362 Объявляет — static constexpr float Padding = 1.f;
364 Записывает в InOutPosition значение IconStartPosition
365 Записывает в InOutSize значение GetIconSizeScale(InView, InOutPosition)
367 Объявляет — FVector ScreenOffset = FVector::ZeroVector;
368 Обновляет ScreenOffset.Z операцией += с InOutSize * 4.f
369 Обновляет ScreenOffset.Z операцией += с Padding
370 Обновляет ScreenOffset.Y операцией += с InOutSize
371 Обновляет ScreenOffset.Y операцией += с static_cast<float>(InIconIndex) * InOutSize * 2.f
372 Обновляет ScreenOffset.Y операцией += с static_cast<float>(InIconIndex) * Padding
373 Записывает в ScreenOffset значение InView->ViewRotation.RotateVector(ScreenOffset)
374 Обновляет InOutPosition операцией += с ScreenOffset
```

<a id="sym-829706"></a>

## FAvaVisualizerBase::GetIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 377 · function

```
const FLinearColor & FAvaVisualizerBase::GetIconColor(bool bInActive,bool bInAltMode)
```

Границы Ctags · строки 377–390

```
379 Если (!bInActive)
381   Возвращает Inactive
384 Если (!bInAltMode)
386   Возвращает Active
389 Возвращает ActiveAltMode
```

<a id="sym-829707"></a>

## FAvaVisualizerBase::GetViewportWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 392 · function

```
UE::Widget::EWidgetMode FAvaVisualizerBase::GetViewportWidgetMode(FEditorViewportClient * InViewportClient) const
```

Возвращает результат InViewportClient->GetWidgetMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает InViewportClient->GetWidgetMode()
```

<a id="sym-829708"></a>

## FAvaVisualizerBase::GetViewportWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 397 · function

```
EAxisList::Type FAvaVisualizerBase::GetViewportWidgetAxisList(FEditorViewportClient * InViewportClient) const
```

AST · строки 397–404

```
399 Объявляет — EAxisList::Type AxisList = InViewportClient->GetCurrentWidgetAxis();
401 Вызывает GetWidgetAxisListDragOverride(InViewportClient, GetViewportWidgetMode(InViewportClient), AxisList)
403 Возвращает AxisList
```

<a id="sym-829709"></a>

## FAvaVisualizerBase::GetLocalVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 406 · function

```
FVector FAvaVisualizerBase::GetLocalVector(FEditorViewportClient * InViewport,const FVector & InVector) const
```

AST · строки 406–452

```
408 Объявляет — FVector OutVector = FVector::ZeroVector;
409 Объявляет — FMatrix RotMatrix;
411 Если (GetCustomInputCoordinateSystem(InViewport, RotMatrix))
413   Записывает в OutVector значение RotMatrix.Inverse().TransformVector(InVector)
415 Иначе
415   Если (GetEditedComponent() && GetEditedComponent()->GetOwner())
417     Записывает в OutVector значение GetEditedComponent()->GetOwner()->GetActorForwardVector().Rotation().RotateVector(InVector)
420 Объявляет — UE::Widget::EWidgetMode WidgetMode = UE::Widget::WM_None;
422 Вызывает GetWidgetMode(InViewport, WidgetMode)
424 Если (WidgetMode == UE::Widget::WM_None)
426   Возвращает OutVector
429 Объявляет — EAxisList::Type AxisList = InViewport->GetCurrentWidgetAxis();
431 Если (!GetWidgetAxisListDragOverride(InViewport, WidgetMode, AxisList))
433   Вызывает GetWidgetAxisList(InViewport, WidgetMode, AxisList)
436 Если (!(AxisList & EAxisList::X))
438   Записывает в OutVector.X значение 0.f
441 Если (!(AxisList & EAxisList::Y))
443   Записывает в OutVector.Y значение 0.f
446 Если (!(AxisList & EAxisList::Z))
448   Записывает в OutVector.Z значение 0.f
451 Возвращает OutVector
```

<a id="sym-829710"></a>

## FAvaVisualizerBase::IsMouseOverComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 454 · function

```
bool FAvaVisualizerBase::IsMouseOverComponent(const UActorComponent * Component,const FSceneView * InView) const
```

AST · строки 454–504

```
456 Если (!Component)
458   Возвращает false
461 Если (!InView || InView->CursorPos.X == -1 || InView->CursorPos.Y == -1)
463   Возвращает false
466 Объявляет — const FBox ActorSizeBox = GetComponentBounds(Component);
468 Если (!ActorSizeBox.IsValid)
470   Возвращает false
474 Объявляет — FTransform ComponentTransform = GetComponentTransform(Component);
475 Вызывает ComponentTransform.SetScale3D(FVector::OneVector)
476 Объявляет — const FOrientedBox ActorOrientedBox = FAvaActorUtils::MakeOrientedBox(ActorSizeBox, ComponentTransform);
480 Объявляет — const FMatrix InvRotMatrix = FMatrix( ActorOrientedBox.AxisX, ActorOrientedBox.AxisY, ActorOrientedBox.AxisZ, FVector::ZeroVector ).Inverse();
487 Объявляет — const FVector2D MouseLocation = { static_cast<double>(InView->CursorPos.X), static_cast<double>(InView->CursorPos.Y) };
491 Объявляет — FVector WorldOrigin;
492 Объявляет — FVector WorldDirection;
494 Вызывает InView->DeprojectFVector2D(MouseLocation, WorldOrigin, WorldDirection)
496 Объявляет — const FVector MouseWorldPosition = InvRotMatrix.TransformVector(WorldOrigin - ActorOrientedBox.Center);
497 Объявляет — const FVector CameraRotationVector = InvRotMatrix.TransformVector((WorldOrigin - InView->ViewLocation).GetUnsafeNormal());
498 Объявляет — const FVector Extent = {ActorOrientedBox.ExtentX, ActorOrientedBox.ExtentY, ActorOrientedBox.ExtentZ};
499 Объявляет — const FBox OriginBounds = FBox(-Extent, Extent);
501 Объявляет — const FVector RayEnd = MouseWorldPosition + CameraRotationVector * 10000.f;
503 Возвращает FMath::LineBoxIntersection(OriginBounds, MouseWorldPosition, RayEnd, RayEnd - MouseWorldPosition)
```

<a id="sym-829711"></a>

## FAvaVisualizerBase::ShouldDrawExtraHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 506 · function

```
bool FAvaVisualizerBase::ShouldDrawExtraHandles(const UActorComponent * InComponent,const FSceneView * InView) const
```

Возвращает результат IsMouseOverComponent с аргументами InComponent, InView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает IsMouseOverComponent(InComponent, InView)
```

<a id="sym-829712"></a>

## FAvaVisualizerBase::TrackingStartedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 511 · function

```
void FAvaVisualizerBase::TrackingStartedInternal(FEditorViewportClient * InViewportClient)
```

AST · строки 511–538

```
513 Если (!GetEditedComponent())
515   Завершает вызов без значения
518 Если (bTracking)
520   Завершает вызов без значения
523 Вызывает StoreInitialValues()
524 Вызывает StartTransaction()
525 Записывает в bTracking значение true
527 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(InViewportClient))
529   Записывает в SnapOperation значение AvaViewportClient->StartSnapOperation()
531   Если (SnapOperation.IsValid())
533     Вызывает SnapOperation->GenerateComponentSnapPoints(GetEditedComponent())
534     Вызывает GenerateContextSensitiveSnapPoints()
535     Вызывает SnapOperation->FinaliseSnapPoints()
```

<a id="sym-829713"></a>

## FAvaVisualizerBase::TrackingStoppedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 540 · function

```
void FAvaVisualizerBase::TrackingStoppedInternal(FEditorViewportClient * InViewportClient)
```

AST · строки 540–546

```
542 Вызывает EndTransaction()
543 Вызывает AddSnapDataBinding()
544 Записывает в bTracking значение false
545 Вызывает SnapOperation.Reset()
```

<a id="sym-829714"></a>

## FAvaVisualizerBase::ModifyProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 548 · function

```
void FAvaVisualizerBase::ModifyProperty(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType,TFunctionRef<void ()> InFunction)
```

AST · строки 548–565

```
550 Если (!InObject)
552   Завершает вызов без значения
555 Вызывает InObject->SetFlags(RF_Transactional)
557 Записывает в bHasBeenModified значение InObject->Modify()
559 Вызывает InFunction()
561 Если (InPropertyChangeType != EPropertyChangeType::Interactive)
563   Вызывает NotifyPropertyModified(InObject, InProperty, InPropertyChangeType)
```

<a id="sym-829715"></a>

## FAvaVisualizerBase::ModifyProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 567 · function

```
void FAvaVisualizerBase::ModifyProperty(UObject * InObject,FName InPropertyName,EPropertyChangeType::Type InPropertyChangeType,TFunctionRef<void ()> InFunction)
```

AST · строки 567–575

```
569 Если (!InObject)
571   Завершает вызов без значения
574 Вызывает ModifyProperty(InObject, FindFProperty<FProperty>(InObject->GetClass(), InPropertyName), InPropertyChangeType, InFunction)
```

<a id="sym-829716"></a>

## FAvaVisualizerBase::NotifyPropertyModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 577 · function

```
void FAvaVisualizerBase::NotifyPropertyModified(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType,FProperty * InMemberProperty)
```

AST · строки 577–583

```
580 Объявляет — TArray<FProperty*> Properties;
581 Вызывает Properties.Add(InProperty)
582 Вызывает NotifyPropertiesModified(InObject, Properties, InPropertyChangeType, InMemberProperty)
```

<a id="sym-829717"></a>

## FAvaVisualizerBase::NotifyPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 585 · function

```
void FAvaVisualizerBase::NotifyPropertiesModified(UObject * InObject,const TArray<FProperty * > & InProperties,EPropertyChangeType::Type InPropertyChangeType,FProperty * InMemberProperty)
```

AST · строки 585–617

```
588 Если (InObject == nullptr)
590   Завершает вызов без значения
593 Перебор — for (FProperty* Property : InProperties)
595   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
597   Если (InMemberProperty)
599     Вызывает PropertyChangedEvent.SetActiveMemberProperty(InMemberProperty)
602   Вызывает InObject->PostEditChangeProperty(PropertyChangedEvent)
606 Если (AActor* Actor = Cast<AActor>(InObject))
608   Вызывает Actor->PostEditMove(InPropertyChangeType == EPropertyChangeType::ValueSet)
610 Иначе
610   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
612     Если (AActor* Owner = ActorComponent->GetOwner())
614       Вызывает Owner->PostEditMove(InPropertyChangeType == EPropertyChangeType::ValueSet)
```

<a id="sym-829718"></a>

## FAvaVisualizerBase::NotifyPropertyChainModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvaVisBase.cpp, строка 619 · function

```
void FAvaVisualizerBase::NotifyPropertyChainModified(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType,int32 InContainerIdx,TArray<FProperty * > InMemberChainProperties)
```

AST · строки 619–658

```
622 Если (InObject == nullptr || InMemberChainProperties.Num() == 0)
624   Завершает вызов без значения
627 Объявляет — FPropertyChangedEvent PropertyChangedEvent(InProperty);
628 Объявляет — FEditPropertyChain PropertyChain;
629 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
630 Вызывает PropertyChangedChainEvent.PropertyChain.AddHead(InProperty)
631 Перебор — for (FProperty*& ChainProperty : InMemberChainProperties)
633   Вызывает PropertyChangedChainEvent.PropertyChain.AddHead(ChainProperty)
636 Вызывает PropertyChangedChainEvent.SetActiveMemberProperty(InMemberChainProperties.Last())
637 Записывает в PropertyChangedChainEvent.ObjectIteratorIndex значение 0
639 Объявляет — TArray<TMap<FString, int32>> ArrayIndices;
640 Вызывает ArrayIndices.SetNum(1)
641 Вызывает ArrayIndices[0].Add(InMemberChainProperties.Last()->GetFName().ToString(), InContainerIdx)
642 Вызывает PropertyChangedChainEvent.SetArrayIndexPerObject(ArrayIndices)
644 Вызывает InObject->PostEditChangeChainProperty(PropertyChangedChainEvent)
647 Если (AActor* Actor = Cast<AActor>(InObject))
649   Вызывает Actor->PostEditMove(InPropertyChangeType == EPropertyChangeType::ValueSet)
651 Иначе
651   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
653     Если (AActor* Owner = ActorComponent->GetOwner())
655       Вызывает Owner->PostEditMove(InPropertyChangeType == EPropertyChangeType::ValueSet)
```

<a id="sym-829719"></a>

## FAvalancheComponentVisualizersModule::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.cpp, строка 15 · function

```
IAvaComponentVisualizersSettings * FAvalancheComponentVisualizersModule::GetSettings() const
```

AST · строки 15–18

```
17 Возвращает GetMutableDefault<UAvaComponentVisualizersSettings>()
```

<a id="sym-829720"></a>

## FAvalancheComponentVisualizersModule::RegisterComponentVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.cpp, строка 20 · function

```
void FAvalancheComponentVisualizersModule::RegisterComponentVisualizer(FName InComponentClassName,TSharedRef<FComponentVisualizer> InVisualizer) const
```

AST · строки 20–26

```
23 Объявляет — FComponentVisualizersModule& VisualisersModule = FModuleManager::LoadModuleChecked<FComponentVisualizersModule>("ComponentVisualizers");
24 Вызывает VisualisersModule.RegisterComponentVisualizer(InComponentClassName, InVisualizer)
25 Вызывает UE::AvaComponentVisualizers::Private::AvalancheVisualizers.Add(InVisualizer)
```

<a id="sym-829721"></a>

## FAvalancheComponentVisualizersModule::IsAvalancheVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.cpp, строка 28 · function

```
bool FAvalancheComponentVisualizersModule::IsAvalancheVisualizer(TSharedRef<FComponentVisualizer> InVisualizer) const
```

Возвращает результат UE::AvaComponentVisualizers::Private::AvalancheVisualizers.Contains с аргументами InVisualizer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UE::AvaComponentVisualizers::Private::AvalancheVisualizers.Contains(InVisualizer)
```

<a id="sym-829722"></a>

## FAvalancheComponentVisualizersModule::GetViewportOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.cpp, строка 33 · function

```
IAvaComponentVisualizersViewportOverlay & FAvalancheComponentVisualizersModule::GetViewportOverlay() const
```

Границы Ctags · строки 33–36

```
35 Возвращает UE::AvaComponentVisualizers::Private::ViewportOverlay
```

<a id="sym-829723"></a>

## FAvalancheComponentVisualizersModule::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.h, строка 11 · prototype

```
IAvaComponentVisualizersSettings * FAvalancheComponentVisualizersModule::GetSettings() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829719)

Комментарий исходника

```
~ Begin IAvalancheComponentVisualizersModule
```

<a id="sym-829724"></a>

## FAvalancheComponentVisualizersModule::RegisterComponentVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.h, строка 12 · prototype

```
void FAvalancheComponentVisualizersModule::RegisterComponentVisualizer(FName InComponentClassName,TSharedRef<FComponentVisualizer> InVisualizer) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829720)

<a id="sym-829725"></a>

## FAvalancheComponentVisualizersModule::IsAvalancheVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.h, строка 13 · prototype

```
bool FAvalancheComponentVisualizersModule::IsAvalancheVisualizer(TSharedRef<FComponentVisualizer> InVisualizer) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829721)

<a id="sym-829726"></a>

## FAvalancheComponentVisualizersModule::GetViewportOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Private/AvalancheComponentVisualizersModule.h, строка 14 · prototype

```
IAvaComponentVisualizersViewportOverlay & FAvalancheComponentVisualizersModule::GetViewportOverlay() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829722)

<a id="sym-829727"></a>

## HAvaHitProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 10 · prototype

```
HAvaHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-829728"></a>

## HAvaHitProxy::HAvaHitProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 12 · function

```
HAvaHitProxy::HAvaHitProxy(const UActorComponent * InComponent)
```

AST · строки 12–14

```
13 Инициализирует — : HComponentVisProxy(InComponent, HPP_Wireframe)
14 Пустое тело функции.
```

<a id="sym-829729"></a>

## HAvaDirectHitProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 19 · prototype

```
HAvaDirectHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-829730"></a>

## HAvaDirectHitProxy::HAvaDirectHitProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 21 · function

```
HAvaDirectHitProxy::HAvaDirectHitProxy(const UActorComponent * InComponent)
```

AST · строки 21–23

```
22 Инициализирует — : HAvaHitProxy(InComponent)
23 Пустое тело функции.
```

<a id="sym-829731"></a>

## FAvaVisualizerBase::GetLastUsedViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 67 · function

```
FEditorViewportClient * FAvaVisualizerBase::GetLastUsedViewportClient() const
```

AST · строки 67–67

```
67 Возвращает LastUsedViewportClient
```

<a id="sym-829732"></a>

## FAvaVisualizerBase::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 70 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaVisualizerBase::GatherEditableProperties(UObject * InObject) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829733"></a>

## FAvaVisualizerBase::GetEditedSceneComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 72 · function

```
const USceneComponent * FAvaVisualizerBase::GetEditedSceneComponent() const
```

AST · строки 72–72

```
72 Возвращает GetEditedSceneComponent(GetEditedComponent())
```

<a id="sym-829734"></a>

## FAvaVisualizerBase::GetEditedSceneComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 73 · prototype

```
const USceneComponent * FAvaVisualizerBase::GetEditedSceneComponent(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829686)

<a id="sym-829735"></a>

## FAvaVisualizerBase::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 75 · function

```
bool FAvaVisualizerBase::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-829736"></a>

## FAvaVisualizerBase::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 77 · function

```
bool FAvaVisualizerBase::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–78

```
78 Возвращает false
```

<a id="sym-829737"></a>

## FAvaVisualizerBase::StartEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 80 · prototype

```
void FAvaVisualizerBase::StartEditing(FEditorViewportClient * InViewportClient,UActorComponent * InEditedComponent)
```

[Разбор связанной реализации](symbols-0830.md#sym-829693)

<a id="sym-829738"></a>

## FAvaVisualizerBase::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 82 · function

```
bool FAvaVisualizerBase::IsEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-829739"></a>

## FAvaVisualizerBase::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 85 · function

```
bool FAvaVisualizerBase::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–86

```
86 Возвращает false
```

<a id="sym-829740"></a>

## FAvaVisualizerBase::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 88 · function

```
bool FAvaVisualizerBase::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-829741"></a>

## FAvaVisualizerBase::IsTracking

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 90 · function

```
bool FAvaVisualizerBase::IsTracking() const
```

AST · строки 90–90

```
90 Возвращает bTracking
```

<a id="sym-829742"></a>

## FAvaVisualizerBase::GetSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 92 · function

```
TSharedPtr<FAvaSnapOperation> FAvaVisualizerBase::GetSnapOperation() const
```

AST · строки 92–92

```
92 Возвращает SnapOperation
```

<a id="sym-829743"></a>

## FAvaVisualizerBase::DrawVisualization

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 95 · prototype

```
void FAvaVisualizerBase::DrawVisualization(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

[Разбор связанной реализации](symbols-0830.md#sym-829697)

Комментарий исходника

```
~ Begin FComponentVisualizer
```

<a id="sym-829744"></a>

## FAvaVisualizerBase::DrawVisualizationHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 96 · function

```
void FAvaVisualizerBase::DrawVisualizationHUD(const UActorComponent * InComponent,const FViewport * InViewport,const FSceneView * InView,FCanvas * InCanvas)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-829745"></a>

## FAvaVisualizerBase::GetCustomInputCoordinateSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 97 · prototype

```
bool FAvaVisualizerBase::GetCustomInputCoordinateSystem(const FEditorViewportClient * InViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829687)

<a id="sym-829746"></a>

## FAvaVisualizerBase::HandleInputDelta

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 98 · prototype

```
bool FAvaVisualizerBase::HandleInputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDeltaTranslate,FRotator & InDeltaRotate,FVector & InDeltaScale)
```

[Разбор связанной реализации](symbols-0830.md#sym-829688)

<a id="sym-829747"></a>

## FAvaVisualizerBase::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 100 · prototype

```
bool FAvaVisualizerBase::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0830.md#sym-829689)

<a id="sym-829748"></a>

## FAvaVisualizerBase::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 102 · prototype

```
void FAvaVisualizerBase::EndEditing()
```

[Разбор связанной реализации](symbols-0830.md#sym-829694)

Комментарий исходника

```
Editing -> We have a hitproxy selected
```

<a id="sym-829749"></a>

## FAvaVisualizerBase::TrackingStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 104 · prototype

```
void FAvaVisualizerBase::TrackingStarted(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0830.md#sym-829695)

Комментарий исходника

```
Tracking -> We are actively dragging a widget
```

<a id="sym-829750"></a>

## FAvaVisualizerBase::TrackingStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 105 · prototype

```
void FAvaVisualizerBase::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

[Разбор связанной реализации](symbols-0830.md#sym-829696)

<a id="sym-829751"></a>

## FAvaVisualizerBase::NotifyPropertyModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 110 · prototype

```
void FAvaVisualizerBase::NotifyPropertyModified(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType=EPropertyChangeType::Unspecified,FProperty * InMemberProperty=nullptr)
```

[Разбор связанной реализации](symbols-0830.md#sym-829716)

Комментарий исходника

```
Notify that a component property has been modified
```

<a id="sym-829752"></a>

## FAvaVisualizerBase::NotifyPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 114 · prototype

```
void FAvaVisualizerBase::NotifyPropertiesModified(UObject * InObject,const TArray<FProperty * > & InProperties,EPropertyChangeType::Type InPropertyChangeType=EPropertyChangeType::Unspecified,FProperty * InMemberProperty=nullptr)
```

[Разбор связанной реализации](symbols-0830.md#sym-829717)

Комментарий исходника

```
Notify that many component properties have been modified
```

<a id="sym-829753"></a>

## FAvaVisualizerBase::NotifyPropertyChainModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 118 · prototype

```
void FAvaVisualizerBase::NotifyPropertyChainModified(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType,int32 InContainerIdx,TArray<FProperty * > InMemberChainProperties)
```

[Разбор связанной реализации](symbols-0830.md#sym-829718)

Комментарий исходника

```
Notify that a component property has been modified inside a container
```

<a id="sym-829754"></a>

## FAvaVisualizerBase::GetIconSizeScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 127 · prototype

```
float FAvaVisualizerBase::GetIconSizeScale(const FSceneView * InView,const FVector & InWorldPosition)
```

[Разбор связанной реализации](symbols-0830.md#sym-829704)

<a id="sym-829755"></a>

## FAvaVisualizerBase::GetIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 128 · prototype

```
const FLinearColor & FAvaVisualizerBase::GetIconColor(bool bInActive,bool bInAltMode=false)
```

[Разбор связанной реализации](symbols-0830.md#sym-829706)

<a id="sym-829756"></a>

## FAvaVisualizerBase::FAvaVisualizerBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 152 · prototype

```
FAvaVisualizerBase::FAvaVisualizerBase()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829757"></a>

## FAvaVisualizerBase::~FAvaVisualizerBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 153 · prototype

```
FAvaVisualizerBase::~FAvaVisualizerBase()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829758"></a>

## FAvaVisualizerBase::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 155 · function

```
void FAvaVisualizerBase::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 155–156

```
156 Пустое тело функции.
```

<a id="sym-829759"></a>

## FAvaVisualizerBase::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 158 · function

```
void FAvaVisualizerBase::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 158–159

```
159 Пустое тело функции.
```

<a id="sym-829760"></a>

## FAvaVisualizerBase::StartTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 161 · prototype

```
void FAvaVisualizerBase::StartTransaction()
```

[Разбор связанной реализации](symbols-0830.md#sym-829690)

<a id="sym-829761"></a>

## FAvaVisualizerBase::EndTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 162 · prototype

```
void FAvaVisualizerBase::EndTransaction()
```

[Разбор связанной реализации](symbols-0830.md#sym-829691)

<a id="sym-829762"></a>

## FAvaVisualizerBase::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 163 · prototype

```
void FAvaVisualizerBase::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0830.md#sym-829692)

<a id="sym-829763"></a>

## FAvaVisualizerBase::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 165 · prototype

```
FBox FAvaVisualizerBase::GetComponentBounds(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829698)

<a id="sym-829764"></a>

## FAvaVisualizerBase::GetComponentTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 166 · prototype

```
FTransform FAvaVisualizerBase::GetComponentTransform(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829699)

<a id="sym-829765"></a>

## FAvaVisualizerBase::CalcIconLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 170 · prototype

```
bool FAvaVisualizerBase::CalcIconLocation(const USceneComponent * InComponent,const FSceneView * InView)
```

[Разбор связанной реализации](symbols-0830.md#sym-829700)

Комментарий исходника

```
Calculates the location of the first top-of-shape icon in world space
Uses the shape's bounding box to do this.
```

<a id="sym-829766"></a>

## FAvaVisualizerBase::GetIconMetrics

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 173 · prototype

```
void FAvaVisualizerBase::GetIconMetrics(const FSceneView * InView,int32 InIconIndex,FVector & InOutPosition,float & InOutSize) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829705)

Комментарий исходника

```
Gets the position and size of icons based on the above ^
```

<a id="sym-829767"></a>

## FAvaVisualizerBase::GetViewportWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 175 · prototype

```
UE::Widget::EWidgetMode FAvaVisualizerBase::GetViewportWidgetMode(FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829707)

<a id="sym-829768"></a>

## FAvaVisualizerBase::GetViewportWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 176 · prototype

```
EAxisList::Type FAvaVisualizerBase::GetViewportWidgetAxisList(FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829708)

<a id="sym-829769"></a>

## FAvaVisualizerBase::GetLocalVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 179 · prototype

```
FVector FAvaVisualizerBase::GetLocalVector(FEditorViewportClient * InViewport,const FVector & InVector) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829709)

Комментарий исходника

```
Converts vectors from world space to local space
```

<a id="sym-829770"></a>

## FAvaVisualizerBase::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 181 · function

```
bool FAvaVisualizerBase::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–182

```
182 Возвращает false
```

<a id="sym-829771"></a>

## FAvaVisualizerBase::IsMouseOverComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 184 · prototype

```
bool FAvaVisualizerBase::IsMouseOverComponent(const UActorComponent * InComponent,const FSceneView * InView) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829710)

<a id="sym-829772"></a>

## FAvaVisualizerBase::ShouldDrawExtraHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 185 · prototype

```
bool FAvaVisualizerBase::ShouldDrawExtraHandles(const UActorComponent * InComponent,const FSceneView * InView) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829711)

<a id="sym-829773"></a>

## FAvaVisualizerBase::AddSnapDataBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 187 · function

```
void FAvaVisualizerBase::AddSnapDataBinding()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-829774"></a>

## FAvaVisualizerBase::GenerateContextSensitiveSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 189 · function

```
void FAvaVisualizerBase::GenerateContextSensitiveSnapPoints()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-829775"></a>

## FAvaVisualizerBase::TrackingStartedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 191 · prototype

```
void FAvaVisualizerBase::TrackingStartedInternal(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0830.md#sym-829712)

<a id="sym-829776"></a>

## FAvaVisualizerBase::TrackingStoppedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 192 · prototype

```
void FAvaVisualizerBase::TrackingStoppedInternal(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0830.md#sym-829713)

<a id="sym-829777"></a>

## FAvaVisualizerBase::ModifyProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 194 · prototype

```
void FAvaVisualizerBase::ModifyProperty(UObject * InObject,FProperty * InProperty,EPropertyChangeType::Type InPropertyChangeType,TFunctionRef<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0830.md#sym-829714)

<a id="sym-829778"></a>

## FAvaVisualizerBase::ModifyProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/AvaVisBase.h, строка 195 · prototype

```
void FAvaVisualizerBase::ModifyProperty(UObject * InObject,FName InPropertyName,EPropertyChangeType::Type InPropertyChangeType,TFunctionRef<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0830.md#sym-829715)

<a id="sym-829779"></a>

## IAvaComponentVisualizersSettings::GetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 12 · prototype

```
float IAvaComponentVisualizersSettings::GetSpriteSize() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829780"></a>

## IAvaComponentVisualizersSettings::SetSpriteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 14 · prototype

```
void IAvaComponentVisualizersSettings::SetSpriteSize(float InSpriteSize)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829781"></a>

## IAvaComponentVisualizersSettings::GetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 16 · prototype

```
UTexture2D * IAvaComponentVisualizersSettings::GetVisualizerSprite(FName InName) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829782"></a>

## IAvaComponentVisualizersSettings::SetVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 18 · prototype

```
void IAvaComponentVisualizersSettings::SetVisualizerSprite(FName InName,UTexture2D * InTexture)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829783"></a>

## IAvaComponentVisualizersSettings::SetDefaultVisualizerSprite

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 21 · prototype

```
void IAvaComponentVisualizersSettings::SetDefaultVisualizerSprite(FName InName,UTexture2D * InTexture)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829784"></a>

## IAvaComponentVisualizersSettings::SaveSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersSettings.h, строка 23 · prototype

```
void IAvaComponentVisualizersSettings::SaveSettings()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829785"></a>

## IAvaComponentVisualizersViewportOverlay::~IAvaComponentVisualizersViewportOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersViewportOverlay.h, строка 14 · prototype

```
IAvaComponentVisualizersViewportOverlay::~IAvaComponentVisualizersViewportOverlay()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829786"></a>

## IAvaComponentVisualizersViewportOverlay::AddWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersViewportOverlay.h, строка 16 · prototype

```
void IAvaComponentVisualizersViewportOverlay::AddWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients,const TArray<UObject * > & InSelectedObjects)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829787"></a>

## IAvaComponentVisualizersViewportOverlay::RemoveWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersViewportOverlay.h, строка 18 · prototype

```
void IAvaComponentVisualizersViewportOverlay::RemoveWidget(const TArray<TSharedPtr<IAvaViewportClient>> & InAvaViewportClients)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829788"></a>

## IAvaComponentVisualizersViewportOverlay::IsWidgetActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvaComponentVisualizersViewportOverlay.h, строка 20 · prototype

```
bool IAvaComponentVisualizersViewportOverlay::IsWidgetActive() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829789"></a>

## IAvalancheComponentVisualizersModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 22 · function

```
IAvalancheComponentVisualizersModule & IAvalancheComponentVisualizersModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IAvalancheComponentVisualizersModule>(UE::AvaComponentVisualizers::ModuleName)
```

<a id="sym-829790"></a>

## IAvalancheComponentVisualizersModule::GetIfLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 27 · function

```
IAvalancheComponentVisualizersModule * IAvalancheComponentVisualizersModule::GetIfLoaded()
```

AST · строки 27–30

```
29 Возвращает FModuleManager::LoadModulePtr<IAvalancheComponentVisualizersModule>(UE::AvaComponentVisualizers::ModuleName)
```

<a id="sym-829791"></a>

## IAvalancheComponentVisualizersModule::RegisterComponentVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 34 · function

```
TSharedPtr<FComponentVisualizer> IAvalancheComponentVisualizersModule::RegisterComponentVisualizer(InStorageType * Storage=nullptr)
```

AST · строки 34–53

```
36 Объявляет — IAvalancheComponentVisualizersModule* VisualizerModule = GetIfLoaded();
38 Если (!VisualizerModule)
40   Возвращает nullptr
43 Объявляет — TSharedRef<FComponentVisualizer> NewVis = MakeShared<InVisualizerClass>();
45 Если (Storage)
47   Вызывает Storage->Add(NewVis)
50 Вызывает VisualizerModule->RegisterComponentVisualizer(InComponentClass::StaticClass()->GetFName(), NewVis)
52 Возвращает NewVis
```

<a id="sym-829792"></a>

## IAvalancheComponentVisualizersModule::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 55 · prototype

```
IAvaComponentVisualizersSettings * IAvalancheComponentVisualizersModule::GetSettings() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829793"></a>

## IAvalancheComponentVisualizersModule::RegisterComponentVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 57 · prototype

```
void IAvalancheComponentVisualizersModule::RegisterComponentVisualizer(FName InComponentClassName,TSharedRef<FComponentVisualizer> InVisualizer) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829794"></a>

## IAvalancheComponentVisualizersModule::IsAvalancheVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 59 · prototype

```
bool IAvalancheComponentVisualizersModule::IsAvalancheVisualizer(TSharedRef<FComponentVisualizer> InVisualizer) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829795"></a>

## IAvalancheComponentVisualizersModule::GetViewportOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/Public/IAvalancheComponentVisualizersModule.h, строка 61 · prototype

```
IAvaComponentVisualizersViewportOverlay & IAvalancheComponentVisualizersModule::GetViewportOverlay() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829796"></a>

## UE::Ava::FDataView::FDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 8 · function

```
UE::Ava::FDataView::FDataView(const UStruct * InStruct,void * InMemory)
```

AST · строки 8–14

```
9 Инициализирует — : Struct(InStruct) , Memory(InMemory)
13 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-829797"></a>

## UE::Ava::FDataView::FDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 16 · function

```
UE::Ava::FDataView::FDataView(UObject * Object)
```

AST · строки 16–19

```
17 Инициализирует — : FDataView(Object ? Object->GetClass() : nullptr, Object)
18 Пустое тело функции.
```

<a id="sym-829798"></a>

## UE::Ava::FDataView::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 21 · function

```
bool UE::Ava::FDataView::IsValid() const
```

AST · строки 21–24

```
23 Возвращает Memory && Struct
```

<a id="sym-829799"></a>

## UE::Ava::FDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 26 · function

```
bool UE::Ava::FDataView::IsValidFor(const UStruct * InStruct) const
```

AST · строки 26–29

```
28 Возвращает IsValid() && Struct->IsChildOf(InStruct)
```

<a id="sym-829800"></a>

## UE::Ava::FConstDataView::FConstDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 31 · function

```
UE::Ava::FConstDataView::FConstDataView(const UStruct * InStruct,const void * InMemory)
```

AST · строки 31–37

```
32 Инициализирует — : Struct(InStruct) , Memory(InMemory)
36 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-829801"></a>

## UE::Ava::FConstDataView::FConstDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 39 · function

```
UE::Ava::FConstDataView::FConstDataView(const UObject * Object)
```

AST · строки 39–42

```
40 Инициализирует — : FConstDataView(Object ? Object->GetClass() : nullptr, Object)
41 Пустое тело функции.
```

<a id="sym-829802"></a>

## UE::Ava::FConstDataView::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 44 · function

```
bool UE::Ava::FConstDataView::IsValid() const
```

AST · строки 44–47

```
46 Возвращает Memory && Struct
```

<a id="sym-829803"></a>

## UE::Ava::FConstDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/AvaDataView.cpp, строка 49 · function

```
bool UE::Ava::FConstDataView::IsValidFor(const UStruct * InStruct) const
```

AST · строки 49–52

```
51 Возвращает IsValid() && Struct->IsChildOf(InStruct)
```

<a id="sym-829804"></a>

## FAvaTypeTests::RunTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/Tests/AvaTypeTest.cpp, строка 8 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAvaTypeTests,"Avalanche.Core.TypeInheritance",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool FAvaTypeTests::RunTest(const FString & Parameters)
```

AST · строки 8–45

```
10 Объявляет — using namespace UE::AvaCore::Tests::Private;
12 Объявляет — const TSharedRef<IAvaTypeCastable> Inst1 = MakeShared<FSubTypeA>();
14 Вызывает TestTrue (TEXT("Inst1 is FSubTypeA") , Inst1->IsA<FSubTypeA>())
15 Вызывает TestFalse(TEXT("Inst1 is NOT FSubTypeB") , Inst1->IsA<FSubTypeB>())
17 Вызывает TestTrue (TEXT("Inst1 is FTypeA") , Inst1->IsA<FTypeA>())
18 Вызывает TestFalse(TEXT("Inst1 is NOT FTypeB") , Inst1->IsA<FTypeB>())
20 Вызывает TestTrue (TEXT("Inst1 is ISuperType") , Inst1->IsA<ISuperType>())
21 Вызывает TestTrue (TEXT("Inst1 is FSuperTypeA") , Inst1->IsA<FSuperTypeA>())
22 Вызывает TestFalse(TEXT("Inst1 is NOT FSuperTypeB") , Inst1->IsA<FSuperTypeB>())
24 Вызывает TestFalse(TEXT("Inst1 is NOT IExternalType") , Inst1->IsA<IExternalType>())
25 Вызывает TestTrue (TEXT("Inst1 is FExternalTypeA") , Inst1->IsA<FExternalTypeA>())
26 Вызывает TestFalse(TEXT("Inst1 is NOT FExternalTypeB") , Inst1->IsA<FExternalTypeB>())
28 Объявляет — const TSharedRef<IAvaTypeCastable> Inst2 = MakeShared<FSubTypeB>();
30 Вызывает TestFalse(TEXT("Inst2 is NOT FSubTypeA") , Inst2->IsA<FSubTypeA>())
31 Вызывает TestTrue (TEXT("Inst2 is FSubTypeB") , Inst2->IsA<FSubTypeB>())
33 Вызывает TestFalse(TEXT("Inst2 is NOT FTypeA") , Inst2->IsA<FTypeA>())
34 Вызывает TestTrue (TEXT("Inst2 is FTypeB") , Inst2->IsA<FTypeB>())
36 Вызывает TestTrue (TEXT("Inst2 is a ISuperType") , Inst2->IsA<ISuperType>())
37 Вызывает TestTrue (TEXT("Inst2 is FSuperTypeA") , Inst2->IsA<FSuperTypeA>())
38 Вызывает TestTrue (TEXT("Inst2 is FSuperTypeB") , Inst2->IsA<FSuperTypeB>())
40 Вызывает TestTrue (TEXT("Inst2 is IExternalType") , Inst2->IsA<IExternalType>())
41 Вызывает TestTrue (TEXT("Inst2 is FExternalTypeA") , Inst2->IsA<FExternalTypeA>())
42 Вызывает TestTrue (TEXT("Inst2 is FExternalTypeB") , Inst2->IsA<FExternalTypeB>())
44 Возвращает true
```

<a id="sym-829805"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/Tests/AvaTypeTest.h, строка 20 · prototype

```
UE_AVA_TYPE_EXTERNAL(UE::AvaCore::Tests::Private::IExternalType)
```

[Одноимённые определения макроса](macros.md#macro-1901)

Комментарий исходника

```
Even Though both FExternalTypeA and FExternalTypeB inherit from IExternalType,
only FExternalTypeB is specified to inherit from it here, deliberately.
Test for an instance of a derived type inheriting only from FExternalTypeA should return false for IsA<IExternalType>()
```

<a id="sym-829806"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/Tests/AvaTypeTest.h, строка 21 · prototype

```
UE_AVA_TYPE_EXTERNAL(UE::AvaCore::Tests::Private::FExternalTypeA)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-829807"></a>

## UE_AVA_TYPE_EXTERNAL

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/Tests/AvaTypeTest.h, строка 22 · prototype

```
UE_AVA_TYPE_EXTERNAL(UE::AvaCore::Tests::Private::FExternalTypeB,UE::AvaCore::Tests::Private::IExternalType)
```

[Одноимённые определения макроса](macros.md#macro-1901)

<a id="sym-829808"></a>

## UE::AvaCore::Tests::Private::ISuperType::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Private/Tests/AvaTypeTest.h, строка 28 · prototype

```
UE::AvaCore::Tests::Private::ISuperType::UE_AVA_TYPE(ISuperType)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-829809"></a>

## UE::Ava::FDataView::FDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 17 · prototype

```
UE::Ava::FDataView::FDataView()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829810"></a>

## UE::Ava::FDataView::FDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 25 · prototype

```
UE_API UE::Ava::FDataView::FDataView(const UStruct * InStruct,void * InMemory)
```

[Разбор связанной реализации](symbols-0830.md#sym-829796)

Комментарий исходника

```
Generic struct constructor.
Valid UStruct is required when passing in valid memory pointer.
Both can be null and the constructed data view will be considered as invalid.
@see IsValid
```

<a id="sym-829811"></a>

## UE::Ava::FDataView::FDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 28 · prototype

```
UE_API UE::Ava::FDataView::FDataView(UObject * Object)
```

[Разбор связанной реализации](symbols-0830.md#sym-829797)

Комментарий исходника

```
UObject constructor.
```

<a id="sym-829812"></a>

## UE::Ava::FDataView::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 34 · prototype

```
UE_API bool UE::Ava::FDataView::IsValid() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829798)

Комментарий исходника

```
Check is the view is valid (both pointer and type are set).
@return True if the view is valid.
```

<a id="sym-829813"></a>

## UE::Ava::FDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 37 · prototype

```
UE_API bool UE::Ava::FDataView::IsValidFor(const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829799)

Комментарий исходника

```
Returns true if both the type and memory are set for the given struct.
```

<a id="sym-829814"></a>

## UE::Ava::FDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 41 · function

```
bool UE::Ava::FDataView::IsValidFor() const
```

AST · строки 41–44

```
43 Возвращает this->IsValidFor(StructUtils::GetAsUStruct<T>())
```

<a id="sym-829815"></a>

## UE::Ava::FDataView::GetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 47 · function

```
const T * UE::Ava::FDataView::GetPtr() const
```

AST · строки 47–50

```
49 Возвращает GetMutablePtr<T>()
```

<a id="sym-829816"></a>

## UE::Ava::FDataView::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 53 · function

```
const T & UE::Ava::FDataView::Get() const
```

Границы Ctags · строки 53–56

```
55 Возвращает GetMutable<T>()
```

<a id="sym-829817"></a>

## UE::Ava::FDataView::GetMutablePtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 59 · function

```
T * UE::Ava::FDataView::GetMutablePtr() const
```

AST · строки 59–66

```
61 Если (IsValidFor<T>())
63   Возвращает static_cast<T*>(Memory)
65 Возвращает nullptr
```

<a id="sym-829818"></a>

## UE::Ava::FDataView::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 69 · function

```
T & UE::Ava::FDataView::GetMutable() const
```

Границы Ctags · строки 69–73

```
71 Вызывает check(IsValidFor<T>())
72 Возвращает *static_cast<T*>(Memory)
```

<a id="sym-829819"></a>

## UE::Ava::FDataView::GetStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 75 · function

```
const UStruct * UE::Ava::FDataView::GetStruct() const
```

AST · строки 75–78

```
77 Возвращает Struct
```

<a id="sym-829820"></a>

## UE::Ava::FDataView::GetMemory

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 80 · function

```
const void * UE::Ava::FDataView::GetMemory() const
```

Возвращает результат GetMutableMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetMutableMemory()
```

<a id="sym-829821"></a>

## UE::Ava::FDataView::GetMutableMemory

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 85 · function

```
void * UE::Ava::FDataView::GetMutableMemory() const
```

AST · строки 85–88

```
87 Возвращает Memory
```

<a id="sym-829822"></a>

## UE::Ava::FConstDataView::FConstDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 100 · prototype

```
UE::Ava::FConstDataView::FConstDataView()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829823"></a>

## UE::Ava::FConstDataView::FConstDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 108 · prototype

```
UE_API UE::Ava::FConstDataView::FConstDataView(const UStruct * InStruct,const void * InMemory)
```

[Разбор связанной реализации](symbols-0830.md#sym-829800)

Комментарий исходника

```
Generic struct constructor.
Valid UStruct is required when passing in valid memory pointer.
Both can be null and the constructed data view will be considered as invalid.
@see IsValid
```

<a id="sym-829824"></a>

## UE::Ava::FConstDataView::FConstDataView

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 111 · prototype

```
UE_API UE::Ava::FConstDataView::FConstDataView(const UObject * Object)
```

[Разбор связанной реализации](symbols-0830.md#sym-829801)

Комментарий исходника

```
UObject constructor.
```

<a id="sym-829825"></a>

## UE::Ava::FConstDataView::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 114 · prototype

```
UE_API bool UE::Ava::FConstDataView::IsValid() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829802)

Комментарий исходника

```
Returns true if both the type and memory are set.
```

<a id="sym-829826"></a>

## UE::Ava::FConstDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 117 · prototype

```
UE_API bool UE::Ava::FConstDataView::IsValidFor(const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829803)

Комментарий исходника

```
Returns true if both the type and memory are set for the given struct.
```

<a id="sym-829827"></a>

## UE::Ava::FConstDataView::IsValidFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 120 · function

```
bool UE::Ava::FConstDataView::IsValidFor() const
```

AST · строки 120–123

```
122 Возвращает this->IsValidFor(StructUtils::GetAsUStruct<T>())
```

<a id="sym-829828"></a>

## UE::Ava::FConstDataView::GetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 126 · function

```
requires (std::is_const_v<T>)T * UE::Ava::FConstDataView::GetPtr() const
```

AST · строки 126–133

```
128 Если (IsValidFor<T>())
130   Возвращает static_cast<T*>(Memory)
132 Возвращает nullptr
```

<a id="sym-829829"></a>

## UE::Ava::FConstDataView::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 136 · function

```
requires (std::is_const_v<T>)T & UE::Ava::FConstDataView::Get() const
```

Границы Ctags · строки 136–140

```
138 Вызывает check(IsValidFor<T>())
139 Возвращает *static_cast<T*>(Memory)
```

<a id="sym-829830"></a>

## UE::Ava::FConstDataView::GetStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 142 · function

```
const UStruct * UE::Ava::FConstDataView::GetStruct() const
```

AST · строки 142–145

```
144 Возвращает Struct
```

<a id="sym-829831"></a>

## UE::Ava::FConstDataView::GetMemory

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaDataView.h, строка 147 · function

```
const void * UE::Ava::FConstDataView::GetMemory() const
```

AST · строки 147–150

```
149 Возвращает Memory
```

<a id="sym-829832"></a>

## UE::AvaCore::GetProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaField.h, строка 33 · function

```
InPropertyType * UE::AvaCore::GetProperty(FName InMemberPropertyName)
```

AST · строки 33–50

```
35 Если (TModels_V<CStaticClassProvider, InStructType>)
37   Возвращает FindFProperty<InPropertyType>(InStructType::StaticClass(), InMemberPropertyName)
40 Иначе
40   Если (TModels_V<CStaticStructProvider, InStructType>)
42     Возвращает FindFProperty<InPropertyType>(InStructType::StaticStruct(), InMemberPropertyName)
45   Иначе
47     Вызывает checkNoEntry()
48     Возвращает nullptr
```

<a id="sym-829833"></a>

## TAvaPropertyChangeDispatcher::TAvaPropertyChangeDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaPropertyChangeDispatcher.h, строка 17 · function

```
TAvaPropertyChangeDispatcher::TAvaPropertyChangeDispatcher(std::initializer_list<TPairInitializer<const FName &,const FMemberFunctionType &>> InCallbacks)
```

AST · строки 17–19

```
18 Инициализирует — : PropertyChangedFunctions(InCallbacks)
19 Пустое тело функции.
```

<a id="sym-829834"></a>

## TAvaPropertyChangeDispatcher::OnPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaPropertyChangeDispatcher.h, строка 21 · function

```
void TAvaPropertyChangeDispatcher::OnPropertyChanged(InClassType * InObject,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 21–29

```
23 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
25 Если (const FMemberFunctionType* CallbackFunction = PropertyChangedFunctions.Find(MemberName))
27   Вызывает ::Invoke(*CallbackFunction, InObject)
```

<a id="sym-829835"></a>

## TAvaType::GetTypeId

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 29 · function

```
FAvaTypeId TAvaType::GetTypeId()
```

AST · строки 29–44

```
31 Если (TModels_V<CAvaStaticTypeable, T>)
33   Возвращает T::GetStaticTypeId()
35 Иначе
35   Если (TModels_V<CAvaStaticTypeable, TAvaExternalType<T>>)
37     Возвращает TAvaExternalType<T>::GetStaticTypeId()
39   Иначе
41     Вызывает checkNoEntry()
42     Возвращает FAvaTypeId::Invalid()
```

<a id="sym-829836"></a>

## TAvaInherits::Cast

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 64 · function

```
const void * TAvaInherits::Cast(const T * InPtr,const FAvaTypeId & InCastToType)
```

AST · строки 64–90

```
67 Если (TAvaType<InSuperType>::GetTypeId() == InCastToType)
69   Возвращает static_cast<const InSuperType*>(InPtr)
72 Иначе
72   Если (const void* CastedPtr = Cast<void, InOtherSuperTypes...>(InPtr, InCastToType))
74     Возвращает CastedPtr
77   Иначе
77     Если (TModels_V<CAvaInheritable, InSuperType>)
79       Возвращает InSuperType::FAvaInherits::Cast(InPtr, InCastToType)
82     Иначе
82       Если (TModels_V<CAvaInheritable, TAvaExternalType<InSuperType>>)
84         Возвращает TAvaExternalType<InSuperType>::FAvaInherits::Cast(InPtr, InCastToType)
86       Иначе
88         Возвращает nullptr
```

<a id="sym-829837"></a>

## TAvaInherits::Cast

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 93 · function

```
const void * TAvaInherits::Cast(const T * InPtr,const FAvaTypeId & InCastToType)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 93–96

```
95 Возвращает nullptr
```

<a id="sym-829838"></a>

## TAvaInherits::Cast

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 99 · function

```
const void * TAvaInherits::Cast(const T * InPtr,const FAvaTypeId & InCastToType)
```

AST · строки 99–112

```
102 Если (!InCastToType.IsValid())
104   Возвращает nullptr
107 Если (TAvaType<T>::GetTypeId() == InCastToType)
109   Возвращает InPtr
111 Возвращает Cast<void, InSuperTypes...>(InPtr, InCastToType)
```

<a id="sym-829839"></a>

## IAvaTypeCastable::~IAvaTypeCastable

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 170 · prototype

```
IAvaTypeCastable IAvaTypeCastable::~IAvaTypeCastable()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829840"></a>

## IAvaTypeCastable::GetTypeId

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 172 · prototype

```
FAvaTypeId IAvaTypeCastable::GetTypeId() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829841"></a>

## IAvaTypeCastable::CastTo_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 174 · prototype

```
const void * IAvaTypeCastable::CastTo_Impl(FAvaTypeId InId) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-829842"></a>

## IAvaTypeCastable::IsA

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 177 · function

```
bool IAvaTypeCastable::IsA() const
```

AST · строки 177–180

```
179 Возвращает !!this->CastTo<T>()
```

<a id="sym-829843"></a>

## IAvaTypeCastable::IsExactlyA

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 183 · function

```
bool IAvaTypeCastable::IsExactlyA() const
```

AST · строки 183–186

```
185 Возвращает GetTypeId() == TAvaType<T>::GetTypeId()
```

<a id="sym-829844"></a>

## IAvaTypeCastable::CastTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 189 · function

```
T * IAvaTypeCastable::CastTo()
```

AST · строки 189–193

```
191 Объявляет — const IAvaTypeCastable* ConstThis = this;
192 Возвращает const_cast<T*>(ConstThis->CastTo<T>())
```

<a id="sym-829845"></a>

## IAvaTypeCastable::CastTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaType.h, строка 196 · function

```
const T * IAvaTypeCastable::CastTo() const
```

AST · строки 196–199

```
198 Возвращает static_cast<const T*>(this->CastTo_Impl(TAvaType<T>::GetTypeId()))
```

<a id="sym-829846"></a>

## CAvaStaticTypeable::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeConcepts.h, строка 9 · prototype

```
decltype(Value=T::GetStaticTypeId ()) CAvaStaticTypeable::Requires(class FAvaTypeId & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-829847"></a>

## CAvaInheritable::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeConcepts.h, строка 21 · prototype

```
T::FAvaInherits & CAvaInheritable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-829848"></a>

## FAvaTypeId::Invalid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 11 · function

```
FAvaTypeId FAvaTypeId::Invalid()
```

Возвращает результат FAvaTypeId с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FAvaTypeId(NAME_None)
```

<a id="sym-829849"></a>

## FAvaTypeId::FAvaTypeId

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 16 · function

```
FAvaTypeId::FAvaTypeId(FName InTypeName)
```

AST · строки 16–19

```
17 Инициализирует — : Name(InTypeName)
18 Пустое тело функции.
```

<a id="sym-829850"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 21 · function

```
uint32 GetTypeHash(FAvaTypeId InTypeId)
```

Возвращает результат GetTypeHash с аргументами InTypeId.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает GetTypeHash(InTypeId.Name)
```

<a id="sym-829851"></a>

## FAvaTypeId::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 26 · function

```
bool FAvaTypeId::operator ==(FAvaTypeId InOther) const
```

Результат определяет оператор == для левого операнда this->Name и правого операнда InOther.Name.

AST · строки 26–29

```
28 Возвращает this->Name == InOther.Name
```

<a id="sym-829852"></a>

## FAvaTypeId::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 31 · function

```
bool FAvaTypeId::IsValid() const
```

AST · строки 31–34

```
33 Возвращает !Name.IsNone()
```

<a id="sym-829853"></a>

## FAvaTypeId::ToName

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 36 · function

```
FName FAvaTypeId::ToName() const
```

AST · строки 36–39

```
38 Возвращает Name
```

<a id="sym-829854"></a>

## FAvaTypeId::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeId.h, строка 41 · function

```
FString FAvaTypeId::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Name.ToString()
```

<a id="sym-829855"></a>

## UE::AvaCore::CastSharedPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaTypeSharedPointer.h, строка 11 · function

```
TSharedPtr<InCastToType> UE::AvaCore::CastSharedPtr(const TSharedPtr<IAvaTypeCastable> & InSharedPtr)
```

AST · строки 11–21

```
13 Если (InSharedPtr.IsValid())
15   Если (InCastToType* CastToPtr = InSharedPtr->CastTo<InCastToType>())
17     Возвращает TSharedPtr<InCastToType>(InSharedPtr, CastToPtr)
20 Возвращает nullptr
```

<a id="sym-829856"></a>

## CAvaWorldProvider::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaWorldSubsystemUtils.h, строка 29 · prototype

```
decltype(OutWorld=InObject.GetWorld ()) CAvaWorldProvider::Requires(UWorld * & OutWorld,const T & InObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-829857"></a>

## FAvaWorldSubsystemUtils::GetWorldSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaWorldSubsystemUtils.h, строка 38 · function

```
InWorldSubsystemType * FAvaWorldSubsystemUtils::GetWorldSubsystem(const InWorldContextType * InWorldContext,bool bInGenerateErrors=false)
```

AST · строки 38–85

```
40 Если (TIsDerivedFrom<InWorldContextType, UObject>::Value)
42   Если (!IsValid(InWorldContext))
44     Если (bInGenerateErrors)
46       Вызывает ensureMsgf(IsValid(InWorldContext), TEXT("Invalid world context object when trying to get %s subsystem."), *InWorldSubsystemType::StaticClass()->GetName())
49     Возвращает nullptr
52 Иначе
54   Если (!InWorldContext)
56     Если (bInGenerateErrors)
58       Вызывает ensureMsgf(InWorldContext, TEXT("Invalid world context object when trying to get %s subsystem."), *InWorldSubsystemType::StaticClass()->GetName())
61     Возвращает nullptr
65 Объявляет — UWorld* World = InWorldContext->GetWorld();
67 Если (!IsValid(World))
69   Если (bInGenerateErrors)
71     Вызывает ensureMsgf(IsValid(World), TEXT("Invalid world when trying to get %s subsystem."), *InWorldSubsystemType::StaticClass()->GetName())
74   Возвращает nullptr
77 Объявляет — InWorldSubsystemType* Subsystem = World->GetSubsystem<InWorldSubsystemType>();
79 Если (!Subsystem && bInGenerateErrors)
81   Вызывает ensureMsgf(Subsystem, TEXT("Subsystem %s missing from world."), *InWorldSubsystemType::StaticClass()->GetName())
84 Возвращает Subsystem
```

<a id="sym-829858"></a>

## TAvaWorldSubsystemInterface::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaWorldSubsystemUtils.h, строка 93 · function

```
InWorldSubsystemType * TAvaWorldSubsystemInterface::Get(const InWorldContextType * InWorldContext,bool bInGenerateErrors=false)
```

AST · строки 93–96

```
95 Возвращает FAvaWorldSubsystemUtils::GetWorldSubsystem<InWorldSubsystemType, InWorldContextType>(InWorldContext, bInGenerateErrors)
```

<a id="sym-829859"></a>

## TAvaWorldSubsystemInterface::SupportsWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/Public/AvaWorldSubsystemUtils.h, строка 100 · function

```
bool TAvaWorldSubsystemInterface::SupportsWorldType(InWorldContextType * InWorldContext)
```

AST · строки 100–119

```
102 Если (TIsDerivedFrom<InWorldContextType, UObject>::Value)
104   Если (!IsValid(InWorldContext))
106     Возвращает false
109 Иначе
111   Если (!InWorldContext)
113     Возвращает false
117 Объявляет — UWorld* World = InWorldContext->GetWorld();
118 Возвращает GetDefault<InWorldSubsystemType>()->ShouldCreateSubsystem(World)
```

<a id="sym-829860"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaEditorTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
General Motion Design Editor unit test log
```

<a id="sym-829861"></a>

## FAvaEditorTestUtils::GetActorLocations

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 16 · prototype

```
TArray<FVector> FAvaEditorTestUtils::GetActorLocations(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0831.md#sym-830689)

<a id="sym-829862"></a>

## FAvaEditorTestUtils::SetActorLocations

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 17 · prototype

```
void FAvaEditorTestUtils::SetActorLocations(const TArray<AActor * > & InActors,const TArray<FVector> & InLocations)
```

[Разбор связанной реализации](symbols-0831.md#sym-830690)

<a id="sym-829863"></a>

## FAvaEditorTestUtils::GenerateRandomVectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 19 · prototype

```
TArray<FVector> FAvaEditorTestUtils::GenerateRandomVectors(int32 InVectorCount)
```

[Разбор связанной реализации](symbols-0831.md#sym-830691)

<a id="sym-829864"></a>

## FAvaEditorTestUtils::GetLowestAxisActorForCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 20 · prototype

```
int32 FAvaEditorTestUtils::GetLowestAxisActorForCamera(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830692)

<a id="sym-829865"></a>

## FAvaEditorTestUtils::GetHighestAxisActorForCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 21 · prototype

```
int32 FAvaEditorTestUtils::GetHighestAxisActorForCamera(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830693)

<a id="sym-829866"></a>

## FAvaEditorTestUtils::GetLowestAxisActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 22 · prototype

```
int32 FAvaEditorTestUtils::GetLowestAxisActor(const TArray<FVector> & InActorLocations,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830694)

<a id="sym-829867"></a>

## FAvaEditorTestUtils::GetHighestAxisActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 23 · prototype

```
int32 FAvaEditorTestUtils::GetHighestAxisActor(const TArray<FVector> & InActorLocations,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830695)

<a id="sym-829868"></a>

## FAvaEditorTestUtils::GetCenterAnchorLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 24 · prototype

```
FVector FAvaEditorTestUtils::GetCenterAnchorLocation(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830696)

<a id="sym-829869"></a>

## FAvaEditorTestUtils::GetExpectedAxisValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 25 · prototype

```
double FAvaEditorTestUtils::GetExpectedAxisValue(const FVector & InAnchorActorLocation,const FVector & InTargetActorLocation,double InCameraLocationX,int32 AlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830697)

<a id="sym-829870"></a>

## FAvaEditorTestUtils::GetRandomValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 28 · prototype

```
double FAvaEditorTestUtils::GetRandomValue(int32 InMinValue=-200,int32 InMaxValue=200)
```

[Разбор связанной реализации](symbols-0831.md#sym-830698)

<a id="sym-829871"></a>

## FAvaEditorTestUtils::CalculateTangentAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 29 · prototype

```
double FAvaEditorTestUtils::CalculateTangentAngle(double InCameraDepthLocation,const FVector & InActorLocation,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830699)

<a id="sym-829872"></a>

## FAvaEditorTestUtils::GetHighestTangentAngleActorIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 32 · prototype

```
int32 FAvaEditorTestUtils::GetHighestTangentAngleActorIndex(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InEdgeActorIndex,bool bInIsLowestAxisValue,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830700)

Комментарий исходника

```
@param bInIsLowestAxisValue defines wether we searching for the lowest or highest axis value
```

<a id="sym-829873"></a>

## FAvaEditorTestUtils::GetLowestTangentAngleActorIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Internal/Tests/Framework/AvaEditorTestUtils.h, строка 33 · prototype

```
int32 FAvaEditorTestUtils::GetLowestTangentAngleActorIndex(const TArray<FVector> & InActorLocations,const FVector & InCameraLocation,int32 InEdgeActorIndex,bool bInIsLowestAxisValue,int32 InAlignmentAxis)
```

[Разбор связанной реализации](symbols-0831.md#sym-830701)

<a id="sym-829874"></a>

## FAvaAdvancedRenamerExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 13 · function

```
void FAvaAdvancedRenamerExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 13–30

```
15 Вызывает FAvaEditorExtension::BindCommands(InCommandList)
17 Объявляет — const FAvaEditorCommands& AvaEditorCommands = FAvaEditorCommands::Get();
19 Вызывает InCommandList->MapAction( AvaEditorCommands.OpenAdvancedRenamerTool_SelectedActors, FExecuteAction::CreateSP(this, &FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SelectedActors), FCanExecuteAction::CreateSP(this, &FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_SelectedActors) )
25 Вызывает InCommandList->MapAction( AvaEditorCommands.OpenAdvancedRenamerTool_SharedClassActors, FExecuteAction::CreateSP(this, &FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SharedClassActors), FCanExecuteAction::CreateSP(this, &FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_ClassActors) )
```

<a id="sym-829875"></a>

## FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_SelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 32 · function

```
bool FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_SelectedActors() const
```

AST · строки 32–52

```
34 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
36 Если (SelectedActors.IsEmpty())
38   Возвращает false
41 Перебор — for (AActor* Actor : SelectedActors)
45   Если (IsValid(Actor))
47     Возвращает true
51 Возвращает false
```

<a id="sym-829876"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 54 · function

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SelectedActors() const
```

AST · строки 54–57

```
56 Вызывает OpenAdvancedRenamerTool(GetSelectedActors())
```

<a id="sym-829877"></a>

## FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_ClassActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 59 · function

```
bool FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_ClassActors() const
```

Возвращает результат CanOpenAdvancedRenamerTool_SelectedActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает CanOpenAdvancedRenamerTool_SelectedActors()
```

<a id="sym-829878"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SharedClassActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 65 · function

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SharedClassActors() const
```

AST · строки 65–71

```
67 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
68 Записывает в SelectedActors значение IAdvancedRenamerModule::Get().GetActorsSharingClassesInWorld(SelectedActors)
70 Вызывает OpenAdvancedRenamerTool(SelectedActors)
```

<a id="sym-829879"></a>

## FAvaAdvancedRenamerExtension::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 73 · function

```
TArray<AActor * > FAvaAdvancedRenamerExtension::GetSelectedActors() const
```

AST · строки 73–100

```
75 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
77 Если (!Editor)
79   Возвращает {}
82 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = Editor->GetToolkitHost();
84 Если (!ToolkitHost.IsValid())
86   Возвращает {}
89 Объявляет — USelection* ActorSelection = ToolkitHost->GetEditorModeManager().GetSelectedActors();
91 Если (!ActorSelection)
93   Возвращает {}
96 Объявляет — TArray<AActor*> SelectedActors;
97 Объявляет — int32 Count = ActorSelection->GetSelectedObjects<AActor>(SelectedActors);
99 Возвращает SelectedActors
```

<a id="sym-829880"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.cpp, строка 102 · function

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool(const TArray<AActor * > & InActors) const
```

AST · строки 102–115

```
104 Объявляет — TSharedPtr<SWidget> HostWindow;
106 Если (TSharedPtr<IAvaEditor> Editor = GetEditor())
108   Если (TSharedPtr<IToolkitHost> ToolkitHost = Editor->GetToolkitHost())
110     Записывает в HostWindow значение ToolkitHost->GetParentWidget()
114 Вызывает IAdvancedRenamerModule::Get().OpenAdvancedRenamerForActors(InActors, HostWindow)
```

<a id="sym-829881"></a>

## FAvaAdvancedRenamerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 14 · prototype

```
FAvaAdvancedRenamerExtension::UE_AVA_INHERITS(FAvaAdvancedRenamerExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-829882"></a>

## FAvaAdvancedRenamerExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 17 · prototype

```
void FAvaAdvancedRenamerExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0830.md#sym-829874)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-829883"></a>

## FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_SelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 21 · prototype

```
bool FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_SelectedActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829875)

<a id="sym-829884"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 23 · prototype

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SelectedActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829876)

<a id="sym-829885"></a>

## FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_ClassActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 25 · prototype

```
bool FAvaAdvancedRenamerExtension::CanOpenAdvancedRenamerTool_ClassActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829877)

<a id="sym-829886"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SharedClassActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 27 · prototype

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool_SharedClassActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829878)

<a id="sym-829887"></a>

## FAvaAdvancedRenamerExtension::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 29 · prototype

```
TArray<AActor * > FAvaAdvancedRenamerExtension::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829879)

<a id="sym-829888"></a>

## FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AdvancedRenamer/AvaAdvancedRenamerExtension.h, строка 31 · prototype

```
void FAvaAdvancedRenamerExtension::OpenAdvancedRenamerTool(const TArray<AActor * > & InActors) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829880)

<a id="sym-829889"></a>

## FAvaEditorActorUtils::GetActorsToEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 10 · function

```
void FAvaEditorActorUtils::GetActorsToEdit(TArray<AActor * > & InOutSelectedActors)
```

AST · строки 10–43

```
12 Если (GetDefault<UAvaEditorSettings>()->bAutoIncludeAttachedActorsInEditActions)
14   Объявляет — TSet<AActor*> SelectedActors(InOutSelectedActors);
15   Объявляет — TArray<AActor*> ActorsRemaining(InOutSelectedActors);
17   Цикл с условием — while (ActorsRemaining.Num() > 0)
19     Если (AActor* const Actor = ActorsRemaining.Pop())
21       Объявляет — TArray<AActor*> AttachedActors;
23       Вызывает Actor->GetAttachedActors(AttachedActors, true, true)
24       Вызывает ActorsRemaining.Append(AttachedActors)
26       Объявляет — const int32 Index = InOutSelectedActors.Find(Actor);
27       Вызывает check(Index != INDEX_NONE)
30       Вызывает Algo::Reverse(AttachedActors)
31       Перебор — for (AActor* const AttachedActor : AttachedActors)
34         Если (!SelectedActors.Contains(AttachedActor))
36           Вызывает SelectedActors.Add(AttachedActor)
37           Вызывает InOutSelectedActors.EmplaceAt(Index + 1, AttachedActor)
```

<a id="sym-829890"></a>

## FAvaEditorActorUtils::GetAttachedComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 45 · function

```
void FAvaEditorActorUtils::GetAttachedComponents(const USceneComponent * InParent,TSet<USceneComponent * > & OutAttachedComponents)
```

AST · строки 45–65

```
47 Если (!InParent)
49   Завершает вызов без значения
52 Объявляет — AActor* ParentOwner = InParent->GetOwner();
53 Объявляет — TArray<USceneComponent*> Children = InParent->GetAttachChildren();
55 Перебор — for (USceneComponent* Child : Children)
57   Если (Child->GetOwner() != ParentOwner)
59     Переходит к следующей итерации — continue;
62   Вызывает OutAttachedComponents.Add(Child)
63   Вызывает GetAttachedComponents(Child, OutAttachedComponents)
```

<a id="sym-829891"></a>

## FAvaEditorActorUtils::GetDirectlyAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 67 · function

```
void FAvaEditorActorUtils::GetDirectlyAttachedActors(const USceneComponent * InParent,TSet<AActor * > & OutAttachedActors)
```

AST · строки 67–88

```
69 Если (!InParent)
71   Завершает вызов без значения
74 Объявляет — AActor* ParentOwner = InParent->GetOwner();
75 Объявляет — TArray<USceneComponent*> Children = InParent->GetAttachChildren();
77 Перебор — for (USceneComponent* Child : Children)
79   Объявляет — AActor* ChildOwner = Child->GetOwner();
81   Если (ChildOwner == ParentOwner)
83     Переходит к следующей итерации — continue;
86   Вызывает OutAttachedActors.Add(ChildOwner)
```

<a id="sym-829892"></a>

## FAvaEditorActorUtils::GetAllAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 90 · function

```
void FAvaEditorActorUtils::GetAllAttachedActors(const USceneComponent * InParent,TSet<AActor * > & OutAttachedActors)
```

AST · строки 90–100

```
92 Объявляет — TSet<USceneComponent*> SceneComponents;
93 Вызывает SceneComponents.Add(const_cast<USceneComponent*>(InParent))
94 Вызывает GetAttachedComponents(InParent, SceneComponents)
96 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
98   Вызывает GetDirectlyAttachedActors(SceneComponent, OutAttachedActors)
```

<a id="sym-829893"></a>

## UE::AvaEditor::Private::IsComponentChildOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 104 · function

```
bool UE::AvaEditor::Private::IsComponentChildOf(const USceneComponent * InSceneComponent,const USceneComponent * InPossibleParent)
```

AST · строки 104–129

```
106 Если (!InSceneComponent || !InPossibleParent)
108   Возвращает false
111 Если (InSceneComponent == InPossibleParent)
113   Возвращает true
116 Объявляет — USceneComponent* ActualParent = InSceneComponent->GetAttachParent();
118 Если (!ActualParent)
120   Возвращает false
123 Если (ActualParent == InPossibleParent)
125   Возвращает true
128 Возвращает IsComponentChildOf(ActualParent, InPossibleParent)
```

<a id="sym-829894"></a>

## FAvaEditorActorUtils::GetDirectlyAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 132 · function

```
void FAvaEditorActorUtils::GetDirectlyAttachedActors(const TSet<USceneComponent * > & InComponentList,TSet<AActor * > & OutAttachedActors)
```

AST · строки 132–138

```
134 Перебор — for (USceneComponent* Component : InComponentList)
136   Вызывает GetDirectlyAttachedActors(Component, OutAttachedActors)
```

<a id="sym-829895"></a>

## FAvaEditorActorUtils::GetAllAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.cpp, строка 140 · function

```
void FAvaEditorActorUtils::GetAllAttachedActors(const TSet<USceneComponent * > & InComponentList,TSet<AActor * > & OutAttachedActors)
```

AST · строки 140–169

```
142 Перебор — for (USceneComponent* Component : InComponentList)
144   Объявляет — bool bIsChild = false;
148   Перебор — for (USceneComponent* ComponentInner : InComponentList)
150     Если (ComponentInner == Component)
152       Переходит к следующей итерации — continue;
155     Если (UE::AvaEditor::Private::IsComponentChildOf(Component, ComponentInner))
157       Записывает в bIsChild значение true
158       Выходит из ближайшего цикла или switch — break;
162   Если (bIsChild)
164     Переходит к следующей итерации — continue;
167   Вызывает GetAllAttachedActors(Component, OutAttachedActors)
```

<a id="sym-829896"></a>

## FAvaEditorActorUtils::GetActorsToEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 14 · prototype

```
void FAvaEditorActorUtils::GetActorsToEdit(TArray<AActor * > & InOutSelectedActors)
```

[Разбор связанной реализации](symbols-0830.md#sym-829889)

<a id="sym-829897"></a>

## FAvaEditorActorUtils::GetAttachedComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 17 · prototype

```
void FAvaEditorActorUtils::GetAttachedComponents(const USceneComponent * InParent,TSet<USceneComponent * > & OutAttachedComponents)
```

[Разбор связанной реализации](symbols-0830.md#sym-829890)

Комментарий исходника

```
Fills the OutAttachedComponents array with all the components attached to the given component within the same actor.
```

<a id="sym-829898"></a>

## FAvaEditorActorUtils::GetDirectlyAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 20 · prototype

```
void FAvaEditorActorUtils::GetDirectlyAttachedActors(const USceneComponent * InParent,TSet<AActor * > & OutAttachedActors)
```

[Разбор связанной реализации](symbols-0830.md#sym-829891)

Комментарий исходника

```
Returns the actors directly attached to this component.
```

<a id="sym-829899"></a>

## FAvaEditorActorUtils::GetAllAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 23 · prototype

```
void FAvaEditorActorUtils::GetAllAttachedActors(const USceneComponent * InParent,TSet<AActor * > & OutAttachedActors)
```

[Разбор связанной реализации](symbols-0830.md#sym-829892)

Комментарий исходника

```
Returns all the actors attached directly or indirectly to this component.
```

<a id="sym-829900"></a>

## FAvaEditorActorUtils::GetDirectlyAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 26 · prototype

```
void FAvaEditorActorUtils::GetDirectlyAttachedActors(const TSet<USceneComponent * > & InComponentList,TSet<AActor * > & OutAttachedActors)
```

[Разбор связанной реализации](symbols-0830.md#sym-829894)

Комментарий исходника

```
Returns all actors attached directly to the given components.
```

<a id="sym-829901"></a>

## FAvaEditorActorUtils::GetAllAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorActorUtils.h, строка 29 · prototype

```
void FAvaEditorActorUtils::GetAllAttachedActors(const TSet<USceneComponent * > & InComponentList,TSet<AActor * > & OutAttachedActors)
```

[Разбор связанной реализации](symbols-0830.md#sym-829895)

Комментарий исходника

```
Returns all actors attached to these components directly or indirectly.
```

<a id="sym-829902"></a>

## FAvaEditorCommands::FAvaEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 11 · function

```
FAvaEditorCommands::FAvaEditorCommands()
```

AST · строки 11–18

```
12 Инициализирует — : TCommands<FAvaEditorCommands>(TEXT("AvaEditor") , LOCTEXT("MotionDesignEditor", "Motion Design Editor") , NAME_None , FAvaEditorStyle::Get().GetStyleSetName() )
17 Пустое тело функции.
```

<a id="sym-829903"></a>

## FAvaEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 20 · function

```
void FAvaEditorCommands::RegisterCommands()
```

AST · строки 20–27

```
22 Вызывает RegisterViewportCommands()
23 Вызывает RegisterPivotCommands()
24 Вызывает RegisterToolsCommands()
25 Вызывает RegisterAdvancedRenamerCommands()
26 Вызывает RegisterClonerEffectorCommands()
```

<a id="sym-829904"></a>

## FAvaEditorCommands::RegisterViewportCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 29 · function

```
void FAvaEditorCommands::RegisterViewportCommands()
```

AST · строки 29–54

```
31 Вызывает UI_COMMAND(SwitchViewports , "Switch Viewports" , "Switch between the Camera Viewport and the 3D Viewport." , EUserInterfaceActionType::ToggleButton , FInputChord(EKeys::C))
37 Вызывает UI_COMMAND(SetMotionDesignViewportType , "Motion Design Viewport" , "Viewport layout to view a fixed camera in an Motion Design Scene" , EUserInterfaceActionType::RadioButton , FInputChord())
43 Вызывает UI_COMMAND(GroupActors , "Group Actors" , "Groups the selected actors under a Null Actor." , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::G))
49 Вызывает UI_COMMAND(UngroupActors , "Ungroup Actors" , "Ungroups the selected null actors." , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::G))
```

<a id="sym-829905"></a>

## FAvaEditorCommands::RegisterPivotCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 56 · function

```
void FAvaEditorCommands::RegisterPivotCommands()
```

AST с фрагментами · строки 56–273

```
58 Вызывает UI_COMMAND(PivotTopLeftActor , "Set Pivot Top Left (Actor)" , "Moves the pivot of the currently selected actor(s) to the top left of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSeven, EModifierKey::Alt))
64 Вызывает UI_COMMAND(PivotTopMiddleActor , "Set Pivot Top (Actor)" , "Moves the pivot of the currently selected actor(s) to the top middle of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadEight, EModifierKey::Alt))
70 Вызывает UI_COMMAND(PivotTopRightActor , "Set Pivot Top Right (Actor)" , "Moves the pivot of the currently selected actor(s) to the top right of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadNine, EModifierKey::Alt))
76 Вызывает UI_COMMAND(PivotMiddleLeftActor , "Set Pivot Middle Left (Actor)" , "Moves the pivot of the currently selected actor(s) to the middle left of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFour, EModifierKey::Alt))
82 Вызывает UI_COMMAND(PivotCenterActor , "Set Pivot Center (Actor)" , "Moves the pivot of the currently selected actor(s) to the center of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFive, EModifierKey::Alt))
88 Вызывает UI_COMMAND(PivotMiddleRightActor , "Set Pivot Middle Right (Actor)" , "Moves the pivot of the currently selected actor(s) to the middle right of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSix, EModifierKey::Alt))
94 Вызывает UI_COMMAND(PivotBottomLeftActor , "Set Pivot Bottom Left (Actor)" , "Moves the pivot of the currently selected actor(s) to the bottom left of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadOne, EModifierKey::Alt))
100 Вызывает UI_COMMAND(PivotBottomMiddleActor , "Set Pivot Bottom Middle (Actor)" , "Moves the pivot of the currently selected actor(s) to the bottom middle of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadTwo, EModifierKey::Alt))
106 Вызывает UI_COMMAND(PivotBottomRightActor , "Set Pivot Bottom Right (Actor)" , "Moves the pivot of the currently selected actor(s) to the bottom right of the actor." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadThree, EModifierKey::Alt))
112 Вызывает UI_COMMAND(PivotDepthFrontActor , "Set Pivot Front (Depth, Actor)" , "Moves the pivot of the currently selected actor(s) to the front of the actor (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Divide, EModifierKey::Alt))
118 Вызывает UI_COMMAND(PivotDepthMiddleActor , "Set Pivot Middle (Depth, Actor)" , "Moves the pivot of the currently selected actor(s) to the middle of the actor (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Multiply, EModifierKey::Alt))
124 Вызывает UI_COMMAND(PivotDepthBackActor , "Set Pivot Back (Depth, Actor)" , "Moves the pivot of the currently selected actor(s) to the back of the actor (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Subtract, EModifierKey::Alt))
130 Вызывает UI_COMMAND(PivotTopLeftActorAndChildren , "Set Pivot Top Left (Actor)" , "Moves the pivot of the currently selected actor(s) to the top left of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSeven, EModifierKey::Control))
136 Вызывает UI_COMMAND(PivotTopMiddleActorAndChildren , "Set Pivot Top (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the top middle of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadEight, EModifierKey::Control))
142 Вызывает UI_COMMAND(PivotTopRightActorAndChildren , "Set Pivot Top Right (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the top right of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadNine, EModifierKey::Control))
148 Вызывает UI_COMMAND(PivotMiddleLeftActorAndChildren , "Set Pivot Middle Left (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the middle left of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFour, EModifierKey::Control))
154 Вызывает UI_COMMAND(PivotCenterActorAndChildren , "Set Pivot Center (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the center of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFive, EModifierKey::Control))
160 Вызывает UI_COMMAND(PivotMiddleRightActorAndChildren , "Set Pivot Middle Right (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the middle right of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSix, EModifierKey::Control))
166 Вызывает UI_COMMAND(PivotBottomLeftActorAndChildren , "Set Pivot Bottom Left (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the bottom left of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadOne, EModifierKey::Control))
172 Вызывает UI_COMMAND(PivotBottomMiddleActorAndChildren , "Set Pivot Bottom Middle (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the bottom middle of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadTwo, EModifierKey::Control))
178 Вызывает UI_COMMAND(PivotBottomRightActorAndChildren , "Set Pivot Bottom Right (Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the bottom right of the actor and its children." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadThree, EModifierKey::Control))
184 Вызывает UI_COMMAND(PivotDepthFrontActorAndChildren , "Set Pivot Front (Depth, Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the front of the actor and its children (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Divide, EModifierKey::Control))
190 Вызывает UI_COMMAND(PivotDepthMiddleActorAndChildren , "Set Pivot Middle (Depth, Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the middle of the actor and its children (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Multiply, EModifierKey::Control))
196 Вызывает UI_COMMAND(PivotDepthBackActorAndChildren , "Set Pivot Back (Depth, Actor and Children)" , "Moves the pivot of the currently selected actor(s) to the back of the actor and its children (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Subtract, EModifierKey::Control))
202 Вызывает UI_COMMAND(PivotTopLeftSelection , "Set Pivot Top Left (Selection)" , "Moves the pivot of the currently selected actor(s) to the top left of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSeven))
208 Вызывает UI_COMMAND(PivotTopMiddleSelection , "Set Pivot Top (Selection)" , "Moves the pivot of the currently selected actor(s) to the top middle of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadEight))
214 Вызывает UI_COMMAND(PivotTopRightSelection , "Set Pivot Top Right (Selection)" , "Moves the pivot of the currently selected actor(s) to the top right of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadNine))
220 Вызывает UI_COMMAND(PivotMiddleLeftSelection , "Set Pivot Middle Left (Selection)" , "Moves the pivot of the currently selected actor(s) to the middle left of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFour))
226 Вызывает UI_COMMAND(PivotCenterSelection , "Set Pivot Center (Selection)" , "Moves the pivot of the currently selected actor(s) to the center of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadFive))
232 Вызывает UI_COMMAND(PivotMiddleRightSelection , "Set Pivot Middle Right (Selection)" , "Moves the pivot of the currently selected actor(s) to the middle right of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadSix))
238 Вызывает UI_COMMAND(PivotBottomLeftSelection , "Set Pivot Bottom Left (Selection)" , "Moves the pivot of the currently selected actor(s) to the bottom left of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadOne))
244 Вызывает UI_COMMAND(PivotBottomMiddleSelection , "Set Pivot Bottom Middle (Selection)" , "Moves the pivot of the currently selected actor(s) to the bottom middle of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadTwo))
250 Вызывает UI_COMMAND(PivotBottomRightSelection , "Set Pivot Bottom Right (Selection)" , "Moves the pivot of the currently selected actor(s) to the bottom right of the combined selected actor and children bounds." , EUserInterfaceActionType::Button , FInputChord(EKeys::NumPadThree))
256 Вызывает UI_COMMAND(PivotDepthFrontSelection , "Set Pivot Front (Depth, Selection)" , "Moves the pivot of the currently selected actor(s) to the front of the combined selected actor and children bounds (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Divide))
262 Вызывает UI_COMMAND(PivotDepthMiddleSelection , "Set Pivot Middle (Depth, Selection)" , "Moves the pivot of the currently selected actor(s) to the middle of the combined selected actor and children bounds (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Multiply))
268 Вызывает UI_COMMAND(PivotDepthBackSelection , "Set Pivot Back (Depth, Selection)" , "Moves the pivot of the currently selected actor(s) to the back of the combined selected actor and children bounds (depth only)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Subtract))
```

<a id="sym-829906"></a>

## FAvaEditorCommands::RegisterToolsCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 275 · function

```
void FAvaEditorCommands::RegisterToolsCommands()
```

AST · строки 275–416

```
277 Вызывает UI_COMMAND(StaticMeshToolsCategory , "Meshes" , "Tools for creating static meshes in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
283 Вызывает UI_COMMAND(CameraToolsCategory , "Cameras" , "Tools for creating camera and cinematic actors in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
289 Вызывает UI_COMMAND(LightsToolsCategory , "Lights" , "Tools for creating lights in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
295 Вызывает UI_COMMAND(CubeTool , "Cube" , "Create a cube actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
301 Вызывает UI_COMMAND(SphereTool , "Sphere" , "Create a sphere actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
307 Вызывает UI_COMMAND(CylinderTool , "Cylinder" , "Create a cylinder actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
313 Вызывает UI_COMMAND(ConeTool , "Cone" , "Create a cone actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
319 Вызывает UI_COMMAND(PlaneTool , "Plane" , "Create a plane actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
325 Вызывает UI_COMMAND(CycloramaTool , "Cyclorama" , "Create a cyclorama actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
331 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , MediaPlateTool , TEXT("MediaPlateTool") , LOCTEXT("MediaPlateTool", "Media Plate") , LOCTEXT("MediaPlateTool_Tooltip", "Create a Media Plate actor in the viewport.") , FSlateIconFinder::FindIconForClass(AMediaPlate::StaticClass()) , EUserInterfaceActionType::ToggleButton , FInputChord() )
341 Вызывает UI_COMMAND(CameraTool , "Camera" , "Create a camera actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
347 Вызывает UI_COMMAND(CineCameraTool , "Cine Camera" , "Create a cine camera actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
353 Вызывает UI_COMMAND(CameraRigCraneTool , "Camera Rig Crane" , "Create a camera rig crane actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
359 Вызывает UI_COMMAND(CameraRigRailTool , "Camera Rig Rail" , "Create a camera rig rail actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
365 Вызывает UI_COMMAND(CameraShakeSourceTool , "Camera Shake Source" , "Create a camera shake source actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
371 Вызывает UI_COMMAND(AvaPostProcessVolumeTool , "Ava Post Process Volume" , "Create a Motion Design post process volume in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
377 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , TickerTool , TEXT("TickerTool") , LOCTEXT("TickerTool", "Ticker") , LOCTEXT("TickerTool_Tooltip", "Create a Motion Design Ticker actor in the viewport.") , FSlateIconFinder::FindIconForClass(AActor::StaticClass()) , EUserInterfaceActionType::ToggleButton , FInputChord() )
387 Вызывает UI_COMMAND(PointLightTool , "Point Light" , "Create a point light actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
393 Вызывает UI_COMMAND(DirectionalLightTool , "Directional Light" , "Create a directional light actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
399 Вызывает UI_COMMAND(SpotLightTool , "Spot Light" , "Create a spot light actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
405 Вызывает UI_COMMAND(RectLightTool , "Rect Light" , "Create a rect light actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
411 Вызывает UI_COMMAND(SkyLightTool , "Sky Light" , "Create a sky light actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-829907"></a>

## FAvaEditorCommands::RegisterAdvancedRenamerCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 418 · function

```
void FAvaEditorCommands::RegisterAdvancedRenamerCommands()
```

AST с фрагментами · строки 418–431

```
420 Вызывает UI_COMMAND(OpenAdvancedRenamerTool_SelectedActors , "Rename Selected Actors" , "Opens the Advanced Renamer Panel to rename all selected actors." , EUserInterfaceActionType::Button , FInputChord())
426 Вызывает UI_COMMAND(OpenAdvancedRenamerTool_SharedClassActors , "Rename Actors of Selected Actor Classes" , "Opens the Advanced Renamer Panel to rename all actors sharing a class with any selected actor." , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-829908"></a>

## FAvaEditorCommands::RegisterClonerEffectorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.cpp, строка 433 · function

```
void FAvaEditorCommands::RegisterClonerEffectorCommands()
```

AST с фрагментами · строки 433–464

```
435 Вызывает UI_COMMAND(DisableEffectors , "Disable Effectors" , "Disable effectors on the selected actors in the level" , EUserInterfaceActionType::Button , FInputChord(EKeys::E, EModifierKey::Alt))
441 Вызывает UI_COMMAND(EnableEffectors , "Enable Effectors" , "Enable effectors on the selected actors in the level" , EUserInterfaceActionType::Button , FInputChord(EKeys::E, EModifierKey::Shift))
447 Вызывает UI_COMMAND(DisableCloners , "Disable Cloners" , "Disable cloners on the selected actors in the level" , EUserInterfaceActionType::Button , FInputChord(EKeys::C, EModifierKey::Alt))
453 Вызывает UI_COMMAND(EnableCloners , "Enable Cloners" , "Enable cloners on the selected actors in the level" , EUserInterfaceActionType::Button , FInputChord(EKeys::C, EModifierKey::Shift))
459 Вызывает UI_COMMAND(CreateCloner , "Create Cloner" , "Create new cloner with selected actors in the level" , EUserInterfaceActionType::Button , FInputChord(EKeys::C, EModifierKey::Control | EModifierKey::Alt))
```

<a id="sym-829909"></a>

## FAvaEditorCommands::FAvaEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 10 · prototype

```
FAvaEditorCommands::FAvaEditorCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829902)

<a id="sym-829910"></a>

## FAvaEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 12 · prototype

```
void FAvaEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829903)

<a id="sym-829911"></a>

## FAvaEditorCommands::RegisterViewportCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 14 · prototype

```
void FAvaEditorCommands::RegisterViewportCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829904)

<a id="sym-829912"></a>

## FAvaEditorCommands::RegisterPivotCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 15 · prototype

```
void FAvaEditorCommands::RegisterPivotCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829905)

<a id="sym-829913"></a>

## FAvaEditorCommands::RegisterToolsCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 16 · prototype

```
void FAvaEditorCommands::RegisterToolsCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829906)

<a id="sym-829914"></a>

## FAvaEditorCommands::RegisterAdvancedRenamerCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 17 · prototype

```
void FAvaEditorCommands::RegisterAdvancedRenamerCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829907)

<a id="sym-829915"></a>

## FAvaEditorCommands::RegisterClonerEffectorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorCommands.h, строка 18 · prototype

```
void FAvaEditorCommands::RegisterClonerEffectorCommands()
```

[Разбор связанной реализации](symbols-0830.md#sym-829908)

<a id="sym-829916"></a>

## FAvaLevelEditorIntegration::BuildEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorIntegration.cpp, строка 23 · function

```
TSharedRef<IAvaEditor> FAvaLevelEditorIntegration::BuildEditor()
```

AST · строки 23–44

```
25 Возвращает FAvaLevelEditorBuilder() .SetIdentifier(TEXT("FAvaLevelEditorIntegration::BuildEditor")) .SetProvider<FAvaEditorProvider>() .AddExtension<FAvaSelectionProviderExtension>() .AddExtension<FAvaOutlinerExtension>() .AddExtension<FAvaSequencerExtension, FAvaLevelSequencerExtension>() .AddExtension<FAvaDetailsExtension>() .AddExtension<FAvaOperatorStackExtension>() .AddExtension<FAvaRCExtension>() .AddExtension<FAvaViewportExtension, FAvaLevelViewportExtension>() .AddExtension<FAvaInteractiveToolsExtension>() .AddExtension<FAvaLevelMaterialDesignerExtension>() .AddExtension<FAvaSceneExtension>() .AddExtension<FAvaSceneRigExtension>() .AddExtension<FAvaTransitionExtension>() .AddExtension<FAvaAdvancedRenamerExtension>() .AddExtension<FAvaComponentVisualizerExtension>() .AddExtension<FAvaClonerEffectorExtension>() .Build()
```

<a id="sym-829917"></a>

## FAvaLevelEditorIntegration::BuildEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorIntegration.h, строка 11 · prototype

```
TSharedRef<IAvaEditor> FAvaLevelEditorIntegration::BuildEditor()
```

[Разбор связанной реализации](symbols-0830.md#sym-829916)

<a id="sym-829918"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(AvaLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-829919"></a>

## FAvaViewportColorPickerLightAdapter::GetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 56 · function

```
bool FAvaViewportColorPickerLightAdapter::GetColorData(const AActor & InActor,FAvaColorChangeData & OutColorData) const
```

AST · строки 56–64

```
58 Если (const ULightComponentBase* Component = InActor.FindComponentByClass<ULightComponentBase>())
60   Записывает в OutColorData значение { EAvaColorStyle::Solid, Component->GetLightColor(), FLinearColor::Black, /* bIsUnlit */ false }
61   Возвращает true
63 Возвращает false
```

<a id="sym-829920"></a>

## FAvaViewportColorPickerLightAdapter::SetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 66 · function

```
void FAvaViewportColorPickerLightAdapter::SetColorData(AActor & InActor,const FAvaColorChangeData & InColorData) const
```

AST · строки 66–83

```
68 Если (ULightComponentBase* Component = InActor.FindComponentByClass<ULightComponentBase>())
70   Объявляет — FProperty* LightColorProperty = Component->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULightComponentBase, LightColor));
72   Вызывает Component->PreEditChange(LightColorProperty)
74   Записывает в Component->LightColor значение InColorData.PrimaryColor.ToFColorSRGB()
76   Объявляет — FPropertyChangedEvent PropertyChangedEvent = { LightColorProperty, EPropertyChangeType::Interactive };
81   Вызывает Component->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-829921"></a>

## FAvaEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 94 · function

```
void FAvaEditorModule::StartupModule()
```

AST · строки 94–120

```
96 Вызывает FAvaEditorCommands::Register()
99 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvaEditorModule::PostEngineInit)
100 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FAvaEditorModule::PreExit)
102 Вызывает RegisterAssetTools()
103 Вызывает RegisterCustomLayouts()
106 Объявляет — using namespace UE::AvaEditor::Private;
109 Вызывает IAvaOutlinerModule::Get().RegisterOverriddenIcon<FAvaOutlinerActor, FAvaOutlinerObjectIconCustomization>(AAvaShapeActor::StaticClass()) .SetOverriddenIcon(FOnGetOverriddenObjectIcon::CreateStatic(&FAvaEditorModule::GetOutlinerShapeActorIcon))
112 Вызывает IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaOutlinerSVGActorContextMenu::OnExtendOutlinerContextMenu)
116 Вызывает FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter<ALight, FAvaViewportColorPickerLightAdapter>()
117 Вызывает FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter<ASkyLight, FAvaViewportColorPickerLightAdapter>()
119 Вызывает UAvaSceneRigSubsystem::RegisterSupportedActorClasses(DefaultSceneRigActorClasses())
```

<a id="sym-829922"></a>

## FAvaEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 122 · function

```
void FAvaEditorModule::ShutdownModule()
```

AST · строки 122–146

```
124 Вызывает FAvaEditorCommands::Unregister()
126 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
127 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
129 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
131   Вызывает AssetRegistry->OnKnownGathersComplete().Remove(OnKnownGathersCompleteHandle)
132   Вызывает OnKnownGathersCompleteHandle.Reset()
135 Если (UObjectInitialized() && !IsEngineExitRequested())
137   Вызывает UnregisterCustomLayouts()
139   Если (IAvaOutlinerModule::IsLoaded())
141     Вызывает IAvaOutlinerModule::Get().UnregisterOverriddenIcon<FAvaOutlinerActor>(AAvaShapeActor::StaticClass()->GetFName())
144   Вызывает UAvaSceneRigSubsystem::UnregisterSupportedActorClasses(DefaultSceneRigActorClasses())
```

<a id="sym-829923"></a>

## FAvaEditorModule::CreateAvaLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 148 · function

```
void FAvaEditorModule::CreateAvaLevelEditor()
```

AST · строки 148–151

```
150 Записывает в AvaLevelEditor значение FAvaLevelEditorIntegration::BuildEditor()
```

<a id="sym-829924"></a>

## FAvaEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 153 · function

```
void FAvaEditorModule::PostEngineInit()
```

AST · строки 153–175

```
155 Вызывает CreateAvaLevelEditor()
157 Если (FSlateApplication::IsInitialized())
159   Вызывает RegisterPropertyEditorCategories()
161   Если (IAssetRegistry* AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet())
164     Если (AssetRegistry->IsGathering())
166       Записывает в OnKnownGathersCompleteHandle значение AssetRegistry->OnKnownGathersComplete().AddRaw(this, &FAvaEditorModule::RegisterLevelTemplates)
169     Иначе
171       Вызывает RegisterLevelTemplates()
```

<a id="sym-829925"></a>

## FAvaEditorModule::PreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 177 · function

```
void FAvaEditorModule::PreExit()
```

Передаёт управление AvaLevelEditor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает AvaLevelEditor.Reset()
```

<a id="sym-829926"></a>

## FAvaEditorModule::GetOutlinerShapeActorIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 182 · function

```
FSlateIcon FAvaEditorModule::GetOutlinerShapeActorIcon(TSharedPtr<const FAvaOutlinerItem> InItem)
```

AST · строки 182–201

```
184 Если (!InItem.IsValid())
186   Возвращает FSlateIcon()
189 Если (const FAvaOutlinerActor* ActorItem = InItem->CastTo<FAvaOutlinerActor>())
191   Если (const AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(ActorItem->GetActor()))
193     Если (const UAvaShapeDynamicMeshBase* DynamicMesh = ShapeActor->GetDynamicMesh())
195       Возвращает FSlateIconFinder::FindIconForClass(DynamicMesh->GetClass())
200 Возвращает FSlateIcon()
```

<a id="sym-829927"></a>

## FAvaEditorModule::RegisterAssetTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 203 · function

```
void FAvaEditorModule::RegisterAssetTools()
```

AST · строки 203–210

```
205 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
207 Вызывает AssetTools.RegisterAdvancedAssetCategory(TEXT("MotionDesignCategory") , LOCTEXT("MotionDesignCategoryName", "Motion Design"))
```

<a id="sym-829928"></a>

## FAvaEditorModule::RegisterPropertyEditorCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 212 · function

```
void FAvaEditorModule::RegisterPropertyEditorCategories()
```

AST · строки 212–285

```
214 Объявляет — static const FName PropertyEditor("PropertyEditor");
215 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
217 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Object", "General", LOCTEXT("General", "General"));
218 Вызывает Section->AddCategory("Transform")
219 Вызывает Section->AddCategory("TransformCommon")
220 Вызывает Section->AddCategory("Mobility")
222 Записывает в Section значение PropertyModule.FindOrCreateSection("Actor", "General", LOCTEXT("General", "General"))
223 Вызывает Section->AddCategory("Transform")
224 Вызывает Section->AddCategory("TransformCommon")
225 Вызывает Section->AddCategory("Mobility")
229 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaShapeActor", "Shape", LOCTEXT("Shape", "Shape"))
230 Вызывает Section->AddCategory("Shape")
232 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaShapeActor", "Material", LOCTEXT("Material", "Material"))
233 Вызывает Section->AddCategory("Material")
235 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaShapeActor", "DynamicMesh", LOCTEXT("DynamicMesh", "Dynamic Mesh"))
236 Вызывает Section->AddCategory("DynamicMeshComponent")
238 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaShapeActor", "Rendering", LOCTEXT("Rendering", "Rendering"))
239 Вызывает Section->AddCategory("Rendering")
240 Вызывает Section->RemoveCategory("Lighting")
241 Вызывает Section->RemoveCategory("VirtualTexture")
242 Вызывает Section->RemoveCategory("MaterialParameters")
243 Вызывает Section->RemoveCategory("TextureStreaming")
245 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaShapeActor", "Lighting", LOCTEXT("Lighting", "Lighting"))
246 Вызывает Section->AddCategory("Lighting")
251 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Text", LOCTEXT("Text", "Text"))
252 Вызывает Section->AddCategory("Text")
253 Вызывает Section->AddCategory("TextAnimation")
255 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Lighting", LOCTEXT("Lighting", "Lighting"))
256 Вызывает Section->AddCategory("Lighting")
258 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Rendering", LOCTEXT("Rendering", "Rendering"))
259 Вызывает Section->AddCategory("Rendering")
261 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Style", LOCTEXT("Style", "Style"))
262 Вызывает Section->AddCategory("Style")
263 Вызывает Section->AddCategory("Materials")
265 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Geometry", LOCTEXT("Geometry", "Geometry"))
266 Вызывает Section->AddCategory("Geometry")
268 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTextActor", "Layout", LOCTEXT("Layout", "Layout"))
269 Вызывает Section->AddCategory("Layout")
274 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaCineCameraActor", "Camera", LOCTEXT("Camera", "Camera"))
275 Вызывает Section->AddCategory("Camera")
276 Вызывает Section->AddCategory("CameraOptions")
277 Вызывает Section->AddCategory("CurrentCameraSettings")
282 Записывает в Section значение PropertyModule.FindOrCreateSection("AvaTickerComponent", "Ticker", LOCTEXT("Ticker", "Ticker"))
283 Вызывает Section->AddCategory("Ticker")
```

<a id="sym-829929"></a>

## FAvaEditorModule::RegisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 287 · function

```
void FAvaEditorModule::RegisterCustomLayouts()
```

AST · строки 287–311

```
289 Объявляет — static FName PropertyEditor("PropertyEditor");
291 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
294 Вызывает PropertyModule.RegisterCustomClassLayout(AAvaShapeActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FAvaCategoryHiderCustomization::MakeInstance))
296 Вызывает PropertyModule.RegisterCustomClassLayout(UAvaShapeDynamicMeshBase::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FAvaMeshesDetailCustomization::MakeInstance))
299 Вызывает PropertyModule.RegisterCustomClassLayout(UAvaSceneSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FAvaSceneSettingsCustomization::MakeDefaultInstance))
302 Объявляет — const TSharedRef<FAvaVectorPropertyTypeIdentifier> VectorPropertyTypeIdentifier = MakeShared<FAvaVectorPropertyTypeIdentifier>();
304 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("Vector"), FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FAvaVectorPropertyTypeCustomization::MakeInstance), VectorPropertyTypeIdentifier)
306 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("Vector2D"), FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FAvaVectorPropertyTypeCustomization::MakeInstance), VectorPropertyTypeIdentifier)
309 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAvaViewportQualitySettings::StaticStruct()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaViewportQualitySettingsPropertyTypeCustomization::MakeInstance))
```

<a id="sym-829930"></a>

## FAvaEditorModule::UnregisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 313 · function

```
void FAvaEditorModule::UnregisterCustomLayouts()
```

AST · строки 313–335

```
315 Объявляет — static FName PropertyEditor("PropertyEditor");
317 Если (FModuleManager::Get().IsModuleLoaded(PropertyEditor))
319   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
322   Вызывает PropertyModule.UnregisterCustomClassLayout(AActor::StaticClass()->GetFName())
323   Вызывает PropertyModule.UnregisterCustomClassLayout(AAvaShapeActor::StaticClass()->GetFName())
324   Вызывает PropertyModule.UnregisterCustomClassLayout(UAvaShapeDynamicMeshBase::StaticClass()->GetFName())
326   Вызывает PropertyModule.UnregisterCustomClassLayout(UAvaSceneSettings::StaticClass()->GetFName())
328   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(UMaterialInterface::StaticClass()->GetFName())
330   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("Vector"))
331   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("Vector2D"))
333   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAvaViewportQualitySettings::StaticStruct()->GetFName())
```

<a id="sym-829931"></a>

## FAvaEditorModule::RegisterLevelTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 337 · function

```
void FAvaEditorModule::RegisterLevelTemplates()
```

AST · строки 337–412

```
339 Если (GUnrealEd)
342   Если (!GUnrealEd->IsTemplateMap(UE::AvaEditor::Private::DefaultLevelPath))
344     Объявляет — FTemplateMapInfo MapTemplate;
345     Записывает в MapTemplate.Category значение TEXT("Motion Design")
346     Записывает в MapTemplate.DisplayName значение LOCTEXT("Map Template", "Motion Design")
347     Записывает в MapTemplate.ThumbnailTexture значение UE::AvaEditor::Private::DefaultLevelThumbnailPath
348     Записывает в MapTemplate.Map значение UE::AvaEditor::Private::DefaultLevelPath
350     Вызывает GUnrealEd->AppendTemplateMaps({ MapTemplate })
353   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
354   Если (AssetRegistry)
356     Объявляет — TArray<FString> LevelTemplatePaths;
357     Вызывает AssetRegistry->GetSubPaths(UE::AvaEditor::Private::LevelTemplatesPath, LevelTemplatePaths, false)
359     Объявляет — TArray<FTemplateMapInfo> TemplateMaps;
361     Перебор — for (const FString& LevelTemplatePath : LevelTemplatePaths)
363       Объявляет — FString LevelTemplateName = FPaths::GetPathLeaf(LevelTemplatePath);
365       Объявляет — TArray<FAssetData> LevelTemplateAssetData;
366       Если (AssetRegistry->GetAssetsByPath(FName(LevelTemplatePath), LevelTemplateAssetData, true))
368         Объявляет — FAssetData LevelAsset;
369         Объявляет — FAssetData ThumbnailAsset;
371         Перебор — for (FAssetData& AssetData : LevelTemplateAssetData)
373           Если (LevelAsset.IsValid() && ThumbnailAsset.IsValid())
375             Выходит из ближайшего цикла или switch — break;
378           Если (!AssetData.AssetName.ToString().Contains(LevelTemplateName))
380             Переходит к следующей итерации — continue;
383           Если (AssetData.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
385             Записывает в LevelAsset значение AssetData
387           Иначе
387             Если (AssetData.AssetClassPath == UTexture2D::StaticClass()->GetClassPathName())
389               Записывает в ThumbnailAsset значение AssetData
393         Если (LevelAsset.IsValid() && ThumbnailAsset.IsValid())
395           Если (!GUnrealEd->IsTemplateMap(LevelAsset.GetObjectPathString()))
397             Объявляет — FString LevelTemplateDisplayName = FName::NameToDisplayString(LevelTemplateName, false);
399             Объявляет — FTemplateMapInfo& MapTemplate = TemplateMaps.Emplace_GetRef();
400             Записывает в MapTemplate.Category значение TEXT("Motion Design")
401             Записывает в MapTemplate.DisplayName значение FText::FromString(LevelTemplateDisplayName)
402             Записывает в MapTemplate.ThumbnailTexture значение ThumbnailAsset.GetSoftObjectPath()
403             Записывает в MapTemplate.Map значение LevelAsset.GetSoftObjectPath()
409     Вызывает GUnrealEd->AppendTemplateMaps(TemplateMaps)
```

<a id="sym-829932"></a>

## FAvaEditorModule::DefaultSceneRigActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.cpp, строка 414 · function

```
const TSet<TSubclassOf<AActor>> & FAvaEditorModule::DefaultSceneRigActorClasses()
```

Границы Ctags · строки 414–433

```
416 Объявляет — static const TSet<TSubclassOf<AActor>> Classes = { // Cameras ACameraActor::StaticClass(), ACineCameraActor::StaticClass(), AAvaCineCameraActor::StaticClass(), // Lights ASkyLight::StaticClass(), ADirectionalLight::StaticClass(), APointLight::StaticClass(), ARectLight::StaticClass(), ASpotLight::StaticClass(), // Misc AAvaNullActor::StaticClass(), APostProcessVolume::StaticClass() };
432 Возвращает Classes
```

<a id="sym-829933"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AvaLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-829934"></a>

## FAvaEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 25 · prototype

```
void FAvaEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0830.md#sym-829921)

Комментарий исходника

```
~ Begin IAvaEditorModule
```

<a id="sym-829935"></a>

## FAvaEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 26 · prototype

```
void FAvaEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0830.md#sym-829922)

<a id="sym-829936"></a>

## FAvaEditorModule::GetOutlinerShapeActorIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 29 · prototype

```
FSlateIcon FAvaEditorModule::GetOutlinerShapeActorIcon(TSharedPtr<const FAvaOutlinerItem> InItem)
```

[Разбор связанной реализации](symbols-0830.md#sym-829926)

<a id="sym-829937"></a>

## FAvaEditorModule::DefaultSceneRigActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 31 · prototype

```
const TSet<TSubclassOf<AActor>> & FAvaEditorModule::DefaultSceneRigActorClasses()
```

[Разбор связанной реализации](symbols-0830.md#sym-829932)

<a id="sym-829938"></a>

## FAvaEditorModule::CreateAvaLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 37 · prototype

```
void FAvaEditorModule::CreateAvaLevelEditor()
```

[Разбор связанной реализации](symbols-0830.md#sym-829923)

<a id="sym-829939"></a>

## FAvaEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 39 · prototype

```
void FAvaEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0830.md#sym-829924)

<a id="sym-829940"></a>

## FAvaEditorModule::PreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 40 · prototype

```
void FAvaEditorModule::PreExit()
```

[Разбор связанной реализации](symbols-0830.md#sym-829925)

<a id="sym-829941"></a>

## FAvaEditorModule::RegisterAssetTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 42 · prototype

```
void FAvaEditorModule::RegisterAssetTools()
```

[Разбор связанной реализации](symbols-0830.md#sym-829927)

<a id="sym-829942"></a>

## FAvaEditorModule::RegisterPropertyEditorCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 43 · prototype

```
void FAvaEditorModule::RegisterPropertyEditorCategories()
```

[Разбор связанной реализации](symbols-0830.md#sym-829928)

<a id="sym-829943"></a>

## FAvaEditorModule::RegisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 45 · prototype

```
void FAvaEditorModule::RegisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0830.md#sym-829929)

<a id="sym-829944"></a>

## FAvaEditorModule::UnregisterCustomLayouts

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 46 · prototype

```
void FAvaEditorModule::UnregisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0830.md#sym-829930)

<a id="sym-829945"></a>

## FAvaEditorModule::RegisterLevelTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorModule.h, строка 48 · prototype

```
void FAvaEditorModule::RegisterLevelTemplates()
```

[Разбор связанной реализации](symbols-0830.md#sym-829931)

<a id="sym-829946"></a>

## UAvaEditorSettings::UAvaEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 9 · function

```
UAvaEditorSettings::UAvaEditorSettings()
```

AST · строки 9–13

```
11 Записывает в CategoryName значение TEXT("Motion Design")
12 Записывает в SectionName значение TEXT("Editor")
```

<a id="sym-829947"></a>

## UAvaEditorSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 15 · function

```
UAvaEditorSettings * UAvaEditorSettings::Get()
```

AST · строки 15–25

```
17 Объявляет — UAvaEditorSettings* DefaultSettings = GetMutableDefault<UAvaEditorSettings>();
18 Объявляет — static bool bInitialized = false;
19 Если (!bInitialized)
21   Записывает в bInitialized значение true
22   Вызывает DefaultSettings->SetFlags(RF_Transactional)
24 Возвращает DefaultSettings
```

<a id="sym-829948"></a>

## UAvaEditorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 27 · function

```
void UAvaEditorSettings::OpenEditorSettingsWindow() const
```

AST · строки 27–31

```
29 Объявляет — static ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
30 Вызывает SettingsModule.ShowViewer(GetContainerName(), CategoryName, SectionName)
```

<a id="sym-829949"></a>

## UAvaEditorSettings::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 33 · function

```
void UAvaEditorSettings::PostLoad()
```

AST · строки 33–53

```
35 Вызывает Super::PostLoad()
37 Если (!ViewportQualityPresets_DEPRECATED.IsEmpty())
39   Вызывает ViewportQualitySettingsPresets.Empty(ViewportQualityPresets_DEPRECATED.Num())
41   Перебор — for (const TPair<FName, FAvaViewportQualitySettings>& Preset : ViewportQualityPresets_DEPRECATED)
43     Объявляет — const FString PresetName = Preset.Key.ToString();
44     Объявляет — const FText PresetText = FText::AsLocalizable_Advanced(TEXT(LOCTEXT_NAMESPACE), PresetName, PresetName);
45     Вызывает ViewportQualitySettingsPresets.Add(FAvaViewportQualitySettingsPreset(PresetText, Preset.Value))
48   Вызывает ViewportQualityPresets_DEPRECATED.Empty()
51 Вызывает EnsureDefaultViewportQualityPresets()
52 Вызывает MaintainViewportQualityPresetsIntegrity()
```

<a id="sym-829950"></a>

## UAvaEditorSettings::EnsureDefaultViewportQualityPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 55 · function

```
void UAvaEditorSettings::EnsureDefaultViewportQualityPresets()
```

AST · строки 55–73

```
57 Объявляет — auto AddPresetIfNotFound = [this](const FText& InPresetName) { FAvaViewportQualitySettingsPreset* const FoundPreset = ViewportQualitySettingsPresets.FindByPredicate( [InPresetName](const FAvaViewportQualitySettingsPreset& InPreset) { return InPreset.PresetName.EqualTo(InPresetName); }); if (!FoundPreset) { ViewportQualitySettingsPresets.Add(FAvaViewportQualitySettingsPreset(InPresetName , FAvaViewportQualitySettings::Preset(InPresetName))); } };
71 Вызывает AddPresetIfNotFound(FAvaViewportQualitySettingsPreset::NoLumen)
72 Вызывает AddPresetIfNotFound(FAvaViewportQualitySettingsPreset::Reduced)
```

<a id="sym-829951"></a>

## UAvaEditorSettings::EnsureDefaultViewportQualityPresets::__anonfd2ec2090102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 58 · function

```
UAvaEditorSettings::EnsureDefaultViewportQualityPresets::__anonfd2ec2090102(const FText& InPresetName)
```

Лямбда AST · строки 58–69

```
57 Захват лямбды — [this]
59 Объявляет — FAvaViewportQualitySettingsPreset* const FoundPreset = ViewportQualitySettingsPresets.FindByPredicate( [InPresetName](const FAvaViewportQualitySettingsPreset& InPreset) { return InPreset.PresetName.EqualTo(InPresetName); });
64 Если (!FoundPreset)
66   Вызывает ViewportQualitySettingsPresets.Add(FAvaViewportQualitySettingsPreset(InPresetName , FAvaViewportQualitySettings::Preset(InPresetName)))
```

<a id="sym-829952"></a>

## UAvaEditorSettings::EnsureDefaultViewportQualityPresets::__anonfd2ec2090102::__anonfd2ec2090202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 61 · function

```
UAvaEditorSettings::EnsureDefaultViewportQualityPresets::__anonfd2ec2090102::__anonfd2ec2090202(const FAvaViewportQualitySettingsPreset& InPreset)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [InPresetName]
62 Возвращает InPreset.PresetName.EqualTo(InPresetName)
```

<a id="sym-829953"></a>

## UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 75 · function

```
void UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity()
```

AST · строки 75–91

```
77 Вызывает ViewportQualitySettingsPresets.RemoveAll([](const FAvaViewportQualitySettingsPreset& InPreset) { return InPreset.PresetName.IsEmptyOrWhitespace(); })
83 Вызывает DefaultViewportQualitySettings.VerifyIntegrity()
84 Вызывает DefaultViewportQualitySettings.SortFeaturesByDisplayText()
86 Перебор — for (FAvaViewportQualitySettingsPreset& Preset : ViewportQualitySettingsPresets)
88   Вызывает Preset.QualitySettings.VerifyIntegrity()
89   Вызывает Preset.QualitySettings.SortFeaturesByDisplayText()
```

<a id="sym-829954"></a>

## UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity::__anonfd2ec2090302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.cpp, строка 78 · function

```
UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity::__anonfd2ec2090302(const FAvaViewportQualitySettingsPreset& InPreset)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает InPreset.PresetName.IsEmptyOrWhitespace()
```

<a id="sym-829955"></a>

## UAvaEditorSettings::UAvaEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 24 · prototype

```
UAvaEditorSettings::UAvaEditorSettings()
```

[Разбор связанной реализации](symbols-0830.md#sym-829946)

<a id="sym-829956"></a>

## UAvaEditorSettings::~UAvaEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 26 · prototype

```
UAvaEditorSettings::~UAvaEditorSettings()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-829957"></a>

## UAvaEditorSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 28 · prototype

```
UAvaEditorSettings * UAvaEditorSettings::Get()
```

[Разбор связанной реализации](symbols-0830.md#sym-829947)

<a id="sym-829958"></a>

## UAvaEditorSettings::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 68 · prototype

```
void UAvaEditorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0830.md#sym-829949)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-829959"></a>

## UAvaEditorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 71 · prototype

```
void UAvaEditorSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829948)

<a id="sym-829960"></a>

## UAvaEditorSettings::EnsureDefaultViewportQualityPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 74 · prototype

```
void UAvaEditorSettings::EnsureDefaultViewportQualityPresets()
```

[Разбор связанной реализации](symbols-0830.md#sym-829950)

<a id="sym-829961"></a>

## UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorSettings.h, строка 76 · prototype

```
void UAvaEditorSettings::MaintainViewportQualityPresetsIntegrity()
```

[Разбор связанной реализации](symbols-0830.md#sym-829953)

<a id="sym-829962"></a>

## FAvaEditorStyle::FAvaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorStyle.cpp, строка 23 · function

```
FAvaEditorStyle::FAvaEditorStyle()
```

AST · строки 23–249

```
24 Инициализирует — : FSlateStyleSet(TEXT("AvaEditor"))
26 Объявляет — const FVector2f Icon16(16.f);
27 Объявляет — const FVector2f Icon22(22.f);
28 Объявляет — const FVector2f Icon25(25.f);
29 Объявляет — const FVector2f Icon40(40.f);
31 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
32 Вызывает check(Plugin.IsValid())
34 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
35 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
38 Вызывает Set("ClassIcon.AvaNullActor", new CORE_IMAGE_BRUSH(TEXT("Icons/SequencerIcons/icon_Sequencer_Move_24x"), Icon16))
39 Вызывает Set("ClassIcon.AvaToolboxStarDynamicMesh", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Favorite", Icon16))
40 Вызывает Set("ClassIcon.AvaToolboxLineDynamicMesh", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/minus", Icon16))
41 Вызывает Set("ClassIcon.AvaToolboxRectangleDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/rectangle", Icon16))
42 Вызывает Set("ClassIcon.AvaToolboxNGonDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16))
43 Вызывает Set("ClassIcon.AvaToolboxIrregularPolygonDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/irregularpolygon", Icon16))
44 Вызывает Set("ClassIcon.AvaToolboxEllipseDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/circle", Icon16))
45 Вызывает Set("ClassIcon.AvaToolboxRingDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/ring", Icon16))
46 Вызывает Set("ClassIcon.AvaTextActor", new IMAGE_BRUSH("Icons/ToolboxIcons/3d-text", Icon16))
47 Вызывает Set("ClassIcon.AvaShapeActor", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16))
48 Вызывает Set("ClassIcon.AvaClonerActor", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/cloner", Icon16))
49 Вызывает Set("ClassIcon.AvaEffectorActor", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/effector", Icon16))
52 Вызывает Set("Icons.Chevron", new IMAGE_BRUSH("Icons/ToolboxIcons/chevron", Icon16))
53 Вызывает Set("Icons.RegularPolygon", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16))
54 Вызывает Set("Icons.IrregularPolygon", new IMAGE_BRUSH("Icons/ToolboxIcons/irregularpolygon", Icon16))
55 Вызывает Set("Icons.Canvas", new IMAGE_BRUSH("Icons/ToolboxIcons/Canvas", Icon16))
56 Вызывает Set("Icons.LayoutGrid", new IMAGE_BRUSH("Icons/ToolboxIcons/LayoutGrid", Icon16))
57 Вызывает Set("Icons.Ellipse", new IMAGE_BRUSH("Icons/ToolboxIcons/circle", Icon16))
58 Вызывает Set("Icons.Ring", new IMAGE_BRUSH("Icons/ToolboxIcons/ring", Icon16))
59 Вызывает Set("Icons.Arrow", new IMAGE_BRUSH("Icons/ToolboxIcons/arrow", Icon16))
60 Вызывает Set("Icons.2DArrow", new IMAGE_BRUSH("Icons/ToolboxIcons/arrow", Icon16))
61 Вызывает Set("Icons.Sphere", new IMAGE_BRUSH("Icons/ToolboxIcons/sphere", Icon16))
62 Вызывает Set("Icons.Pyramid", new IMAGE_BRUSH("Icons/ToolboxIcons/pyramid", Icon16))
63 Вызывает Set("Icons.Cone", new IMAGE_BRUSH("Icons/ToolboxIcons/cone", Icon16))
64 Вызывает Set("Icons.Torus", new IMAGE_BRUSH("Icons/ToolboxIcons/torus", Icon16))
65 Вызывает Set("Icons.Cube", new IMAGE_BRUSH("Icons/ToolboxIcons/cube", Icon16))
66 Вызывает Set("Icons.Rectangle", new IMAGE_BRUSH("Icons/ToolboxIcons/rectangle", Icon16))
67 Вызывает Set("Icons.Plane", new IMAGE_BRUSH("Icons/ToolboxIcons/plane", Icon16))
68 Вызывает Set("Icons.Cylinder", new IMAGE_BRUSH("Icons/ToolboxIcons/cylinder", Icon16))
69 Вызывает Set("Icons.Line", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/minus", Icon16))
70 Вызывает Set("Icons.Star", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Favorite", Icon16))
71 Вызывает Set("Icons.3DText", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Toolbar_Text", Icon16))
72 Вызывает Set("Icons.RoundedBox", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Toolbar_Primitive", Icon16))
74 Вызывает Set("Icons.Alignment.Translation.TopLeft", new IMAGE_BRUSH("Icons/DetailsPanelIcons/TopLeft", Icon16))
75 Вызывает Set("Icons.Alignment.Translation.Top", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Top", Icon16))
76 Вызывает Set("Icons.Alignment.Translation.TopRight", new IMAGE_BRUSH("Icons/DetailsPanelIcons/TopRight", Icon16))
77 Вызывает Set("Icons.Alignment.Translation.Left", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Left", Icon16))
78 Вызывает Set("Icons.Alignment.Translation.Center", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Center", Icon16))
79 Вызывает Set("Icons.Alignment.Translation.Right", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Right", Icon16))
80 Вызывает Set("Icons.Alignment.Translation.BottomLeft", new IMAGE_BRUSH("Icons/DetailsPanelIcons/BottomLeft", Icon16))
81 Вызывает Set("Icons.Alignment.Translation.Bottom", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Bottom", Icon16))
82 Вызывает Set("Icons.Alignment.Translation.BottomRight", new IMAGE_BRUSH("Icons/DetailsPanelIcons/BottomRight", Icon16))
84 Вызывает Set("Icons.Alignment.Translation.Back", new IMAGE_BRUSH_SVG("Icons/DetailsPanelIcons/StackBack", Icon22))
85 Вызывает Set("Icons.Alignment.Translation.Center_X", new IMAGE_BRUSH_SVG("Icons/DetailsPanelIcons/StackCenter", Icon22))
86 Вызывает Set("Icons.Alignment.Translation.Front", new IMAGE_BRUSH_SVG("Icons/DetailsPanelIcons/StackFront", Icon22))
88 Вызывает Set("Icons.Alignment.Center_YZ", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignCenterVertAndHoriz", Icon22))
89 Вызывает Set("Icons.Alignment.Left", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignLeft", Icon22))
90 Вызывает Set("Icons.Alignment.Center_Y", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignCenterHoriz", Icon22))
91 Вызывает Set("Icons.Alignment.Right", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignRight", Icon22))
92 Вызывает Set("Icons.Alignment.Top", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignTop", Icon22))
93 Вызывает Set("Icons.Alignment.Center_Z", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignCenterVert", Icon22))
94 Вызывает Set("Icons.Alignment.Bottom", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/AlignBottom", Icon22))
95 Вызывает Set("Icons.Alignment.DistributeX", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/DistributeDepth", Icon22))
96 Вызывает Set("Icons.Alignment.DistributeY", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/DistributeHorizontal", Icon22))
97 Вызывает Set("Icons.Alignment.DistributeZ", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/DistributeVertical", Icon22))
99 Вызывает Set("Icons.Alignment.Rotation.Actor.Roll", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignActorRoll", Icon22))
100 Вызывает Set("Icons.Alignment.Rotation.Actor.Pitch", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignActorPitch", Icon22))
101 Вызывает Set("Icons.Alignment.Rotation.Actor.Yaw", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignActorYaw", Icon22))
102 Вызывает Set("Icons.Alignment.Rotation.Actor.All", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignActorAll", Icon22))
103 Вызывает Set("Icons.Alignment.Rotation.Camera.Roll", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignCameraRoll", Icon22))
104 Вызывает Set("Icons.Alignment.Rotation.Camera.Pitch", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignCameraPitch", Icon22))
105 Вызывает Set("Icons.Alignment.Rotation.Camera.Yaw", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignCameraYaw", Icon22))
106 Вызывает Set("Icons.Alignment.Rotation.Camera.All", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/RotationAlignCameraAll", Icon22))
109 Вызывает Set("Icons.Grid.Toggle", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/GridToggle", Icon22))
110 Вызывает Set("Icons.Grid.AlwaysShowToggle", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/GridAlwaysVisibleToggle", Icon22))
113 Вызывает Set("Icons.Snap.Toggle", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SnapToggle", Icon22))
114 Вызывает Set("Icons.Snap.ToggleGrid", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SnapGridToggle", Icon22))
115 Вызывает Set("Icons.Snap.ToggleActor", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SnapActorToggle", Icon22))
116 Вызывает Set("Icons.Snap.ToggleScreen", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SnapScreenToggle", Icon22))
119 Вызывает Set("Icons.Screen.SizeToScreen", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SizeToScreen", Icon22))
120 Вызывает Set("Icons.Screen.SizeToScreenStretch", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/SizeToScreenStretch", Icon22))
121 Вызывает Set("Icons.Screen.FitToScreen", new IMAGE_BRUSH_SVG("Icons/PaletteIcons/FitToScreen", Icon22))
124 Вызывает Set("Icons.Logs.Pin", new IMAGE_BRUSH_SVG("Icons/LogsIcons/Pin", Icon16))
125 Вызывает Set("Icons.Logs.Unpin", new IMAGE_BRUSH_SVG("Icons/LogsIcons/Unpin", Icon16))
128 Вызывает Set("Icons.Editor.ButtonExpander", new IMAGE_BRUSH("Icons/EditorIcons/ButtonExpander", FVector2f(7.0f)))
129 Вызывает Set("Icons.Editor.ToolHightlight", new IMAGE_BRUSH("Icons/EditorIcons/ToolIconHighlight", Icon40))
130 Вызывает Set("Icons.Editor.GameView", new IMAGE_BRUSH_SVG("Icons/EditorIcons/GameView", Icon25))
131 Вызывает Set("Icons.Editor.Visualizers", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Visualizers", Icon25))
132 Вызывает Set("Icons.Editor.Guides", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Guides", Icon25))
133 Вызывает Set("Icons.Editor.Billboards", new IMAGE_BRUSH("Icons/EditorIcons/Billboards", Icon25))
134 Вызывает Set("Icons.Editor.SelectionLock", new IMAGE_BRUSH("Icons/EditorIcons/SelectionLock", Icon25))
135 Вызывает Set("Icons.Editor.IsolateActors", new IMAGE_BRUSH("Icons/EditorIcons/IsolateActors", Icon25))
136 Вызывает Set("Icons.Editor.Settings", new IMAGE_BRUSH("Icons/EditorIcons/Settings", Icon25))
137 Вызывает Set("Icons.Editor.Favorites", new IMAGE_BRUSH("Icons/EditorIcons/Favorites", FVector2f(9.0f, 14.0f)))
138 Вызывает Set("Icons.Editor.RemoteControlEditor", new IMAGE_BRUSH("Icons/EditorIcons/RemoteControl", Icon25))
139 Вызывает Set("Icons.Editor.BoundingBoxes", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Bounding-Box", Icon25))
140 Вызывает Set("Icons.Editor.SafeFrames", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Broadcast-Safe", Icon25))
141 Вызывает Set("Icons.Editor.KeyPreview", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Key-Preview", Icon25))
142 Вызывает Set("Icons.Editor.Stats", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Performance", Icon25))
143 Вызывает Set("Icons.Editor.Snapshot", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Snapshot", Icon25))
144 Вызывает Set("Icons.Editor.WireframeMode", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Mode_Wireframe", Icon25))
145 Вызывает Set("Icons.Editor.Snap.Toggle", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Snapping_Toggle", Icon25))
146 Вызывает Set("Icons.Editor.Grid.Toggle", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Snapping_Grid", Icon25))
147 Вызывает Set("Icons.Editor.Radio.BlackBackground", new IMAGE_BRUSH_SVG("Icons/EditorIcons/radio-background", Icon16, FStyleColors::Foldout.GetSpecifiedColor()))
148 Вызывает Set("Icons.Editor.Mask.Toggle", new IMAGE_BRUSH("Icons/EditorIcons/Mode_Mask", Icon25))
149 Вызывает Set("Icons.Editor.PivotMode", new IMAGE_BRUSH("Icons/EditorIcons/Pivot_Mode", Icon25))
151 Вызывает Set("Icons.Lock2d", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Lock2d", Icon16))
152 Вызывает Set("Icons.Lock3d", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Lock3d", Icon16))
153 Вызывает Set("Icons.Unlock", new IMAGE_BRUSH("Icons/DetailsPanelIcons/Unlock", Icon16))
155 Вызывает Set("AvaEditor.Thumbnail.Invalid", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.0f, FLinearColor(1.0f, 0.2f, 0.2f, 1.0f), 1.0f))
157 Вызывает Set("AvaEditor.StaticMeshToolsCategory", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/StaticMeshActor_16", Icon16))
158 Вызывает Set("AvaEditor.CameraToolsCategory", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/CameraActor_16", Icon16))
159 Вызывает Set("AvaEditor.LightsToolsCategory", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/PointLight_16", Icon16))
161 Вызывает Set("AvaEditor.CubeTool", new IMAGE_BRUSH("Icons/ToolboxIcons/cube", Icon16))
162 Вызывает Set("AvaEditor.SphereTool", new IMAGE_BRUSH("Icons/ToolboxIcons/sphere", Icon16))
163 Вызывает Set("AvaEditor.CylinderTool", new IMAGE_BRUSH("Icons/ToolboxIcons/cylinder", Icon16))
164 Вызывает Set("AvaEditor.ConeTool", new IMAGE_BRUSH("Icons/ToolboxIcons/cone", Icon16))
165 Вызывает Set("AvaEditor.PlaneTool", new IMAGE_BRUSH("Icons/ToolboxIcons/plane", Icon16))
166 Вызывает Set("AvaEditor.CycloramaTool", new IMAGE_BRUSH("Icons/ToolboxIcons/roundedsquare", Icon16))
168 Вызывает Set("AvaEditor.CameraTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/CameraActor_16", Icon16))
169 Вызывает Set("AvaEditor.CineCameraTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/CineCameraActor_16", Icon16))
170 Вызывает Set("AvaEditor.CameraRigCraneTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/CameraRig_Crane_16", Icon16))
171 Вызывает Set("AvaEditor.CameraRigRailTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/CameraRig_Rail_16", Icon16))
172 Вызывает Set("AvaEditor.CameraShakeSourceTool", new CORE_IMAGE_BRUSH_SVG("Starship/Common/CameraShake", Icon16))
173 Вызывает Set("AvaEditor.AvaPostProcessVolumeTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/PostProcessVolume_16", Icon16))
175 Вызывает Set("AvaEditor.PointLightTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/PointLight_16", Icon16))
176 Вызывает Set("AvaEditor.DirectionalLightTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/DirectionalLight_16", Icon16))
177 Вызывает Set("AvaEditor.RectLightTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/RectLight_16", Icon16))
178 Вызывает Set("AvaEditor.SpotLightTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/SpotLight_16", Icon16))
179 Вызывает Set("AvaEditor.SkyLightTool", new CORE_IMAGE_BRUSH_SVG("Starship/AssetIcons/SkyLight_16", Icon16))
182 Вызывает Set("AvaEditor.PalettesTab.ExpanderHeader", new FSlateColorBrush(FStyleColors::Header))
185 Объявляет — const FTextBlockStyle& AppStyle_ContentBrowserTopBarFont = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ContentBrowser.TopBar.Font");
186 Объявляет — FLinearColor ButtonTextColor = AppStyle_ContentBrowserTopBarFont.ColorAndOpacity.GetSpecifiedColor();
187 Обновляет ButtonTextColor.A операцией /= с 2
188 Объявляет — FLinearColor ButtonShadowColorAndOpacity = AppStyle_ContentBrowserTopBarFont.ShadowColorAndOpacity;
189 Обновляет ButtonShadowColorAndOpacity.A операцией /= с 2
190 Вызывает Set("AvaEditor.Button.TextStyle", FTextBlockStyle(AppStyle_ContentBrowserTopBarFont) .SetColorAndOpacity(ButtonTextColor) .SetShadowColorAndOpacity(ButtonShadowColorAndOpacity))
194 Объявляет — const FButtonStyle& AppStyle_SimpleButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
196 Вызывает Set("AvaEditor.BorderlessButton", FButtonStyle(AppStyle_SimpleButton) .SetNormalPadding(0.0f) .SetPressedPadding(0.0f))
200 Вызывает Set("AvaEditor.HighlightButton", FButtonStyle(AppStyle_SimpleButton) .SetNormal(FSlateColorBrush(FStyleColors::Secondary)) .SetHovered(FSlateColorBrush(FStyleColors::Hover)) .SetPressed(FSlateColorBrush(FStyleColors::Header)) .SetDisabled(FSlateColorBrush(FStyleColors::Dropdown)))
206 Вызывает Set("AvaEditor.SuperBarButton", FButtonStyle(AppStyle_SimpleButton) .SetNormal(FSlateNoResource()) .SetHovered(FSlateColorBrush(FStyleColors::Secondary)) .SetPressed(FSlateColorBrush(FStyleColors::Hover)) .SetDisabled(FSlateNoResource()))
212 Вызывает Set("AvaEditor.SuperBarButton.Rounded", FButtonStyle(AppStyle_SimpleButton) .SetNormal(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f)) .SetDisabled(FSlateNoResource()))
218 Вызывает Set("AvaEditor.SuperBarSubMenuButton", FButtonStyle(AppStyle_SimpleButton) .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetDisabled(FSlateNoResource()))
224 Вызывает Set("AvaEditor.DarkButton", FButtonStyle(AppStyle_SimpleButton) .SetNormal(FSlateColorBrush(FStyleColors::Recessed)) .SetHovered(FSlateColorBrush(FStyleColors::Hover)) .SetPressed(FSlateColorBrush(FStyleColors::Header)) .SetDisabled(FSlateColorBrush(FStyleColors::Dropdown)))
230 Объявляет — const FButtonStyle& AppStyle_FlatButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton");
231 Вызывает Set("LevelSnapshotsEditor.RemoveFilterButton", FButtonStyle(AppStyle_FlatButton) .SetNormal(FSlateNoResource()) .SetNormalPadding(FMargin(0, 1.5f)) .SetPressedPadding(FMargin(0, 1.5f)))
237 Объявляет — const FTextBlockStyle& AppStyle_GraphCompactNodeTitle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.CompactNode.Title");
238 Вызывает Set("AvaEditor.FilterRow.And", FTextBlockStyle(AppStyle_GraphCompactNodeTitle) .SetFont(DEFAULT_FONT("BoldCondensed", 16)))
240 Вызывает Set("AvaEditor.FilterRow.Or", FTextBlockStyle(AppStyle_GraphCompactNodeTitle) .SetFont(DEFAULT_FONT("BoldCondensed", 18)))
244 Объявляет — const FCheckBoxStyle& AppStyle_RadioButton = FAppStyle::GetWidgetStyle<FCheckBoxStyle>("RadioButton");
245 Вызывает Set("AvaEditor.BlackRadioButton", FCheckBoxStyle(AppStyle_RadioButton) .SetBackgroundImage(*GetBrush("Icons.Editor.Radio.BlackBackground")))
248 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-829963"></a>

## FAvaEditorStyle::~FAvaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorStyle.cpp, строка 251 · function

```
FAvaEditorStyle::~FAvaEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-829964"></a>

## FAvaEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorStyle.h, строка 10 · function

```
FAvaEditorStyle & FAvaEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-829965"></a>

## FAvaEditorStyle::FAvaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorStyle.h, строка 16 · prototype

```
FAvaEditorStyle::FAvaEditorStyle()
```

[Разбор связанной реализации](symbols-0830.md#sym-829962)

<a id="sym-829966"></a>

## FAvaEditorViewportUtils::MeshSizeToPixelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorViewportUtils.cpp, строка 8 · function

```
bool FAvaEditorViewportUtils::MeshSizeToPixelSize(const TSharedRef<IAvaViewportClient> & InViewportClient,double InMeshSize,double & OutPixelSize)
```

AST · строки 8–27

```
10 Объявляет — const FIntPoint CanvasSize = InViewportClient->GetVirtualViewportSize();
12 Если (CanvasSize.X <= 0)
14   Возвращает false
17 Объявляет — const FVector2D FrustumSize = InViewportClient->GetFrustumSizeAtDistance(UAvaEditorSettings::Get()->CameraDistance);
19 Если (FrustumSize.X <= 0)
21   Возвращает false
24 Записывает в OutPixelSize значение (InMeshSize / FrustumSize.X) * static_cast<double>(CanvasSize.X)
26 Возвращает true
```

<a id="sym-829967"></a>

## FAvaEditorViewportUtils::PixelSizeToMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorViewportUtils.cpp, строка 29 · function

```
bool FAvaEditorViewportUtils::PixelSizeToMeshSize(const TSharedRef<IAvaViewportClient> & InViewportClient,double InPixelSize,double & OutMeshSize)
```

AST · строки 29–48

```
31 Объявляет — const FIntPoint CanvasSize = InViewportClient->GetVirtualViewportSize();
33 Если (CanvasSize.X <= 0)
35   Возвращает false
38 Объявляет — const FVector2D FrustumSize = InViewportClient->GetFrustumSizeAtDistance(UAvaEditorSettings::Get()->CameraDistance);
40 Если (FrustumSize.X <= 0)
42   Возвращает false
45 Записывает в OutMeshSize значение (InPixelSize / static_cast<double>(CanvasSize.X)) * FrustumSize.X
47 Возвращает true
```

<a id="sym-829968"></a>

## FAvaEditorViewportUtils::MeshSizeToPixelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorViewportUtils.h, строка 12 · prototype

```
bool FAvaEditorViewportUtils::MeshSizeToPixelSize(const TSharedRef<IAvaViewportClient> & InViewportClient,double InMeshSize,double & OutPixelSize)
```

[Разбор связанной реализации](symbols-0830.md#sym-829966)

<a id="sym-829969"></a>

## FAvaEditorViewportUtils::PixelSizeToMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/AvaEditorViewportUtils.h, строка 14 · prototype

```
bool FAvaEditorViewportUtils::PixelSizeToMeshSize(const TSharedRef<IAvaViewportClient> & InViewportClient,double InPixelSize,double & OutMeshSize)
```

[Разбор связанной реализации](symbols-0830.md#sym-829967)

<a id="sym-829970"></a>

## FAvaClonerEffectorExtension::FAvaClonerEffectorExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 15 · function

```
FAvaClonerEffectorExtension::FAvaClonerEffectorExtension()
```

AST · строки 15–18

```
16 Инициализирует — : ClonerEffectorCommands(MakeShared<FUICommandList>())
17 Пустое тело функции.
```

<a id="sym-829971"></a>

## FAvaClonerEffectorExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 20 · function

```
void FAvaClonerEffectorExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 20–40

```
22 Вызывает InCommandList->Append(ClonerEffectorCommands)
24 Объявляет — const FAvaEditorCommands& EditorCommands = FAvaEditorCommands::Get();
26 Вызывает ClonerEffectorCommands->MapAction(EditorCommands.DisableEffectors , FExecuteAction::CreateSP(this, &FAvaClonerEffectorExtension::EnableEffectors, false))
29 Вызывает ClonerEffectorCommands->MapAction(EditorCommands.EnableEffectors , FExecuteAction::CreateSP(this, &FAvaClonerEffectorExtension::EnableEffectors, true))
32 Вызывает ClonerEffectorCommands->MapAction(EditorCommands.DisableCloners , FExecuteAction::CreateSP(this, &FAvaClonerEffectorExtension::EnableCloners, false))
35 Вызывает ClonerEffectorCommands->MapAction(EditorCommands.EnableCloners , FExecuteAction::CreateSP(this, &FAvaClonerEffectorExtension::EnableCloners, true))
38 Вызывает ClonerEffectorCommands->MapAction(EditorCommands.CreateCloner , FExecuteAction::CreateSP(this, &FAvaClonerEffectorExtension::CreateCloner))
```

<a id="sym-829972"></a>

## FAvaClonerEffectorExtension::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 42 · function

```
TSet<AActor * > FAvaClonerEffectorExtension::GetSelectedActors() const
```

AST · строки 42–61

```
44 Объявляет — TSet<AActor*> SelectedActors;
46 Объявляет — const FEditorModeTools* ModeTools = GetEditorModeTools();
47 Если (!ModeTools)
49   Возвращает SelectedActors
52 Объявляет — const UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
53 Если (!SelectionSet)
55   Возвращает SelectedActors
58 Вызывает SelectedActors.Append(SelectionSet->GetSelectedObjects<AActor>())
60 Возвращает SelectedActors
```

<a id="sym-829973"></a>

## FAvaClonerEffectorExtension::EnableEffectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 63 · function

```
void FAvaClonerEffectorExtension::EnableEffectors(bool bInEnable) const
```

AST · строки 63–96

```
65 Объявляет — TSet<AActor*> SelectedActors = GetSelectedActors();
67 Объявляет — TSet<UCEEffectorComponent*> EffectorComponents;
68 Перебор — for (AActor* SelectedActor : SelectedActors)
70   Если (IsValid(SelectedActor))
72     Объявляет — TArray<UCEEffectorComponent*> Components;
73     Вызывает SelectedActor->GetComponents(Components, /** IncludeChildren */false)
74     Вызывает EffectorComponents.Append(Components)
78 Объявляет — UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get();
80 Если (!EffectorSubsystem)
82   Завершает вызов без значения
85 Объявляет — constexpr bool bTransact = true;
88 Если (!SelectedActors.IsEmpty())
90   Вызывает EffectorSubsystem->SetEffectorsEnabled(EffectorComponents, bInEnable, bTransact)
92 Иначе
94   Вызывает EffectorSubsystem->SetLevelEffectorsEnabled(GetWorld(), bInEnable, bTransact)
```

<a id="sym-829974"></a>

## FAvaClonerEffectorExtension::EnableCloners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 98 · function

```
void FAvaClonerEffectorExtension::EnableCloners(bool bInEnable) const
```

AST · строки 98–131

```
100 Объявляет — TSet<AActor*> SelectedActors = GetSelectedActors();
102 Объявляет — TSet<UCEClonerComponent*> ClonerComponents;
103 Перебор — for (AActor* SelectedActor : SelectedActors)
105   Если (IsValid(SelectedActor))
107     Объявляет — TArray<UCEClonerComponent*> Components;
108     Вызывает SelectedActor->GetComponents(Components, /** IncludeChildren */false)
109     Вызывает ClonerComponents.Append(Components)
113 Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
115 Если (!ClonerSubsystem)
117   Завершает вызов без значения
120 Объявляет — constexpr bool bTransact = true;
123 Если (!SelectedActors.IsEmpty())
125   Вызывает ClonerSubsystem->SetClonersEnabled(ClonerComponents, bInEnable, bTransact)
127 Иначе
129   Вызывает ClonerSubsystem->SetLevelClonersEnabled(GetWorld(), bInEnable, bTransact)
```

<a id="sym-829975"></a>

## FAvaClonerEffectorExtension::CreateCloner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.cpp, строка 133 · function

```
void FAvaClonerEffectorExtension::CreateCloner() const
```

AST · строки 133–152

```
135 Объявляет — const FEditorModeTools* ModeTools = GetEditorModeTools();
136 Если (!ModeTools)
138   Завершает вызов без значения
141 Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
142 Если (!ClonerSubsystem)
144   Завершает вызов без значения
147 Объявляет — TSet<AActor*> SelectedActors = GetSelectedActors();
148 Объявляет — UWorld* World = ModeTools->GetWorld();
150 Объявляет — constexpr UCEClonerSubsystem::ECEClonerActionFlags Flags = UCEClonerSubsystem::ECEClonerActionFlags::All;
151 Вызывает ClonerSubsystem->CreateClonerWithActors(World, SelectedActors, Flags)
```

<a id="sym-829976"></a>

## FAvaClonerEffectorExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 15 · prototype

```
FAvaClonerEffectorExtension::UE_AVA_INHERITS(FAvaClonerEffectorExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-829977"></a>

## FAvaClonerEffectorExtension::FAvaClonerEffectorExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 17 · prototype

```
FAvaClonerEffectorExtension::FAvaClonerEffectorExtension()
```

[Разбор связанной реализации](symbols-0830.md#sym-829970)

<a id="sym-829978"></a>

## FAvaClonerEffectorExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 20 · prototype

```
void FAvaClonerEffectorExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0830.md#sym-829971)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-829979"></a>

## FAvaClonerEffectorExtension::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 24 · prototype

```
TSet<AActor * > FAvaClonerEffectorExtension::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829972)

<a id="sym-829980"></a>

## FAvaClonerEffectorExtension::EnableEffectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 26 · prototype

```
void FAvaClonerEffectorExtension::EnableEffectors(bool bInEnable) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829973)

<a id="sym-829981"></a>

## FAvaClonerEffectorExtension::EnableCloners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 27 · prototype

```
void FAvaClonerEffectorExtension::EnableCloners(bool bInEnable) const
```

[Разбор связанной реализации](symbols-0830.md#sym-829974)

<a id="sym-829982"></a>

## FAvaClonerEffectorExtension::CreateCloner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ClonerEffector/AvaClonerEffectorExtension.h, строка 28 · prototype

```
void FAvaClonerEffectorExtension::CreateCloner() const
```

[Разбор связанной реализации](symbols-0830.md#sym-829975)

<a id="sym-829983"></a>

## FAvaComponentVisualizerExtension::~FAvaComponentVisualizerExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.cpp, строка 10 · function

```
FAvaComponentVisualizerExtension::~FAvaComponentVisualizerExtension()
```

AST · строки 10–16

```
12 Если (UAvaViewportSettings* Settings = GetMutableDefault<UAvaViewportSettings>())
14   Вызывает Settings->OnChange.RemoveAll(this)
```

<a id="sym-829984"></a>

## FAvaComponentVisualizerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.cpp, строка 18 · function

```
void FAvaComponentVisualizerExtension::Activate()
```

AST · строки 18–26

```
20 Вызывает FAvaEditorExtension::Activate()
22 Если (UAvaViewportSettings* ViewportSettings = GetMutableDefault<UAvaViewportSettings>())
24   Вызывает ViewportSettings->OnChange.AddRaw(this, &FAvaComponentVisualizerExtension::OnViewportSettingsChanged)
```

<a id="sym-829985"></a>

## FAvaComponentVisualizerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.cpp, строка 28 · function

```
void FAvaComponentVisualizerExtension::Deactivate()
```

AST · строки 28–59

```
30 Вызывает FAvaEditorExtension::Deactivate()
32 Объявляет — IAvalancheComponentVisualizersModule* ComponentVisualizersModule = IAvalancheComponentVisualizersModule::GetIfLoaded();
34 Если (!ComponentVisualizersModule)
36   Завершает вызов без значения
39 Если (UAvaViewportSettings* ViewportSettings = GetMutableDefault<UAvaViewportSettings>())
41   Вызывает ViewportSettings->OnChange.RemoveAll(this)
44 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
46 Если (!Editor.IsValid())
48   Завершает вызов без значения
51 Объявляет — TSharedPtr<FAvaViewportExtension> ViewportExtension = Editor->FindExtension<FAvaViewportExtension>();
53 Если (!ViewportExtension.IsValid())
55   Завершает вызов без значения
58 Вызывает ComponentVisualizersModule->GetViewportOverlay().RemoveWidget(ViewportExtension->GetViewportClients())
```

<a id="sym-829986"></a>

## FAvaComponentVisualizerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.cpp, строка 61 · function

```
void FAvaComponentVisualizerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 61–122

```
63 Объявляет — IAvalancheComponentVisualizersModule* ComponentVisualizersModule = IAvalancheComponentVisualizersModule::GetIfLoaded();
65 Если (!ComponentVisualizersModule)
67   Завершает вызов без значения
70 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
72 Если (!Editor.IsValid())
74   Завершает вызов без значения
77 Объявляет — TSharedPtr<FAvaViewportExtension> ViewportExtension = Editor->FindExtension<FAvaViewportExtension>();
79 Если (!ViewportExtension.IsValid())
81   Завершает вызов без значения
84 Объявляет — const TArray<TSharedPtr<IAvaViewportClient>> AvaViewportClients = ViewportExtension->GetViewportClients();
86 Вызывает ComponentVisualizersModule->GetViewportOverlay().RemoveWidget(AvaViewportClients)
88 Объявляет — const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>();
90 Если (!ViewportSettings || !ViewportSettings->bEnableViewportOverlay || !ViewportSettings->bEnableShapesEditorOverlay)
92   Завершает вызов без значения
95 Объявляет — USelection* ActorSelection = InSelection.GetSelection<AActor>();
97 Если (!ActorSelection)
99   Завершает вызов без значения
102 Объявляет — TArray<AActor*> SelectedActors;
103 Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
105 Объявляет — TArray<UObject*> SelectedObjects;
106 Вызывает SelectedObjects.Reserve(SelectedActors.Num() * 3)
108 Перебор — for (AActor* SelectedActor : SelectedActors)
110   Вызывает SelectedObjects.Add(SelectedActor)
112   Объявляет — TArray<UActorComponent*> ActorComponents;
113   Вызывает SelectedActor->GetComponents<UActorComponent>(ActorComponents)
115   Вызывает SelectedObjects.Append(ActorComponents)
118 Если (!SelectedObjects.IsEmpty())
120   Вызывает ComponentVisualizersModule->GetViewportOverlay().AddWidget(AvaViewportClients, SelectedObjects)
```

<a id="sym-829987"></a>

## FAvaComponentVisualizerExtension::OnViewportSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.cpp, строка 124 · function

```
void FAvaComponentVisualizerExtension::OnViewportSettingsChanged(const UAvaViewportSettings * InSettings,FName InSetting)
```

AST · строки 124–189

```
126 Если (!InSettings)
128   Завершает вызов без значения
131 Объявляет — IAvalancheComponentVisualizersModule* ComponentVisualizersModule = IAvalancheComponentVisualizersModule::GetIfLoaded();
133 Если (!ComponentVisualizersModule)
135   Завершает вызов без значения
138 Объявляет — static const FName bEnableViewportOverlayName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, bEnableViewportOverlay);
139 Объявляет — static const FName bEnableShapesEditorOverlayName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, bEnableShapesEditorOverlay);
140 Объявляет — static const FName ShapeEditorOverlayTypeName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, ShapeEditorOverlayType);
142 Если (InSetting != bEnableViewportOverlayName && InSetting != bEnableShapesEditorOverlayName && InSetting != ShapeEditorOverlayTypeName)
144   Завершает вызов без значения
147 Объявляет — const bool bAllowWidget = InSettings->bEnableViewportOverlay && InSettings->bEnableShapesEditorOverlay;
149 Если (bAllowWidget == ComponentVisualizersModule->GetViewportOverlay().IsWidgetActive() && InSetting != ShapeEditorOverlayTypeName)
151   Завершает вызов без значения
154 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
156 Если (!Editor.IsValid())
158   Завершает вызов без значения
161 Объявляет — TSharedPtr<FAvaViewportExtension> ViewportExtension = Editor->FindExtension<FAvaViewportExtension>();
163 Если (!ViewportExtension.IsValid())
165   Завершает вызов без значения
168 Если (!bAllowWidget)
170   Вызывает ComponentVisualizersModule->GetViewportOverlay().RemoveWidget(ViewportExtension->GetViewportClients())
171   Завершает вызов без значения
174 Объявляет — FEditorModeTools* const ModeTools = GetEditorModeTools();
176 Если (!ModeTools)
178   Завершает вызов без значения
181 Объявляет — const FAvaEditorSelection Selection(*ModeTools, ModeTools->GetSelectedActors());
183 Если (!Selection.IsValid())
185   Завершает вызов без значения
188 Вызывает NotifyOnSelectionChanged(Selection)
```

<a id="sym-829988"></a>

## FAvaComponentVisualizerExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.h, строка 12 · prototype

```
FAvaComponentVisualizerExtension::UE_AVA_INHERITS(FAvaComponentVisualizerExtension,FAvaEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-829989"></a>

## FAvaComponentVisualizerExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.h, строка 17 · prototype

```
void FAvaComponentVisualizerExtension::Activate()
```

[Разбор связанной реализации](symbols-0830.md#sym-829984)

Комментарий исходника

```
~ Begin IAvaEditorExtension
```

<a id="sym-829990"></a>

## FAvaComponentVisualizerExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.h, строка 18 · prototype

```
void FAvaComponentVisualizerExtension::Deactivate()
```

[Разбор связанной реализации](symbols-0830.md#sym-829985)

<a id="sym-829991"></a>

## FAvaComponentVisualizerExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.h, строка 19 · prototype

```
void FAvaComponentVisualizerExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0830.md#sym-829986)

<a id="sym-829992"></a>

## FAvaComponentVisualizerExtension::OnViewportSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/ComponentVisualizer/AvaComponentVisualizerExtension.h, строка 23 · prototype

```
void FAvaComponentVisualizerExtension::OnViewportSettingsChanged(const UAvaViewportSettings * InSettings,FName InSetting)
```

[Разбор связанной реализации](symbols-0830.md#sym-829987)

<a id="sym-829993"></a>

## FAvaDetailsExtension::GetDetailsModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 11 · function

```
FEditorModeTools * FAvaDetailsExtension::GetDetailsModeTools() const
```

Возвращает результат GetEditorModeTools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает GetEditorModeTools()
```

<a id="sym-829994"></a>

## FAvaDetailsExtension::GetDetailsKeyframeHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 16 · function

```
TSharedPtr<IDetailKeyframeHandler> FAvaDetailsExtension::GetDetailsKeyframeHandler() const
```

AST · строки 16–19

```
18 Возвращает SharedThis(const_cast<FAvaDetailsExtension*>(this))
```

<a id="sym-829995"></a>

## FAvaDetailsExtension::IsPropertyKeyingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 21 · function

```
bool FAvaDetailsExtension::IsPropertyKeyingEnabled() const
```

AST · строки 21–31

```
23 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
24 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
26   Возвращает false
29 Возвращает Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-829996"></a>

## FAvaDetailsExtension::IsPropertyKeyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 33 · function

```
bool FAvaDetailsExtension::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 33–42

```
35 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
36 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
38   Возвращает false
41 Возвращает Sequencer->CanKeyProperty(FCanKeyPropertyParams(InObjectClass, InPropertyHandle))
```

<a id="sym-829997"></a>

## FAvaDetailsExtension::OnKeyPropertyClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 44 · function

```
void FAvaDetailsExtension::OnKeyPropertyClicked(const IPropertyHandle & InPropertyHandle)
```

AST · строки 44–62

```
46 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
47 Если (!Sequencer.IsValid())
49   Завершает вызов без значения
52 Объявляет — TArray<UObject*> Objects;
53 Вызывает InPropertyHandle.GetOuterObjects(Objects)
55 Если (Objects.IsEmpty())
57   Завершает вызов без значения
60 Объявляет — FKeyPropertyParams KeyPropertyParams(Objects, InPropertyHandle, ESequencerKeyMode::ManualKeyForced);
61 Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-829998"></a>

## FAvaDetailsExtension::IsPropertyAnimated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 64 · function

```
bool FAvaDetailsExtension::IsPropertyAnimated(const IPropertyHandle & InPropertyHandle,UObject * InParentObject) const
```

AST · строки 64–98

```
66 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
67 Если (!Sequencer)
69   Возвращает false
72 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
73 Если (!Sequence)
75   Возвращает false
78 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
79 Если (!MovieScene)
81   Возвращает false
84 Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(InParentObject, /*bCreateHandleIfMissing*/false);
85 Если (!ObjectHandle.IsValid())
87   Возвращает false
90 Объявляет — FName PropertyName;
92 Объявляет — FPropertyPath PropertyPath;
93 Вызывает PropertyPath.AddProperty(FPropertyInfo(InPropertyHandle.GetProperty()))
94 Записывает в PropertyName значение *PropertyPath.ToString(TEXT("."))
97 Возвращает !!MovieScene->FindTrack<UMovieSceneTrack>(ObjectHandle, PropertyName)
```

<a id="sym-829999"></a>

## FAvaDetailsExtension::GetPropertyKeyedStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 100 · function

```
EPropertyKeyedStatus FAvaDetailsExtension::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 100–107

```
102 Если (TSharedPtr<ISequencer> Sequencer = GetSequencer())
104   Возвращает Sequencer->GetPropertyKeyedStatus(PropertyHandle)
106 Возвращает EPropertyKeyedStatus::NotKeyed
```

<a id="sym-830000"></a>

## FAvaDetailsExtension::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/Private/DetailView/AvaDetailsExtension.cpp, строка 109 · function

```
TSharedPtr<ISequencer> FAvaDetailsExtension::GetSequencer() const
```

AST · строки 109–123

```
111 Объявляет — TSharedPtr<IAvaEditor> Editor = GetEditor();
112 Если (!Editor.IsValid())
114   Возвращает nullptr
117 Если (const TSharedPtr<FAvaSequencerExtension> SequencerExtension = Editor->FindExtension<FAvaSequencerExtension>())
119   Возвращает SequencerExtension->GetSequencer()
122 Возвращает nullptr
```

