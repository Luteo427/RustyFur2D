# Записи 655001–656000

[По модулям](README.md) · [Предыдущий том](symbols-0655.md) · [Следующий том](symbols-0657.md)

<a id="sym-655001"></a>

## SGroomEditorViewport::SetSkeletalMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 56 · prototype

```
void SGroomEditorViewport::SetSkeletalMeshComponent(USkeletalMeshComponent * SkeletalGroomTarget)
```

[Разбор связанной реализации](symbols-0655.md#sym-654831)

Комментарий исходника

```
set the mesh on which we are grooming
```

<a id="sym-655002"></a>

## SGroomEditorViewport::GetCurrentLOD

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 59 · prototype

```
int32 SGroomEditorViewport::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654824)

Комментарий исходника

```
IPreviewLODController interface
```

<a id="sym-655003"></a>

## SGroomEditorViewport::GetLODCount

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 60 · prototype

```
int32 SGroomEditorViewport::GetLODCount() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654825)

<a id="sym-655004"></a>

## SGroomEditorViewport::IsLODSelected

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 61 · prototype

```
bool SGroomEditorViewport::IsLODSelected(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654823)

<a id="sym-655005"></a>

## SGroomEditorViewport::SetLODLevel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 62 · prototype

```
void SGroomEditorViewport::SetLODLevel(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654822)

<a id="sym-655006"></a>

## SGroomEditorViewport::FillLODCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 63 · prototype

```
void SGroomEditorViewport::FillLODCommands(TArray<TSharedPtr<FUICommandInfo>> & Commands)
```

[Разбор связанной реализации](symbols-0655.md#sym-654826)

<a id="sym-655007"></a>

## SGroomEditorViewport::GetAutoLODStartingIndex

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 64 · function

```
int32 SGroomEditorViewport::GetAutoLODStartingIndex() const
```

AST · строки 64–64

```
64 Возвращает 1
```

<a id="sym-655008"></a>

## SGroomEditorViewport::GetAdvancedPreviewScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 67 · function

```
TSharedPtr<class FAdvancedPreviewScene> SGroomEditorViewport::GetAdvancedPreviewScene()
```

AST · строки 67–67

```
67 Возвращает AdvancedPreviewScene
```

<a id="sym-655009"></a>

## SGroomEditorViewport::MakeEditorViewportClient

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 72 · prototype

```
TSharedRef<FEditorViewportClient> SGroomEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0655.md#sym-654833)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-655010"></a>

## SGroomEditorViewport::BuildViewportToolbar

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 73 · prototype

```
TSharedPtr<SWidget> SGroomEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0655.md#sym-654834)

<a id="sym-655011"></a>

## SGroomEditorViewport::CreatePreviewProfileController

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 74 · prototype

```
TSharedPtr<IPreviewProfileController> SGroomEditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0655.md#sym-654838)

<a id="sym-655012"></a>

## SGroomEditorViewport::OnGetViewportContentVisibility

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 75 · prototype

```
EVisibility SGroomEditorViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654839)

<a id="sym-655013"></a>

## SGroomEditorViewport::BindCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 76 · prototype

```
void SGroomEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0655.md#sym-654820)

<a id="sym-655014"></a>

## SGroomEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 77 · prototype

```
void SGroomEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0655.md#sym-654827)

<a id="sym-655015"></a>

## SGroomEditorViewport::IsVisible

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 81 · prototype

```
bool SGroomEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654819)

<a id="sym-655016"></a>

## SGroomEditorViewport::RefreshViewport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 83 · prototype

```
void SGroomEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0655.md#sym-654821)

<a id="sym-655017"></a>

## FHairStrandsRuntime::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsRuntime/Private/HairStrandsRuntime.cpp, строка 16 · function

```
void FHairStrandsRuntime::StartupModule()
```

Передаёт управление IGroomCacheStreamingManager::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–22

```
21 Вызывает IGroomCacheStreamingManager::Register()
```

<a id="sym-655018"></a>

## FHairStrandsRuntime::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsRuntime/Private/HairStrandsRuntime.cpp, строка 24 · function

```
void FHairStrandsRuntime::ShutdownModule()
```

Передаёт управление IGroomCacheStreamingManager::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает IGroomCacheStreamingManager::Unregister()
```

<a id="sym-655019"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/HairStrands/Source/HairStrandsRuntime/Private/HairStrandsRuntime.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FHairStrandsRuntime,HairStrandsRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-655020"></a>

## UE::Groom::Private::GetConnectionReference

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 18 · function

```
UE::Dataflow::TConnectionReference<DataflowType> UE::Groom::Private::GetConnectionReference(const TArray<DataflowType> & DataflowInputs,int32 InputIndex)
```

Границы Ctags · строки 18–21

```
20 Возвращает { &DataflowInputs[InputIndex], InputIndex, &DataflowInputs }
```

<a id="sym-655021"></a>

## UE::Groom::Private::RegisterArrayConnection

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 24 · function

```
void UE::Groom::Private::RegisterArrayConnection(const TArray<DataflowType> & DataflowInputs,FDataflowNode & DataflowNode)
```

AST · строки 24–33

```
26 Если (!DataflowInputs.IsEmpty())
28   Цикл — for(int32 InputIndex = 0; InputIndex < DataflowInputs.Num(); ++InputIndex)
30     Вызывает DataflowNode.FindOrRegisterInputArrayConnection(GetConnectionReference(DataflowInputs, InputIndex))
```

<a id="sym-655022"></a>

## UE::Groom::Private::UnregisterArrayConnection

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 36 · function

```
void UE::Groom::Private::UnregisterArrayConnection(TArray<DataflowType> & DataflowInputs,FDataflowNode & DataflowNode)
```

AST · строки 36–57

```
38 Объявляет — TArray<FDataflowInput*> NodeInputs = DataflowNode.GetInputs();
39 Объявляет — int32 NumRegisteredInputs = 0;
40 Перебор — for (FDataflowInput* NodeInput: NodeInputs)
42   Если (PolicyType::SupportsTypeStatic(NodeInput->GetType()))
44     Операция — NumRegisteredInputs++
47 Объявляет — const int32 NumDataflowInputs = DataflowInputs.Num();
48 Если (NumRegisteredInputs > NumDataflowInputs)
50   Вызывает DataflowInputs.SetNum(NumRegisteredInputs)
51   Цикл — for (int32 InputIndex = NumDataflowInputs; InputIndex < NumRegisteredInputs; ++InputIndex)
53     Вызывает DataflowNode.UnregisterInputConnection(GetConnectionReference(DataflowInputs, InputIndex))
55   Вызывает DataflowInputs.SetNum(NumDataflowInputs)
```

<a id="sym-655023"></a>

## UE::Groom::Private::RemoveOptionPin

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 60 · function

```
void UE::Groom::Private::RemoveOptionPin(TArray<DataflowType> & DataflowInputs,const FDataflowNode & DataflowNode,const UE::Dataflow::FPin & Pin)
```

AST · строки 60–76

```
62 Если (!DataflowInputs.IsEmpty() && (Pin.Direction == UE::Dataflow::FPin::EDirection::INPUT))
64   Цикл — for(int32 InputIndex = 0; InputIndex < DataflowInputs.Num(); ++InputIndex)
66     Если (const FDataflowInput* const DeformerInput = DataflowNode.FindInput(GetConnectionReference(DataflowInputs, InputIndex)))
68       Если (Pin.Type == DeformerInput->GetType() && Pin.Name == DeformerInput->GetName() )
70         Вызывает DataflowInputs.RemoveAt(InputIndex)
71         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655024"></a>

## UE::Groom::Private::GatherOptionPins

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 79 · function

```
void UE::Groom::Private::GatherOptionPins(const TArray<DataflowType> & DataflowInputs,const FDataflowNode & DataflowNode,TArray<UE::Dataflow::FPin> & Pins)
```

AST · строки 79–88

```
81 Цикл — for(int32 InputIndex = DataflowInputs.Num()-1; InputIndex >= 0; --InputIndex)
83   Если (const FDataflowInput* const DeformerInput = DataflowNode.FindInput(GetConnectionReference(DataflowInputs, InputIndex)))
85     Вызывает Pins.Emplace(UE::Dataflow::FPin{ UE::Dataflow::FPin::EDirection::INPUT, DeformerInput->GetType(), DeformerInput->GetName() })
```

<a id="sym-655025"></a>

## UE::Groom::Private::AddOptionPin

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 91 · function

```
void UE::Groom::Private::AddOptionPin(TArray<DataflowType> & DataflowInputs,FDataflowNode & DataflowNode,const FName & PinName,TArray<UE::Dataflow::FPin> & Pins)
```

AST · строки 91–100

```
93 Объявляет — const uint32 InputIndex = DataflowInputs.AddDefaulted();
94 Объявляет — FDataflowInput& DeformerInput = DataflowNode.RegisterInputArrayConnection(GetConnectionReference(DataflowInputs, InputIndex) );
96 Вызывает DeformerInput.SetName(PinName)
98 Вызывает DataflowNode.SetInputConcreteType(GetConnectionReference(DataflowInputs, InputIndex), FName(TDataflowPolicyTypeName<PinType>::GetName()))
99 Вызывает Pins.Emplace(UE::Dataflow::FPin{ UE::Dataflow::FPin::EDirection::INPUT, DeformerInput.GetType(), DeformerInput.GetName() })
```

<a id="sym-655026"></a>

## UE::Groom::Private::GetPinValue

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 103 · function

```
PinType UE::Groom::Private::GetPinValue(const TArray<DataflowType> & DataflowInputs,const FDataflowNode & DataflowNode,UE::Dataflow::FDataflowSimulationContext & SimulationContext,const int32 & InputIndex)
```

AST · строки 103–113

```
105 Объявляет — PinType ResultValue = PinType();
106 Объявляет — const UE::Dataflow::TConnectionReference<DataflowType> InputReference = GetConnectionReference(DataflowInputs, InputIndex);
107 Если (DataflowNode.IsConnected(InputReference))
109   Объявляет — const StorageType PinValue = DataflowNode.GetValue<DataflowType>(SimulationContext, InputReference);
110   Вызывает FDataflowConverter<StorageType>::To(PinValue, ResultValue)
112 Возвращает ResultValue
```

<a id="sym-655027"></a>

## UE::Groom::Private::CreateDeformerInstance

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 115 · function

```
void UE::Groom::Private::CreateDeformerInstance(UOptimusDeformer * DeformerGraph,UMeshDeformerInstance * DeformerInstance,const FGuid InstanceGuid,UDataflow * DataflowObject)
```

AST · строки 115–139

```
117 Если (DeformerGraph && DeformerInstance && DeformerInstance->GetOuter())
119   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([DeformerGraph, DeformerInstance, InstanceGuid, DataflowObject]() { if (UMeshComponent* MeshComponent = Cast<UMeshComponent>(DeformerInstance->GetOuter())) { if (!MeshComponent->IsBeingDestroyed() && MeshComponent->GetScene()) { if (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables()) { if (UOptimusDeformerDynamicInstanceManager* DeformerInstanceManager = Cast<UOptimusDeformerDynamicInstanceManager>(DeformerInstance)) { if (!DeformerInstanceManager->GetDeformerInstance(InstanceGuid)) { DeformerInstanceManager->AddProducerDeformer(DataflowObject, InstanceGuid, DeformerGraph); } } } } } }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-655028"></a>

## UE::Groom::Private::CreateDeformerInstance::__anon5302c1810102

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 120 · function

```
UE::Groom::Private::CreateDeformerInstance::__anon5302c1810102()
```

Лямбда AST · строки 120–137

```
119 Захват лямбды — [DeformerGraph, DeformerInstance, InstanceGuid, DataflowObject]
121 Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(DeformerInstance->GetOuter()))
123   Если (!MeshComponent->IsBeingDestroyed() && MeshComponent->GetScene())
125     Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
127       Если (UOptimusDeformerDynamicInstanceManager* DeformerInstanceManager = Cast<UOptimusDeformerDynamicInstanceManager>(DeformerInstance))
129         Если (!DeformerInstanceManager->GetDeformerInstance(InstanceGuid))
131           Вызывает DeformerInstanceManager->AddProducerDeformer(DataflowObject, InstanceGuid, DeformerGraph)
```

<a id="sym-655029"></a>

## FAddSolverDeformerDataflowNode::EvaluateSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 142 · function

```
void FAddSolverDeformerDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 142–405

```
144 Объявляет — const TArray<FDataflowSimulationProperty> SolverProperties = GetValue(SimulationContext, &PhysicsSolvers);
145 Объявляет — const float SimulationDeltaTime = GetValue(SimulationContext, &SimulationTime).DeltaTime;
147 Объявляет — UOptimusDeformer* OptimusDeformer = Cast<UOptimusDeformer>(MeshDeformer);
148 Если (!SolverProperties.IsEmpty() && OptimusDeformer)
150   Перебор — for(const FDataflowSimulationProperty& SolverProperty : SolverProperties)
152     Если (SolverProperty.SimulationProxy)
154       Если (FDataflowGroomSolverProxy* GroomProxy = SolverProperty.SimulationProxy->AsType<FDataflowGroomSolverProxy>())
156         Объявляет — FGuid& DeformerInstanceGuid = GroomProxy->DeformerInstanceGuids.FindOrAdd(GetGuid());
157         Если (!DeformerInstanceGuid.IsValid())
160           Если (UDataflow* DataflowObject = Cast<UDataflow>(SimulationContext.Owner))
162             Если (GroomProxy->DeformerInstance)
165               Записывает в DeformerInstanceGuid значение FGuid::NewGuid()
168               Вызывает UE::Groom::Private::CreateDeformerInstance(OptimusDeformer, GroomProxy->DeformerInstance, DeformerInstanceGuid, DataflowObject)
172         Иначе
172           Если (UOptimusDeformerDynamicInstanceManager* DeformerInstanceManager = Cast<UOptimusDeformerDynamicInstanceManager>(GroomProxy->DeformerInstance))
174             Если (UOptimusDeformerInstance* DeformerInstance = DeformerInstanceManager->GetDeformerInstance(DeformerInstanceGuid))
177               Вызывает DeformerInstanceManager->EnqueueProducerDeformer(DeformerInstanceGuid, EOptimusDeformerExecutionPhase::OverrideDefaultDeformer, 1)
180               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerNumericInputs.Num(); ++InputIndex)
182                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerNumericInputs, InputIndex)))
185                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<int32>::GetName())
187                     Вызывает DeformerInstance->SetIntVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<int32>( DeformerNumericInputs, *this, SimulationContext, InputIndex))
190                   Иначе
190                     Если (DeformerInput->GetType() == TDataflowPolicyTypeName<uint32>::GetName())
192                       Вызывает DeformerInstance->SetIntVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<uint32>( DeformerNumericInputs, *this, SimulationContext, InputIndex))
195                     Иначе
195                       Если (DeformerInput->GetType() == TDataflowPolicyTypeName<double>::GetName())
197                         Вызывает DeformerInstance->SetFloatVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<double>( DeformerNumericInputs, *this, SimulationContext, InputIndex))
200                       Иначе
200                         Если (DeformerInput->GetType() == TDataflowPolicyTypeName<float>::GetName())
202                           Вызывает DeformerInstance->SetFloatVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<float>( DeformerNumericInputs, *this, SimulationContext, InputIndex))
207               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerVectorInputs.Num(); ++InputIndex)
209                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerVectorInputs, InputIndex)))
212                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FVector2D>::GetName())
214                     Вызывает DeformerInstance->SetVector2Variable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FVector2D>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
217                   Иначе
217                     Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FVector>::GetName())
219                       Вызывает DeformerInstance->SetVectorVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FVector>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
222                     Иначе
222                       Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FVector4>::GetName())
224                         Вызывает DeformerInstance->SetVector4Variable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FVector4>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
227                       Иначе
227                         Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FQuat>::GetName())
229                           Вызывает DeformerInstance->SetQuatVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FQuat>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
232                         Иначе
232                           Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FLinearColor>::GetName())
234                             Вызывает DeformerInstance->SetLinearColorVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FLinearColor>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
237                           Иначе
237                             Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FIntPoint>::GetName())
239                               Вызывает DeformerInstance->SetInt2Variable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FIntPoint>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
242                             Иначе
242                               Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FIntVector3>::GetName())
244                                 Вызывает DeformerInstance->SetInt3Variable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FIntVector3>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
247                               Иначе
247                                 Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FIntVector4>::GetName())
249                                   Вызывает DeformerInstance->SetInt4Variable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FIntVector4>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
252                                 Иначе
252                                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FRotator>::GetName())
254                                     Вызывает DeformerInstance->SetRotatorVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FRotator>( DeformerVectorInputs, *this, SimulationContext, InputIndex))
259               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerStringInputs.Num(); ++InputIndex)
261                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerStringInputs, InputIndex)))
264                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FName>::GetName())
266                     Вызывает DeformerInstance->SetNameVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FName>( DeformerStringInputs, *this, SimulationContext, InputIndex))
271               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerBoolInputs.Num(); ++InputIndex)
273                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerBoolInputs, InputIndex)))
276                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<bool>::GetName())
278                     Вызывает DeformerInstance->SetBoolVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<bool>( DeformerBoolInputs, *this, SimulationContext, InputIndex))
283               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerTransformInputs.Num(); ++InputIndex)
285                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerTransformInputs, InputIndex)))
288                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<FTransform>::GetName())
290                     Вызывает DeformerInstance->SetTransformVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<FTransform>( DeformerTransformInputs, *this, SimulationContext, InputIndex))
295               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerNumericArrays.Num(); ++InputIndex)
297                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerNumericArrays, InputIndex)))
300                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<int32>>::GetName())
302                     Вызывает DeformerInstance->SetIntArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<int32>>( DeformerNumericArrays, *this, SimulationContext, InputIndex))
305                   Иначе
305                     Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<uint32>>::GetName())
307                       Вызывает DeformerInstance->SetIntArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<int32>>( DeformerNumericArrays, *this, SimulationContext, InputIndex))
310                     Иначе
310                       Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<double>>::GetName())
312                         Вызывает DeformerInstance->SetFloatArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<double>>( DeformerNumericArrays, *this, SimulationContext, InputIndex))
315                       Иначе
315                         Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<float>>::GetName())
317                           Вызывает DeformerInstance->SetFloatArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<double>>( DeformerNumericArrays, *this, SimulationContext, InputIndex))
322               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerVectorArrays.Num(); ++InputIndex)
324                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerVectorArrays, InputIndex)))
327                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FVector2D>>::GetName())
329                     Вызывает DeformerInstance->SetVector2ArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FVector2D>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
332                   Иначе
332                     Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FVector>>::GetName())
334                       Вызывает DeformerInstance->SetVectorArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FVector>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
337                     Иначе
337                       Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FVector4>>::GetName())
339                         Вызывает DeformerInstance->SetVector4ArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FVector4>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
342                       Иначе
342                         Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FQuat>>::GetName())
344                           Вызывает DeformerInstance->SetQuatArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FQuat>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
347                         Иначе
347                           Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FLinearColor>>::GetName())
349                             Вызывает DeformerInstance->SetLinearColorArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FLinearColor>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
352                           Иначе
352                             Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FIntPoint>>::GetName())
354                               Вызывает DeformerInstance->SetInt2ArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FIntPoint>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
357                             Иначе
357                               Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FIntVector3>>::GetName())
359                                 Вызывает DeformerInstance->SetInt3ArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FIntVector3>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
362                               Иначе
362                                 Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FIntVector4>>::GetName())
364                                   Вызывает DeformerInstance->SetInt4ArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FIntVector4>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
367                                 Иначе
367                                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FRotator>>::GetName())
369                                     Вызывает DeformerInstance->SetRotatorArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FRotator>>( DeformerVectorArrays, *this, SimulationContext, InputIndex))
374               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerBoolArrays.Num(); ++InputIndex)
376                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerBoolArrays, InputIndex)))
379                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FTransform>>::GetName())
381                     Вызывает DeformerInstance->SetBoolArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<bool>>( DeformerBoolArrays, *this, SimulationContext, InputIndex))
386               Цикл — for(int32 InputIndex = 0; InputIndex < DeformerTransformArrays.Num(); ++InputIndex)
388                 Если (const FDataflowInput* const DeformerInput = FindInput( UE::Groom::Private::GetConnectionReference(DeformerTransformArrays, InputIndex)))
391                   Если (DeformerInput->GetType() == TDataflowPolicyTypeName<TArray<FTransform>>::GetName())
393                     Вызывает DeformerInstance->SetTransformArrayVariable(DeformerInput->GetName(), UE::Groom::Private::GetPinValue<TArray<FTransform>>( DeformerTransformArrays, *this, SimulationContext, InputIndex))
404 Вызывает SetValue(SimulationContext, SolverProperties, &PhysicsSolvers)
```

<a id="sym-655030"></a>

## FAddSolverDeformerDataflowNode::OnInvalidate

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 407 · function

```
void FAddSolverDeformerDataflowNode::OnInvalidate()
```

AST · строки 407–408

```
408 Пустое тело функции.
```

<a id="sym-655031"></a>

## FAddSolverDeformerDataflowNode::AddPins

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 410 · function

```
TArray<UE::Dataflow::FPin> FAddSolverDeformerDataflowNode::AddPins()
```

AST · строки 410–554

```
412 Если (UOptimusDeformer* OptimusDeformer = Cast<UOptimusDeformer>(MeshDeformer))
414   Объявляет — TArray<UE::Dataflow::FPin> Pins;
415   Перебор — for (UOptimusVariableDescription* Variable : OptimusDeformer->GetVariables())
417     Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FIntProperty::StaticClass()))
419       Вызывает UE::Groom::Private::AddOptionPin<int32>(DeformerNumericInputs, *this, Variable->VariableName, Pins)
421     Иначе
421       Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FUInt32Property::StaticClass()))
423         Вызывает UE::Groom::Private::AddOptionPin<uint32>(DeformerNumericInputs, *this, Variable->VariableName, Pins)
425       Иначе
425         Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FDoubleProperty::StaticClass()))
427           Вызывает UE::Groom::Private::AddOptionPin<double>(DeformerNumericInputs, *this, Variable->VariableName, Pins)
429         Иначе
429           Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass()))
431             Вызывает UE::Groom::Private::AddOptionPin<float>(DeformerNumericInputs, *this, Variable->VariableName, Pins)
433           Иначе
433             Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FVector2D>::Get()))
435               Вызывает UE::Groom::Private::AddOptionPin<FVector2D>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
437             Иначе
437               Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FVector>::Get()))
439                 Вызывает UE::Groom::Private::AddOptionPin<FVector>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
441               Иначе
441                 Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FVector4>::Get()))
443                   Вызывает UE::Groom::Private::AddOptionPin<FVector4>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
445                 Иначе
445                   Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FQuat>::Get()))
447                     Вызывает UE::Groom::Private::AddOptionPin<FQuat>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
449                   Иначе
449                     Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FLinearColor>::Get()))
451                       Вызывает UE::Groom::Private::AddOptionPin<FLinearColor>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
453                     Иначе
453                       Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FIntPoint>::Get()))
455                         Вызывает UE::Groom::Private::AddOptionPin<FIntPoint>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
457                       Иначе
457                         Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FIntVector3>::Get()))
459                           Вызывает UE::Groom::Private::AddOptionPin<FIntVector3>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
461                         Иначе
461                           Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FIntVector4>::Get()))
463                             Вызывает UE::Groom::Private::AddOptionPin<FIntVector4>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
465                           Иначе
465                             Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FRotator>::Get()))
467                               Вызывает UE::Groom::Private::AddOptionPin<FRotator>(DeformerVectorInputs, *this, Variable->VariableName, Pins)
469                             Иначе
469                               Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FNameProperty::StaticClass()))
471                                 Вызывает UE::Groom::Private::AddOptionPin<FName>(DeformerStringInputs, *this, Variable->VariableName, Pins)
473                               Иначе
473                                 Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(*FBoolProperty::StaticClass()))
475                                   Вызывает UE::Groom::Private::AddOptionPin<bool>(DeformerBoolInputs, *this, Variable->VariableName, Pins)
477                                 Иначе
477                                   Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FTransform>::Get()))
479                                     Вызывает UE::Groom::Private::AddOptionPin<FTransform>(DeformerTransformInputs, *this, Variable->VariableName, Pins)
481                                   Иначе
481                                     Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FIntProperty::StaticClass()))
483                                       Вызывает UE::Groom::Private::AddOptionPin<TArray<int32>>(DeformerNumericArrays, *this, Variable->VariableName, Pins)
485                                     Иначе
485                                       Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FUInt32Property::StaticClass()))
487                                         Вызывает UE::Groom::Private::AddOptionPin<TArray<uint32>>(DeformerNumericArrays, *this, Variable->VariableName, Pins)
489                                       Иначе
489                                         Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FDoubleProperty::StaticClass()))
491                                           Вызывает UE::Groom::Private::AddOptionPin<TArray<double>>(DeformerNumericArrays, *this, Variable->VariableName, Pins)
493                                         Иначе
493                                           Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FFloatProperty::StaticClass()))
495                                             Вызывает UE::Groom::Private::AddOptionPin<TArray<float>>(DeformerNumericArrays, *this, Variable->VariableName, Pins)
497                                           Иначе
497                                             Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FVector2D>::Get()))
499                                               Вызывает UE::Groom::Private::AddOptionPin<TArray<FVector2D>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
501                                             Иначе
501                                               Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FVector>::Get()))
503                                                 Вызывает UE::Groom::Private::AddOptionPin<TArray<FVector>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
505                                               Иначе
505                                                 Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FVector4>::Get()))
507                                                   Вызывает UE::Groom::Private::AddOptionPin<TArray<FVector4>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
509                                                 Иначе
509                                                   Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FQuat>::Get()))
511                                                     Вызывает UE::Groom::Private::AddOptionPin<TArray<FQuat>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
513                                                   Иначе
513                                                     Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FLinearColor>::Get()))
515                                                       Вызывает UE::Groom::Private::AddOptionPin<TArray<FLinearColor>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
517                                                     Иначе
517                                                       Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FIntPoint>::Get()))
519                                                         Вызывает UE::Groom::Private::AddOptionPin<TArray<FIntPoint>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
521                                                       Иначе
521                                                         Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FIntVector3>::Get()))
523                                                           Вызывает UE::Groom::Private::AddOptionPin<TArray<FIntVector3>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
525                                                         Иначе
525                                                           Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FIntVector4>::Get()))
527                                                             Вызывает UE::Groom::Private::AddOptionPin<TArray<FIntVector4>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
529                                                           Иначе
529                                                             Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FRotator>::Get()))
531                                                               Вызывает UE::Groom::Private::AddOptionPin<TArray<FRotator>>(DeformerVectorArrays, *this, Variable->VariableName, Pins)
533                                                             Иначе
533                                                               Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FNameProperty::StaticClass()))
535                                                                 Вызывает UE::Groom::Private::AddOptionPin<TArray<FName>>(DeformerStringArrays, *this, Variable->VariableName, Pins)
537                                                               Иначе
537                                                                 Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(*FBoolProperty::StaticClass()))
539                                                                   Вызывает UE::Groom::Private::AddOptionPin<TArray<bool>>(DeformerBoolArrays, *this, Variable->VariableName, Pins)
541                                                                 Иначе
541                                                                   Если (Variable->DataType == FOptimusDataTypeRegistry::Get().FindArrayType(TBaseStructure<FTransform>::Get()))
543                                                                     Вызывает UE::Groom::Private::AddOptionPin<TArray<FTransform>>(DeformerTransformArrays, *this, Variable->VariableName, Pins)
545                                                                   Иначе
547                                                                     Вызывает UE_LOGF(LogTemp, Error, "Unsupported Dataflow variable type")
550   Возвращает Pins
553 Возвращает Super::AddPins()
```

<a id="sym-655032"></a>

## FAddSolverDeformerDataflowNode::GetPinsToRemove

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 556 · function

```
TArray<UE::Dataflow::FPin> FAddSolverDeformerDataflowNode::GetPinsToRemove() const
```

AST · строки 556–575

```
558 Если (!DeformerNumericInputs.IsEmpty() || !DeformerStringInputs.IsEmpty() || !DeformerVectorInputs.IsEmpty() || !DeformerBoolInputs.IsEmpty() || !DeformerTransformInputs.IsEmpty())
560   Объявляет — TArray<UE::Dataflow::FPin> Pins;
561   Вызывает UE::Groom::Private::GatherOptionPins(DeformerNumericInputs, *this, Pins)
562   Вызывает UE::Groom::Private::GatherOptionPins(DeformerVectorInputs, *this, Pins)
563   Вызывает UE::Groom::Private::GatherOptionPins(DeformerStringInputs, *this, Pins)
564   Вызывает UE::Groom::Private::GatherOptionPins(DeformerBoolInputs, *this, Pins)
565   Вызывает UE::Groom::Private::GatherOptionPins(DeformerTransformInputs, *this, Pins)
567   Вызывает UE::Groom::Private::GatherOptionPins(DeformerNumericArrays, *this, Pins)
568   Вызывает UE::Groom::Private::GatherOptionPins(DeformerVectorArrays, *this, Pins)
569   Вызывает UE::Groom::Private::GatherOptionPins(DeformerStringArrays, *this, Pins)
570   Вызывает UE::Groom::Private::GatherOptionPins(DeformerBoolArrays, *this, Pins)
571   Вызывает UE::Groom::Private::GatherOptionPins(DeformerTransformArrays, *this, Pins)
572   Возвращает Pins
574 Возвращает Super::GetPinsToRemove()
```

<a id="sym-655033"></a>

## FAddSolverDeformerDataflowNode::OnPinRemoved

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 577 · function

```
void FAddSolverDeformerDataflowNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 577–594

```
579 Если (!DeformerNumericInputs.IsEmpty() || !DeformerStringInputs.IsEmpty() || !DeformerVectorInputs.IsEmpty() || !DeformerBoolInputs.IsEmpty() || !DeformerTransformInputs.IsEmpty())
581   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerNumericInputs, *this, Pin)
582   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerVectorInputs, *this, Pin)
583   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerStringInputs, *this, Pin)
584   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerBoolInputs, *this, Pin)
585   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerTransformInputs, *this, Pin)
587   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerNumericArrays, *this, Pin)
588   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerVectorArrays, *this, Pin)
589   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerStringArrays, *this, Pin)
590   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerBoolArrays, *this, Pin)
591   Вызывает UE::Groom::Private::RemoveOptionPin(DeformerTransformArrays, *this, Pin)
593 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-655034"></a>

## FAddSolverDeformerDataflowNode::PostSerialize

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/AddSolverDeformerNode.cpp, строка 596 · function

```
void FAddSolverDeformerDataflowNode::PostSerialize(const FArchive & Ar)
```

AST · строки 596–636

```
601 Если (Ar.IsLoading())
603   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerNumericInputs, *this)
604   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerVectorInputs, *this)
605   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerStringInputs, *this)
606   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerBoolInputs, *this)
607   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerTransformInputs, *this)
609   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerNumericArrays, *this)
610   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerVectorArrays, *this)
611   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerStringArrays, *this)
612   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerBoolArrays, *this)
613   Вызывает UE::Groom::Private::RegisterArrayConnection(DeformerTransformArrays, *this)
615   Если (Ar.IsTransacting())
617     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerNumericInputs, *this)
618     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerVectorInputs, *this)
619     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerStringInputs, *this)
620     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerBoolInputs, *this)
621     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerTransformInputs, *this)
623     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerNumericArrays, *this)
624     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerVectorArrays, *this)
625     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerStringArrays, *this)
626     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerBoolArrays, *this)
627     Вызывает UE::Groom::Private::UnregisterArrayConnection(DeformerTransformArrays, *this)
629   Иначе
631     Вызывает ensureAlways((DeformerNumericInputs.Num() + DeformerVectorInputs.Num() + DeformerStringInputs.Num() + DeformerBoolInputs.Num() + DeformerTransformInputs.Num() + DeformerNumericArrays.Num() + DeformerVectorArrays.Num() + DeformerStringArrays.Num() + DeformerBoolArrays.Num() + DeformerTransformArrays.Num() + 2)== GetNumInputs())
```

<a id="sym-655035"></a>

## UE::Groom::FGroomCacheAdapter::~FGroomCacheAdapter

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 18 · function

```
UE::Groom::FGroomCacheAdapter::~FGroomCacheAdapter()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-655036"></a>

## UE::Groom::FGroomCacheAdapter::SupportsComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 21 · function

```
Chaos::FComponentCacheAdapter::SupportType UE::Groom::FGroomCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 21–34

```
23 Объявляет — const UClass* Desired = GetDesiredClass();
24 Если (InComponentClass == Desired)
26   Возвращает Chaos::FComponentCacheAdapter::SupportType::Direct
28 Иначе
28   Если (InComponentClass->IsChildOf(Desired))
30     Возвращает Chaos::FComponentCacheAdapter::SupportType::Derived
33 Возвращает Chaos::FComponentCacheAdapter::SupportType::None
```

<a id="sym-655037"></a>

## UE::Groom::FGroomCacheAdapter::GetDesiredClass

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 36 · function

```
UClass * UE::Groom::FGroomCacheAdapter::GetDesiredClass() const
```

Возвращает результат UGroomComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UGroomComponent::StaticClass()
```

<a id="sym-655038"></a>

## UE::Groom::FGroomCacheAdapter::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 41 · function

```
uint8 UE::Groom::FGroomCacheAdapter::GetPriority() const
```

AST · строки 41–44

```
43 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-655039"></a>

## UE::Groom::FGroomCacheAdapter::GetGuid

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 46 · function

```
FGuid UE::Groom::FGroomCacheAdapter::GetGuid() const
```

AST · строки 46–51

```
48 Объявляет — FGuid NewGuid;
49 Вызывает checkSlow(FGuid::Parse(TEXT("FC61D2A13092410CBCF2F767C8490986"), NewGuid))
50 Возвращает NewGuid
```

<a id="sym-655040"></a>

## UE::Groom::FGroomCacheAdapter::GetComponentSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 53 · function

```
Chaos::FPhysicsSolver * UE::Groom::FGroomCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–56

```
55 Возвращает nullptr
```

<a id="sym-655041"></a>

## UE::Groom::FGroomCacheAdapter::BuildEventsSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 58 · function

```
Chaos::FPhysicsSolverEvents * UE::Groom::FGroomCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 58–71

```
60 Если (UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent))
62   Если (GroomComponent->GetGroomSolver())
64     Если (UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(GroomComponent->GetGroomSolver()))
66       Возвращает static_cast<FDataflowGroomSolverProxy*>(GroomSolver->GetSimulationProxy())
70 Возвращает nullptr
```

<a id="sym-655042"></a>

## UE::Groom::FGroomCacheAdapter::ValidForPlayback

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 73 · function

```
bool UE::Groom::FGroomCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 73–77

```
75 Объявляет — const UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent);
76 Возвращает GroomComponent != nullptr
```

<a id="sym-655043"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForLoad

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 79 · function

```
void UE::Groom::FGroomCacheAdapter::InitializeForLoad(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

AST · строки 79–98

```
81 Записывает в bIsLoading значение true
82 Если (UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent))
84   Если (UChaosCache* ChaosCache = InObserved.GetChaosCache())
86     Если (ChaosCache->GetCacheData() && !GroomComponent->GetGroomCache())
88       Вызывает GroomComponent->SetGroomCache(Cast<UGroomCache>(ChaosCache->GetCacheData()))
89       Вызывает GroomComponent->SetManualTick(true)
91       Если (GroomComponent->GroomAsset && !GroomComponent->GroomAsset->GetEnableSimulationCache())
93         Вызывает GroomComponent->GroomAsset->ValidateSimulationCache()
```

<a id="sym-655044"></a>

## UE::Groom::FGroomCacheAdapter::SetRestState

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 100 · function

```
void UE::Groom::FGroomCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

AST · строки 100–119

```
102 Если (bIsLoading)
104   Если (UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent))
106     Если (UGroomCache* GroomCache = GroomComponent->GetGroomCache())
108       Если (InTime < GroomCache->GetDuration())
112         Объявляет — const float CacheDt = GroomCache->GetGroomAnimationInfo().SecondsPerFrame;
113         Объявляет — const float CorrectedTime = FMath::Max(0.0f, float(InTime) - CacheDt);
114         Вызывает GroomComponent->TickAtThisTime(CorrectedTime, /*bInIsRunning=*/true, /*bInBackwards=*/false, /*bInIsLooping=*/true)
```

<a id="sym-655045"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForRecord

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 121 · function

```
bool UE::Groom::FGroomCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

AST · строки 121–165

```
123 Записывает в bIsLoading значение false
124 Если (UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent))
126   Объявляет — FGroomCacheData& GroomCache = GroomCaches.FindOrAdd(InComponent);
128   Записывает в GroomCache.AnimInfo.Attributes значение EGroomCacheAttributes::Position
129   Записывает в GroomCache.AnimInfo.StartFrame значение 0
130   Записывает в GroomCache.AnimInfo.StartTime значение 0.0f
131   Записывает в GroomCache.AnimInfo.EndFrame значение 0
132   Записывает в GroomCache.AnimInfo.EndTime значение 0.0f
134   Вызывает GroomCache.PositionsBuffer.Reset()
135   Вызывает GroomCache.CacheTimes.Reset()
136   Записывает в GroomCache.CacheName значение InObserved.CacheName.ToString()
137   Записывает в GroomCache.CacheProcessor значение FGroomCacheProcessor(EGroomCacheType::Guides, GroomCache.AnimInfo.Attributes)
139   Вызывает GroomComponent->SetGroomCache(nullptr)
140   Вызывает GroomComponent->SetManualTick(false)
144   Вызывает GroomComponent->RecreateRenderState_Concurrent()
146   Если (UChaosCache* ChaosCache = InObserved.GetChaosCache())
148     Ветка препроцессора — #if WITH_EDITOR
149       Если (!ChaosCache->GetCacheData())
151         Объявляет — FString PackageNameCache, NameCache;
152         Вызывает FHairStrandsCore::AssetHelper().CreateFilename(GroomComponent->GroomAsset->GetOutermost()->GetName(), TEXT("_GroomCache"), PackageNameCache, NameCache)
153         Объявляет — UPackage* PackageCache = CreatePackage(*PackageNameCache);
155         Объявляет — UGroomCache* CacheData = NewObject<UGroomCache>(PackageCache, *NameCache, RF_Public | RF_Standalone | RF_Transactional);
156         Вызывает FHairStrandsCore::AssetHelper().RegisterAsset(CacheData)
158         Вызывает ChaosCache->SetCacheData(CacheData)
160       Записывает в GroomCache.CacheAsset значение Cast<UGroomCache>(ChaosCache->GetCacheData())
164 Возвращает true
```

<a id="sym-655046"></a>

## UE::Groom::FGroomCacheAdapter::Record_PostSolve

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 167 · function

```
void UE::Groom::FGroomCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComponent,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

AST · строки 167–191

```
169 Если (!bIsLoading)
171   Если (const UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(InComponent))
173     Если (FGroomCacheData* GroomCache = GroomCaches.Find(InComponent))
175       Объявляет — TSharedPtr<FStrandsPositionOutput> PositionOutput = MakeShared<FStrandsPositionOutput>();
176       Вызывает GroomCache->PositionsBuffer.Add(PositionOutput)
177       Вызывает GroomCache->CacheTimes.Add(InTime)
179       Ветка препроцессора — #if WITH_EDITOR
180         Вызывает ReadbackTasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady([GroomComponent, PositionOutput]( ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent) { RequestStrandsPosition(GroomComponent, PositionOutput, true); }, TStatId(), nullptr, ENamedThreads::Type::RHIThread))
186       Операция — GroomCache->AnimInfo.EndFrame++
187       Записывает в GroomCache->AnimInfo.EndTime значение InTime
```

<a id="sym-655047"></a>

## UE::Groom::FGroomCacheAdapter::Record_PostSolve::__anonc12baa9c0102

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 182 · function

```
UE::Groom::FGroomCacheAdapter::Record_PostSolve::__anonc12baa9c0102( ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent)
```

Лямбда AST · строки 182–184

```
180 Захват лямбды — [GroomComponent, PositionOutput]
183 Вызывает RequestStrandsPosition(GroomComponent, PositionOutput, true)
```

<a id="sym-655048"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForPlayback

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 193 · function

```
bool UE::Groom::FGroomCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

AST · строки 193–197

```
195 Записывает в bIsLoading значение false
196 Возвращает false
```

<a id="sym-655049"></a>

## UE::Groom::FillGuidesPositions

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 199 · function

```
void UE::Groom::FillGuidesPositions(const FStrandsPositionOutput & PositionsBuffer,TArray<FGroomCacheInputData> & GroupsData)
```

AST · строки 199–222

```
201 Если (PositionsBuffer.IsValid() && PositionsBuffer.Groups.Num() == GroupsData.Num())
203   Цикл — for(uint32 GroupIndex = 0, NumGroups = GroupsData.Num(); GroupIndex < NumGroups; ++GroupIndex)
205     Объявляет — const FStrandsPositionOutput::FGroup& PositionsGroup = PositionsBuffer.Groups[GroupIndex];
206     Объявляет — TArray<FVector3f>& GuidesPositions = GroupsData[GroupIndex].Guides.StrandsPoints.PointsPosition;
208     Объявляет — const uint32 NumPoints = GuidesPositions.Num();
209     Объявляет — uint32 PointIndex = 0;
210     Цикл — for(uint32 GuideIndex = 0, NumGuides = PositionsGroup.Num(); GuideIndex < NumGuides; ++GuideIndex)
214       Цикл — for(int32 VertexIndex = 0, NumVertices = PositionsGroup[GuideIndex].Num(); VertexIndex < NumVertices && PointIndex < NumPoints; ++VertexIndex, ++PointIndex)
217         Записывает в GuidesPositions[PointIndex] значение PositionsGroup[GuideIndex][VertexIndex]
```

<a id="sym-655050"></a>

## UE::Groom::FGroomCacheAdapter::WaitForSolverTasks

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 224 · function

```
void UE::Groom::FGroomCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

AST · строки 224–230

```
226 Если (ReadbackTasks.Num())
228   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(ReadbackTasks, ENamedThreads::GameThread)
```

<a id="sym-655051"></a>

## UE::Groom::FGroomCacheAdapter::FillCacheProcessor

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 234 · function

```
void UE::Groom::FGroomCacheAdapter::FillCacheProcessor(const UGroomComponent * GroomComponent,FGroomCacheData & GroomCache,const int32 NumFrames,float & MaxTime,int32 & MaxFrame)
```

AST · строки 234–258

```
236 Если (UGroomAsset* GroomAsset = GroomComponent->GroomAsset)
238   Объявляет — TArray<FGroomCacheInputData> GroupsData;
239   Если (UE::Groom::BuildGroupsData(GroomAsset->GetHairDescription(), GroomAsset->GetHairGroupsPlatformData(), GroomAsset->GetHairGroupsInfo(), GroomAsset->GetHairGroupsInterpolation(), GroupsData))
241     Если (GroomCache.PositionsBuffer.Num() == NumFrames)
243       Цикл — for(int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
245         Если (GroomCache.PositionsBuffer[FrameIndex]->IsValid())
247           Записывает в MaxTime значение FMath::Max(MaxTime, GroomCache.CacheTimes[FrameIndex])
248           Записывает в MaxFrame значение FMath::Max(MaxFrame, FrameIndex+1)
250           Объявляет — TArray<FGroomCacheInputData> LocalData = GroupsData;
251           Вызывает FillGuidesPositions(*GroomCache.PositionsBuffer[FrameIndex], LocalData)
252           Вызывает GroomCache.CacheProcessor.AddGroomSample(MoveTemp(LocalData))
```

<a id="sym-655052"></a>

## UE::Groom::FGroomCacheAdapter::Finalize

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomCacheAdapter.cpp, строка 262 · function

```
void UE::Groom::FGroomCacheAdapter::Finalize()
```

AST · строки 262–308

```
264 Если (!bIsLoading)
266   Перебор — for(TPair<UPrimitiveComponent*,FGroomCacheData>& GroomCache : GroomCaches)
268     Если (UGroomComponent* GroomComponent = CastChecked<UGroomComponent>(GroomCache.Key))
270       Ветка препроцессора — #if WITH_EDITORONLY_DATA
271         Если (!GroomCache.Value.PositionsBuffer.IsEmpty())
273           Объявляет — float MaxTime = -TNumericLimits<float>::Max();
274           Объявляет — int32 MaxFrame = -TNumericLimits<int32>::Max();
275           Вызывает FillCacheProcessor(GroomComponent, GroomCache.Value, GroomCache.Value.AnimInfo.EndFrame - GroomCache.Value.AnimInfo.StartFrame, MaxTime, MaxFrame)
278           Записывает в GroomCache.Value.AnimInfo.EndTime значение MaxTime
279           Записывает в GroomCache.Value.AnimInfo.EndFrame значение MaxFrame
281           Записывает в GroomCache.Value.AnimInfo.NumFrames значение GroomCache.Value.AnimInfo.EndFrame - GroomCache.Value.AnimInfo.StartFrame
282           Записывает в GroomCache.Value.AnimInfo.Duration значение GroomCache.Value.AnimInfo.EndTime - GroomCache.Value.AnimInfo.StartTime
283           Записывает в GroomCache.Value.AnimInfo.SecondsPerFrame значение GroomCache.Value.AnimInfo.NumFrames > 0 ? GroomCache.Value.AnimInfo.Duration / GroomCache.Value.AnimInfo.NumFrames : 0.0f
287           Вызывает GroomCache.Value.PositionsBuffer.Reset()
288           Вызывает GroomCache.Value.CacheTimes.Reset()
289           Если (GroomCache.Value.CacheAsset)
291             Вызывает GroomCache.Value.CacheAsset->Initialize(EGroomCacheType::Guides)
292             Вызывает UE::Groom::BuildGroomCache(GroomCache.Value.CacheProcessor, GroomCache.Value.AnimInfo, GroomCache.Value.CacheAsset)
294             Если (GroomCache.Value.CacheAsset->MarkPackageDirty())
296               Вызывает FHairStrandsCore::SaveAsset(GroomCache.Value.CacheAsset)
301       Вызывает GroomComponent->SetGroomCache(nullptr)
302       Вызывает GroomComponent->SetManualTick(false)
306 Вызывает GroomCaches.Reset()
307 Вызывает ReadbackTasks.Reset()
```

<a id="sym-655053"></a>

## UE::Groom::Private::GatherViewLocations

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 12 · function

```
void UE::Groom::Private::GatherViewLocations(const UWorld * LocalWorld,TArray<FVector> & ViewLocations)
```

AST · строки 12–35

```
14 Если (LocalWorld)
16   Если (LocalWorld->GetPlayerControllerIterator())
18     Цикл — for (FConstPlayerControllerIterator Iterator = LocalWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
20       Объявляет — APlayerController* PlayerController = Iterator->Get();
21       Если (PlayerController && PlayerController->IsLocalPlayerController())
23         Объявляет — FVector PlayerLocation;
23         Объявляет — FRotator CameraRotation;
24         Вызывает PlayerController->GetPlayerViewPoint(PlayerLocation, CameraRotation)
26         Вызывает ViewLocations.Add(PlayerLocation)
30   Иначе
32     Записывает в ViewLocations значение LocalWorld->ViewLocationsRenderedLastFrame
```

<a id="sym-655054"></a>

## UE::Groom::Private::GetGroomBounds

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 37 · function

```
FBox UE::Groom::Private::GetGroomBounds(const UGroomComponent * GroomComponent,const int32 GroupIndex)
```

AST · строки 37–64

```
39 Объявляет — FBox LocalBounds(EForceInit::ForceInitToZero);
40 Если (GroomComponent && GroomComponent->GroomAsset)
42   Объявляет — const FTransform LocalToWorld = GroomComponent->GetComponentTransform();
43   Объявляет — const FHairGroupPlatformData& GroupData = GroomComponent->GroomAsset->GetHairGroupsPlatformData()[GroupIndex];
44   Если (GroupData.Guides.HasValidData())
49     Объявляет — const float InvScale = 1.f / LocalToWorld.GetMaximumAxisScale();
52     Объявляет — const FHairGroupDesc Desc = GroomComponent->GroomGroupsDesc[GroupIndex];
53     Объявляет — const FVector HairBorder(0.5f * Desc.HairWidth * FMath::Max3(1.0f, Desc.HairRootScale, Desc.HairTipScale) * InvScale);
55     Обновляет LocalBounds операцией += с GroupData.Guides.GetBounds()
57     Обновляет LocalBounds.Min операцией -= с HairBorder
58     Обновляет LocalBounds.Max операцией += с HairBorder
60     Возвращает LocalBounds.TransformBy(LocalToWorld)
63 Возвращает LocalBounds
```

<a id="sym-655055"></a>

## UGroomSolverComponent::UGroomSolverComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 67 · function

```
UGroomSolverComponent::UGroomSolverComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–79

```
68 Инициализирует — : Super(ObjectInitializer)
70 Записывает в PrimaryComponentTick.bCanEverTick значение true
71 Записывает в bTickInEditor значение true
72 Записывает в bAutoActivate значение true
73 Записывает в bSelectable значение true
74 Записывает в Mobility значение EComponentMobility::Movable
75 Записывает в bCanEverAffectNavigation значение false
78 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-655056"></a>

## UGroomSolverComponent::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 83 · function

```
void UGroomSolverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 83–92

```
85 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
87 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
88 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGroomSolverComponent, MeshDeformer))
90   Вызывает SetDeformerSolver(MeshDeformer)
```

<a id="sym-655057"></a>

## UGroomSolverComponent::OnRegister

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 96 · function

```
void UGroomSolverComponent::OnRegister()
```

AST · строки 96–102

```
98 Вызывает Super::OnRegister()
100 Записывает в DeformerInstance значение (MeshDeformer != nullptr) ? MeshDeformer->CreateInstance(this, DeformerSettings) : nullptr
101 Записывает в GroomSolverProxy.DeformerInstance значение DeformerInstance
```

<a id="sym-655058"></a>

## UGroomSolverComponent::OnUnregister

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 104 · function

```
void UGroomSolverComponent::OnUnregister()
```

AST · строки 104–110

```
106 Вызывает Super::OnUnregister()
108 Записывает в DeformerInstance значение nullptr
109 Записывает в GroomSolverProxy.DeformerInstance значение nullptr
```

<a id="sym-655059"></a>

## UGroomSolverComponent::SelectDynamicCurves

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 112 · function

```
void UGroomSolverComponent::SelectDynamicCurves()
```

AST с фрагментами · строки 112–220

```
114 Объявляет — TArray<FVector> ViewLocations;
115 Вызывает UE::Groom::Private::GatherViewLocations(GetWorld(), ViewLocations)
117 Вызывает SolverSettings.CurveDynamicIndices.Reset()
118 Вызывает SolverSettings.CurveKinematicIndices.Reset()
119 Вызывает SolverSettings.PointDynamicIndices.Reset()
120 Вызывает SolverSettings.PointKinematicIndices.Reset()
121 Вызывает SolverSettings.ObjectDistanceLods.Reset()
123 Объявляет — static constexpr int32 GroupSize = 64;
125 Если (ViewLocations.Num() > 0)
127   Объявляет — uint32 CurveOffset = 0, PointOffset = 0;
128   Перебор — for(const TObjectPtr<UGroomComponent>& GroomComponent : GetGroomComponents())
130     Если (GroomComponent && GroomComponent->GroomAsset)
132       Объявляет — const FBoxSphereBounds GroomBounds = GroomComponent->CalcBounds(GroomComponent->GetComponentTransform());
134       Объявляет — FVector::FReal MinDistance = FMath::Square(WORLD_MAX);
135       Перебор — for (const FVector& ViewLocation : ViewLocations)
137         Записывает в MinDistance значение FMath::Min(MinDistance, (GroomBounds.Origin - ViewLocation).SizeSquared())
139       Записывает в MinDistance значение FMath::Sqrt(MinDistance)
141       Объявляет — const bool bHasValidBounds = GetSolverSettings().MaxLODDistance >= GetSolverSettings().MinLODDistance;
142       Объявляет — const FVector::FReal DistanceRatio = bHasValidBounds ? FMath::Clamp((MinDistance - GetSolverSettings().MinLODDistance) / (GetSolverSettings().MaxLODDistance - GetSolverSettings().MinLODDistance), 0.0f, 1.0f) : 1.0f;
145       Если (!bHasValidBounds)
147         Вызывает UE_LOGF(LogTemp, Warning, "Groom solver max distance should be higher than the min distance")
150       Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
152       Объявляет — int32 TotalNumPoints = 0;
153       Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
155         Объявляет — const FHairGroupInstance* GroupInstance = GroomComponent->GetGroupInstance(GroupIndex);
156         Если (GroomComponent->IsDeformationEnable(GroupIndex) && GroupInstance && GroupInstance->Guides.IsValid())
158           Обновляет TotalNumPoints операцией += с (1.0-DistanceRatio) * GroupInstance->Guides.GetData().GetNumPoints()
161       Объявляет — const float PointsScale = FMath::Clamp(GetSolverSettings().MaxPointsCount / static_cast<float>(TotalNumPoints), 0.0f, 1.0f);
162       Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
164         Объявляет — const FHairGroupInstance* GroupInstance = GroomComponent->GetGroupInstance(GroupIndex);
165         Если (GroomComponent->IsDeformationEnable(GroupIndex) && GroupInstance && GroupInstance->Guides.IsValid())
167           Объявляет — const int32 NumTotalCurves = GroupInstance->Guides.GetData().GetNumCurves();
168           Объявляет — const int32 NumTotalPoints = GroupInstance->Guides.GetData().GetNumPoints();
170           Объявляет — const int32 NumCurvePoints = NumTotalPoints / NumTotalCurves;
171           Объявляет — const int32 NumDynamicCurves = (1.0-DistanceRatio) * NumTotalCurves * PointsScale;
173           Объявляет — const int32 NumDynamicPoints = NumDynamicCurves * NumCurvePoints;
174           Объявляет — const int32 NumKinematicPoints = NumTotalPoints-NumDynamicPoints;
176           Объявляет — const int32 NumDynamicPadding = FMath::CeilToInt32(NumDynamicPoints / static_cast<float>(GroupSize)) * GroupSize - NumDynamicPoints;
177           Объявляет — const int32 NumKinematicPadding = FMath::CeilToInt32(NumKinematicPoints / static_cast<float>(GroupSize)) * GroupSize - NumKinematicPoints;
179           Цикл — for (int32 CurveIndex = 0; CurveIndex < NumDynamicCurves; ++CurveIndex)
181             Вызывает SolverSettings.CurveDynamicIndices.Add(CurveOffset + CurveIndex)
183           Цикл — for (int32 CurveIndex = NumDynamicCurves; CurveIndex < NumTotalCurves; ++CurveIndex)
185             Вызывает SolverSettings.CurveKinematicIndices.Add(CurveOffset + CurveIndex)
187           Цикл — for (int32 PointIndex = 0; PointIndex < NumDynamicPoints; ++PointIndex)
189             Вызывает SolverSettings.PointDynamicIndices.Add(PointOffset + PointIndex)
191           Цикл — for (int32 PointIndex = 0; PointIndex < NumDynamicPadding; ++PointIndex)
193             Вызывает SolverSettings.PointDynamicIndices.Add(INDEX_NONE)
195           Цикл — for (int32 PointIndex = NumDynamicPoints; PointIndex < NumTotalPoints; ++PointIndex)
197             Вызывает SolverSettings.PointKinematicIndices.Add(PointOffset + PointIndex)
199           Цикл — for (int32 PointIndex = 0; PointIndex < NumKinematicPadding; ++PointIndex)
201             Вызывает SolverSettings.PointKinematicIndices.Add(INDEX_NONE)
204           Объявляет — const int32 NumObjectLODs = FMath::CeilLogTwo(NumTotalCurves);
205           Объявляет — const uint32 ObjectLod = NumObjectLODs - 1 - FMath::FloorLog2(NumDynamicCurves);
207           Вызывает SolverSettings.ObjectDistanceLods.Add(ObjectLod)
209           Обновляет CurveOffset операцией += с NumTotalCurves
210           Обновляет PointOffset операцией += с NumTotalPoints
```

<a id="sym-655060"></a>

## UGroomSolverComponent::TickComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 222 · function

```
void UGroomSolverComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 222–232

```
224 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
226 Если (DeformerInstance != nullptr)
228   Вызывает MarkRenderDynamicDataDirty()
231 Вызывает SelectDynamicCurves()
```

<a id="sym-655061"></a>

## UGroomSolverComponent::SendRenderDynamicData_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 234 · function

```
void UGroomSolverComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 234–246

```
236 Вызывает Super::SendRenderDynamicData_Concurrent()
238 Если (DeformerInstance != nullptr )
240   Объявляет — UMeshDeformerInstance::FEnqueueWorkDesc Desc;
241   Записывает в Desc.Scene значение GetScene()
242   Записывает в Desc.OwnerName значение GetFName()
243   Записывает в Desc.ExecutionGroup значение UMeshDeformerInstance::ExecutionGroup_BeginInitViews
244   Вызывает DeformerInstance->EnqueueWork(Desc)
```

<a id="sym-655062"></a>

## UGroomSolverComponent::CreateRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 248 · function

```
void UGroomSolverComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 248–256

```
250 Если (DeformerInstance)
252   Вызывает DeformerInstance->AllocateResources()
255 Вызывает Super::CreateRenderState_Concurrent(Context)
```

<a id="sym-655063"></a>

## UGroomSolverComponent::DestroyRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 258 · function

```
void UGroomSolverComponent::DestroyRenderState_Concurrent()
```

AST · строки 258–266

```
260 Вызывает Super::DestroyRenderState_Concurrent()
262 Если (DeformerInstance)
264   Вызывает DeformerInstance->ReleaseResources()
```

<a id="sym-655064"></a>

## UGroomSolverComponent::AddGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 268 · function

```
void UGroomSolverComponent::AddGroomComponent(UGroomComponent * GroomPhysicsComponent)
```

AST · строки 268–279

```
270 Если (GroomPhysicsComponent)
272   Вызывает GroomComponents.Add(GroomPhysicsComponent)
273   Вызывает GroomPhysicsComponent->SetGroomSolver(this)
275   Ветка препроцессора — #if WITH_EDITOR
276     Вызывает GroomPhysicsComponent->InvalidateAndRecreate()
```

<a id="sym-655065"></a>

## UGroomSolverComponent::RemoveGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 281 · function

```
void UGroomSolverComponent::RemoveGroomComponent(UGroomComponent * GroomPhysicsComponent)
```

AST · строки 281–292

```
283 Если (GroomPhysicsComponent)
285   Вызывает GroomComponents.Remove(GroomPhysicsComponent)
286   Вызывает GroomPhysicsComponent->SetGroomSolver(nullptr)
288   Ветка препроцессора — #if WITH_EDITOR
289     Вызывает GroomPhysicsComponent->InvalidateAndRecreate()
```

<a id="sym-655066"></a>

## UGroomSolverComponent::ResetGroomComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 294 · function

```
void UGroomSolverComponent::ResetGroomComponents()
```

AST · строки 294–301

```
296 Перебор — for(UGroomComponent* GroomPhysicsComponent : GroomComponents)
298   Вызывает GroomPhysicsComponent->SetGroomSolver(nullptr)
300 Вызывает GroomComponents.Reset()
```

<a id="sym-655067"></a>

## UGroomSolverComponent::AddCollisionComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 303 · function

```
void UGroomSolverComponent::AddCollisionComponent(UMeshComponent * CollisionComponent,const int32 LODIndex)
```

Передаёт управление CollisionComponents.Add с аргументами CollisionComponent, LODIndex. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает CollisionComponents.Add(CollisionComponent, LODIndex)
```

<a id="sym-655068"></a>

## UGroomSolverComponent::RemoveCollisionComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 308 · function

```
void UGroomSolverComponent::RemoveCollisionComponent(UMeshComponent * CollisionComponent)
```

Передаёт управление CollisionComponents.Remove с аргументами CollisionComponent. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает CollisionComponents.Remove(CollisionComponent)
```

<a id="sym-655069"></a>

## UGroomSolverComponent::ResetCollisionComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 313 · function

```
void UGroomSolverComponent::ResetCollisionComponents()
```

Передаёт управление CollisionComponents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает CollisionComponents.Reset()
```

<a id="sym-655070"></a>

## UGroomSolverComponent::SetDeformerSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/GroomSolverComponent.cpp, строка 318 · function

```
void UGroomSolverComponent::SetDeformerSolver(UMeshDeformer * DeformerSolver)
```

AST · строки 318–334

```
320 Записывает в MeshDeformer значение DeformerSolver
321 Если (MeshDeformer && !IsBeingDestroyed())
323   Записывает в DeformerSettings значение MeshDeformer->CreateSettingsInstance(this)
324   Записывает в DeformerInstance значение MeshDeformer->CreateInstance(this, DeformerSettings)
325   Записывает в GroomSolverProxy.DeformerInstance значение DeformerInstance
327 Иначе
329   Записывает в DeformerSettings значение nullptr
330   Записывает в DeformerInstance значение nullptr
331   Записывает в GroomSolverProxy.DeformerInstance значение nullptr
333 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-655071"></a>

## FHairStrandsSolverModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/HairStrandsSolverModule.cpp, строка 9 · function

```
void FHairStrandsSolverModule::StartupModule()
```

AST · строки 9–15

```
11 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddSolverDeformerDataflowNode)
13 Записывает в GroomCacheAdapter значение MakeUnique<UE::Groom::FGroomCacheAdapter>()
14 Вызывает Chaos::RegisterAdapter(GroomCacheAdapter.Get())
```

<a id="sym-655072"></a>

## FHairStrandsSolverModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Private/HairStrandsSolverModule.cpp, строка 17 · function

```
void FHairStrandsSolverModule::ShutdownModule()
```

AST · строки 17–21

```
19 Вызывает Chaos::UnregisterAdapter(GroomCacheAdapter.Get())
20 Записывает в GroomCacheAdapter значение nullptr
```

<a id="sym-655073"></a>

## FAddSolverDeformerDataflowNode::EvaluateSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 85 · prototype

```
void FAddSolverDeformerDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655029)

Комментарий исходника

```
~ Begin UDataflowNode interface
```

<a id="sym-655074"></a>

## FAddSolverDeformerDataflowNode::AddPins

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 86 · prototype

```
TArray<UE::Dataflow::FPin> FAddSolverDeformerDataflowNode::AddPins()
```

[Разбор связанной реализации](symbols-0656.md#sym-655031)

<a id="sym-655075"></a>

## FAddSolverDeformerDataflowNode::CanAddPin

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 87 · function

```
bool FAddSolverDeformerDataflowNode::CanAddPin() const
```

AST · строки 87–87

```
87 Возвращает DeformerNumericInputs.IsEmpty() && DeformerVectorInputs.IsEmpty() && DeformerStringInputs.IsEmpty()
```

<a id="sym-655076"></a>

## FAddSolverDeformerDataflowNode::GetPinsToRemove

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 88 · prototype

```
TArray<UE::Dataflow::FPin> FAddSolverDeformerDataflowNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655032)

<a id="sym-655077"></a>

## FAddSolverDeformerDataflowNode::CanRemovePin

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 89 · function

```
bool FAddSolverDeformerDataflowNode::CanRemovePin() const
```

AST · строки 89–89

```
89 Возвращает !CanAddPin()
```

<a id="sym-655078"></a>

## FAddSolverDeformerDataflowNode::OnPinRemoved

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 90 · prototype

```
void FAddSolverDeformerDataflowNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0656.md#sym-655033)

<a id="sym-655079"></a>

## FAddSolverDeformerDataflowNode::OnInvalidate

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 91 · prototype

```
void FAddSolverDeformerDataflowNode::OnInvalidate()
```

[Разбор связанной реализации](symbols-0656.md#sym-655030)

<a id="sym-655080"></a>

## FAddSolverDeformerDataflowNode::PostSerialize

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/AddSolverDeformerNode.h, строка 92 · prototype

```
void FAddSolverDeformerDataflowNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0656.md#sym-655034)

<a id="sym-655081"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGroomCache,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-655082"></a>

## UE::Groom::FGroomCacheAdapter::~FGroomCacheAdapter

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 21 · prototype

```
UE::Groom::FGroomCacheAdapter::~FGroomCacheAdapter()
```

[Разбор связанной реализации](symbols-0656.md#sym-655035)

<a id="sym-655083"></a>

## UE::Groom::FGroomCacheAdapter::SupportsComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 24 · prototype

```
SupportType UE::Groom::FGroomCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655036)

Комментарий исходника

```
~Begin FComponentCacheAdapter interface
```

<a id="sym-655084"></a>

## UE::Groom::FGroomCacheAdapter::GetDesiredClass

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 25 · prototype

```
UClass * UE::Groom::FGroomCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655037)

<a id="sym-655085"></a>

## UE::Groom::FGroomCacheAdapter::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 26 · prototype

```
uint8 UE::Groom::FGroomCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655038)

<a id="sym-655086"></a>

## UE::Groom::FGroomCacheAdapter::GetGuid

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 27 · prototype

```
FGuid UE::Groom::FGroomCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655039)

<a id="sym-655087"></a>

## UE::Groom::FGroomCacheAdapter::SetRestState

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 28 · prototype

```
void UE::Groom::FGroomCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655044)

<a id="sym-655088"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForRecord

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 29 · prototype

```
bool UE::Groom::FGroomCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0656.md#sym-655045)

<a id="sym-655089"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForPlayback

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 30 · prototype

```
bool UE::Groom::FGroomCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

[Разбор связанной реализации](symbols-0656.md#sym-655048)

<a id="sym-655090"></a>

## UE::Groom::FGroomCacheAdapter::InitializeForLoad

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 31 · prototype

```
void UE::Groom::FGroomCacheAdapter::InitializeForLoad(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0656.md#sym-655043)

<a id="sym-655091"></a>

## UE::Groom::FGroomCacheAdapter::ValidForPlayback

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 32 · prototype

```
bool UE::Groom::FGroomCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655042)

<a id="sym-655092"></a>

## UE::Groom::FGroomCacheAdapter::Finalize

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 33 · prototype

```
void UE::Groom::FGroomCacheAdapter::Finalize()
```

[Разбор связанной реализации](symbols-0656.md#sym-655052)

<a id="sym-655093"></a>

## UE::Groom::FGroomCacheAdapter::GetComponentSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 34 · prototype

```
Chaos::FPhysicsSolver * UE::Groom::FGroomCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655040)

<a id="sym-655094"></a>

## UE::Groom::FGroomCacheAdapter::BuildEventsSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 35 · prototype

```
Chaos::FPhysicsSolverEvents * UE::Groom::FGroomCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655041)

<a id="sym-655095"></a>

## UE::Groom::FGroomCacheAdapter::Record_PostSolve

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 36 · prototype

```
void UE::Groom::FGroomCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655046)

<a id="sym-655096"></a>

## UE::Groom::FGroomCacheAdapter::Playback_PreSolve

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 37 · function

```
void UE::Groom::FGroomCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<Chaos::TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-655097"></a>

## UE::Groom::FGroomCacheAdapter::WaitForSolverTasks

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 38 · prototype

```
void UE::Groom::FGroomCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655050)

<a id="sym-655098"></a>

## UE::Groom::FGroomCacheAdapter::FGroomCacheData::FGroomCacheData

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 46 · function

```
UE::Groom::FGroomCacheAdapter::FGroomCacheData::FGroomCacheData()
```

AST · строки 46–47

```
46 Инициализирует — : CacheProcessor(EGroomCacheType::Guides, EGroomCacheAttributes::Position)
47 Пустое тело функции.
```

<a id="sym-655099"></a>

## UE::Groom::FGroomCacheAdapter::FillCacheProcessor

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomCacheAdapter.h, строка 70 · prototype

```
void UE::Groom::FGroomCacheAdapter::FillCacheProcessor(const UGroomComponent * GroomComponent,FGroomCacheData & GroomCache,const int32 NumFrames,float & MaxTime,int32 & MaxFrame)
```

[Разбор связанной реализации](symbols-0656.md#sym-655051)

Комментарий исходника

```
Fill the cache processor from the position buffer
```

<a id="sym-655100"></a>

## FDataflowGroomSolverProxy::FDataflowGroomSolverProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 59 · function

```
GENERATED_USTRUCT_BODY () FDataflowGroomSolverProxy::FDataflowGroomSolverProxy(FGroomSolverSettings InProp=FGroomSolverSettings ())
```

AST · строки 59–62

```
59 Инициализирует — : FDataflowPhysicsSolverProxy()
61 Пустое тело функции.
```

<a id="sym-655101"></a>

## FDataflowGroomSolverProxy::~FDataflowGroomSolverProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 63 · function

```
FDataflowGroomSolverProxy::~FDataflowGroomSolverProxy()
```

Передаёт управление EventTeardown.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает EventTeardown.Broadcast()
```

<a id="sym-655102"></a>

## FDataflowGroomSolverProxy::AdvanceSolverDatas

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 69 · function

```
void FDataflowGroomSolverProxy::AdvanceSolverDatas(const float DeltaTime)
```

AST · строки 69–74

```
71 Вызывает EventPreSolve.Broadcast(DeltaTime)
72 Вызывает EventPreBuffer.Broadcast(DeltaTime)
73 Вызывает EventPostSolve.Broadcast(DeltaTime)
```

<a id="sym-655103"></a>

## FDataflowGroomSolverProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 76 · function

```
bool FDataflowGroomSolverProxy::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-655104"></a>

## FDataflowGroomSolverProxy::GetScriptStruct

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 78 · function

```
const UScriptStruct * FDataflowGroomSolverProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает StaticStruct()
```

<a id="sym-655105"></a>

## UGroomSolverComponent::UGroomSolverComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 105 · prototype

```
UE_API UGroomSolverComponent::UGroomSolverComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655055)

<a id="sym-655106"></a>

## UGroomSolverComponent::GetSimulationName

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 108 · function

```
FString UGroomSolverComponent::GetSimulationName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает GetName()
```

<a id="sym-655107"></a>

## UGroomSolverComponent::GetSimulationAsset

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 109 · function

```
FDataflowSimulationAsset & UGroomSolverComponent::GetSimulationAsset()
```

Границы Ctags · строки 109–109

```
109 Возвращает SimulationAsset
```

<a id="sym-655108"></a>

## UGroomSolverComponent::GetSimulationAsset

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 110 · function

```
const FDataflowSimulationAsset & UGroomSolverComponent::GetSimulationAsset() const
```

Границы Ctags · строки 110–110

```
110 Возвращает SimulationAsset
```

<a id="sym-655109"></a>

## UGroomSolverComponent::GetSimulationProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 111 · function

```
FDataflowSimulationProxy * UGroomSolverComponent::GetSimulationProxy()
```

Применяет унарный оператор & к GroomSolverProxy и возвращает результат.

AST · строки 111–111

```
111 Возвращает &GroomSolverProxy
```

<a id="sym-655110"></a>

## UGroomSolverComponent::GetSimulationProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 112 · function

```
const FDataflowSimulationProxy * UGroomSolverComponent::GetSimulationProxy() const
```

Применяет унарный оператор & к GroomSolverProxy и возвращает результат.

AST · строки 112–112

```
112 Возвращает &GroomSolverProxy
```

<a id="sym-655111"></a>

## UGroomSolverComponent::BuildSimulationProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 113 · function

```
void UGroomSolverComponent::BuildSimulationProxy()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-655112"></a>

## UGroomSolverComponent::ResetSimulationProxy

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 114 · function

```
void UGroomSolverComponent::ResetSimulationProxy()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-655113"></a>

## UGroomSolverComponent::WriteToSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 115 · function

```
void UGroomSolverComponent::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-655114"></a>

## UGroomSolverComponent::ReadFromSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 116 · function

```
void UGroomSolverComponent::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-655115"></a>

## UGroomSolverComponent::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 121 · prototype

```
UE_API void UGroomSolverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655056)

<a id="sym-655116"></a>

## UGroomSolverComponent::TickComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 126 · prototype

```
UE_API void UGroomSolverComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0656.md#sym-655060)

Комментарий исходника

```
~ Begin USceneComponent interface
```

<a id="sym-655117"></a>

## UGroomSolverComponent::OnRegister

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 127 · prototype

```
UE_API void UGroomSolverComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0656.md#sym-655057)

<a id="sym-655118"></a>

## UGroomSolverComponent::OnUnregister

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 128 · prototype

```
UE_API void UGroomSolverComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0656.md#sym-655058)

<a id="sym-655119"></a>

## UGroomSolverComponent::CreateRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 129 · prototype

```
UE_API void UGroomSolverComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0656.md#sym-655062)

<a id="sym-655120"></a>

## UGroomSolverComponent::SendRenderDynamicData_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 130 · prototype

```
UE_API void UGroomSolverComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0656.md#sym-655061)

<a id="sym-655121"></a>

## UGroomSolverComponent::DestroyRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 131 · prototype

```
UE_API void UGroomSolverComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0656.md#sym-655063)

<a id="sym-655122"></a>

## UGroomSolverComponent::AddGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 136 · prototype

```
UE_API void UGroomSolverComponent::AddGroomComponent(UGroomComponent * GroomComponent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655064)

Комментарий исходника

```
Add a groom component to the solver
```

<a id="sym-655123"></a>

## UGroomSolverComponent::RemoveGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 140 · prototype

```
UE_API void UGroomSolverComponent::RemoveGroomComponent(UGroomComponent * GroomComponent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655065)

Комментарий исходника

```
Remove a groom component to the solver
```

<a id="sym-655124"></a>

## UGroomSolverComponent::ResetGroomComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 144 · prototype

```
UE_API void UGroomSolverComponent::ResetGroomComponents()
```

[Разбор связанной реализации](symbols-0656.md#sym-655066)

Комментарий исходника

```
Reset the solver groom components
```

<a id="sym-655125"></a>

## UGroomSolverComponent::AddCollisionComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 148 · prototype

```
UE_API void UGroomSolverComponent::AddCollisionComponent(UMeshComponent * CollisionComponent,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-0656.md#sym-655067)

Комментарий исходника

```
Add a collision component to the solver
```

<a id="sym-655126"></a>

## UGroomSolverComponent::RemoveCollisionComponent

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 152 · prototype

```
UE_API void UGroomSolverComponent::RemoveCollisionComponent(UMeshComponent * CollisionComponent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655068)

Комментарий исходника

```
Remove a collision component to the solver
```

<a id="sym-655127"></a>

## UGroomSolverComponent::ResetCollisionComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 156 · prototype

```
UE_API void UGroomSolverComponent::ResetCollisionComponents()
```

[Разбор связанной реализации](symbols-0656.md#sym-655069)

Комментарий исходника

```
Reset the solver collision components
```

<a id="sym-655128"></a>

## UGroomSolverComponent::GetGroomComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 159 · function

```
const TSet<TObjectPtr<UGroomComponent>> & UGroomSolverComponent::GetGroomComponents() const
```

Границы Ctags · строки 159–159

```
159 Возвращает GroomComponents
```

<a id="sym-655129"></a>

## UGroomSolverComponent::GetCollisionComponents

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 162 · function

```
const TMap<TObjectPtr<UMeshComponent>,int32> & UGroomSolverComponent::GetCollisionComponents() const
```

Границы Ctags · строки 162–162

```
162 Возвращает CollisionComponents
```

<a id="sym-655130"></a>

## UGroomSolverComponent::SetDeformerSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 166 · prototype

```
UE_API void UGroomSolverComponent::SetDeformerSolver(UMeshDeformer * DeformerSolver)
```

[Разбор связанной реализации](symbols-0656.md#sym-655070)

Комментарий исходника

```
Change the MeshDeformer solver that is used for this Component.
```

<a id="sym-655131"></a>

## UGroomSolverComponent::GetSolverSettings

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 169 · function

```
const FGroomSolverSettings & UGroomSolverComponent::GetSolverSettings() const
```

Границы Ctags · строки 169–169

```
169 Возвращает SolverSettings
```

<a id="sym-655132"></a>

## UGroomSolverComponent::GetMeshDeformerInstance

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 172 · function

```
UMeshDeformerInstance * UGroomSolverComponent::GetMeshDeformerInstance() const
```

AST · строки 172–172

```
172 Возвращает DeformerInstance
```

<a id="sym-655133"></a>

## UGroomSolverComponent::SelectDynamicCurves

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/GroomSolverComponent.h, строка 177 · prototype

```
void UGroomSolverComponent::SelectDynamicCurves()
```

[Разбор связанной реализации](symbols-0656.md#sym-655059)

Комментарий исходника

```
Select the number of dynamic curves based on the distance component-views
```

<a id="sym-655134"></a>

## FHairStrandsSolverModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/HairStrandsSolverModule.h, строка 15 · prototype

```
void FHairStrandsSolverModule::StartupModule()
```

[Разбор связанной реализации](symbols-0656.md#sym-655071)

Комментарий исходника

```
~ IModuleInterface begin interface
```

<a id="sym-655135"></a>

## FHairStrandsSolverModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/Public/HairStrandsSolverModule.h, строка 16 · prototype

```
void FHairStrandsSolverModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0656.md#sym-655072)

<a id="sym-655136"></a>

## FHarmonixModule::StartupModule

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix.cpp, строка 7 · function

```
void FHarmonixModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-655137"></a>

## FHarmonixModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix.cpp, строка 12 · function

```
void FHarmonixModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-655138"></a>

## UHarmonixPluginSettings::UHarmonixPluginSettings

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/HarmonixPluginSettings.cpp, строка 11 · function

```
UHarmonixPluginSettings::UHarmonixPluginSettings()
```

AST · строки 11–15

```
13 Записывает в CategoryName значение TEXT("Plugins")
14 Записывает в SectionName значение TEXT("Harmonix")
```

<a id="sym-655139"></a>

## UHarmonixPluginSettings::GetSectionText

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/HarmonixPluginSettings.cpp, строка 19 · function

```
FText UHarmonixPluginSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "PluginSettingsDisplayName", "Harmonix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("PluginSettingsDisplayName", "Harmonix")
```

<a id="sym-655140"></a>

## Harmonix::GetPropertyPostEditType

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/PropertyUtility.cpp, строка 7 · function

```
Harmonix::EPostEditType Harmonix::GetPropertyPostEditType(const FProperty * Property)
```

AST · строки 7–22

```
9 Если (const FString* PostEdit = Property->FindMetaData("PostEditType"))
11   Если (PostEdit->Equals(TEXT("Trivial")))
13     Возвращает EPostEditType::Trivial
15   Иначе
15     Если (PostEdit->Equals(TEXT("NonTrivial")))
17       Возвращает EPostEditType::NonTrivial
21 Возвращает EPostEditType::None
```

<a id="sym-655141"></a>

## Harmonix::GetPropertyPostEditAction

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/PropertyUtility.cpp, строка 24 · function

```
Harmonix::EPostEditAction Harmonix::GetPropertyPostEditAction(const FProperty * Property,EPropertyChangeType::Type ChangeType,EPostEditAction DefaultAction)
```

AST · строки 24–69

```
26 Объявляет — EPostEditType PostEditType = GetPropertyPostEditType(Property);
28 Выбор ветви — switch (ChangeType)
30   Ветка EPropertyChangeType::Interactive
32     Если (PostEditType == EPostEditType::Trivial)
34       Возвращает EPostEditAction::UpdateTrivial
40     Возвращает EPostEditAction::DoNothing
42   Ветка EPropertyChangeType::ValueSet
44     Если (PostEditType == EPostEditType::Trivial)
46       Возвращает EPostEditAction::UpdateTrivial
48     Иначе
48       Если (PostEditType == EPostEditType::NonTrivial)
50         Возвращает EPostEditAction::UpdateNonTrivial
55     Возвращает DefaultAction
57   Ветка EPropertyChangeType::ArrayAdd
58   Ветка EPropertyChangeType::ArrayClear
59   Ветка EPropertyChangeType::ArrayRemove
60   Ветка EPropertyChangeType::ArrayMove
63     Возвращает EPostEditAction::UpdateNonTrivial
68 Возвращает EPostEditAction::DoNothing
```

<a id="sym-655142"></a>

## Harmonix::LogPropertyValue

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/PropertyUtility.cpp, строка 71 · function

```
void Harmonix::LogPropertyValue(void * PropValuePtr,FProperty * Property)
```

AST · строки 71–79

```
73 Вызывает check(PropValuePtr)
74 Вызывает check(Property)
76 Объявляет — FString ValueString;
77 Вызывает Property->ExportTextItem_Direct(ValueString, PropValuePtr, nullptr, nullptr, 0)
78 Вызывает UE_LOGF(LogPropertyUtility, Log, "\t%ls = %ls", *Property->GetName(), *ValueString)
```

<a id="sym-655143"></a>

## Harmonix::CopyStructRecursive

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/PropertyUtility.cpp, строка 81 · function

```
bool Harmonix::CopyStructRecursive(void * InDest,void * InSrc,const UScriptStruct * ScriptStruct)
```

AST · строки 81–147

```
83 Вызывает check(InDest)
84 Вызывает check(InSrc)
85 Вызывает check(ScriptStruct)
87 Цикл — for (TFieldIterator<FProperty> It(ScriptStruct); It; ++It)
89   Объявляет — FProperty* Property = *It;
91   Объявляет — void* DestValuePtr = Property->ContainerPtrToValuePtr<void>(InDest);
92   Объявляет — void* SrcValuePtr = Property->ContainerPtrToValuePtr<void>(InSrc);
94   Если (!ensureAlways(DestValuePtr && SrcValuePtr))
96     Возвращает false
99   Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
101     Если (!CopyStructRecursive(DestValuePtr, SrcValuePtr, StructProp->Struct))
103       Возвращает false
106   Иначе
106     Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
108       Объявляет — FStructProperty* InnerStruct = CastField<FStructProperty>(ArrayProp->Inner);
110       Объявляет — int idx = 0;
111       Объявляет — void* DestElemPtr = ArrayProp->GetValueAddressAtIndex_Direct(ArrayProp->Inner, DestValuePtr, idx);
112       Объявляет — void* SrcElemPtr = ArrayProp->GetValueAddressAtIndex_Direct(ArrayProp->Inner, SrcValuePtr, idx);
114       Если (!ensureAlways(DestElemPtr && SrcElemPtr))
116         Возвращает false
119       Цикл с условием — while (DestElemPtr && SrcElemPtr)
121         Если (InnerStruct)
123           Если (!CopyStructRecursive(DestElemPtr, SrcElemPtr, InnerStruct->Struct))
125             Возвращает false
128         Иначе
130           Вызывает ArrayProp->Inner->CopySingleValue(DestElemPtr, SrcElemPtr)
133         Операция — ++idx
135         Записывает в DestElemPtr значение ArrayProp->GetValueAddressAtIndex_Direct(InnerStruct, DestValuePtr, idx)
136         Записывает в SrcElemPtr значение ArrayProp->GetValueAddressAtIndex_Direct(InnerStruct, SrcValuePtr, idx)
140     Иначе
142       Вызывает Property->CopySingleValue(DestValuePtr, SrcValuePtr)
146 Возвращает true
```

<a id="sym-655144"></a>

## Harmonix::LogStructRecursive

Plugins/Runtime/Harmonix/Source/Harmonix/Private/Harmonix/PropertyUtility.cpp, строка 150 · function

```
void Harmonix::LogStructRecursive(void * PropPtr,const UScriptStruct * ScriptStruct)
```

AST · строки 150–196

```
152 Вызывает check(PropPtr)
153 Вызывает check(ScriptStruct)
155 Цикл — for (TFieldIterator<FProperty> It(ScriptStruct); It; ++It)
157   Объявляет — FProperty* Property = *It;
159   Объявляет — void* PropValuePtr = Property->ContainerPtrToValuePtr<void>(PropPtr);
161   Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
163     Вызывает UE_LOGF(LogPropertyUtility, Log, "%ls: {", *Property->GetName())
164     Вызывает LogStructRecursive(PropValuePtr, StructProp->Struct)
165     Вызывает UE_LOGF(LogPropertyUtility, Log, "} ~%ls", *Property->GetName())
167   Иначе
167     Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
169       Вызывает UE_LOGF(LogPropertyUtility, Log, "%ls: [", *Property->GetName())
170       Если (FStructProperty* InnerStruct = CastField<FStructProperty>(ArrayProp->Inner))
172         Объявляет — int idx = 0;
173         Цикл с условием — while (void* ElemPtr = ArrayProp->GetValueAddressAtIndex_Direct(InnerStruct, PropValuePtr, idx))
175           Вызывает UE_LOGF(LogPropertyUtility, Log, "Property: %ls Idx: %d", *Property->GetName(), idx)
176           Вызывает LogStructRecursive(ElemPtr, InnerStruct->Struct)
177           Операция — ++idx
180       Иначе
182         Объявляет — int idx = 0;
183         Цикл с условием — while (void* ElemPtr = ArrayProp->GetValueAddressAtIndex_Direct(InnerStruct, PropValuePtr, idx))
185           Вызывает UE_LOGF(LogPropertyUtility, Log, "Property: %ls Idx: %d", *Property->GetName(), idx)
186           Вызывает LogPropertyValue(ElemPtr, ArrayProp->Inner)
189       Вызывает UE_LOGF(LogPropertyUtility, Log, "] ~%ls", *Property->GetName())
191     Иначе
193       Вызывает LogPropertyValue(PropValuePtr, Property)
```

<a id="sym-655145"></a>

## FHarmonixModule::Get

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 14 · function

```
FHarmonixModule & FHarmonixModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked<FHarmonixModule>("Harmonix")
```

<a id="sym-655146"></a>

## FHarmonixModule::StartupModule

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 20 · prototype

```
UE_API void FHarmonixModule::StartupModule()
```

[Разбор связанной реализации](symbols-0656.md#sym-655136)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-655147"></a>

## FHarmonixModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 21 · prototype

```
UE_API void FHarmonixModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0656.md#sym-655137)

<a id="sym-655148"></a>

## FHarmonixModule::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 35 · function

```
void FHarmonixModule::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs(float Milliseconds)
```

AST · строки 35–35

```
35 Записывает в Get().AudioLatencyMs значение Milliseconds
```

<a id="sym-655149"></a>

## FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 36 · function

```
float FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs()
```

AST · строки 36–36

```
36 Возвращает Get().AudioLatencyMs
```

<a id="sym-655150"></a>

## FHarmonixModule::SetMeasuredVideoToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 46 · function

```
void FHarmonixModule::SetMeasuredVideoToAudioRenderOffsetMs(float Milliseconds)
```

AST · строки 46–46

```
46 Записывает в Get().VideoLatencyMs значение Milliseconds
```

<a id="sym-655151"></a>

## FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 47 · function

```
float FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs()
```

AST · строки 47–47

```
47 Возвращает Get().VideoLatencyMs
```

<a id="sym-655152"></a>

## UHarmonixBlueprintUtil::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 145 · function

```
void UHarmonixBlueprintUtil::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs(float Milliseconds)
```

Передаёт управление FHarmonixModule::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs с аргументами Milliseconds. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает FHarmonixModule::SetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs(Milliseconds)
```

<a id="sym-655153"></a>

## UHarmonixBlueprintUtil::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 150 · function

```
float UHarmonixBlueprintUtil::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs()
```

Возвращает результат FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs()
```

<a id="sym-655154"></a>

## UHarmonixBlueprintUtil::SetMeasuredVideoToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 155 · function

```
void UHarmonixBlueprintUtil::SetMeasuredVideoToAudioRenderOffsetMs(float Milliseconds)
```

Передаёт управление FHarmonixModule::SetMeasuredVideoToAudioRenderOffsetMs с аргументами Milliseconds. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает FHarmonixModule::SetMeasuredVideoToAudioRenderOffsetMs(Milliseconds)
```

<a id="sym-655155"></a>

## UHarmonixBlueprintUtil::GetMeasuredVideoToAudioRenderOffsetMs

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix.h, строка 160 · function

```
float UHarmonixBlueprintUtil::GetMeasuredVideoToAudioRenderOffsetMs()
```

Возвращает результат FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs()
```

<a id="sym-655156"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 42 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges()
```

AST · строки 42–46

```
43 Инициализирует — : Data() , RefCount(1) , QueuedDataUpdate()
46 Пустое тело функции.
```

<a id="sym-655157"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 48 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(const TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Other)
```

AST · строки 48–52

```
49 Инициализирует — : Data(Other.Data) , RefCount(1) , QueuedDataUpdate(Other.QueuedDataUpdate)
52 Пустое тело функции.
```

<a id="sym-655158"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 54 · function

```
TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =(const TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Other)
```

Границы Ctags · строки 54–62

```
56 Если (this != &Other)
58   Записывает в Data значение Other.Data
59   Записывает в QueuedDataUpdate значение Other.QueuedDataUpdate
61 Возвращает *this
```

<a id="sym-655159"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 64 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> && Other)
```

AST · строки 64–70

```
65 Инициализирует — : Data(MoveTemp(Other.Data)) , QueuedDataUpdate(MoveTemp(Other.QueuedDataUpdate))
68 Вызывает RefCount.store(Other.RefCount.load())
69 Записывает в Other.RefCount значение 0
```

<a id="sym-655160"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 72 · function

```
TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =(TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> && Other)
```

Границы Ctags · строки 72–79

```
74 Записывает в Data значение MoveTemp(Other.Data)
75 Вызывает RefCount.store(Other.RefCount.load())
76 Записывает в Other.RefCount значение 0
77 Записывает в QueuedDataUpdate значение MoveTemp(Other.QueuedDataUpdate)
78 Возвращает *this
```

<a id="sym-655161"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::~TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 81 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::~TRefCountedAudioRenderableWithQueuedChanges()
```

Передаёт управление check с аргументами RefCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает check(RefCount == 0)
```

<a id="sym-655162"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 90 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(TArgs &&...Args)
```

AST · строки 90–93

```
91 Инициализирует — : Data(Forward<TArgs>(Args)...) , RefCount(1)
93 Пустое тело функции.
```

<a id="sym-655163"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 95 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(const DATA_STRUCT & Other)
```

AST · строки 95–99

```
96 Инициализирует — : Data(Other) , RefCount(1) , QueuedDataUpdate()
99 Пустое тело функции.
```

<a id="sym-655164"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 101 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(DATA_STRUCT & Other)
```

AST · строки 101–105

```
102 Инициализирует — : Data(Other) , RefCount(1) , QueuedDataUpdate()
105 Пустое тело функции.
```

<a id="sym-655165"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 107 · function

```
TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =(const DATA_STRUCT & Other)
```

Границы Ctags · строки 107–112

```
109 Записывает в Data значение Other
110 Записывает в QueuedDataUpdate значение nullptr
111 Возвращает *this
```

<a id="sym-655166"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 114 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::TRefCountedAudioRenderableWithQueuedChanges(DATA_STRUCT && Other)
```

AST · строки 114–118

```
115 Инициализирует — : Data(MoveTemp(Other)) , RefCount(1) , QueuedDataUpdate()
118 Пустое тело функции.
```

<a id="sym-655167"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 120 · function

```
TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator =(DATA_STRUCT && Other)
```

Границы Ctags · строки 120–125

```
122 Записывает в Data значение MoveTemp(Other)
123 Записывает в QueuedDataUpdate значение nullptr
124 Возвращает *this
```

<a id="sym-655168"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 133 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator DATA_STRUCT*()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 133–136

```
135 Возвращает &Data
```

<a id="sym-655169"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator const DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 138 · function

```
Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator const DATA_STRUCT*() const
```

Применяет унарный оператор & к Data и возвращает результат.

Границы Ctags · строки 138–141

```
140 Возвращает &Data
```

<a id="sym-655170"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 144 · function

```
DATA_STRUCT * Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ->()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 144–147

```
146 Возвращает &Data
```

<a id="sym-655171"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 148 · function

```
const DATA_STRUCT * Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ->() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 148–151

```
150 Возвращает &Data
```

<a id="sym-655172"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ==

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 155 · function

```
bool Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ==(const TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT> & Other) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Other.Data.

AST · строки 155–158

```
157 Возвращает Data == Other.Data
```

<a id="sym-655173"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ==

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 159 · function

```
bool Harmonix::TRefCountedAudioRenderableWithQueuedChanges::operator ==(const DATA_STRUCT & Other) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Other.

AST · строки 159–162

```
161 Возвращает Data == Other
```

<a id="sym-655174"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::AddRef

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 172 · function

```
void Harmonix::TRefCountedAudioRenderableWithQueuedChanges::AddRef() const
```

AST · строки 172–181

```
174 Ветка препроцессора — #if defined(_MSC_VER) && (defined(_M_X64) || defined(_M_IX86))
177   Операция — ++RefCount
178   Ветка препроцессора — #else
179     Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-655175"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::RemoveRef

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 182 · function

```
void Harmonix::TRefCountedAudioRenderableWithQueuedChanges::RemoveRef() const
```

AST · строки 182–200

```
184 Объявляет — uint32 OldCount = RefCount.fetch_sub(1, std::memory_order_release);
185 Вызывает checkSlow(OldCount > 0)
186 Если (OldCount == 1)
190   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
195   Ветка препроцессора — #if !defined(__clang_analyzer__)
197     Операция — delete this
```

<a id="sym-655176"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::GetRefCount

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 201 · function

```
int32 Harmonix::TRefCountedAudioRenderableWithQueuedChanges::GetRefCount()
```

AST · строки 201–204

```
203 Возвращает RefCount
```

<a id="sym-655177"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::QueueUpdate

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 209 · function

```
void Harmonix::TRefCountedAudioRenderableWithQueuedChanges::QueueUpdate(const TSharedAudioRenderableDataPtr<DATA_STRUCT,TRefCountedAudioRenderableWithQueuedChanges> & Update)
```

AST · строки 209–223

```
211 Если (!QueuedDataUpdate)
213   Записывает в QueuedDataUpdate значение Update
214   Завершает вызов без значения
216 Объявляет — TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT>* Walker = QueuedDataUpdate;
218 Цикл с условием — while (Walker->HasUpdate())
220   Записывает в Walker значение Walker->QueuedDataUpdate
222 Записывает в Walker->QueuedDataUpdate значение Update
```

<a id="sym-655178"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::HasUpdate

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 224 · function

```
bool Harmonix::TRefCountedAudioRenderableWithQueuedChanges::HasUpdate() const
```

AST · строки 224–227

```
226 Возвращает QueuedDataUpdate
```

<a id="sym-655179"></a>

## Harmonix::TRefCountedAudioRenderableWithQueuedChanges::GetUpdate

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 229 · function

```
const TSharedAudioRenderableDataPtr<DATA_STRUCT,TRefCountedAudioRenderableWithQueuedChanges> & Harmonix::TRefCountedAudioRenderableWithQueuedChanges::GetUpdate() const
```

Границы Ctags · строки 229–232

```
231 Возвращает QueuedDataUpdate
```

<a id="sym-655180"></a>

## Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 242 · function

```
TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable(const DATA_STRUCT & Source)
```

AST · строки 242–245

```
244 Возвращает TSharedAudioRenderableDataPtr<DATA_STRUCT, REFCOUNT_TYPE>(new REFCOUNT_TYPE(Source))
```

<a id="sym-655181"></a>

## Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 246 · function

```
TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable(DATA_STRUCT & Source)
```

AST · строки 246–249

```
248 Возвращает TSharedAudioRenderableDataPtr<DATA_STRUCT, REFCOUNT_TYPE>(new REFCOUNT_TYPE(Source))
```

<a id="sym-655182"></a>

## Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 251 · function

```
TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> Harmonix::TSharedAudioRenderableDataPtr::CreateSharedRenderable(TArgs &&...Args)
```

AST · строки 251–254

```
253 Возвращает TSharedAudioRenderableDataPtr<DATA_STRUCT, REFCOUNT_TYPE>(new REFCOUNT_TYPE(Forward<TArgs>(Args)...))
```

<a id="sym-655183"></a>

## Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 259 · function

```
Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr()
```

AST · строки 259–261

```
260 Инициализирует — : Renderable(nullptr)
261 Пустое тело функции.
```

<a id="sym-655184"></a>

## Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 263 · function

```
Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr(const TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> & Other)
```

AST · строки 263–270

```
264 Инициализирует — : Renderable(Other.Renderable)
266 Если (Renderable)
268   Вызывает Renderable->AddRef()
```

<a id="sym-655185"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 272 · function

```
TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> & Harmonix::TSharedAudioRenderableDataPtr::operator =(const TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> & Other)
```

Границы Ctags · строки 272–288

```
274 Если (this != &Other)
276   Объявляет — REFCOUNT_TYPE* OldRenderable = Renderable;
277   Записывает в Renderable значение Other.Renderable
278   Если (Renderable)
280     Вызывает Renderable->AddRef()
282   Если (OldRenderable)
284     Вызывает OldRenderable->RemoveRef()
287 Возвращает *this
```

<a id="sym-655186"></a>

## Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 290 · function

```
Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr(TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> && Other)
```

AST · строки 290–292

```
291 Инициализирует — : Renderable(MoveTemp(Other.Renderable))
292 Пустое тело функции.
```

<a id="sym-655187"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 294 · function

```
TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> & Harmonix::TSharedAudioRenderableDataPtr::operator =(TSharedAudioRenderableDataPtr<DATA_STRUCT,REFCOUNT_TYPE> && Other)
```

Границы Ctags · строки 294–304

```
296 Объявляет — REFCOUNT_TYPE* OldRenderable = Renderable;
297 Записывает в Renderable значение MoveTemp(Other.Renderable)
298 Записывает в Other.Renderable значение nullptr
299 Если (OldRenderable)
301   Вызывает OldRenderable->RemoveRef()
303 Возвращает *this
```

<a id="sym-655188"></a>

## Harmonix::TSharedAudioRenderableDataPtr::~TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 306 · function

```
Harmonix::TSharedAudioRenderableDataPtr::~TSharedAudioRenderableDataPtr()
```

AST · строки 306–313

```
308 Если (Renderable)
310   Вызывает Renderable->RemoveRef()
311   Записывает в Renderable значение nullptr
```

<a id="sym-655189"></a>

## Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 316 · function

```
Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr(REFCOUNT_TYPE * SharedStruct)
```

AST · строки 316–323

```
317 Инициализирует — : Renderable(SharedStruct)
319 Если (Renderable)
321   Вызывает check (Renderable->GetRefCount() == 1)
```

<a id="sym-655190"></a>

## Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 325 · function

```
Harmonix::TSharedAudioRenderableDataPtr::TSharedAudioRenderableDataPtr(const DATA_STRUCT & Source)
```

AST · строки 325–327

```
326 Инициализирует — : Renderable(new REFCOUNT_TYPE(Source))
327 Пустое тело функции.
```

<a id="sym-655191"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 332 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator DATA_STRUCT*()
```

AST · строки 332–335

```
334 Возвращает static_cast<DATA_STRUCT*>(*Renderable)
```

<a id="sym-655192"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator const DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 336 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator const DATA_STRUCT*() const
```

Границы Ctags · строки 336–339

```
338 Возвращает static_cast<const DATA_STRUCT*>(*Renderable)
```

<a id="sym-655193"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator REFCOUNT_TYPE*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 340 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator REFCOUNT_TYPE*()
```

AST · строки 340–343

```
342 Возвращает Renderable
```

<a id="sym-655194"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator const REFCOUNT_TYPE*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 344 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator const REFCOUNT_TYPE*() const
```

Границы Ctags · строки 344–347

```
346 Возвращает Renderable
```

<a id="sym-655195"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 349 · function

```
DATA_STRUCT * Harmonix::TSharedAudioRenderableDataPtr::operator ->()
```

AST · строки 349–352

```
351 Возвращает *Renderable
```

<a id="sym-655196"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 353 · function

```
const DATA_STRUCT * Harmonix::TSharedAudioRenderableDataPtr::operator ->() const
```

AST · строки 353–356

```
355 Возвращает *Renderable
```

<a id="sym-655197"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator *

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 357 · function

```
REFCOUNT_TYPE * Harmonix::TSharedAudioRenderableDataPtr::operator *()
```

AST · строки 357–360

```
359 Возвращает Renderable
```

<a id="sym-655198"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator *

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 361 · function

```
const REFCOUNT_TYPE * Harmonix::TSharedAudioRenderableDataPtr::operator *() const
```

AST · строки 361–364

```
363 Возвращает Renderable
```

<a id="sym-655199"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator bool

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 366 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator bool()
```

Результат определяет оператор != для левого операнда Renderable и правого операнда nullptr.

Границы Ctags · строки 366–369

```
368 Возвращает Renderable != nullptr
```

<a id="sym-655200"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator bool

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 370 · function

```
Harmonix::TSharedAudioRenderableDataPtr::operator bool() const
```

Результат определяет оператор != для левого операнда Renderable и правого операнда nullptr.

Границы Ctags · строки 370–373

```
372 Возвращает Renderable != nullptr
```

<a id="sym-655201"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator ==

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 374 · function

```
bool Harmonix::TSharedAudioRenderableDataPtr::operator ==(const TSharedAudioRenderableDataPtr & Other) const
```

AST · строки 374–377

```
376 Возвращает Renderable == *Other
```

<a id="sym-655202"></a>

## Harmonix::TSharedAudioRenderableDataPtr::operator !=

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 378 · function

```
bool Harmonix::TSharedAudioRenderableDataPtr::operator !=(const TSharedAudioRenderableDataPtr & Other) const
```

AST · строки 378–381

```
380 Возвращает Renderable != *Other
```

<a id="sym-655203"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 401 · prototype

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue()
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-655204"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 402 · prototype

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue(const TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> & Other)
```

Явное объявление · строки 402–402

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-655205"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 403 · prototype

```
TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> & Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator =(const TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> & Other)
```

Явное объявление · строки 403–403

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-655206"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 404 · prototype

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue(TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> && Other)
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-655207"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator =

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 405 · prototype

```
TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> & Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator =(TGameThreadToAudioRenderThreadSettingQueue<DATA_STRUCT> && Other)
```

Явное объявление · строки 405–405

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-655208"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::~TGameThreadToAudioRenderThreadSettingQueue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 406 · prototype

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::~TGameThreadToAudioRenderThreadSettingQueue()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-655209"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 408 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::TGameThreadToAudioRenderThreadSettingQueue(const DATA_STRUCT & InitialSettings)
```

AST · строки 408–410

```
409 Инициализирует — : Tail(InitialSettings)
410 Пустое тело функции.
```

<a id="sym-655210"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator bool

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 412 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator bool() const
```

Границы Ctags · строки 412–415

```
414 Возвращает Tail
```

<a id="sym-655211"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 417 · function

```
DATA_STRUCT * Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator ->()
```

AST · строки 417–421

```
420 Возвращает Tail
```

<a id="sym-655212"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator ->

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 423 · function

```
const DATA_STRUCT * Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator ->() const
```

AST · строки 423–427

```
426 Возвращает Tail
```

<a id="sym-655213"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator *

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 429 · function

```
SharedNodePtrType & Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator *()
```

Границы Ctags · строки 429–433

```
432 Возвращает Tail
```

<a id="sym-655214"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator *

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 435 · function

```
const SharedNodePtrType & Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator *() const
```

Границы Ctags · строки 435–439

```
438 Возвращает Tail
```

<a id="sym-655215"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator SharedNodePtrType&

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 441 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator SharedNodePtrType&()
```

AST · строки 441–444

```
443 Возвращает Tail
```

<a id="sym-655216"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator const SharedNodePtrType&

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 446 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator const SharedNodePtrType&() const
```

Границы Ctags · строки 446–449

```
448 Возвращает Tail
```

<a id="sym-655217"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 451 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator DATA_STRUCT*()
```

AST · строки 451–454

```
453 Возвращает Tail
```

<a id="sym-655218"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator const DATA_STRUCT*

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 456 · function

```
Harmonix::TGameThreadToAudioRenderThreadSettingQueue::operator const DATA_STRUCT*() const
```

Границы Ctags · строки 456–459

```
458 Возвращает Tail
```

<a id="sym-655219"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::SetNewSettings

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 461 · function

```
void Harmonix::TGameThreadToAudioRenderThreadSettingQueue::SetNewSettings(const SharedNodePtrType & NewSettings)
```

AST · строки 461–469

```
463 Если (Tail)
465   Объявляет — TRefCountedAudioRenderableWithQueuedChanges<DATA_STRUCT>* Renderable = Tail;
466   Вызывает Renderable->QueueUpdate(NewSettings)
468 Записывает в Tail значение NewSettings
```

<a id="sym-655220"></a>

## Harmonix::TGameThreadToAudioRenderThreadSettingQueue::SetNewSettings

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 471 · function

```
void Harmonix::TGameThreadToAudioRenderThreadSettingQueue::SetNewSettings(const DATA_STRUCT & NewSettings)
```

AST · строки 471–475

```
473 Объявляет — auto NewSharedRenderable = SharedNodePtrType::CreateSharedRenderable(NewSettings);
474 Вызывает SetNewSettings(NewSharedRenderable)
```

<a id="sym-655221"></a>

## Harmonix::TAudioRenderableProxy::GetAudioProxyTypeName

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 490 · function

```
FName Harmonix::TAudioRenderableProxy::GetAudioProxyTypeName()
```

Возвращает результат DATA_STRUCT::GetAudioProxyTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает DATA_STRUCT::GetAudioProxyTypeName()
```

<a id="sym-655222"></a>

## Harmonix::TAudioRenderableProxy::GetInterfaceId

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 494 · function

```
FName Harmonix::TAudioRenderableProxy::GetInterfaceId()
```

Возвращает результат GetAudioProxyTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает GetAudioProxyTypeName()
```

<a id="sym-655223"></a>

## Harmonix::TAudioRenderableProxy::QueryInterface

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 495 · function

```
void * Harmonix::TAudioRenderableProxy::QueryInterface(const FName InterfaceId)
```

AST · строки 495–502

```
497 Если (InterfaceId == GetAudioProxyTypeName())
499   Возвращает this
501 Возвращает Audio::IProxyData::QueryInterface(InterfaceId)
```

<a id="sym-655224"></a>

## Harmonix::TAudioRenderableProxy::TAudioRenderableProxy

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 507 · function

```
Harmonix::TAudioRenderableProxy::TAudioRenderableProxy(const TSharedPtr<QUEUE_TYPE> & InSettingsQueue)
```

AST · строки 507–510

```
508 Инициализирует — : SettingsQueue(InSettingsQueue)
509 Пустое тело функции.
```

<a id="sym-655225"></a>

## Harmonix::TAudioRenderableProxy::TAudioRenderableProxy

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 512 · prototype

```
Harmonix::TAudioRenderableProxy::TAudioRenderableProxy(const TAudioRenderableProxy<DATA_STRUCT,QUEUE_TYPE> & Other)
```

Явное объявление · строки 512–512

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-655226"></a>

## Harmonix::TAudioRenderableProxy::GetRenderable

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/AudioRenderableProxy.h, строка 514 · function

```
NodePtr Harmonix::TAudioRenderableProxy::GetRenderable()
```

AST · строки 514–521

```
516 Если (!SettingsQueue.IsValid())
518   Возвращает NodePtr()
520 Возвращает *SettingsQueue
```

<a id="sym-655227"></a>

## UHarmonixPluginSettings::GetSectionText

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/HarmonixPluginSettings.h, строка 22 · prototype

```
UE_API FText UHarmonixPluginSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655139)

Комментарий исходника

```
~ UDeveloperSettings interface
```

<a id="sym-655228"></a>

## UHarmonixPluginSettings::UHarmonixPluginSettings

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/HarmonixPluginSettings.h, строка 25 · prototype

```
UE_API UHarmonixPluginSettings::UHarmonixPluginSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655138)

<a id="sym-655229"></a>

## FLocalMinimumMagnitudeTracker::FLocalMinimumMagnitudeTracker

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/LocalMinimumMagnitudeTracker.h, строка 11 · function

```
FLocalMinimumMagnitudeTracker::FLocalMinimumMagnitudeTracker()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–11

```
11 Вызывает Reset()
```

<a id="sym-655230"></a>

## FLocalMinimumMagnitudeTracker::Reset

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/LocalMinimumMagnitudeTracker.h, строка 13 · function

```
void FLocalMinimumMagnitudeTracker::Reset()
```

AST · строки 13–20

```
15 Записывает в Ring[0] значение 0
16 Записывает в NextWrite значение 0
17 Записывает в MinPosition значение 0
18 Записывает в AccumulatedError значение 0
19 Записывает в Wrapped значение false
```

<a id="sym-655231"></a>

## FLocalMinimumMagnitudeTracker::Push

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/LocalMinimumMagnitudeTracker.h, строка 22 · function

```
void FLocalMinimumMagnitudeTracker::Push(T v)
```

AST · строки 22–47

```
24 Если (Wrapped)
26   Обновляет AccumulatedError операцией -= с Ring[NextWrite]
28 Обновляет AccumulatedError операцией += с v
29 Записывает в Ring[NextWrite] значение v
30 Если (NextWrite == MinPosition)
33   Записывает в MinPosition значение (NextWrite + 1) % SIZE
34   Цикл — for (int32 i = 1; i < SIZE; ++i)
36     Объявляет — int32 testIdx = (NextWrite + 1 + i) % SIZE;
37     Если (FMath::Abs(Ring[testIdx]) <= FMath::Abs(Ring[MinPosition]))
38       Записывает в MinPosition значение testIdx
41 Иначе
41   Если (FMath::Abs(v) <= FMath::Abs(Ring[MinPosition]))
43     Записывает в MinPosition значение NextWrite
45 Записывает в Wrapped значение Wrapped || (NextWrite + 1) >= SIZE
46 Записывает в NextWrite значение (NextWrite + 1) % SIZE
```

<a id="sym-655232"></a>

## FLocalMinimumMagnitudeTracker::Min

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/LocalMinimumMagnitudeTracker.h, строка 49 · function

```
T FLocalMinimumMagnitudeTracker::Min() const
```

Возвращает результат индексирования Ring значением MinPosition. Проверка допустимости индекса внутри оператора [] зависит от типа Ring.

AST · строки 49–49

```
49 Возвращает Ring[MinPosition]
```

<a id="sym-655233"></a>

## FLocalMinimumMagnitudeTracker::Average

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/LocalMinimumMagnitudeTracker.h, строка 51 · function

```
T FLocalMinimumMagnitudeTracker::Average() const
```

AST · строки 51–59

```
53 Объявляет — int32 Count = Wrapped ? (T)SIZE : (T)NextWrite;
54 Если (Count == 0)
56   Возвращает 0
58 Возвращает AccumulatedError / (T)Count
```

<a id="sym-655234"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/MusicalTimebase.h, строка 40 · prototype

```
ENUM_RANGE_BY_COUNT(ECalibratedMusicTimebase,ECalibratedMusicTimebase::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-655235"></a>

## Harmonix::GetPropertyPostEditAction

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 31 · prototype

```
EPostEditAction Harmonix::GetPropertyPostEditAction(const FProperty * Property,EPropertyChangeType::Type ChangeType,EPostEditAction DefaultAction=EPostEditAction::UpdateNonTrivial)
```

[Разбор связанной реализации](symbols-0656.md#sym-655141)

<a id="sym-655236"></a>

## Harmonix::GetPropertyPostEditType

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 34 · prototype

```
EPostEditType Harmonix::GetPropertyPostEditType(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0656.md#sym-655140)

<a id="sym-655237"></a>

## Harmonix::LogPropertyValue

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 37 · prototype

```
void Harmonix::LogPropertyValue(void * PropValuePtr,FProperty * Property)
```

[Разбор связанной реализации](symbols-0656.md#sym-655142)

Комментарий исходника

```
Avoid using these methods directly. Use the template versions
```

<a id="sym-655238"></a>

## Harmonix::CopyStructRecursive

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 38 · prototype

```
bool Harmonix::CopyStructRecursive(void * InDest,void * InSrc,const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-0656.md#sym-655143)

<a id="sym-655239"></a>

## Harmonix::LogStructRecursive

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 39 · prototype

```
void Harmonix::LogStructRecursive(void * PropPtr,const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-0656.md#sym-655144)

<a id="sym-655240"></a>

## Harmonix::GetStructPropertyChainString

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 80 · function

```
FString Harmonix::GetStructPropertyChainString(TStructType * StructPtr,const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 80–154

```
82 Если (!ensureAlways(StructPtr))
83   Возвращает FString()
85 Объявляет — auto Head = PropertyChangedChainEvent.PropertyChain.GetHead();
87 Если (FStructProperty* StructProp = CastField<FStructProperty>(Head->GetValue()))
90   Если (!ensureAlways(StructProp->Struct->IsA(TStructType::StaticStruct()->StaticClass())))
92     Возвращает FString()
95 Иначе
97   Вызывает ensureAlways(false)
98   Возвращает FString()
101 Объявляет — FString PropertyPathString = Head->GetValue()->GetName();
104 Объявляет — void* ValuePtr = (void*)StructPtr;
105 Объявляет — auto Node = Head->GetNextNode();
106 Цикл с условием — while (Node)
108   Объявляет — FProperty* Property = Node->GetValue();
110   Записывает в ValuePtr значение Property->ContainerPtrToValuePtr<void>(ValuePtr)
111   Если (!ensureAlways(ValuePtr))
113     Выходит из ближайшего цикла или switch — break;
116   Объявляет — int Index = PropertyChangedChainEvent.GetArrayIndex(Property->GetName());
118   Если (Index != INDEX_NONE)
120     Обновляет PropertyPathString операцией += с FString::Printf(TEXT(".%s[%d]"), *Property->GetName(), Index)
122   Иначе
124     Обновляет PropertyPathString операцией += с FString::Printf(TEXT(".%s"), *Property->GetName())
128   Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
130     Записывает в ValuePtr значение ArrayProp->GetValueAddressAtIndex_Direct(ArrayProp->Inner, ValuePtr, Index)
131     Если (!ensureAlways(ValuePtr))
133       Выходит из ближайшего цикла или switch — break;
136   Иначе
136     Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
140     Иначе
144       Вызывает ensureAlways(Node == PropertyChangedChainEvent.PropertyChain.GetTail())
145       Объявляет — FString ValueString;
146       Вызывает Property->ExportTextItem_Direct(ValueString, ValuePtr, nullptr, nullptr, 0)
147       Обновляет PropertyPathString операцией += с FString::Printf(TEXT(" = %s"), *ValueString)
150   Записывает в Node значение Node->GetNextNode()
153 Возвращает PropertyPathString
```

<a id="sym-655241"></a>

## Harmonix::LogStructProperties

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 208 · function

```
void Harmonix::LogStructProperties(TStructType * StructPtr)
```

AST · строки 208–215

```
210 Если (!ensure(StructPtr))
212   Завершает вызов без значения
214 Вызывает LogStructRecursive(StructPtr, TStructType::StaticStruct())
```

<a id="sym-655242"></a>

## Harmonix::CopyStructProperty

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 260 · function

```
bool Harmonix::CopyStructProperty(TStructType * InDest,TStructType * InSrc,const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 260–343

```
262 Если (!ensure(InDest && InSrc))
264   Вызывает UE_LOGF(LogPropertyUtility, Warning, "Can't copy structs. Dest and Src must both be valid pointers")
265   Возвращает false
268 Объявляет — auto Head = PropertyChangedChainEvent.PropertyChain.GetHead();
270 Если (FStructProperty* StructProp = CastField<FStructProperty>(Head->GetValue()))
273   Если (!ensure(StructProp->Struct->IsA(TStructType::StaticStruct()->StaticClass())))
275     Вызывает UE_LOGF(LogPropertyUtility, Warning, "Can't copy structs from property chain. Property Chain Head FStructType is of type: %ls, while the src struct is of type: %ls.", *StructProp->Struct->GetStructCPPName(), *TStructType::StaticStruct()->GetStructCPPName())
277     Возвращает false
280 Иначе
283   Вызывает ensure(false)
284   Вызывает UE_LOGF(LogPropertyUtility, Warning, "Can't copy structs from property chain. Property Chain head is not a FStructType.")
285   Возвращает false
289 Объявляет — void* SrcValuePtr = (void*)InSrc;
290 Объявляет — void* DestValuePtr = (void*)InDest;
291 Объявляет — auto Node = Head->GetNextNode();
292 Цикл с условием — while (Node)
294   Объявляет — FProperty* Property = Node->GetValue();
296   Записывает в SrcValuePtr значение Property->ContainerPtrToValuePtr<void>(SrcValuePtr)
297   Записывает в DestValuePtr значение Property->ContainerPtrToValuePtr<void>(DestValuePtr)
299   Если (!SrcValuePtr || !DestValuePtr)
301     Вызывает UE_LOGF(LogPropertyUtility, Warning, "Got a nullptr copying struct: \"%ls\"\n\tProperty: \"%ls\"", *Head->GetValue()->GetName(), *Property->GetName())
304     Возвращает false
307   Объявляет — int Index = PropertyChangedChainEvent.GetArrayIndex(Property->GetName());
309   Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
311     Вызывает check(Index != INDEX_NONE)
313     Записывает в SrcValuePtr значение ArrayProp->GetValueAddressAtIndex_Direct(ArrayProp->Inner, SrcValuePtr, Index)
314     Записывает в DestValuePtr значение ArrayProp->GetValueAddressAtIndex_Direct(ArrayProp->Inner, DestValuePtr, Index)
316     Если (!SrcValuePtr || !DestValuePtr)
318       Вызывает UE_LOGF(LogPropertyUtility, Warning, "Got a nullptr copying struct: \"%ls\"\n\tArrayProperty: \"%ls\", Index: %d", *Head->GetValue()->GetName(), *Property->GetName(), Index)
321       Возвращает false
324   Иначе
324     Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
328     Иначе
332       Если (ensureAlways(Node == PropertyChangedChainEvent.PropertyChain.GetTail()))
334         Вызывает Property->CopySingleValue(DestValuePtr, SrcValuePtr)
335         Возвращает true
337       Возвращает false
340   Записывает в Node значение Node->GetNextNode()
342 Возвращает false
```

<a id="sym-655243"></a>

## Harmonix::CopyStructProperties

Plugins/Runtime/Harmonix/Source/Harmonix/Public/Harmonix/PropertyUtility.h, строка 352 · function

```
bool Harmonix::CopyStructProperties(TStructType * InDest,TStructType * InSrc)
```

AST · строки 352–360

```
354 Если (!ensureAlways(InDest && InSrc))
356   Возвращает false
359 Возвращает CopyStructRecursive(InDest, InSrc, TStructType::StaticStruct())
```

<a id="sym-655244"></a>

## Harmonix::Dsp::AudioAnalysis::SmoothEnergy

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/AnalysisUtilities.cpp, строка 10 · function

```
float Harmonix::Dsp::AudioAnalysis::SmoothEnergy(float TargetEnergyLinear,const float PreviousEnergyLinear,const float ElapsedMs,const FHarmonixAudioAnalyzerOutputSettings & Settings)
```

AST · строки 10–35

```
16 Если (TargetEnergyLinear > PreviousEnergyLinear)
18   Объявляет — const int32 RiseBlocks = static_cast<int32>(Settings.RiseMs / ElapsedMs);
19   Объявляет — const float MaxRise = RiseBlocks > 1 ? 1.0f / RiseBlocks : 1.0f;
20   Если (PreviousEnergyLinear + MaxRise < TargetEnergyLinear)
22     Записывает в TargetEnergyLinear значение PreviousEnergyLinear + MaxRise
25 Иначе
27   Объявляет — const int32 FallBlocks = static_cast<int32>(Settings.FallMs / ElapsedMs);
28   Объявляет — const float MaxFall = FallBlocks > 1 ? 1.0f / FallBlocks : 1.0f;
29   Если (PreviousEnergyLinear - MaxFall > TargetEnergyLinear)
31     Записывает в TargetEnergyLinear значение PreviousEnergyLinear - MaxFall
34 Возвращает TargetEnergyLinear
```

<a id="sym-655245"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FFFTAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 14 · function

```
Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FFFTAnalyzer(float InSampleRate)
```

AST · строки 14–17

```
14 Инициализирует — : SampleRate(InSampleRate)
16 Вызывает Reset()
```

<a id="sym-655246"></a>

## Harmonix::Dsp::AudioAnalysis::SettingsRequireRecalculate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 19 · function

```
bool Harmonix::Dsp::AudioAnalysis::SettingsRequireRecalculate(const FHarmonixFFTAnalyzerSettings & Old,const FHarmonixFFTAnalyzerSettings & New)
```

AST · строки 19–26

```
21 Возвращает Old.MinFrequencyHz != New.MinFrequencyHz || Old.MaxFrequencyHz != New.MaxFrequencyHz || Old.MelScaleBinning != New.MelScaleBinning || Old.FFTSize != New.FFTSize || Old.NumResultBins != New.NumResultBins
```

<a id="sym-655247"></a>

## Harmonix::Dsp::AudioAnalysis::CleanSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 29 · function

```
void Harmonix::Dsp::AudioAnalysis::CleanSettings(FHarmonixFFTAnalyzerSettings & InOutSettings)
```

AST · строки 29–39

```
31 Записывает в InOutSettings.FFTSize значение FMath::Clamp(InOutSettings.FFTSize, FFFTAnalyzer::MinFFTSize, FFFTAnalyzer::MaxFFTSize)
32 Записывает в InOutSettings.MinFrequencyHz значение FMath::Clamp(InOutSettings.MinFrequencyHz, FFFTAnalyzer::MinFrequency, FFFTAnalyzer::MaxFrequency)
33 Записывает в InOutSettings.MaxFrequencyHz значение FMath::Clamp(InOutSettings.MaxFrequencyHz, FFFTAnalyzer::MinFrequency, FFFTAnalyzer::MaxFrequency)
34 Записывает в InOutSettings.NumResultBins значение InOutSettings.NumResultBins > 0 ? FMath::Min(InOutSettings.NumResultBins, InOutSettings.FFTSize / 2) : InOutSettings.FFTSize / 2
37 Записывает в InOutSettings.OutputSettings.RiseMs значение FMath::Clamp(InOutSettings.OutputSettings.RiseMs, FFFTAnalyzer::MinSmoothingTime, FFFTAnalyzer::MaxSmoothingTime)
38 Записывает в InOutSettings.OutputSettings.FallMs значение FMath::Clamp(InOutSettings.OutputSettings.FallMs, FFFTAnalyzer::MinSmoothingTime, FFFTAnalyzer::MaxSmoothingTime)
```

<a id="sym-655248"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::SetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 41 · function

```
void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::SetSettings(const FHarmonixFFTAnalyzerSettings & InSettings)
```

AST · строки 41–49

```
43 Объявляет — FHarmonixFFTAnalyzerSettings SettingsCopy = InSettings;
44 Вызывает CleanSettings(SettingsCopy)
46 Объявляет — FScopeLock Lock{ &SettingsGuard };
47 Записывает в NeedsRecalculate значение NeedsRecalculate || SettingsRequireRecalculate(Settings, SettingsCopy)
48 Записывает в Settings значение SettingsCopy
```

<a id="sym-655249"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 51 · function

```
void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Reset()
```

AST · строки 51–55

```
53 Вызывает SetSettings(FHarmonixFFTAnalyzerSettings{})
54 Записывает в State значение FState{}
```

<a id="sym-655250"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 57 · function

```
void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Process(const Audio::FAlignedFloatBuffer & InBuffer,FHarmonixFFTAnalyzerResults & InOutResults)
```

AST · строки 57–144

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Process)
62 Объявляет — FHarmonixFFTAnalyzerSettings SettingsCopy;
64 Объявляет — bool ShouldRecalculate;
66 Объявляет — FScopeLock Lock{ &SettingsGuard };
67 Записывает в SettingsCopy значение Settings
68 Записывает в ShouldRecalculate значение NeedsRecalculate
69 Записывает в NeedsRecalculate значение false
72 Если (SampleRate <= 0.0f)
74   Завершает вызов без значения
77 Если (ShouldRecalculate)
79   Вызывает Recalculate(SampleRate, SettingsCopy, State)
83 Если (!State.FFT.IsValid())
85   Завершает вызов без значения
91 Объявляет — Audio::TAutoSlidingWindow<float> SlidingWindow(*State.SlidingBuffer, InBuffer, State.WindowedBuffer);
94 Перебор — for (TArray<float>& Window : SlidingWindow)
97   Вызывает State.Window->ApplyToBuffer(Window.GetData())
100   Вызывает State.FFT->ForwardRealToComplex(Window.GetData(), State.FFTOutput.GetData())
101   Вызывает Audio::ArrayComplexToPower(State.FFTOutput, State.RawSpectrumOutput)
102   Вызывает Audio::ArrayMultiplyByConstantInPlace(State.RawSpectrumOutput, State.FFTScaling)
103   Вызывает Audio::ArraySqrtInPlace(State.RawSpectrumOutput)
106   Объявляет — const float ElapsedMs = 1000.0f * SettingsCopy.FFTSize / SampleRate;
107   Если (InOutResults.Spectrum.Num() != SettingsCopy.NumResultBins)
109     Вызывает InOutResults.Spectrum.SetNumZeroed(SettingsCopy.NumResultBins)
111   Цикл — for (int32 i = 0; i < SettingsCopy.NumResultBins; ++i)
114     Объявляет — float Value = 0.0f;
115     Объявляет — int32 StartBin = static_cast<int32>(State.BinRanges[i]);
116     Объявляет — const int32 EndBin = static_cast<int32>(State.BinRanges[i + 1]);
117     Тело цикла — do
119       Если (State.RawSpectrumOutput[StartBin] > Value)
121         Записывает в Value значение State.RawSpectrumOutput[StartBin]
123       Операция — ++StartBin
117     Условие продолжения — (StartBin < EndBin)
128     Объявляет — const float PreviousValue = InOutResults.Spectrum[i];
129     Объявляет — const bool IsRising = Value > PreviousValue;
130     Объявляет — const float Target = IsRising ? FMath::Max(State.RiseTargets[i], Value) : Value;
131     Записывает в InOutResults.Spectrum[i] значение SmoothEnergy(Target, PreviousValue, ElapsedMs, SettingsCopy.OutputSettings)
133     Если (IsRising)
135       Записывает в State.RiseTargets[i] значение Target > InOutResults.Spectrum[i] ? Target : -1
137     Иначе
139       Записывает в State.RiseTargets[i] значение -1
```

<a id="sym-655251"></a>

## Harmonix::Dsp::AudioAnalysis::BinToFrequency

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 146 · function

```
float Harmonix::Dsp::AudioAnalysis::BinToFrequency(const int32 BinIndex,const int32 FFTSize,const float SampleRate)
```

AST · строки 146–149

```
148 Возвращает static_cast<float>(BinIndex) * SampleRate / FFTSize
```

<a id="sym-655252"></a>

## Harmonix::Dsp::AudioAnalysis::FrequencyToMel

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 152 · function

```
float Harmonix::Dsp::AudioAnalysis::FrequencyToMel(const float Frequency)
```

AST · строки 152–155

```
154 Возвращает 1127.01048f * FMath::Loge(1.0f + Frequency / 700.0f)
```

<a id="sym-655253"></a>

## Harmonix::Dsp::AudioAnalysis::MelToFrequency

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 157 · function

```
float Harmonix::Dsp::AudioAnalysis::MelToFrequency(const float Mel)
```

AST · строки 157–160

```
159 Возвращает 700.0f * (FMath::Exp(Mel / 1127.01048f) - 1.0f)
```

<a id="sym-655254"></a>

## Harmonix::Dsp::AudioAnalysis::ComputeBinRanges

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 162 · function

```
void Harmonix::Dsp::AudioAnalysis::ComputeBinRanges(const float SampleRate,const FHarmonixFFTAnalyzerSettings & InSettings,TArray<float> & BinRanges)
```

AST · строки 162–218

```
165 Объявляет — TArray<float> Frequencies;
166 Вызывает Frequencies.SetNumUninitialized(InSettings.FFTSize / 2 + 1)
167 Цикл — for (int32 i = 0; i < Frequencies.Num(); ++i)
169   Записывает в Frequencies[i] значение BinToFrequency(i, InSettings.FFTSize, SampleRate)
173 Объявляет — float MinFreqMels;
174 Объявляет — float MaxFreqMels;
175 Если (InSettings.MelScaleBinning)
177   Записывает в MinFreqMels значение FrequencyToMel(InSettings.MinFrequencyHz)
178   Записывает в MaxFreqMels значение FrequencyToMel(InSettings.MaxFrequencyHz)
181 Объявляет — const int32 NumResultBins = InSettings.NumResultBins < 0 ? InSettings.FFTSize / 2 : InSettings.NumResultBins;
182 Объявляет — const int32 NumSrcBins = Frequencies.Num() - 3;
183 Объявляет — int32 SrcBinIdx = 2;
184 Цикл — for (int32 DstBinIdx = 0; DstBinIdx <= NumResultBins; DstBinIdx++)
187   Объявляет — float DstFrac = static_cast<float>(DstBinIdx) / NumResultBins;
188   Объявляет — float Freq;
189   Если (InSettings.MelScaleBinning)
191     Объявляет — const float FreqMels = FMath::Lerp(MinFreqMels, MaxFreqMels, DstFrac);
192     Записывает в Freq значение MelToFrequency(FreqMels)
194   Иначе
197     Записывает в Freq значение FMath::Lerp(InSettings.MinFrequencyHz, InSettings.MaxFrequencyHz, DstFrac)
202   Цикл — for (; SrcBinIdx < (NumSrcBins - 1); SrcBinIdx++)
204     Объявляет — const float NextFreq = Frequencies[SrcBinIdx + 1];
205     Если (NextFreq > Freq)
207       Выходит из ближайшего цикла или switch — break;
212   Объявляет — const float PrevFreq = Frequencies[SrcBinIdx];
213   Объявляет — const float NextFreq = Frequencies[SrcBinIdx + 1];
214   Объявляет — const float FracIntoBin = (Freq - PrevFreq) / (NextFreq - PrevFreq);
215   Объявляет — const float FractionalSrcBinIdx = static_cast<float>(SrcBinIdx) + FracIntoBin;
216   Записывает в BinRanges[DstBinIdx] значение FractionalSrcBinIdx
```

<a id="sym-655255"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Recalculate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/FFTAnalyzer.cpp, строка 220 · function

```
void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Recalculate(const float SampleRate,FHarmonixFFTAnalyzerSettings & InOutSettings,FState & InOutState)
```

AST · строки 220–290

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Recalculate)
226 Объявляет — Audio::FFFTSettings FFTSettings;
227 Записывает в FFTSettings.bArrays128BitAligned значение true
228 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
231 Записывает в InOutSettings.FFTSize значение FMath::RoundUpToPowerOfTwo(InOutSettings.FFTSize)
232 Записывает в InOutSettings.FFTSize значение FMath::Clamp(InOutSettings.FFTSize, MinFFTSize, MaxFFTSize)
233 Записывает в FFTSettings.Log2Size значение 0
234 Цикл с условием — while (InOutSettings.FFTSize > (1 << FFTSettings.Log2Size))
236   Операция — ++FFTSettings.Log2Size
240 Записывает в InOutState.FFT значение Audio::FFFTFactory::NewFFTAlgorithm(FFTSettings)
242 Если (!InOutState.FFT.IsValid())
244   Завершает вызов без значения
248 Выбор ветви — switch (InOutState.FFT->ForwardScaling())
250   Ветка Audio::EFFTScaling::MultipliedByFFTSize
251     Записывает в InOutState.FFTScaling значение 1.0f / (InOutSettings.FFTSize * InOutSettings.FFTSize)
252     Выходит из ближайшего цикла или switch — break;
254   Ветка Audio::EFFTScaling::MultipliedBySqrtFFTSize
255     Записывает в InOutState.FFTScaling значение 1.0f / InOutSettings.FFTSize
256     Выходит из ближайшего цикла или switch — break;
258   Ветка Audio::EFFTScaling::DividedByFFTSize
259     Записывает в InOutState.FFTScaling значение InOutSettings.FFTSize * InOutSettings.FFTSize
260     Выходит из ближайшего цикла или switch — break;
262   Ветка Audio::EFFTScaling::DividedBySqrtFFTSize
263     Записывает в InOutState.FFTScaling значение InOutSettings.FFTSize
264     Выходит из ближайшего цикла или switch — break;
266   Ветка Audio::EFFTScaling::None
267   Ветка default
268     Записывает в InOutState.FFTScaling значение 1.f
269     Выходит из ближайшего цикла или switch — break;
274 Объявляет — const int32 NumWindowFrames = InOutSettings.FFTSize;
275 Записывает в InOutState.SlidingBuffer значение MakeUnique<Audio::TSlidingBuffer<float>>(NumWindowFrames, NumWindowFrames)
276 Записывает в InOutState.Window значение MakeUnique<Audio::FWindow>(Audio::EWindowType::Hamming, NumWindowFrames, 1, false)
277 Вызывает InOutState.WindowedBuffer.SetNumUninitialized(NumWindowFrames)
278 Вызывает InOutState.FFTOutput.SetNumUninitialized(InOutState.FFT->NumOutputFloats())
279 Вызывает InOutState.RawSpectrumOutput.SetNumUninitialized(InOutState.FFTOutput.Num() / 2)
280 Записывает в InOutSettings.NumResultBins значение InOutSettings.NumResultBins > 0 ? FMath::Min(InOutSettings.NumResultBins, InOutSettings.FFTSize / 2) : InOutSettings.FFTSize / 2
283 Вызывает InOutState.RiseTargets.SetNumUninitialized(InOutSettings.NumResultBins)
284 Перебор — for (float& RiseTarget : InOutState.RiseTargets)
286   Записывает в RiseTarget значение -1
288 Вызывает InOutState.BinRanges.SetNumUninitialized(InOutSettings.NumResultBins + 1)
289 Вызывает ComputeBinRanges(SampleRate, InOutSettings, InOutState.BinRanges)
```

<a id="sym-655256"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/WaveFileComparison.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWaveFileComparison,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-655257"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/WaveFileComparison.cpp, строка 15 · function

```
bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare(const FString & Wave1FilePath,const FString & Wave2FilePath)
```

AST · строки 15–33

```
17 Объявляет — IPlatformFile& PlatformFileApi = FPlatformFileManager::Get().GetPlatformFile();
18 Объявляет — IFileHandle* FileHandle = PlatformFileApi.OpenRead(*Wave1FilePath);
19 Если (!FileHandle)
21   Возвращает false
23 Объявляет — TSharedRef<FArchive> Wave1Archive = MakeShared<FArchiveFileReaderGeneric>(FileHandle, *Wave1FilePath, FileHandle->Size());
25 Записывает в FileHandle значение PlatformFileApi.OpenRead(*Wave2FilePath)
26 Если (!FileHandle)
28   Возвращает false
30 Объявляет — TSharedRef<FArchive> Wave2Archive = MakeShared<FArchiveFileReaderGeneric>(FileHandle, *Wave2FilePath, FileHandle->Size());
32 Возвращает LoadForCompare(*Wave1Archive, *Wave2Archive)
```

<a id="sym-655258"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/WaveFileComparison.cpp, строка 35 · function

```
bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare(FArchive & Wave1Archive,FArchive & Wave2Archive)
```

AST · строки 35–83

```
37 Записывает в bOk значение false
39 Если (!Wave1.Load(Wave1Archive))
41   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Failed to load Wave 1.")
42   Возвращает false
45 Если (!Wave2.Load(Wave2Archive))
47   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Failed to load Wave 2.")
48   Возвращает false
51 Если (*Wave1.Info.pChannels != *Wave2.Info.pChannels)
53   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Can't compare... different channel counts.")
54   Возвращает false
57 Если (*Wave1.Info.pFormatTag != *Wave2.Info.pFormatTag)
59   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Can't compare... different sample formats.")
60   Возвращает false
63 Если (*Wave1.Info.pBitsPerSample!= *Wave2.Info.pBitsPerSample)
65   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Can't compare... different bits per sample.")
66   Возвращает false
69 Если (*Wave1.Info.pFormatTag != FWaveModInfo::WAVE_INFO_FORMAT_PCM && *Wave1.Info.pFormatTag != FWaveModInfo::WAVE_INFO_FORMAT_IEEE_FLOAT)
71   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Can't compare... samples are not shorts or floats.")
72   Возвращает false
75 Если (*Wave1.Info.pFormatTag == FWaveModInfo::WAVE_INFO_FORMAT_PCM && *Wave1.Info.pBitsPerSample != 16)
77   Вызывает UE_LOGF(LogWaveFileComparison, Log, "Can't compare... pcm samples are not shorts.")
78   Возвращает false
81 Записывает в bOk значение true
82 Возвращает true
```

<a id="sym-655259"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::GetPSNR

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/WaveFileComparison.cpp, строка 85 · function

```
float Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::GetPSNR(bool bCommonSizeOnly) const
```

AST · строки 85–103

```
87 Если (!bOk)
89   Возвращает std::numeric_limits<float>::max()
92 Если (*Wave1.Info.pFormatTag == FWaveModInfo::WAVE_INFO_FORMAT_PCM)
94   Возвращает Harmonix::Dsp::AudioAnalysis::CalculatePSNR<int16>(reinterpret_cast<const int16*>(Wave1.Info.SampleDataStart), reinterpret_cast<const int16*>(Wave2.Info.SampleDataStart), *Wave1.Info.pChannels, FMath::Min(Wave1.Info.GetNumSamples(), Wave2.Info.GetNumSamples()) / *Wave1.Info.pChannels)
99 Возвращает Harmonix::Dsp::AudioAnalysis::CalculatePSNR<float>(reinterpret_cast<const float*>(Wave1.Info.SampleDataStart), reinterpret_cast<const float*>(Wave2.Info.SampleDataStart), *Wave1.Info.pChannels, FMath::Min(Wave1.Info.GetNumSamples(), Wave2.Info.GetNumSamples()) / *Wave1.Info.pChannels)
```

<a id="sym-655260"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::FOneWaveFile::Load

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioAnalysis/WaveFileComparison.cpp, строка 105 · function

```
bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::FOneWaveFile::Load(FArchive & Archive)
```

Границы Ctags · строки 105–118

```
107 Если (ensureAlways(Archive.IsLoading()))
109   Вызывает BulkData.SetNumUninitialized(Archive.TotalSize())
110   Вызывает Archive.Serialize(BulkData.GetData(), BulkData.Num())
111   Если (!Info.ReadWaveInfo(BulkData.GetData(), BulkData.Num()))
113     Возвращает false
115   Возвращает true
117 Возвращает false
```

<a id="sym-655261"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 11 · prototype

```
LLM_DEFINE_TAG(Harmonix_AudioBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-655262"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioBuffer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655263"></a>

## GetAsciiArtLevel

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 15 · function

```
const FString GetAsciiArtLevel(float X)
```

AST · строки 15–69

```
17 Объявляет — float Inc = 1.0 / 8.0;
19 Если (X < -1)
21   Возвращает "#----<    |"
23 Если (X < -7.0 * Inc)
25   Возвращает "|o---<    |"
27 Если (X < -5.0 * Inc)
29   Возвращает "| o--<    |"
31 Если (X < -3.0 * Inc)
33   Возвращает "|  o-<    |"
35 Если (X < -1.0 * Inc)
37   Возвращает "|   o<    |"
39 Если (X < 0)
41   Возвращает "|    <    |"
43 Если (X == 0.0f)
45   Возвращает "|    .    |"
47 Если (X < Inc)
49   Возвращает "|    >    |"
51 Если (X < 3.0 * Inc)
53   Возвращает "|    >o   |"
55 Если (X < 5.0 * Inc)
57   Возвращает "|    >-o  |"
59 Если (X < 7.0 * Inc)
61   Возвращает "|    >--o |"
63 Если (X <= 1)
65   Возвращает "|    >---o|"
67 Возвращает "|    >----#"
```

<a id="sym-655264"></a>

## HarmonixDsp::FAudioBuffer::DebugLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 71 · function

```
void HarmonixDsp::FAudioBuffer::DebugLog(const int16 * InData,uint64 InNumSamples)
```

Границы Ctags с фрагментами · строки 71–89

```
73 Объявляет — FString DebugString = FString("smp#: int16 value\n");
74 Обновляет DebugString операцией += с FString("------------------------------------\n")
75 Цикл — for (uint64 SampleIdx = 0; SampleIdx < InNumSamples; ++SampleIdx)
77   Объявляет — float Sample = HarmonixDsp::k1Dot15FixedToFloating * (float)InData[SampleIdx];
78   Объявляет — float Db = HarmonixDsp::dBFS(FMath::Abs(Sample));
79   Если (Db < -99.9f)
81     Записывает в Db значение -99.9f
83   Объявляет — constexpr int32 ColumnWidth = 6;
84   Обновляет DebugString операцией += с FString::Printf(TEXT("%" UINT64_FMT ": %d %d %s (%f db)\n"), SampleIdx, ColumnWidth, InData[SampleIdx], *GetAsciiArtLevel(Sample), Db)
86 Обновляет DebugString операцией += с FString("------------------------------------\n")
88 Вызывает UE_LOGF(LogAudioBuffer, Verbose, "%ls", *DebugString)
```

<a id="sym-655265"></a>

## HarmonixDsp::FAudioBuffer::DebugLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 91 · function

```
void HarmonixDsp::FAudioBuffer::DebugLog(const float * InData,uint64 InNumSamples)
```

Границы Ctags с фрагментами · строки 91–106

```
93 Объявляет — FString DebugString = FString("smp#: float value\n");
94 Обновляет DebugString операцией += с FString("------------------------------------\n")
95 Цикл — for (uint64 SampleIdx = 0; SampleIdx < InNumSamples; ++SampleIdx)
97   Объявляет — float Db = HarmonixDsp::dBFS(FMath::Abs(InData[SampleIdx]));
98   Если (Db < -99.9f)
100     Записывает в Db значение -99.9f
102   Обновляет DebugString операцией += с FString::Printf(TEXT("%" UINT64_FMT ":%f  %s (%f dB)\n"), SampleIdx, InData[SampleIdx], *GetAsciiArtLevel(InData[SampleIdx]), Db)
104 Обновляет DebugString операцией += с FString("------------------------------------\n")
105 Вызывает UE_LOGF(LogAudioBuffer, Verbose, "%ls", *DebugString)
```

<a id="sym-655266"></a>

## HarmonixDsp::FAudioBuffer::Convert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 108 · function

```
void HarmonixDsp::FAudioBuffer::Convert(const TAudioBuffer<float> & Source,TAudioBuffer<int16> & Destination)
```

Границы Ctags · строки 108–122

```
110 Вызывает check(Destination.GetMaxConfig() == Source.GetMaxConfig())
111 Объявляет — int32 NumFrames = Destination.GetMaxNumFrames();
112 Цикл — for (int32 Ch = 0; Ch < Destination.GetMaxNumChannels(); ++Ch)
114   Объявляет — int16* DstData = Destination.GetValidChannelData(Ch);
115   Объявляет — const float* SrcData = Source.GetValidChannelData(Ch);
116   Цикл — for (int32 SampleIdx = 0; SampleIdx < NumFrames; ++SampleIdx)
118     Объявляет — float Sample = SrcData[SampleIdx] * HarmonixDsp::kFloatingTo1Dot15Fixed;
119     Записывает в DstData[SampleIdx] значение (int16)Sample
```

<a id="sym-655267"></a>

## HarmonixDsp::FAudioBuffer::Convert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBuffer.cpp, строка 124 · function

```
void HarmonixDsp::FAudioBuffer::Convert(const TAudioBuffer<int16> & Source,TAudioBuffer<float> & Destination)
```

Границы Ctags · строки 124–138

```
126 Вызывает check(Source.GetMaxConfig() == Destination.GetMaxConfig())
127 Объявляет — int32 FrameNum = Source.GetMaxNumFrames();
128 Цикл — for (int32 Ch = 0; Ch < Source.GetMaxNumChannels(); ++Ch)
130   Объявляет — const int16* SrcData = Source.GetValidChannelData(Ch);
131   Объявляет — float* DstData = Destination.GetValidChannelData(Ch);
132   Цикл — for (int32 SampleIdx = 0; SampleIdx < FrameNum; ++SampleIdx)
134     Объявляет — float Sample = (float)SrcData[SampleIdx] * HarmonixDsp::k1Dot15FixedToFloating;
135     Записывает в DstData[SampleIdx] значение Sample
```

<a id="sym-655268"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioBufferConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655269"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 8 · function

```
FAudioBufferConfig::FAudioBufferConfig()
```

AST · строки 8–15

```
9 Инициализирует — : SampleRate(0.0f) , NumChannels(0) , NumFrames(0) , Interleaved(false)
14 Вызывает SetChannelLayout(EAudioBufferChannelLayout::UnsupportedFormat)
```

<a id="sym-655270"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 17 · function

```
FAudioBufferConfig::FAudioBufferConfig(int32 InNumChannels,int32 InNumFrames,float InSampleRate,bool InInterleaved)
```

AST · строки 17–24

```
18 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels) , NumFrames(InNumFrames) , Interleaved(InInterleaved)
23 Вызывает SetChannelLayout(EAudioBufferChannelLayout::Raw)
```

<a id="sym-655271"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 26 · function

```
FAudioBufferConfig::FAudioBufferConfig(EAudioBufferChannelLayout InChannelLayout,int32 InNumFrames,float InSampleRate,bool InInterleaved)
```

AST · строки 26–33

```
27 Инициализирует — : SampleRate(InSampleRate) , NumChannels(FAudioBuffer::GetNumChannelsInChannelLayout(InChannelLayout)) , NumFrames(InNumFrames) , Interleaved(InInterleaved)
32 Вызывает SetChannelLayout(InChannelLayout)
```

<a id="sym-655272"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 35 · function

```
FAudioBufferConfig::FAudioBufferConfig(EAudioBufferChannelLayout InChannelLayout,int32 InNumChannels,int32 InNumFrames,float InSampleRate,bool InInterleaved)
```

AST · строки 35–43

```
36 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels) , NumFrames(InNumFrames) , Interleaved(InInterleaved)
41 Вызывает check(InChannelLayout == EAudioBufferChannelLayout::Raw || InNumChannels == FAudioBuffer::GetNumChannelsInChannelLayout(InChannelLayout))
42 Вызывает SetChannelLayout(InChannelLayout)
```

<a id="sym-655273"></a>

## FAudioBufferConfig::GetNumTotalSamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 45 · function

```
int32 FAudioBufferConfig::GetNumTotalSamples() const
```

AST · строки 45–48

```
47 Возвращает NumChannels * NumFrames
```

<a id="sym-655274"></a>

## FAudioBufferConfig::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 50 · function

```
float FAudioBufferConfig::GetSampleRate() const
```

AST · строки 50–53

```
52 Возвращает SampleRate
```

<a id="sym-655275"></a>

## FAudioBufferConfig::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 55 · function

```
void FAudioBufferConfig::SetSampleRate(float InSamplesPerSecond)
```

AST · строки 55–59

```
57 Вызывает check(0 <= InSamplesPerSecond && InSamplesPerSecond <= 192000.0f)
58 Записывает в SampleRate значение InSamplesPerSecond
```

<a id="sym-655276"></a>

## FAudioBufferConfig::SetNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 61 · function

```
void FAudioBufferConfig::SetNumChannels(int32 InNumChannels)
```

AST · строки 61–68

```
63 Записывает в NumChannels значение InNumChannels
64 Если (NumChannels < FAudioBuffer::GetNumChannelsInChannelLayout(ChannelLayout) && ChannelLayout != EAudioBufferChannelLayout::Raw)
66   Вызывает UE_LOGF(LogAudioBufferConfig, Warning, "NumChannels Set below number of channels required by channel layout!")
```

<a id="sym-655277"></a>

## FAudioBufferConfig::SetNumFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 70 · function

```
void FAudioBufferConfig::SetNumFrames(int32 InNumFrames)
```

Выполняет присваивание NumFrames из InNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в NumFrames значение InNumFrames
```

<a id="sym-655278"></a>

## FAudioBufferConfig::GetInterleavedConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 75 · function

```
FAudioBufferConfig FAudioBufferConfig::GetInterleavedConfig() const
```

Возвращает результат FAudioBufferConfig с аргументами ChannelLayout, NumFrames, SampleRate, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FAudioBufferConfig(ChannelLayout, NumFrames, SampleRate, true)
```

<a id="sym-655279"></a>

## FAudioBufferConfig::GetDeinterleavedConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 80 · function

```
FAudioBufferConfig FAudioBufferConfig::GetDeinterleavedConfig() const
```

Возвращает результат FAudioBufferConfig с аргументами ChannelLayout, NumFrames, SampleRate, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FAudioBufferConfig(ChannelLayout, NumFrames, SampleRate, false)
```

<a id="sym-655280"></a>

## FAudioBufferConfig::SetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 85 · function

```
void FAudioBufferConfig::SetChannelLayout(EAudioBufferChannelLayout InChannelLayout)
```

AST · строки 85–92

```
87 Записывает в ChannelLayout значение InChannelLayout
88 Если (NumChannels < FAudioBuffer::GetNumChannelsInChannelLayout(ChannelLayout) && ChannelLayout != EAudioBufferChannelLayout::Raw)
90   Вызывает UE_LOGF(LogAudioBufferConfig, Warning, "New Channel Layout requires more channels!")
```

<a id="sym-655281"></a>

## FAudioBufferConfig::SetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 94 · function

```
void FAudioBufferConfig::SetChannelMask(uint32 InChannelMask)
```

Выполняет присваивание ChannelMask из InChannelMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в ChannelMask значение InChannelMask
```

<a id="sym-655282"></a>

## FAudioBufferConfig::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioBufferConfig.cpp, строка 99 · function

```
bool FAudioBufferConfig::operator ==(const FAudioBufferConfig & Other) const
```

AST · строки 99–118

```
101 Если (GetNumChannels() != Other.GetNumChannels())
103   Возвращает false
105 Если (GetNumFrames() != Other.GetNumFrames())
107   Возвращает false
109 Если (GetSampleRate() != Other.GetSampleRate())
111   Возвращает false
113 Если (Interleaved != Other.Interleaved)
115   Возвращает false
117 Возвращает true
```

<a id="sym-655283"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogHarmonixStreamingAudioRendererV2)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655284"></a>

## FStreamingAudioRendererV2::FStreamingAudioRendererV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 13 · function

```
FStreamingAudioRendererV2::FStreamingAudioRendererV2()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-655285"></a>

## FStreamingAudioRendererV2::~FStreamingAudioRendererV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 17 · function

```
FStreamingAudioRendererV2::~FStreamingAudioRendererV2()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-655286"></a>

## FStreamingAudioRendererV2::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 21 · function

```
void FStreamingAudioRendererV2::Reset()
```

AST · строки 21–26

```
23 Вызывает WavePlayer.Reset()
24 Вызывает InterleavedCircularBuffer.SetNum(0)
25 Записывает в Shifter значение nullptr
```

<a id="sym-655287"></a>

## FStreamingAudioRendererV2::SetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 28 · function

```
void FStreamingAudioRendererV2::SetSoundWaveData(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FSettings & InSettings)
```

AST с фрагментами · строки 28–59

```
30 Записывает в SoundWaveData значение InSoundWaveData.ToSharedPtr()
32 Вызывает WavePlayer.Reset()
33 Записывает в WavePlayer значение CreateWavePlayer(InSoundWaveData)
35 Вызывает check(WavePlayer->IsPlayerValid())
37 Записывает в NumDeinterleaveChannels значение SoundWaveData->GetNumChannels()
38 Объявляет — int32 DecodeBufferSize = NumDeinterleaveChannels * DeinterleaveBlockSizeInFrames;
39 Вызывает DecodeBuffer.Reset(DecodeBufferSize)
40 Вызывает DecodeBuffer.AddUninitialized(DecodeBufferSize)
43 Вызывает LastLoopFrameCache.SetNumUninitialized(NumDeinterleaveChannels)
44 Записывает в bLastLoopFrameCached значение false
48 Объявляет — int32 FrameCapacity = DecodeBufferSize * 2;
49 Вызывает InterleavedCircularBuffer.SetCapacity(FrameCapacity)
51 Записывает в TrackChannelInfo значение InSettings.TrackChannelInfo
52 Записывает в Shifter значение InSettings.Shifter
53 Записывает в MySampler значение InSettings.Sampler
55 Если (Shifter)
57   Вызывает Shifter->SetSampleSourceReset(InSoundWaveData, AsShared(), InSettings.ShifterSettings)
```

<a id="sym-655288"></a>

## FStreamingAudioRendererV2::GetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 61 · function

```
TSharedPtr<const FSoundWaveData> FStreamingAudioRendererV2::GetSoundWaveData() const
```

AST · строки 61–64

```
63 Возвращает SoundWaveData
```

<a id="sym-655289"></a>

## FStreamingAudioRendererV2::MigrateToSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 66 · function

```
void FStreamingAudioRendererV2::MigrateToSampler(const FFusionSampler * InSampler)
```

Выполняет присваивание MySampler из InSampler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в MySampler значение InSampler
```

<a id="sym-655290"></a>

## FStreamingAudioRendererV2::SetFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 71 · function

```
void FStreamingAudioRendererV2::SetFrame(uint32 InFrameNum)
```

AST · строки 71–77

```
73 Если (WavePlayer->IsPlayerValid())
75   Вызывает SeekSourceAudioToFrame(InFrameNum)
```

<a id="sym-655291"></a>

## FStreamingAudioRendererV2::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 79 · function

```
double FStreamingAudioRendererV2::Render(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InResampleInc,double InPitchShift,double InSpeed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & InGain)
```

AST · строки 79–98

```
81 Если (!SoundWaveData || SoundWaveData->GetNumFrames() == 0)
83   Вызывает OutBuffer.ZeroValidFrames()
84   Возвращает InPos
87 Если (!Shifter)
89   Объявляет — double Increment = InResampleInc * InPitchShift;
90   Если (!MaintainPitchWhenSpeedChanges)
92     Обновляет Increment операцией *= с InSpeed
94   Возвращает RenderInternal(OutBuffer, InPos, InMaxFrame, Increment, InGain)
97 Возвращает Shifter->Render(OutBuffer, InPos, InMaxFrame, InResampleInc, InPitchShift, InSpeed, MaintainPitchWhenSpeedChanges, InGain)
```

<a id="sym-655292"></a>

## FStreamingAudioRendererV2::RenderInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 100 · function

```
double FStreamingAudioRendererV2::RenderInternal(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InInc,const FGainMatrix & InGain)
```

AST · строки 100–129

```
102 Вызывает check(OutBuffer.GetNumValidFrames() <= AudioRendering::kMicroSliceSize)
104 Если (!SoundWaveData || SoundWaveData->GetNumFrames() < FMath::FloorToInt32(InPos))
106   Вызывает OutBuffer.ZeroValidFrames()
107   Возвращает InPos
110 Объявляет — uint32 NumOutFrames = OutBuffer.GetNumValidFrames();
112 Объявляет — FLerpData LerpArray[AudioRendering::kMicroSliceSize];
113 Записывает в InPos значение CalculateLerpData(LerpArray, AudioRendering::kMicroSliceSize, NumOutFrames, InPos, InMaxFrame, InInc)
115 Если (TrackChannelInfo && TrackChannelInfo->Num() > 0)
117   Вызывает RenderMultiChannelRoutedUnshifted(OutBuffer, LerpArray, NumOutFrames, InGain, InInc)
119 Иначе
119   Если (SoundWaveData->GetNumChannels() <= 2)
121     Вызывает RenderSimpleUnshifted(OutBuffer, LerpArray, NumOutFrames, InGain, InInc)
123   Иначе
125     Вызывает RenderMultiChannelUnshifted(OutBuffer, LerpArray, NumOutFrames, InGain, InInc)
128 Возвращает InPos
```

<a id="sym-655293"></a>

## FStreamingAudioRendererV2::RenderUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 131 · function

```
double FStreamingAudioRendererV2::RenderUnshifted(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InInc,const FGainMatrix & InGain)
```

AST · строки 131–140

```
133 Если (!SoundWaveData)
135   Вызывает OutBuffer.ZeroValidFrames()
136   Возвращает InPos
139 Возвращает RenderInternal(OutBuffer, InPos, InMaxFrame, InInc, InGain)
```

<a id="sym-655294"></a>

## FStreamingAudioRendererV2::CalculateNumFramesNeeded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 142 · function

```
int32 FStreamingAudioRendererV2::CalculateNumFramesNeeded(const FLerpData * LerpData,int32 NumPoints)
```

AST · строки 142–172

```
144 Если (NumPoints == 0)
146   Возвращает 0
149 Если (LerpData[NumPoints - 1].PosB >= LerpData[0].PosA)
152   Возвращает 1 + LerpData[NumPoints - 1].PosB - LerpData[0].PosA
156 Если (SoundWaveData->GetLoopRegions().IsEmpty())
158   Возвращает SoundWaveData->GetNumFrames() - LerpData[0].PosA
161 Объявляет — const FSoundWaveCuePoint& LoopRegion = SoundWaveData->GetLoopRegions()[0];
167 Объявляет — uint32 FirstFrameInLoop = LoopRegion.FramePosition;
168 Объявляет — uint32 LastFrameInLoop = LoopRegion.FramePosition + LoopRegion.FrameLength;
169 Объявляет — int32 NumNeeded = 1 + LastFrameInLoop - LerpData[0].PosA;
170 Обновляет NumNeeded операцией += с 1 + LerpData[NumPoints - 1].PosB - FirstFrameInLoop
171 Возвращает NumNeeded
```

<a id="sym-655295"></a>

## FStreamingAudioRendererV2::RenderSimpleUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 174 · function

```
void FStreamingAudioRendererV2::RenderSimpleUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

AST · строки 174–228

```
176 Вызывает check(InNumFrames <= AudioRendering::kMicroSliceSize)
179 Вызывает OutBuffer.ZeroValidFrames()
181 Объявляет — int32 NumOutChannels = OutBuffer.GetNumValidChannels();
182 Объявляет — int32 NumInputChannels = SoundWaveData->GetNumChannels();
184 Объявляет — uint32 StartFrameIndex = LerpArray[0].PosA;
185 Объявляет — int32 NumSourceFramesNeeded = CalculateNumFramesNeeded(LerpArray, InNumFrames);
188 Объявляет — int32 NumSamplesNeeded = NumInputChannels * NumSourceFramesNeeded;
190 Если (NumSamplesNeeded == 0)
192   Завершает вызов без значения
195 Вызывает WorkBuffer.SetNum(NumSamplesNeeded)
196 Вызывает GenerateSourceAudio(StartFrameIndex, WorkBuffer)
198 Объявляет — int32 PosA;
199 Объявляет — int32 PosB;
200 Объявляет — float SampleA;
201 Объявляет — float SampleB;
203 Цикл — for (int32 ich = 0; ich < NumInputChannels; ++ich)
205   Цикл — for (uint32 FrameNum = 0; FrameNum < InNumFrames; ++FrameNum)
207     Объявляет — const FLerpData& Lerp = LerpArray[FrameNum];
209     Записывает в PosA значение Lerp.PosARelative * NumInputChannels + ich
210     Записывает в PosB значение Lerp.PosBRelative * NumInputChannels + ich
212     Записывает в SampleA значение PosA < WorkBuffer.Num() ? WorkBuffer[PosA] : 0.0f
213     Записывает в SampleB значение PosB < WorkBuffer.Num() ? WorkBuffer[PosB] : 0.0f
214     Объявляет — const float Sample = SampleA * Lerp.WeightA + SampleB * Lerp.WeightB;
216     Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
218       Если (FMath::Abs(InGain[ich].f[och]) < UE_KINDA_SMALL_NUMBER)
220         Переходит к следующей итерации — continue;
223       Объявляет — float* OutData = OutBuffer.GetValidChannelData(och);
224       Обновляет OutData[FrameNum] операцией += с Sample* InGain[ich].f[och]
```

<a id="sym-655296"></a>

## FStreamingAudioRendererV2::RenderMultiChannelUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 230 · function

```
void FStreamingAudioRendererV2::RenderMultiChannelUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

AST · строки 230–301

```
232 Вызывает check(InNumFrames <= AudioRendering::kMicroSliceSize)
235 Вызывает OutBuffer.ZeroValidFrames()
237 Объявляет — int32 NumOutChannels = OutBuffer.GetNumValidChannels();
238 Объявляет — int32 NumInputChannels = SoundWaveData->GetNumChannels();
241 Объявляет — Audio::FAlignedFloatBuffer ResampleBuffer;
242 Объявляет — constexpr int32 kNumResampleChannels = 2;
243 Вызывает ResampleBuffer.SetNum(kNumResampleChannels * InNumFrames)
245 Объявляет — uint32 StartFrameIndex = LerpArray[0].PosA;
246 Объявляет — int32 NumSourceFramesNeeded = CalculateNumFramesNeeded(LerpArray, InNumFrames);
249 Объявляет — int32 NumSamplesNeeded = NumInputChannels * NumSourceFramesNeeded;
251 Если (NumSamplesNeeded == 0)
253   Завершает вызов без значения
256 Вызывает WorkBuffer.SetNum(NumSamplesNeeded)
257 Вызывает GenerateSourceAudio(StartFrameIndex, WorkBuffer)
259 Объявляет — int32 PosA;
260 Объявляет — int32 PosB;
261 Объявляет — float SampleA;
262 Объявляет — float SampleB;
264 Цикл — for (int32 ich = 0; ich < NumInputChannels; ++ich)
266   Цикл — for (uint32 FrameNum = 0; FrameNum < InNumFrames; ++FrameNum)
268     Объявляет — const FLerpData& Lerp = LerpArray[FrameNum];
270     Записывает в PosA значение Lerp.PosARelative * NumInputChannels + ich
271     Записывает в PosB значение Lerp.PosBRelative * NumInputChannels + ich
273     Записывает в SampleA значение PosA < WorkBuffer.Num() ? WorkBuffer[PosA] : 0.0f
274     Записывает в SampleB значение PosB < WorkBuffer.Num() ? WorkBuffer[PosB] : 0.0f
275     Объявляет — const float Sample = SampleA * Lerp.WeightA + SampleB * Lerp.WeightB;
277     Объявляет — uint32 ipos = FrameNum * kNumResampleChannels + ich;
278     Обновляет ResampleBuffer[ipos] операцией += с Sample
283 Цикл — for (int32 ich = 0; ich < kNumResampleChannels; ++ich)
285   Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
287     Если (FMath::Abs(InGain[ich].f[och]) < UE_KINDA_SMALL_NUMBER)
289       Переходит к следующей итерации — continue;
292     Объявляет — float* OutChannelData = OutBuffer.GetValidChannelData(och);
294     Цикл — for (uint32 FrameIdx = 0; FrameIdx < InNumFrames; ++FrameIdx)
296       Объявляет — uint32 ipos = FrameIdx * kNumResampleChannels + ich;
297       Обновляет OutChannelData[FrameIdx] операцией += с ResampleBuffer[ipos] * InGain[ich].f[och]
```

<a id="sym-655297"></a>

## FStreamingAudioRendererV2::RenderMultiChannelRoutedUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 303 · function

```
void FStreamingAudioRendererV2::RenderMultiChannelRoutedUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

AST · строки 303–406

```
305 Вызывает check(InNumFrames <= AudioRendering::kMicroSliceSize)
308 Вызывает OutBuffer.ZeroValidFrames()
310 Объявляет — int32 NumOutChannels = OutBuffer.GetNumValidChannels();
311 Объявляет — int32 NumInputChannels = SoundWaveData->GetNumChannels();
314 Объявляет — Audio::FAlignedFloatBuffer ResampleBuffer;
315 Объявляет — constexpr int32 kNumResampleChannels = 2;
316 Вызывает ResampleBuffer.SetNum(kNumResampleChannels * InNumFrames)
318 Объявляет — uint32 StartFrameIndex = LerpArray[0].PosA;
319 Объявляет — int32 NumSourceFramesNeeded = CalculateNumFramesNeeded(LerpArray, InNumFrames);
322 Объявляет — int32 NumSamplesNeeded = NumInputChannels * NumSourceFramesNeeded;
324 Если (NumSamplesNeeded == 0)
326   Завершает вызов без значения
329 Вызывает WorkBuffer.SetNum(NumSamplesNeeded)
330 Вызывает GenerateSourceAudio(StartFrameIndex, WorkBuffer)
332 Объявляет — int32 PosA;
333 Объявляет — int32 PosB;
334 Объявляет — float SampleA;
335 Объявляет — float SampleB;
337 Цикл — for (int32 ich = 0; ich < NumInputChannels; ++ich)
340   Объявляет — float chGain = 1.0f;
341   Объявляет — float ssGain = 1.0f;
342   Объявляет — FGainMatrix chGainMatrix(kNumResampleChannels, OutBuffer.GetNumValidChannels(), OutBuffer.GetChannelLayout());
343   Объявляет — bool FoundTrack = false;
344   Цикл — for (uint32 Idx = 0; Idx < (uint32)TrackChannelInfo->Num(); Idx++)
346     Если ((*TrackChannelInfo)[Idx].GetStreamIndexesGain(ich, chGain))
348       Объявляет — FPannerDetails chPan;
349       Вызывает (*TrackChannelInfo)[Idx].GetStreamIndexesPan(ich, chPan)
350       Записывает в ssGain значение MySampler ? MySampler->GetSubstreamGain(Idx) : 1.0f
351       Вызывает chGainMatrix.Set(ssGain, chPan)
352       Записывает в FoundTrack значение true
353       Выходит из ближайшего цикла или switch — break;
357   Вызывает UE_LOGF(LogHarmonixStreamingAudioRendererV2, Warning, "TODO: Apply chGain and ssGain to gain matrix!")
359   Если (!FoundTrack)
361     Переходит к следующей итерации — continue;
364   Объявляет — float chPanMixLeft = 0.0f;
365   Объявляет — float chPanMixRight = 0.0f;
366   Вызывает UE_LOGF(LogHarmonixStreamingAudioRendererV2, Warning, "TODO: Don't use chPanMix... vars but use gain matrix!")
369   Цикл — for (uint32 FrameNum = 0; FrameNum < InNumFrames; ++FrameNum)
371     Объявляет — const FLerpData& Lerp = LerpArray[FrameNum];
373     Записывает в PosA значение Lerp.PosARelative * NumInputChannels + ich
374     Записывает в PosB значение Lerp.PosBRelative * NumInputChannels + ich
376     Записывает в SampleA значение PosA < WorkBuffer.Num() ? WorkBuffer[PosA] : 0.0f
377     Записывает в SampleB значение PosB < WorkBuffer.Num() ? WorkBuffer[PosB] : 0.0f
378     Объявляет — const float Sample = SampleA * Lerp.WeightA + SampleB * Lerp.WeightB;
380     Объявляет — uint32 ipos0 = FrameNum * kNumResampleChannels;
381     Объявляет — uint32 ipos1 = FrameNum * kNumResampleChannels + 1;
382     Обновляет ResampleBuffer[ipos0] операцией += с Sample * chGain * chPanMixLeft * ssGain
383     Обновляет ResampleBuffer[ipos1] операцией += с Sample * chGain * chPanMixRight * ssGain
388 Цикл — for (int32 ich = 0; ich < kNumResampleChannels; ++ich)
390   Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
392     Если (FMath::Abs(InGain[ich].f[och]) < UE_KINDA_SMALL_NUMBER)
394       Переходит к следующей итерации — continue;
397     Объявляет — float* OutChannelData = OutBuffer.GetValidChannelData(och);
399     Цикл — for (uint32 FrameIdx = 0; FrameIdx < InNumFrames; ++FrameIdx)
401       Объявляет — uint32 ipos = FrameIdx * kNumResampleChannels + ich;
402       Обновляет OutChannelData[FrameIdx] операцией += с ResampleBuffer[ipos] * InGain[ich].f[och]
```

<a id="sym-655298"></a>

## FStreamingAudioRendererV2::SeekSourceAudioToFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 408 · function

```
void FStreamingAudioRendererV2::SeekSourceAudioToFrame(uint32 FrameIdx)
```

AST · строки 408–454

```
410 Вызывает check(WavePlayer->IsPlayerValid())
413 Объявляет — uint32 SourceFrameIndex = GetSourceAudioFrameIndex();
415 Если (SourceFrameIndex == FrameIdx)
417   Завершает вызов без значения
419 Объявляет — uint32 FramesInWave = (uint32)WavePlayer->GetSourceNumFrames();
420 Если (FrameIdx >= FramesInWave)
423   Завершает вызов без значения
427 Если (FrameIdx > SourceFrameIndex)
429   Если (bLastLoopFrameCached && HasLoopSection() && FrameIdx == GetLoopEndFrame())
431     Завершает вызов без значения
434   Объявляет — int32 NumFramesAhead = FrameIdx - SourceFrameIndex;
435   Объявляет — int32 NumSourceFramesAvailable = InterleavedCircularBuffer.Num() / NumDeinterleaveChannels;
437   Если (NumFramesAhead <= NumSourceFramesAvailable)
439     Вызывает InterleavedCircularBuffer.Pop(NumFramesAhead * NumDeinterleaveChannels)
440     Вызывает check(GetSourceAudioFrameIndex() == FrameIdx)
441     Завершает вызов без значения
446 Если (WavePlayer->SeekToFrame(FrameIdx))
449   Вызывает ensure(WavePlayer->GetCurrentPlaybackFrame() == FrameIdx)
450   Вызывает InterleavedCircularBuffer.SetNum(0)
453 Вызывает checkf(GetSourceAudioFrameIndex() == FrameIdx, TEXT("Failed to seek. SourceFrameIdx = %d, ExpectedFrameIdx = %d"), GetSourceAudioFrameIndex(), FrameIdx)
```

<a id="sym-655299"></a>

## FStreamingAudioRendererV2::DecodeSourceAudio

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 456 · function

```
void FStreamingAudioRendererV2::DecodeSourceAudio(Audio::TCircularAudioBuffer<float> & OutBuffer)
```

AST · строки 456–475

```
458 Вызывает check(WavePlayer->IsPlayerValid())
460 Объявляет — const int32 NumSamplesToGenerate = DeinterleaveBlockSizeInFrames * NumDeinterleaveChannels;
461 Вызывает check(NumSamplesToGenerate == DecodeBuffer.Num())
463 Если (OutBuffer.Remainder() == 0)
465   Завершает вызов без значения
468 Объявляет — int32 NumSamplesToRead = FMath::Min(static_cast<int32>(OutBuffer.Remainder()), NumSamplesToGenerate);
469 Объявляет — int32 NumFramesRead = WavePlayer->GenerateSourceAudio(MakeArrayView(DecodeBuffer.GetData(), NumSamplesToRead));
470 Объявляет — int32 NumSamplesRead = NumFramesRead * NumDeinterleaveChannels;
471 Если (NumSamplesRead > 0)
473   Вызывает OutBuffer.Push(DecodeBuffer.GetData(), NumSamplesRead)
```

<a id="sym-655300"></a>

## FStreamingAudioRendererV2::GetSourceAudioFrameIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 477 · function

```
uint32 FStreamingAudioRendererV2::GetSourceAudioFrameIndex()
```

AST · строки 477–489

```
479 Вызывает check(WavePlayer->IsPlayerValid())
480 Объявляет — int32 PlaybackFrame = WavePlayer->GetCurrentPlaybackFrame();
481 Объявляет — int32 ReaderFramesInWave = WavePlayer->GetSourceNumFrames();
482 Если (ReaderFramesInWave < PlaybackFrame)
484   Записывает в PlaybackFrame значение ReaderFramesInWave
487 Объявляет — int32 NumBufferedFrames = InterleavedCircularBuffer.Num() / NumDeinterleaveChannels;
488 Возвращает PlaybackFrame - NumBufferedFrames
```

<a id="sym-655301"></a>

## FStreamingAudioRendererV2::CreateWavePlayer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 491 · function

```
TUniquePtr<FSoundWaveProxyPlayer> FStreamingAudioRendererV2::CreateWavePlayer(const TSharedRef<const FSoundWaveData> & WaveData)
```

AST · строки 491–501

```
493 Объявляет — float SampleRate = WaveData->GetSampleRate();
494 Объявляет — int32 NumChannels = WaveData->GetNumChannels();
495 Объявляет — FSoundWaveProxyPlayer::FSettings PlayerSettings(SampleRate, NumChannels);
496 Записывает в PlayerSettings.MaxDecodeSizeFrames значение MaxDecodeSizeInFrames
497 Записывает в PlayerSettings.bMaintainAudioSync значение true
498 Объявляет — TUniquePtr<FSoundWaveProxyPlayer> NewWavePlayer = FSoundWaveProxyPlayer::Create(PlayerSettings);
499 Вызывает NewWavePlayer->SetSoundWave(WaveData)
500 Возвращает MoveTemp(NewWavePlayer)
```

<a id="sym-655302"></a>

## FStreamingAudioRendererV2::HasLoopSection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 503 · function

```
bool FStreamingAudioRendererV2::HasLoopSection() const
```

AST · строки 503–507

```
505 Вызывает check(SoundWaveData)
506 Возвращает SoundWaveData->GetLoopRegions().Num() > 0
```

<a id="sym-655303"></a>

## FStreamingAudioRendererV2::GetLoopStartFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 509 · function

```
uint32 FStreamingAudioRendererV2::GetLoopStartFrame() const
```

AST · строки 509–513

```
511 Вызывает check(HasLoopSection())
512 Возвращает SoundWaveData->GetLoopRegions()[0].FramePosition
```

<a id="sym-655304"></a>

## FStreamingAudioRendererV2::GetLoopEndFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 515 · function

```
uint32 FStreamingAudioRendererV2::GetLoopEndFrame() const
```

AST · строки 515–520

```
517 Вызывает check(HasLoopSection())
518 Объявляет — const FSoundWaveCuePoint& LoopRegion = SoundWaveData->GetLoopRegions()[0];
519 Возвращает LoopRegion.FramePosition + LoopRegion.FrameLength
```

<a id="sym-655305"></a>

## FStreamingAudioRendererV2::GenerateSourceAudio

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 522 · function

```
void FStreamingAudioRendererV2::GenerateSourceAudio(uint32 StartFrameIndex,Audio::FAlignedFloatBuffer & OutAudio)
```

AST · строки 522–604

```
524 Вызывает check(OutAudio.Num() % NumDeinterleaveChannels == 0)
526 Если (HasLoopSection())
528   Объявляет — uint32 NumFramesRequested = OutAudio.Num() / NumDeinterleaveChannels;
529   Объявляет — uint32 FirstFrameInLoop = GetLoopStartFrame();
530   Объявляет — uint32 LastFrameInLoop = GetLoopEndFrame();
531   Объявляет — uint32 LoopLengthFrames = 1 + LastFrameInLoop - FirstFrameInLoop;
532   Объявляет — bool bLoopingThisChunk = (StartFrameIndex + NumFramesRequested) > (LastFrameInLoop + 1);
534   Если (!ensure(StartFrameIndex <= LastFrameInLoop))
536     Вызывает GenerateSourceAudioInternal(StartFrameIndex, OutAudio)
537     Завершает вызов без значения
540   Если (bLoopingThisChunk)
542     Вызывает check(NumFramesRequested < LoopLengthFrames)
544     Объявляет — int32 NumFrames = 1 + LastFrameInLoop - StartFrameIndex;
545     Объявляет — int32 NumSamples = NumFrames * NumDeinterleaveChannels;
547     Если (NumFrames == 1)
549       Если (bLastLoopFrameCached)
551         Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumDeinterleaveChannels; ++ChannelIndex)
553           Записывает в OutAudio[ChannelIndex] значение LastLoopFrameCache[ChannelIndex]
556       Иначе
562         Если (ensure(GetSourceAudioFrameIndex() == StartFrameIndex))
564           Вызывает GenerateSourceAudioInternal(StartFrameIndex, OutAudio)
566         Иначе
568           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumDeinterleaveChannels; ++ChannelIndex)
570             Записывает в OutAudio[ChannelIndex] значение 0.0f
575     Иначе
577       Вызывает GenerateSourceAudioInternal(StartFrameIndex, OutAudio)
581     Если (!bLastLoopFrameCached)
583       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumDeinterleaveChannels; ++ChannelIndex)
585         Записывает в LastLoopFrameCache[ChannelIndex] значение OutAudio[(NumFrames - 1) * NumDeinterleaveChannels + ChannelIndex]
587       Записывает в bLastLoopFrameCached значение true
590     Объявляет — int32 SampleOffset = NumSamples;
591     Записывает в NumFrames значение NumFramesRequested - NumFrames
592     Записывает в NumSamples значение NumFrames * NumDeinterleaveChannels
593     Вызывает GenerateSourceAudioInternal(FirstFrameInLoop, MakeArrayView(OutAudio.GetData() + SampleOffset, NumSamples))
595   Иначе
597     Вызывает GenerateSourceAudioInternal(StartFrameIndex, OutAudio)
600 Иначе
602   Вызывает GenerateSourceAudioInternal(StartFrameIndex, OutAudio)
```

<a id="sym-655306"></a>

## FStreamingAudioRendererV2::GenerateSourceAudioInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.cpp, строка 606 · function

```
void FStreamingAudioRendererV2::GenerateSourceAudioInternal(uint32 StartFrameIndex,TArrayView<float> OutAudio)
```

AST · строки 606–647

```
608 Объявляет — int32 NumSamplesRequested = OutAudio.Num();
609 Объявляет — int32 BufferIdx = 0;
611 Цикл с условием — while (NumSamplesRequested > 0 && WavePlayer->IsPlayerValid())
613   Если (GetSourceAudioFrameIndex() != StartFrameIndex)
615     Вызывает SeekSourceAudioToFrame(StartFrameIndex)
618   Вызывает check(InterleavedCircularBuffer.Num() % NumDeinterleaveChannels == 0)
620   Объявляет — int32 NumSamplesAvailable = InterleavedCircularBuffer.Num();
622   Если (NumSamplesRequested > NumSamplesAvailable)
624     Вызывает DecodeSourceAudio(InterleavedCircularBuffer)
627   Объявляет — int32 NumSamplesToRead = FMath::Min(static_cast<int32>(InterleavedCircularBuffer.Num()), NumSamplesRequested);
629   Если (NumSamplesToRead == 0)
631     Выходит из ближайшего цикла или switch — break;
634   Вызывает InterleavedCircularBuffer.Peek(OutAudio.GetData() + BufferIdx, NumSamplesToRead)
635   Обновляет NumSamplesRequested операцией -= с NumSamplesToRead
636   Обновляет BufferIdx операцией += с NumSamplesToRead
637   Обновляет StartFrameIndex операцией += с (uint32)(NumSamplesToRead / NumDeinterleaveChannels)
640 Если (NumSamplesRequested > 0)
642   Вызывает FMemory::Memzero(OutAudio.GetData() + BufferIdx, sizeof(float) * NumSamplesRequested)
644   Вызывает UE_LOGF(LogHarmonixStreamingAudioRendererV2, Verbose, "%ls: Failed to generated samples: StartFrameIndex: %d, NumSamplesRequested: %d", *SoundWaveData->GetFName().ToString(), StartFrameIndex, NumSamplesRequested)
```

<a id="sym-655307"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixStreamingAudioRendererV2,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-655308"></a>

## FStreamingAudioRendererV2::FStreamingAudioRendererV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 31 · prototype

```
UE_API FStreamingAudioRendererV2::FStreamingAudioRendererV2()
```

[Разбор связанной реализации](symbols-0656.md#sym-655284)

<a id="sym-655309"></a>

## FStreamingAudioRendererV2::~FStreamingAudioRendererV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 32 · prototype

```
UE_API FStreamingAudioRendererV2::~FStreamingAudioRendererV2()
```

[Разбор связанной реализации](symbols-0656.md#sym-655285)

<a id="sym-655310"></a>

## FStreamingAudioRendererV2::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 34 · prototype

```
UE_API void FStreamingAudioRendererV2::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655286)

<a id="sym-655311"></a>

## FStreamingAudioRendererV2::SetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 35 · prototype

```
UE_API void FStreamingAudioRendererV2::SetSoundWaveData(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655287)

<a id="sym-655312"></a>

## FStreamingAudioRendererV2::GetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 36 · prototype

```
UE_API TSharedPtr<const FSoundWaveData> FStreamingAudioRendererV2::GetSoundWaveData() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655288)

<a id="sym-655313"></a>

## FStreamingAudioRendererV2::MigrateToSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 38 · prototype

```
UE_API void FStreamingAudioRendererV2::MigrateToSampler(const FFusionSampler * InSampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655289)

<a id="sym-655314"></a>

## FStreamingAudioRendererV2::SetFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 40 · prototype

```
UE_API void FStreamingAudioRendererV2::SetFrame(uint32 InFrameNum)
```

[Разбор связанной реализации](symbols-0656.md#sym-655290)

<a id="sym-655315"></a>

## FStreamingAudioRendererV2::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 42 · prototype

```
UE_API double FStreamingAudioRendererV2::Render(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InResampleInc,double InPitchShift,double InSpeed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & InGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655291)

<a id="sym-655316"></a>

## FStreamingAudioRendererV2::RenderInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 45 · prototype

```
UE_API double FStreamingAudioRendererV2::RenderInternal(TAudioBuffer<float> & OutBuffer,double Pos,int32 MaxFrame,double Inc,const FGainMatrix & Gain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655292)

<a id="sym-655317"></a>

## FStreamingAudioRendererV2::RenderUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 47 · prototype

```
UE_API double FStreamingAudioRendererV2::RenderUnshifted(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InInc,const FGainMatrix & InGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655293)

<a id="sym-655318"></a>

## FStreamingAudioRendererV2::GenerateSourceAudio

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 50 · prototype

```
UE_API void FStreamingAudioRendererV2::GenerateSourceAudio(uint32 StartFrame,Audio::FAlignedFloatBuffer & OutAudio)
```

[Разбор связанной реализации](symbols-0656.md#sym-655305)

<a id="sym-655319"></a>

## FStreamingAudioRendererV2::RenderSimpleUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 54 · prototype

```
void FStreamingAudioRendererV2::RenderSimpleUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

[Разбор связанной реализации](symbols-0656.md#sym-655295)

<a id="sym-655320"></a>

## FStreamingAudioRendererV2::RenderMultiChannelUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 55 · prototype

```
void FStreamingAudioRendererV2::RenderMultiChannelUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

[Разбор связанной реализации](symbols-0656.md#sym-655296)

<a id="sym-655321"></a>

## FStreamingAudioRendererV2::RenderMultiChannelRoutedUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 56 · prototype

```
void FStreamingAudioRendererV2::RenderMultiChannelRoutedUnshifted(TAudioBuffer<float> & OutBuffer,const FLerpData * LerpArray,uint32 InNumFrames,const FGainMatrix & InGain,double InInc)
```

[Разбор связанной реализации](symbols-0656.md#sym-655297)

<a id="sym-655322"></a>

## FStreamingAudioRendererV2::SeekSourceAudioToFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 58 · prototype

```
void FStreamingAudioRendererV2::SeekSourceAudioToFrame(uint32 FrameIdx)
```

[Разбор связанной реализации](symbols-0656.md#sym-655298)

<a id="sym-655323"></a>

## FStreamingAudioRendererV2::DecodeSourceAudio

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 59 · prototype

```
void FStreamingAudioRendererV2::DecodeSourceAudio(Audio::TCircularAudioBuffer<float> & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655299)

<a id="sym-655324"></a>

## FStreamingAudioRendererV2::GenerateSourceAudioInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 60 · prototype

```
void FStreamingAudioRendererV2::GenerateSourceAudioInternal(uint32 StartFrameIndex,TArrayView<float> OutAudio)
```

[Разбор связанной реализации](symbols-0656.md#sym-655306)

<a id="sym-655325"></a>

## FStreamingAudioRendererV2::GetSourceAudioFrameIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 62 · prototype

```
uint32 FStreamingAudioRendererV2::GetSourceAudioFrameIndex()
```

[Разбор связанной реализации](symbols-0656.md#sym-655300)

<a id="sym-655326"></a>

## FStreamingAudioRendererV2::CreateWavePlayer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 64 · prototype

```
TUniquePtr<FSoundWaveProxyPlayer> FStreamingAudioRendererV2::CreateWavePlayer(const TSharedRef<const FSoundWaveData> & WaveData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655301)

<a id="sym-655327"></a>

## FStreamingAudioRendererV2::HasLoopSection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 66 · prototype

```
bool FStreamingAudioRendererV2::HasLoopSection() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655302)

<a id="sym-655328"></a>

## FStreamingAudioRendererV2::GetLoopStartFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 67 · prototype

```
uint32 FStreamingAudioRendererV2::GetLoopStartFrame() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655303)

<a id="sym-655329"></a>

## FStreamingAudioRendererV2::GetLoopEndFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 68 · prototype

```
uint32 FStreamingAudioRendererV2::GetLoopEndFrame() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655304)

<a id="sym-655330"></a>

## FStreamingAudioRendererV2::CalculateNumFramesNeeded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioData/StreamingAudioRendererV2.h, строка 95 · prototype

```
int32 FStreamingAudioRendererV2::CalculateNumFramesNeeded(const FLerpData * LerpData,int32 NumPoints)
```

[Разбор связанной реализации](symbols-0656.md#sym-655294)

<a id="sym-655331"></a>

## IAudioDataRenderer::SetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioDataRenderer.cpp, строка 6 · function

```
void IAudioDataRenderer::SetSoundWaveData(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FSettings & InSettings)
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-655332"></a>

## IAudioDataRenderer::GetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioDataRenderer.cpp, строка 10 · function

```
TSharedPtr<const FSoundWaveData> IAudioDataRenderer::GetSoundWaveData() const
```

AST · строки 10–13

```
12 Возвращает {}
```

<a id="sym-655333"></a>

## IAudioDataRenderer::CalculateLerpData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioDataRenderer.cpp, строка 15 · function

```
double IAudioDataRenderer::CalculateLerpData(FLerpData * LerpArray,int32 InNumPoints,uint32 InNumOutFrames,double InPos,int32 InMaxFrame,double InInc) const
```

AST · строки 15–99

```
17 Вызывает check(InNumPoints >= (int32)InNumOutFrames)
18 Вызывает FMemory::Memset(LerpArray, 0, sizeof(FLerpData) * InNumPoints)
20 Объявляет — const TSharedPtr<const FSoundWaveData> SoundWaveData = GetSoundWaveData();
21 Если (!SoundWaveData)
23   Возвращает 0.0
26 Если (InMaxFrame < 0 || InMaxFrame > (int32)SoundWaveData->GetNumFrames())
28   Записывает в InMaxFrame значение (int32)SoundWaveData->GetNumFrames()
31 Объявляет — double NumSourceFrames = (double)InMaxFrame;
33 Объявляет — uint32 LoopStartFrameIndex = 0;
34 Объявляет — uint32 LoopEndFrameIndex = 0;
35 Объявляет — bool IsLooping = false;
36 Если (SoundWaveData->GetLoopRegions().Num() > 0)
38   Записывает в IsLooping значение true
39   Объявляет — const FSoundWaveCuePoint& LoopRegion = SoundWaveData->GetLoopRegions()[0];
40   Записывает в LoopStartFrameIndex значение LoopRegion.FramePosition
41   Записывает в LoopEndFrameIndex значение LoopRegion.FramePosition + LoopRegion.FrameLength
45 Объявляет — double LoopEnd = (double)LoopEndFrameIndex + 1.0;
46 Объявляет — double LoopLength = LoopEnd - (double)LoopStartFrameIndex;
50 Объявляет — double PosRelative = InPos - FMath::Floor(InPos);
54 Цикл — for (uint32 FrameNum = 0; FrameNum < InNumOutFrames; ++FrameNum)
56   Объявляет — FLerpData& LerpData = LerpArray[FrameNum];
57   Если (InPos < NumSourceFrames)
60     Записывает в LerpData.PosA значение (uint32)FMath::Floor(InPos)
62     Если (IsLooping && (LerpData.PosA == LoopEndFrameIndex))
64       Записывает в LerpData.PosB значение LoopStartFrameIndex
66     Иначе
68       Записывает в LerpData.PosB значение LerpData.PosA + 1
72     Записывает в LerpData.WeightB значение (float)InPos - (float)LerpData.PosA
73     Вызывает checkSlow(0.0 <= LerpData.WeightB && LerpData.WeightB <= 1.0)
74     Записывает в LerpData.WeightA значение 1.0f - LerpData.WeightB
78     Если (LerpData.PosB >= NumSourceFrames)
80       Записывает в LerpData.PosB значение LerpData.PosA
81       Записывает в LerpData.WeightB значение 0.0f
85   Обновляет InPos операцией += с InInc
86   Если (IsLooping && (InPos >= LoopEnd))
88     Обновляет InPos операцией -= с LoopLength
92   Записывает в LerpData.PosARelative значение (uint32)FMath::Floor(PosRelative)
93   Записывает в LerpData.PosBRelative значение LerpData.PosARelative + 1
94   Обновляет PosRelative операцией += с InInc
98 Возвращает InPos
```

<a id="sym-655334"></a>

## HarmonixDsp::MapLinearToDecibelRange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/AudioUtility.cpp, строка 7 · function

```
float HarmonixDsp::MapLinearToDecibelRange(float ValueLinear,float MaxDecibels,float RangeDecibels)
```

AST · строки 7–31

```
9 Объявляет — float ValueDb = -1000.0f;
10 Если (ValueLinear > 1.0e-9f)
12   Записывает в ValueDb значение 10 * log10f(ValueLinear)
15 Объявляет — float Output;
17 Если (ValueDb >= MaxDecibels)
19   Записывает в Output значение 1
21 Иначе
21   Если (ValueDb <= MaxDecibels - RangeDecibels)
23     Записывает в Output значение 0
25   Иначе
27     Записывает в Output значение 1 - ((MaxDecibels - ValueDb) / RangeDecibels)
30 Возвращает Output
```

<a id="sym-655335"></a>

## FTypedParameter::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Containers/TypedParameter.cpp, строка 10 · function

```
bool FTypedParameter::Serialize(FArchive & Ar)
```

AST · строки 10–16

```
12 Объявляет — uint8 Version = kVersion;
13 Операция — Ar << Version
14 Операция — Ar << Value
15 Возвращает true
```

<a id="sym-655336"></a>

## FTypedParameter::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Containers/TypedParameter.cpp, строка 18 · function

```
EParameterType FTypedParameter::GetType() const
```

AST · строки 18–21

```
20 Возвращает FromVariantType(Value.GetType())
```

<a id="sym-655337"></a>

## FTypedParameter::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Containers/TypedParameter.cpp, строка 23 · function

```
void FTypedParameter::SetType(EParameterType InType)
```

AST · строки 23–74

```
25 Если (GetType() == InType)
26   Завершает вызов без значения
28 Выбор ветви — switch (InType)
30   Ветка EParameterType::Bool
31     Записывает в Value значение FVariant(false)
32     Завершает вызов без значения
33   Ветка EParameterType::Double
34     Записывает в Value значение FVariant(double(0))
35     Завершает вызов без значения
36   Ветка EParameterType::Float
37     Записывает в Value значение FVariant(float(0.0f))
38     Завершает вызов без значения
39   Ветка EParameterType::Int8
40     Записывает в Value значение FVariant(int8(0))
41     Завершает вызов без значения
42   Ветка EParameterType::Int16
43     Записывает в Value значение FVariant(int16(0))
44     Завершает вызов без значения
45   Ветка EParameterType::Int32
46     Записывает в Value значение FVariant(int32(0))
47     Завершает вызов без значения
48   Ветка EParameterType::Int64
49     Записывает в Value значение FVariant(int64(0))
50     Завершает вызов без значения
51   Ветка EParameterType::Name
52     Записывает в Value значение FVariant(FName())
53     Завершает вызов без значения
54   Ветка EParameterType::String
55     Записывает в Value значение FVariant(FString())
56     Завершает вызов без значения
57   Ветка EParameterType::UInt8
58     Записывает в Value значение FVariant(uint8(0))
59     Завершает вызов без значения
60   Ветка EParameterType::UInt16
61     Записывает в Value значение FVariant(uint16(0))
62     Завершает вызов без значения
63   Ветка EParameterType::UInt32
64     Записывает в Value значение FVariant(uint32(0))
65     Завершает вызов без значения
66   Ветка EParameterType::UInt64
67     Записывает в Value значение FVariant(uint64(0))
68     Завершает вызов без значения
69   Ветка default
70     Вызывает checkNoEntry()
71     Записывает в Value значение FVariant(int32(0))
72     Завершает вызов без значения
```

<a id="sym-655338"></a>

## HarmonixDsp::__anon0611f8ea0111::SampleRateConvert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Conversions.cpp, строка 16 · function

```
double HarmonixDsp::__anon0611f8ea0111::SampleRateConvert(const float * Input,uint32 InNumInputSamples,double InStartPos,double InIncrement,float * Output,uint32 InNumOutputSamples,float InGain)
```

AST · строки 16–96

```
20 Если (InNumInputSamples < 2)
23   Возвращает InStartPos
28 Объявляет — double EndPos = InStartPos + InIncrement * (InNumOutputSamples - 1);
33 Объявляет — static const uint32 numLeadSamples = 0;
34 Объявляет — static const uint32 numTrailSamples = 1;
36 Объявляет — double FirstInputSampleRequired = FMath::Floor(InStartPos);
37 Объявляет — double LastInputSampleRequired = FMath::Floor(EndPos) + 1.0;
38 Вызывает check(0 <= FirstInputSampleRequired)
41 Объявляет — uint32 NumSamplesToProduce = InNumOutputSamples;
42 Если (LastInputSampleRequired > InNumInputSamples)
44   Записывает в NumSamplesToProduce значение (uint32)((double)(InNumInputSamples - InStartPos) / InIncrement)
47 Объявляет — double Pos = InStartPos;
48 Объявляет — float Posf;
49 Объявляет — uint32 PosA;
50 Объявляет — uint32 PosB;
51 Объявляет — float WeightB;
55 Объявляет — uint32 FrameNum;
56 Цикл — for (FrameNum = 0; FrameNum < NumSamplesToProduce; ++FrameNum)
58   Объявляет — float Sample = 0.0f;
59   Записывает в Posf значение (float)Pos
62   Записывает в PosA значение (uint32)FMath::Floor(Posf)
64   Записывает в PosB значение PosA + 1
65   Записывает в WeightB значение Posf - (float)PosA
66   Вызывает check(0.0f <= WeightB && WeightB < 1.0f)
68   Объявляет — float SampleA = Input[PosA];
69   Объявляет — float SampleB = Input[PosB];
71   Записывает в Sample значение (1.0f - WeightB) * SampleA + (WeightB) * SampleB
73   Обновляет Pos операцией += с InIncrement
76   Если (bAccumulate)
78     Обновляет Output[FrameNum] операцией += с Sample * InGain
80   Иначе
82     Записывает в Output[FrameNum] значение Sample * InGain
86 Если (!bAccumulate)
88   Цикл — for (; FrameNum < InNumOutputSamples; ++FrameNum)
90     Записывает в Output[FrameNum] значение 0.0f
95 Возвращает Pos
```

<a id="sym-655339"></a>

## HarmonixDsp::SampleRateConvert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Conversions.cpp, строка 100 · function

```
double HarmonixDsp::SampleRateConvert(const float * Input,uint32 InNumInputSamples,double InStartPos,double InIncrement,float * Output,uint32 InNumOutputSamples,float InGain,bool Accumulate)
```

AST · строки 100–118

```
110 Если (Accumulate)
112   Возвращает SampleRateConvert<true>(Input, InNumInputSamples, InStartPos, InIncrement, Output, InNumOutputSamples, InGain)
114 Иначе
116   Возвращает SampleRateConvert<false>(Input, InNumInputSamples, InStartPos, InIncrement, Output, InNumOutputSamples, InGain)
```

<a id="sym-655340"></a>

## HarmonixDsp::GetNumInputSamplesRequiredForSRC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Conversions.cpp, строка 120 · function

```
uint32 HarmonixDsp::GetNumInputSamplesRequiredForSRC(uint32 InNumOutputSamplesRequired,double InStartPos,double InIncrement)
```

AST · строки 120–133

```
123 Вызывает check(InNumOutputSamplesRequired > 0)
126 Объявляет — double EndPos = InStartPos + InIncrement * (InNumOutputSamplesRequired - 1);
129 Объявляет — uint32 LastInputSampleRequired = (uint32)FMath::Floor(EndPos) + 1;
132 Возвращает LastInputSampleRequired + 1
```

<a id="sym-655341"></a>

## HarmonixDsp::GetNumInputSamplesRequiredForSRC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Conversions.h, строка 27 · prototype

```
uint32 HarmonixDsp::GetNumInputSamplesRequiredForSRC(uint32 NumOutputSamplesRequired,double StartPos,double Increment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655340)

<a id="sym-655342"></a>

## HarmonixDsp::SampleRateConvert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Conversions.h, строка 32 · prototype

```
double HarmonixDsp::SampleRateConvert(const float * Input,uint32 NumInputSamples,double StartPos,double Increment,float * Output,uint32 NumOutputSamples,float gain=1.0f,bool Accumulate=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655339)

<a id="sym-655343"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetMagnitudeResponse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 9 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetMagnitudeResponse(float const * InFrequencies,int32 InNumFreq,float * OutResponse)
```

AST · строки 9–42

```
14 Объявляет — double B0Temp = B0 * B0 + B1 * B1 + B2 * B2;
15 Объявляет — double B1Temp = (B0 * B1 + B1 * B2) * 2.0f;
16 Объявляет — double B2Temp = (B0 * B2) * 2.0f;
18 Объявляет — double A0Temp = 1.0f + A1 * A1 + A2 * A2;
19 Объявляет — double A1Temp = (1.0f * A1 + A1 * A2) * 2.0f;
20 Объявляет — double A2Temp = (1.0f * A2) * 2.0f;
22 Объявляет — double ToRadians = UE_TWO_PI / SR;
24 Объявляет — double Omega;
27 Объявляет — double Half_Z_Z;
29 Объявляет — double Half_Z2_Z2;
30 Объявляет — double B;
31 Объявляет — double A;
33 Цикл — for (int32 n = 0; n < InNumFreq; ++n)
35   Записывает в Omega значение InFrequencies[n] * ToRadians
36   Записывает в Half_Z_Z значение FMath::Cos(Omega)
37   Записывает в Half_Z2_Z2 значение FMath::Cos(2 * Omega)
38   Записывает в B значение B0Temp + B1Temp * Half_Z_Z + B2Temp * Half_Z2_Z2
39   Записывает в A значение A0Temp + A1Temp * Half_Z_Z + A2Temp * Half_Z2_Z2
40   Записывает в OutResponse[n] значение (float)FMath::Sqrt(B / A)
```

<a id="sym-655344"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 44 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings(const FBiquadFilterSettings & InSettings)
```

AST · строки 44–80

```
46 Записывает в B0 значение 1.0f
47 Записывает в B1 значение 0.0f
48 Записывает в B2 значение 0.0f
49 Записывает в A1 значение 0.0f
50 Записывает в A2 значение 0.0f
51 Если (InSettings.IsEnabled)
53   Выбор ветви — switch (InSettings.Type)
55     Ветка EBiquadFilterType::LowPass
56       Вызывает MakeLowPassCoefs(InSettings.Freq, InSettings.Q)
57       Выходит из ближайшего цикла или switch — break;
59     Ветка EBiquadFilterType::HighPass
60       Вызывает MakeHighPassCoefs(InSettings.Freq, InSettings.Q)
61       Выходит из ближайшего цикла или switch — break;
63     Ветка EBiquadFilterType::BandPass
64       Вызывает MakeBandPassCoefs(InSettings.Freq, InSettings.Q)
65       Выходит из ближайшего цикла или switch — break;
67     Ветка EBiquadFilterType::Peaking
68       Вызывает MakePeakingCoefs(InSettings.Freq, InSettings.DesignedDBGain, InSettings.Q)
69       Выходит из ближайшего цикла или switch — break;
71     Ветка EBiquadFilterType::LowShelf
72       Вызывает MakeLowShelfCoefs(InSettings.Freq, InSettings.DesignedDBGain, InSettings.Q)
73       Выходит из ближайшего цикла или switch — break;
75     Ветка EBiquadFilterType::HighShelf
76       Вызывает MakeHighShelfCoefs(InSettings.Freq, InSettings.DesignedDBGain, InSettings.Q)
77       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655345"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsStable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 82 · function

```
bool Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsStable() const
```

AST · строки 82–98

```
84 Объявляет — TComplex<double> Pole1;
85 Объявляет — TComplex<double> Pole2;
86 Вызывает GetPoles(Pole1, Pole2)
91 Если (Pole1.Magnitude() > 1.0)
92   Возвращает false
94 Если (Pole2.Magnitude() > 1.0)
95   Возвращает false
97 Возвращает true
```

<a id="sym-655346"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetPoles

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 101 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetPoles(TComplex<double> & OutP1,TComplex<double> & OutP2) const
```

AST · строки 101–108

```
103 Объявляет — double A0 = 1.0;
104 Объявляет — uint32 numRoots = FPolynomial::ComputeRootsOfQuadratic(A0, A1, A2, OutP1, OutP2);
107 Вызывает check(numRoots == 2)
```

<a id="sym-655347"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 110 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowPassCoefs(float InF0,float InQ)
```

AST · строки 110–131

```
112 Если (InF0 > ((float)SR / 2.0f))
114   Записывает в InF0 значение (float)SR / 2.0f
116 Объявляет — double W0 = UE_TWO_PI * InF0 / SR;
117 Объявляет — double CosW0 = FMath::Cos(W0);
118 Объявляет — double SinW0 = FMath::Sin(W0);
120 Объявляет — double alpha = SinW0 / (2 * InQ);
122 Объявляет — double OneMinusCosW0 = 1 - CosW0;
124 Объявляет — double OneOverA0 = 1.0f / (1.0f + alpha);
126 Записывает в B0 значение 0.5 * OneMinusCosW0 * OneOverA0
127 Записывает в B1 значение OneMinusCosW0 * OneOverA0
128 Записывает в B2 значение 0.5 * OneMinusCosW0 * OneOverA0
129 Записывает в A1 значение -2.0 * CosW0 * OneOverA0
130 Записывает в A2 значение (1.0 - alpha) * OneOverA0
```

<a id="sym-655348"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 133 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighPassCoefs(float InF0,float InQ)
```

AST · строки 133–154

```
135 Если (InF0 > ((float)SR / 2.0f))
137   Записывает в InF0 значение (float)SR / 2.0f
139 Объявляет — double W0 = UE_TWO_PI * InF0 / SR;
140 Объявляет — double CosW0 = FMath::Cos(W0);
141 Объявляет — double SinW0 = FMath::Sin(W0);
143 Объявляет — double alpha = SinW0 / (2 * InQ);
145 Объявляет — double OnePlusCosW0 = 1 + CosW0;
147 Объявляет — double OneOverA0 = 1.0f / (1.0f + alpha);
149 Записывает в B0 значение 0.5 * OnePlusCosW0 * OneOverA0
150 Записывает в B1 значение -1.0 * OnePlusCosW0 * OneOverA0
151 Записывает в B2 значение 0.5 * OnePlusCosW0 * OneOverA0
152 Записывает в A1 значение -2.0 * CosW0 * OneOverA0
153 Записывает в A2 значение (1.0 - alpha) * OneOverA0
```

<a id="sym-655349"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeBandPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 156 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeBandPassCoefs(float InF0,float InQ)
```

AST · строки 156–178

```
158 Если (InF0 > ((float)SR / 2.0f))
160   Записывает в InF0 значение (float)SR / 2.0f
163 Объявляет — double W0 = UE_TWO_PI * InF0 / SR;
164 Объявляет — double CosW0 = FMath::Cos(W0);
165 Объявляет — double SinW0 = FMath::Sin(W0);
167 Объявляет — double alpha = SinW0 / (2 * InQ);
169 Объявляет — double OnePlusCosW0 = 1 + CosW0;
171 Объявляет — double OneOverA0 = 1.0f / (1.0f + alpha);
173 Записывает в B0 значение alpha * OneOverA0
174 Записывает в B1 значение 0.0
175 Записывает в B2 значение -alpha * OneOverA0
176 Записывает в A1 значение -2.0 * CosW0 * OneOverA0
177 Записывает в A2 значение (1.0 - alpha) * OneOverA0
```

<a id="sym-655350"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakePeakingCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 180 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakePeakingCoefs(float InF0,float InGainDb,float InQ)
```

AST · строки 180–207

```
182 Если (InF0 > ((float)SR / 2.0f))
184   Записывает в InF0 значение (float)SR / 2.0f
187 Объявляет — double V = FMath::Pow(10, FMath::Abs(InGainDb) / 20.0f);
188 Объявляет — double K = FMath::Tan(UE_PI * InF0 / SR);
189 Если (InGainDb >= 0)
191   Объявляет — double norm = 1 / (1 + 1 / InQ * K + K * K);
192   Записывает в B0 значение (1 + V / InQ * K + K * K) * norm
193   Записывает в B1 значение 2 * (K * K - 1) * norm
194   Записывает в B2 значение (1 - V / InQ * K + K * K) * norm
195   Записывает в A1 значение B1
196   Записывает в A2 значение (1 - 1 / InQ * K + K * K) * norm
198 Иначе
200   Объявляет — double norm = 1 / (1 + V / InQ * K + K * K);
201   Записывает в B0 значение (1 + 1 / InQ * K + K * K) * norm
202   Записывает в B1 значение 2 * (K * K - 1) * norm
203   Записывает в B2 значение (1 - 1 / InQ * K + K * K) * norm
204   Записывает в A1 значение B1
205   Записывает в A2 значение (1 - V / InQ * K + K * K) * norm
```

<a id="sym-655351"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowShelfCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 209 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowShelfCoefs(float InF0,float InGainDb,float InQ)
```

AST · строки 209–236

```
211 Если (InF0 > ((float)SR / 2.0f))
213   Записывает в InF0 значение (float)SR / 2.0f
215 Объявляет — double W0 = UE_TWO_PI * InF0 / SR;
216 Объявляет — double CosW0 = FMath::Cos(W0);
217 Объявляет — double SinW0 = FMath::Sin(W0);
218 Объявляет — double A = FMath::Pow(10, InGainDb / 40.0f);
220 Объявляет — double z = (A + 1 / A) * (1 / InQ - 1) + 2;
221 Если (z < 0.001)
223   Записывает в z значение 0.001
226 Объявляет — double alpha = SinW0 / 2 * FMath::Sqrt(z);
228 Объявляет — double A0 = (A + 1) + ((A - 1) * CosW0) + (2 * FMath::Sqrt(A) * alpha);
229 Объявляет — double OneOverA0 = 1.0 / A0;
231 Записывает в B0 значение (A * ((A + 1) - ((A - 1) * CosW0) + (2 * FMath::Sqrt(A) * alpha))) * OneOverA0
232 Записывает в B1 значение (2 * A * ((A - 1) - ((A + 1) * CosW0))) * OneOverA0
233 Записывает в B2 значение (A * ((A + 1) - ((A - 1) * CosW0) - (2 * FMath::Sqrt(A) * alpha))) * OneOverA0
234 Записывает в A1 значение (-2 * ((A - 1) + ((A + 1) * CosW0))) * OneOverA0
235 Записывает в A2 значение ((A + 1) + ((A - 1) * CosW0) - (2 * FMath::Sqrt(A) * alpha)) * OneOverA0
```

<a id="sym-655352"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighShelfCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/BiquadFilter.cpp, строка 238 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighShelfCoefs(float InF0,float InGainDb,float InQ)
```

AST · строки 238–261

```
240 Если (InF0 > ((float)SR / 2.0f))
242   Записывает в InF0 значение (float)SR / 2.0f
244 Объявляет — double W0 = UE_TWO_PI * InF0 / SR;
245 Объявляет — double CosW0 = FMath::Cos(W0);
246 Объявляет — double SinW0 = FMath::Sin(W0);
247 Объявляет — double A = FMath::Pow(10, InGainDb / 40.0f);
249 Объявляет — double z = (A + 1 / A) * (1 / InQ - 1) + 2;
250 Если (z < 0.001)
250   Записывает в z значение 0.001
251 Объявляет — double alpha = SinW0 / 2 * FMath::Sqrt(z);
253 Объявляет — double A0 = (A + 1) - ((A - 1) * CosW0) + (2 * FMath::Sqrt(A) * alpha);
254 Объявляет — double OneOverA0 = 1.0 / A0;
256 Записывает в B0 значение (A * ((A + 1) + ((A - 1) * CosW0) + (2 * FMath::Sqrt(A) * alpha))) * OneOverA0
257 Записывает в B1 значение (-2 * A * ((A - 1) + ((A + 1) * CosW0))) * OneOverA0
258 Записывает в B2 значение (A * ((A + 1) + ((A - 1) * CosW0) - (2 * FMath::Sqrt(A) * alpha))) * OneOverA0
259 Записывает в A1 значение (2 * ((A - 1) - ((A + 1) * CosW0))) * OneOverA0
260 Записывает в A2 значение ((A + 1) - ((A - 1) * CosW0) - (2 * FMath::Sqrt(A) * alpha)) * OneOverA0
```

<a id="sym-655353"></a>

## Harmonix::Dsp::Effects::FDelay::FreeUpMemory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 10 · function

```
void Harmonix::Dsp::Effects::FDelay::FreeUpMemory()
```

Передаёт управление WetChannelInterleaved.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает WetChannelInterleaved.Reset()
```

<a id="sym-655354"></a>

## Harmonix::Dsp::Effects::FDelay::FDelay

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 15 · function

```
Harmonix::Dsp::Effects::FDelay::FDelay()
```

AST · строки 15–61

```
17 Вызывает SetWetGain(0.5f)
18 Вызывает SetDryGain(0.5f)
19 Вызывает SetFeedbackGain(0.0f)
21 Объявляет — float NumRampPerSecond = (float)SampleRate / (float)HopNum;
23 Вызывает SetDelaySeconds(DelayTimeSeconds)
25 Вызывает DelayRamper.SetRampTimeMs((float)SampleRate / 2.0f, 500.0f)
27 Вызывает WetRamper.SetTarget(WetGain)
28 Вызывает WetRamper.SetRampTimeMs(NumRampPerSecond, 20.0f)
30 Вызывает DryRamper.SetTarget(DryGain)
31 Вызывает DryRamper.SetRampTimeMs(NumRampPerSecond, 20.0f)
33 Вызывает FeedbackRamper.SetTarget(FeedbackGain)
34 Вызывает FeedbackRamper.SetRampTimeMs(NumRampPerSecond, 20.0f)
36 Вызывает DelaySpreadLeft.SetTarget(0.0f)
37 Вызывает DelaySpreadLeft.SetRampTimeMs(NumRampPerSecond, 20.0f)
39 Вызывает DelaySpreadRight.SetTarget(100.0f)
40 Вызывает DelaySpreadRight.SetRampTimeMs(NumRampPerSecond, 20.0f)
42 Записывает в LfoSettings.Shape значение EWaveShape::Sine
43 Записывает в LfoSettings.IsEnabled значение false
44 Записывает в LfoSettings.ShouldRetrigger значение true
45 Записывает в LfoSettings.BeatSync значение LfoSyncOption == ETimeSyncOption::TempoSync
46 Записывает в LfoSettings.Shape значение EWaveShape::Triangle
47 Записывает в LfoSettings.Freq значение 1.0f
48 Записывает в LfoSettings.InitialPhase значение 0.0f
49 Записывает в LfoSettings.TempoBPM значение 120.0f
50 Записывает в LfoSettings.Depth значение 1.0f
51 Вызывает SetLfoDepth(0)
52 Вызывает Lfo.UseSettings(&LfoSettings)
54 Вызывает WetFilters.Prepare(float(SampleRate))
55 Вызывает WetFilters.SetTargetGain(1.0f, true)
57 Вызывает FeedbackFilters.Prepare(SampleRate, -1, SampleRate)
58 Вызывает FeedbackFilters.SetTargetGain(1.0f, true)
60 Вызывает SetParamsToTargets()
```

<a id="sym-655355"></a>

## Harmonix::Dsp::Effects::FDelay::~FDelay

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 63 · function

```
Harmonix::Dsp::Effects::FDelay::~FDelay()
```

Передаёт управление FreeUpMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает FreeUpMemory()
```

<a id="sym-655356"></a>

## Harmonix::Dsp::Effects::FDelay::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 68 · function

```
void Harmonix::Dsp::Effects::FDelay::Prepare(float InSampleRate,uint32 InMaxChannels,float InMaxDelayTimeMs)
```

AST · строки 68–133

```
70 Вызывает FreeUpMemory()
72 Записывает в SampleRate значение (uint32)InSampleRate
73 Записывает в MaxChannels значение InMaxChannels
75 Записывает в MaxBlockSize значение 1
77 Объявляет — float numRampPerSecond = (float)SampleRate / (float)HopNum;
79 Вызывает SetDelaySeconds(DelayTimeSeconds)
80 Вызывает DelayRamper.SetRampTimeMs((float)SampleRate / 2.0f, 500.0f)
82 Вызывает WetRamper.SetTarget(WetGain)
83 Вызывает WetRamper.SetRampTimeMs(numRampPerSecond, 20.0f)
85 Вызывает DryRamper.SetTarget(DryGain)
86 Вызывает DryRamper.SetRampTimeMs(numRampPerSecond, 20.0f)
88 Вызывает FeedbackRamper.SetTarget(FeedbackGain)
89 Вызывает FeedbackRamper.SetRampTimeMs(numRampPerSecond, 20.0f)
91 Вызывает DelaySpreadLeft.SetTarget(0.0f)
92 Вызывает DelaySpreadLeft.SetRampTimeMs(numRampPerSecond, 20.0f)
94 Вызывает DelaySpreadRight.SetTarget(100.0f)
95 Вызывает DelaySpreadRight.SetRampTimeMs(numRampPerSecond, 20.0f)
97 Вызывает Lfo.Prepare(float(SampleRate))
99 Вызывает WetFilters.Prepare(float(SampleRate))
100 Вызывает WetFilters.SetTargetGain(1.0f, true)
102 Вызывает SetParamsToTargets()
104 Записывает в MaxDelayInSamples значение FMath::CeilToFloat(InSampleRate * InMaxDelayTimeMs / 1000.0f)
105 Записывает в MaxDelayInMs значение InMaxDelayTimeMs
112 Объявляет — uint32 minLength = (uint32)MaxDelayInSamples + MaxBlockSize;
117 Записывает в Length значение 1
118 Цикл с условием — while (Length < minLength)
120   Обновляет Length операцией *= с 2
123 Записывает в PosMask значение Length - 1
126 Вызывает DelayLineInterleaved.Reset()
127 Вызывает DelayLineInterleaved.SetNumZeroed(MaxChannels * Length)
129 Вызывает WetChannelInterleaved.Reset()
130 Вызывает WetChannelInterleaved.SetNumZeroed(MaxChannels * Length)
132 Записывает в Speed значение 1.0f
```

<a id="sym-655357"></a>

## Harmonix::Dsp::Effects::FDelay::Unprepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 135 · function

```
void Harmonix::Dsp::Effects::FDelay::Unprepare()
```

AST · строки 135–141

```
137 Вызывает DelayLineInterleaved.Reset()
138 Вызывает WetFilters.ResetState()
139 Вызывает FeedbackFilters.ResetState()
140 Вызывает FreeUpMemory()
```

<a id="sym-655358"></a>

## Harmonix::Dsp::Effects::FDelay::ApplyNewParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 143 · function

```
void Harmonix::Dsp::Effects::FDelay::ApplyNewParams()
```

AST · строки 143–171

```
145 Если (DelayRamper.GetTarget() != DelayInSamples && !LfoSettings.IsEnabled)
147   Вызывает DelayRamper.SetTarget(DelayInSamples)
150 Если (WetRamper.GetTarget() != WetGain)
152   Вызывает WetRamper.SetTarget(WetGain)
155 Если (DryRamper.GetTarget() != DryGain)
157   Вызывает DryRamper.SetTarget(DryGain)
160 Если (FeedbackRamper.GetTarget() != FeedbackGain)
162   Вызывает FeedbackRamper.SetTarget(FeedbackGain)
165 Если (CanSlamParams)
167   Вызывает SetParamsToTargets()
170 Вызывает Lfo.UseSettings(&LfoSettings)
```

<a id="sym-655359"></a>

## Harmonix::Dsp::Effects::FDelay::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 173 · function

```
void Harmonix::Dsp::Effects::FDelay::Process(Audio::FMultichannelBufferView & InOutBuffer)
```

AST · строки 173–288

```
175 Объявляет — const int32 NumFrames = Audio::GetMultichannelBufferNumFrames(InOutBuffer);
176 Записывает в ActiveChannels значение InOutBuffer.Num()
177 Вызывает check(MaxChannels >= ActiveChannels)
179 Вызывает ApplyNewParams()
181 Записывает в CanSlamParams значение false
183 Объявляет — float PanParams[2] = { 1.0f, 1.0f };
185 Вызывает check(ActiveChannels <= AbsoluteMaxChannels)
186 Объявляет — TDynamicStridePtr<float> InOutDataPointers[AbsoluteMaxChannels];
187 Объявляет — TDynamicStridePtr<float> DelayLinePointers[AbsoluteMaxChannels];
188 Объявляет — TDynamicStridePtr<float> WetChannelPointers[AbsoluteMaxChannels];
189 Цикл — for (int32 i = 0; i < ActiveChannels; ++i)
191   Записывает в InOutDataPointers[i] значение TDynamicStridePtr(&InOutBuffer[i][0], 1)
192   Записывает в DelayLinePointers[i] значение TDynamicStridePtr(&DelayLineInterleaved[i], ActiveChannels)
193   Записывает в WetChannelPointers[i] значение TDynamicStridePtr(&WetChannelInterleaved[i], ActiveChannels)
196 Цикл — for (int32 s = 0; s < NumFrames; ++s)
198   Если (DelayType == EDelayStereoType::CustomSpread)
200     Записывает в PanParams[1] значение (DelaySpreadLeft.GetCurrent() + DelaySpreadRight.GetCurrent()) / 200.0f
201     Записывает в PanParams[0] значение (200.0f - DelaySpreadLeft.GetCurrent() - DelaySpreadRight.GetCurrent()) / 200.0f
204   Объявляет — float ChSum = 0.0f;
205   Цикл — for (int32 c = 0; c < ActiveChannels; ++c)
207     Если (LfoSettings.IsEnabled)
209       Объявляет — const float DelayWithLfo = FMath::CeilToFloat(DelayInSamples + Lfo.GetValue());
210       Вызывает DelayRamper.SetTarget(FMath::Clamp(DelayWithLfo, 1, MaxDelayInSamples))
213     Объявляет — const float Input = InOutDataPointers[c][s];
214     Объявляет — float ProcessInput = Input;
215     Если (DelayType == EDelayStereoType::PingPongSum)
217       Обновляет ChSum операцией += с Input
218       Если (c == ActiveChannels - 1)
220         Записывает в ProcessInput значение ChSum / static_cast<float>(ActiveChannels)
222       Иначе
224         Записывает в ProcessInput значение 0.0f
227     Иначе
227       Если (DelayType == EDelayStereoType::PingPongForceLR)
229         Обновляет ChSum операцией += с Input
230         Если ((c & 1) == 1)
232           Записывает в ProcessInput значение ChSum / 2.0f
233           Записывает в ChSum значение 0.0f
235         Иначе
237           Записывает в ProcessInput значение 0.0f
241     Объявляет — FDelayOutput Output;
242     Вызывает ProcessInternal(ProcessInput, DelayLinePointers[c], Output)
245     Записывает в InOutDataPointers[c][s] значение DryRamper.GetCurrent() * Input
248     Записывает в WetChannelPointers[c][s] значение Output.Delay * WetRamper.GetCurrent() * PanParams[c % 2]
251     Объявляет — const int32 PongCh = GetPongCh(c, ActiveChannels);
252     Записывает в DelayLinePointers[PongCh][DelayPos] значение Output.Feedback
256   Если (FeedbackFilters.GetSettings().IsEnabled)
258     Объявляет — float* DelayLineFramePointer = DelayLineInterleaved.GetData() + DelayPos * MaxChannels;
259     Вызывает FeedbackFilters.ProcessInterleavedInPlace(DelayLineFramePointer, 1, MaxChannels, ActiveChannels)
262   Вызывает RampValues(s)
266 Если (WetFilters.GetSettings().IsEnabled)
268   Вызывает WetFilters.ProcessInterleavedInPlace(WetChannelInterleaved.GetData(), NumFrames, MaxChannels, ActiveChannels)
272 Цикл — for (int32 s = 0; s < NumFrames; ++s)
274   Цикл — for (int32 c = 0; c < ActiveChannels; ++c)
276     Обновляет InOutDataPointers[c][s] операцией += с WetChannelPointers[c][s]
281 Если (OutputGain != 1.0f)
283   Вызывает Algo::ForEach(InOutBuffer, [Gain = OutputGain](TArrayView<float>& Channel) { Audio::ArrayMultiplyByConstantInPlace(Channel, Gain); })
```

<a id="sym-655360"></a>

## Harmonix::Dsp::Effects::FDelay::Process::__anond7df886f0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 284 · function

```
Harmonix::Dsp::Effects::FDelay::Process::__anond7df886f0102(TArrayView<float>& Channel)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [Gain = OutputGain]
285 Вызывает Audio::ArrayMultiplyByConstantInPlace(Channel, Gain)
```

<a id="sym-655361"></a>

## Harmonix::Dsp::Effects::FDelay::GetPongCh

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 290 · function

```
int32 Harmonix::Dsp::Effects::FDelay::GetPongCh(int32 ChannelIndex,int32 NumChannels) const
```

AST · строки 290–330

```
292 Объявляет — int32 Rv = ChannelIndex;
293 Если ((DelayType == EDelayStereoType::PingPongSum) || (DelayType == EDelayStereoType::PingPongIndividual) || (DelayType == EDelayStereoType::PingPongForceLR && NumChannels == 2))
297   Если (NumChannels == 2)
299     Записывает в Rv значение (ChannelIndex + 1) % NumChannels
301   Иначе
301     Если (NumChannels == 6 && FiveOneSurroundRotation[ChannelIndex] >= 0)
303       Записывает в Rv значение FiveOneSurroundRotation[ChannelIndex]
305     Иначе
305       Если (NumChannels == 8 && SevenOneSurroundRotation[ChannelIndex] >= 0)
307         Записывает в Rv значение SevenOneSurroundRotation[ChannelIndex]
309       Иначе
309         Если (NumChannels == 12 && SevenOneFourSurroundRotation[ChannelIndex] >= 0)
311           Записывает в Rv значение SevenOneFourSurroundRotation[ChannelIndex]
314 Иначе
314   Если (DelayType == EDelayStereoType::PingPongForceLR)
316     Если (NumChannels == 6 && FiveOneSurroundLRForce[ChannelIndex] >= 0)
318       Записывает в Rv значение FiveOneSurroundLRForce[ChannelIndex]
320     Иначе
320       Если (NumChannels == 8 && SevenOneSurroundLRForce[ChannelIndex] >= 0)
322         Записывает в Rv значение SevenOneSurroundLRForce[ChannelIndex]
324       Иначе
324         Если (NumChannels == 12 && SevenOneFourSurroundLRForce[ChannelIndex] >= 0)
326           Записывает в Rv значение SevenOneFourSurroundLRForce[ChannelIndex]
329 Возвращает Rv
```

<a id="sym-655362"></a>

## Harmonix::Dsp::Effects::FDelay::ProcessInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 332 · function

```
void Harmonix::Dsp::Effects::FDelay::ProcessInternal(float const X,const TDynamicStridePtr<float> & DelayLinePtr,FDelayOutput & OutDelay) const
```

AST · строки 332–360

```
335 Вызывает check(DelayPos < Length)
336 Вызывает check(DelayLinePtr != nullptr)
342 Объявляет — const float CurrentDelay = FMath::Max(DelayRamper.GetCurrent(), 1);
345 Объявляет — const uint32 DelayA = FMath::CeilToInt(CurrentDelay);
348 Объявляет — const float WeightB = static_cast<float>(DelayA) - CurrentDelay;
349 Вызывает check(0.0f <= WeightB && WeightB < 1.0f)
351 Объявляет — const uint32 DelayPosA = (Length + DelayPos - DelayA) & PosMask;
352 Объявляет — const uint32 DelayPosB = (DelayPosA + 1) & PosMask;
354 Объявляет — const float XDelayA = DelayLinePtr[DelayPosA];
355 Объявляет — const float XDelayB = DelayLinePtr[DelayPosB];
357 Записывает в OutDelay.Delay значение XDelayA * (1.0f - WeightB) + XDelayB * (WeightB)
359 Записывает в OutDelay.Feedback значение X + FeedbackRamper.GetCurrent() * OutDelay.Delay
```

<a id="sym-655363"></a>

## Harmonix::Dsp::Effects::FDelay::RampValues

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 362 · function

```
void Harmonix::Dsp::Effects::FDelay::RampValues(int32 FrameNum)
```

AST · строки 362–380

```
364 Записывает в DelayPos значение (DelayPos + 1) & PosMask
366 Если ((FrameNum % HopNum) == 0)
368   Вызывает WetRamper.Ramp()
369   Вызывает DryRamper.Ramp()
370   Вызывает FeedbackRamper.Ramp()
371   Вызывает DelaySpreadLeft.Ramp()
372   Вызывает DelaySpreadRight.Ramp()
375 Если ((FrameNum % 2) == 0)
377   Вызывает DelayRamper.Ramp()
378   Вызывает Lfo.Advance(1)
```

<a id="sym-655364"></a>

## Harmonix::Dsp::Effects::FDelay::SetDelaySeconds

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 382 · function

```
void Harmonix::Dsp::Effects::FDelay::SetDelaySeconds(float InSeconds)
```

AST · строки 382–403

```
384 Записывает в InSeconds значение FMath::Max(InSeconds, UE_SMALL_NUMBER)
385 Записывает в DelayTimeSeconds значение InSeconds
387 Выбор ветви — switch (TimeSyncOption)
389   Ветка ETimeSyncOption::TempoSync
390     Обновляет InSeconds операцией *= с 60 / TempoBpm
391     Выходит из ближайшего цикла или switch — break;
392   Ветка ETimeSyncOption::SpeedScale
393     Обновляет InSeconds операцией /= с Speed
394     Выходит из ближайшего цикла или switch — break;
395   Ветка ETimeSyncOption::None
396     Выходит из ближайшего цикла или switch — break;
397   Ветка default
398     Выходит из ближайшего цикла или switch — break;
401 Объявляет — float numSamples = InSeconds * SampleRate;
402 Записывает в DelayInSamples значение FMath::Clamp(numSamples, 1, MaxDelayInSamples)
```

<a id="sym-655365"></a>

## Harmonix::Dsp::Effects::FDelay::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 405 · function

```
void Harmonix::Dsp::Effects::FDelay::SetTempo(float Bpm)
```

AST · строки 405–428

```
407 Записывает в Bpm значение FMath::Max(Bpm, 1.0f)
408 Если (TempoBpm != Bpm)
410   Записывает в TempoBpm значение Bpm
411   Если (TimeSyncOption != ETimeSyncOption::None)
413     Вызывает SetDelaySeconds(DelayTimeSeconds)
416   Записывает в LfoSettings.TempoBPM значение Bpm
417   Выбор ветви — switch (LfoSyncOption)
419     Ветка ETimeSyncOption::TempoSync
420       Вызывает Lfo.UseSettings(&LfoSettings)
421       Выходит из ближайшего цикла или switch — break;
422     Ветка ETimeSyncOption::SpeedScale
423     Ветка ETimeSyncOption::None
424     Ветка default
425       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655366"></a>

## Harmonix::Dsp::Effects::FDelay::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 430 · function

```
void Harmonix::Dsp::Effects::FDelay::SetSpeed(float InSpeed)
```

AST · строки 430–453

```
432 Записывает в InSpeed значение FMath::Max(InSpeed, UE_SMALL_NUMBER)
433 Если (Speed != InSpeed)
435   Записывает в Speed значение InSpeed
436   Если (TimeSyncOption != ETimeSyncOption::None)
438     Вызывает SetDelaySeconds(DelayTimeSeconds)
441   Выбор ветви — switch (LfoSyncOption)
443     Ветка ETimeSyncOption::SpeedScale
444       Записывает в LfoSettings.Freq значение LfoBaseFrequency / Speed
445       Вызывает Lfo.UseSettings(&LfoSettings)
446       Выходит из ближайшего цикла или switch — break;
447     Ветка ETimeSyncOption::TempoSync
448     Ветка ETimeSyncOption::None
449     Ветка default
450       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655367"></a>

## Harmonix::Dsp::Effects::FDelay::SetTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 455 · function

```
void Harmonix::Dsp::Effects::FDelay::SetTimeSyncOption(ETimeSyncOption InOption)
```

AST · строки 455–462

```
457 Если (TimeSyncOption != InOption)
459   Записывает в TimeSyncOption значение InOption
460   Вызывает SetDelaySeconds(DelayTimeSeconds)
```

<a id="sym-655368"></a>

## Harmonix::Dsp::Effects::FDelay::SetFeedbackGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 464 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFeedbackGain(float InFeedbackGain)
```

AST · строки 464–472

```
466 Записывает в InFeedbackGain значение FMath::Clamp(InFeedbackGain, 0.0f, 1.0f)
467 Если (HarmonixDsp::LinearToDB(InFeedbackGain) < -90.0f)
469   Записывает в InFeedbackGain значение 0.0f
471 Записывает в FeedbackGain значение InFeedbackGain
```

<a id="sym-655369"></a>

## Harmonix::Dsp::Effects::FDelay::GetFeedbackGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 474 · function

```
float Harmonix::Dsp::Effects::FDelay::GetFeedbackGain() const
```

AST · строки 474–477

```
476 Возвращает FeedbackGain
```

<a id="sym-655370"></a>

## Harmonix::Dsp::Effects::FDelay::SetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 479 · function

```
void Harmonix::Dsp::Effects::FDelay::SetWetGain(float InWetGain)
```

AST · строки 479–487

```
481 Записывает в InWetGain значение FMath::Clamp(InWetGain, 0.0f, 1.0f)
482 Если (HarmonixDsp::LinearToDB(InWetGain) < -90.0f)
484   Записывает в InWetGain значение 0.0f
486 Записывает в WetGain значение InWetGain
```

<a id="sym-655371"></a>

## Harmonix::Dsp::Effects::FDelay::GetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 489 · function

```
float Harmonix::Dsp::Effects::FDelay::GetWetGain() const
```

AST · строки 489–492

```
491 Возвращает WetGain
```

<a id="sym-655372"></a>

## Harmonix::Dsp::Effects::FDelay::SetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 494 · function

```
void Harmonix::Dsp::Effects::FDelay::SetDryGain(float InDryGain)
```

AST · строки 494–502

```
496 Записывает в InDryGain значение FMath::Clamp(InDryGain, 0.0f, 1.0f)
497 Если (HarmonixDsp::LinearToDB(InDryGain) < -90.0f)
499   Записывает в InDryGain значение 0.0f
501 Записывает в DryGain значение InDryGain
```

<a id="sym-655373"></a>

## Harmonix::Dsp::Effects::FDelay::GetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 504 · function

```
float Harmonix::Dsp::Effects::FDelay::GetDryGain() const
```

AST · строки 504–507

```
506 Возвращает DryGain
```

<a id="sym-655374"></a>

## Harmonix::Dsp::Effects::FDelay::SetWetFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 509 · function

```
void Harmonix::Dsp::Effects::FDelay::SetWetFilterEnabled(bool Enabled)
```

AST · строки 509–515

```
511 Если (Enabled != WetFilters.GetIsEnabled())
513   Вызывает WetFilters.SetEnabled(Enabled)
```

<a id="sym-655375"></a>

## Harmonix::Dsp::Effects::FDelay::SetFeedbackFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 517 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFeedbackFilterEnabled(bool Enabled)
```

AST · строки 517–523

```
519 Если (Enabled != FeedbackFilters.GetIsEnabled())
521   Вызывает FeedbackFilters.SetEnabled(Enabled)
```

<a id="sym-655376"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 525 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFilterFreq(float Freq)
```

AST · строки 525–533

```
527 Записывает в Freq значение FMath::Clamp(Freq, 20.0f, 20000.0f)
528 Если (Freq != WetFilters.GetFreqTarget())
530   Вызывает WetFilters.SetFreqTarget(Freq)
531   Вызывает FeedbackFilters.SetFreqTarget(Freq)
```

<a id="sym-655377"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterQ

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 535 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFilterQ(float InQ)
```

AST · строки 535–543

```
537 Записывает в InQ значение FMath::Clamp(InQ, 0.01f, 10.0f)
538 Если (InQ != WetFilters.GetQTarget())
540   Вызывает WetFilters.SetQTarget(InQ)
541   Вызывает FeedbackFilters.SetQTarget(InQ)
```

<a id="sym-655378"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 545 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFilterType(EDelayFilterType DelayFilter)
```

AST · строки 545–548

```
547 Вызывает SetFilterType((EBiquadFilterType)((uint8)(DelayFilter)))
```

<a id="sym-655379"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 550 · function

```
void Harmonix::Dsp::Effects::FDelay::SetFilterType(EBiquadFilterType Type)
```

AST · строки 550–557

```
552 Если (Type != WetFilters.GetType())
554   Вызывает WetFilters.SetType(Type)
555   Вызывает FeedbackFilters.SetType(Type)
```

<a id="sym-655380"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 559 · function

```
void Harmonix::Dsp::Effects::FDelay::SetLfoEnabled(bool Enabled)
```

Выполняет присваивание LfoSettings.IsEnabled из Enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–562

```
561 Записывает в LfoSettings.IsEnabled значение Enabled
```

<a id="sym-655381"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 564 · function

```
void Harmonix::Dsp::Effects::FDelay::SetLfoTimeSyncOption(ETimeSyncOption InOption)
```

AST · строки 564–587

```
566 Если (LfoSyncOption != InOption)
568   Записывает в LfoSyncOption значение InOption
569   Выбор ветви — switch (LfoSyncOption)
571     Ветка ETimeSyncOption::TempoSync
572       Записывает в LfoSettings.BeatSync значение true
573       Записывает в LfoSettings.Freq значение LfoBaseFrequency
574       Выходит из ближайшего цикла или switch — break;
575     Ветка ETimeSyncOption::SpeedScale
576       Записывает в LfoSettings.BeatSync значение false
577       Записывает в LfoSettings.Freq значение LfoBaseFrequency / Speed
578       Выходит из ближайшего цикла или switch — break;
579     Ветка ETimeSyncOption::None
580     Ветка default
581       Записывает в LfoSettings.BeatSync значение false
582       Записывает в LfoSettings.Freq значение LfoBaseFrequency
583       Выходит из ближайшего цикла или switch — break;
585   Вызывает Lfo.UseSettings(&LfoSettings)
```

<a id="sym-655382"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 589 · function

```
void Harmonix::Dsp::Effects::FDelay::SetLfoFreq(float InFreq)
```

AST · строки 589–602

```
591 Записывает в InFreq значение FMath::Clamp(InFreq, UE_SMALL_NUMBER, 40.0f)
592 Если (InFreq != LfoBaseFrequency)
594   Записывает в LfoBaseFrequency значение InFreq
595   Записывает в LfoSettings.Freq значение LfoBaseFrequency
596   Если (LfoSyncOption == ETimeSyncOption::SpeedScale)
598     Обновляет LfoSettings.Freq операцией /= с Speed
600   Вызывает Lfo.UseSettings(&LfoSettings)
```

<a id="sym-655383"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 604 · function

```
void Harmonix::Dsp::Effects::FDelay::SetLfoDepth(float InDepth)
```

AST · строки 604–621

```
608 Объявляет — float DepthSeconds = InDepth;
610 Выбор ветви — switch (TimeSyncOption)
612   Ветка ETimeSyncOption::TempoSync
613     Записывает в DepthSeconds значение InDepth * 60 / TempoBpm
614     Выходит из ближайшего цикла или switch — break;
615   Ветка default
616     Выходит из ближайшего цикла или switch — break;
619 Объявляет — const float DepthSamples = FMath::Clamp(SampleRate * DepthSeconds, 0.0f, MaxDelayInSamples);
620 Вызывает Lfo.SetRangeAndMode(TInterval<float>(0, DepthSamples), Modulators::ELfoMode::MinUp)
```

<a id="sym-655384"></a>

## Harmonix::Dsp::Effects::FDelay::GetLfoDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 623 · function

```
float Harmonix::Dsp::Effects::FDelay::GetLfoDepth() const
```

AST · строки 623–626

```
625 Возвращает Lfo.GetRange().Size()
```

<a id="sym-655385"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoSpreadLeft

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 628 · function

```
void Harmonix::Dsp::Effects::FDelay::SetStereoSpreadLeft(float InSpread)
```

AST · строки 628–631

```
630 Вызывает DelaySpreadLeft.SetTarget(FMath::Clamp(InSpread, 0.0f, 100.0f))
```

<a id="sym-655386"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoSpreadRight

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 633 · function

```
void Harmonix::Dsp::Effects::FDelay::SetStereoSpreadRight(float InSpread)
```

AST · строки 633–636

```
635 Вызывает DelaySpreadRight.SetTarget(FMath::Clamp(InSpread, 0.0f, 100.0f))
```

<a id="sym-655387"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 639 · function

```
void Harmonix::Dsp::Effects::FDelay::SetStereoType(EDelayStereoType InType)
```

AST · строки 639–642

```
641 Записывает в DelayType значение EDelayStereoType(InType)
```

<a id="sym-655388"></a>

## Harmonix::Dsp::Effects::FDelay::CalculateSecsToIdle

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Delay.cpp, строка 644 · function

```
float Harmonix::Dsp::Effects::FDelay::CalculateSecsToIdle()
```

AST · строки 644–660

```
646 Объявляет — float AbsGain = FMath::Abs(FeedbackGain);
648 Если (AbsGain > 0.99999f)
651   Возвращает 2592000.0f
654 Если (AbsGain < 0.0001f)
656   Записывает в AbsGain значение 0.0001f
659 Возвращает DelayTimeSeconds * (LOG10OFONEBIT / HarmonixDsp::Log10(AbsGain))
```

<a id="sym-655389"></a>

## Harmonix::Dsp::Effects::FDistortionV2::FDistortionV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 38 · function

```
Harmonix::Dsp::Effects::FDistortionV2::FDistortionV2(uint32 InSampleRate,uint32 InMaxRenderBufferSize)
```

AST · строки 38–43

```
39 Инициализирует — : Type(EDistortionTypeV2::Clean) , DoOversampling(false)
42 Вызывает Setup(InSampleRate, InMaxRenderBufferSize)
```

<a id="sym-655390"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Setup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 45 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::Setup(uint32 InSampleRate,uint32 InMaxRenderBufferSize)
```

AST · строки 45–79

```
47 Записывает в SampleRate значение InSampleRate
48 Объявляет — float NumRampPerSecond = SampleRate / (float)kRampHops;
50 Цикл — for (int32 i = 0; i < FDistortionSettingsV2::kNumFilters; i++)
52   Вызывает FilterCoefs[i].SetRampTimeMs(NumRampPerSecond, 20.0f)
53   Вызывает FilterCoefs[i].SnapTo(FBiquadFilterCoefs())
54   Записывает в FilterPreClip[i] значение false
55   Вызывает FilterGain[i].SetRampTimeMs(NumRampPerSecond, 20.0f)
56   Вызывает FilterGain->SnapTo(1.0f)
59 Цикл — for (int32 i = 0; i < kMaxChannels; ++i)
61   Вызывает OversampleFilterUp[i].Init(kOversamplingFilterTaps, kNumFilterTaps, false)
62   Вызывает OversampleFilterDown[i].Init(kOversamplingFilterTaps, kNumFilterTaps, false)
65 Вызывает InputGain.SetRampTimeMs(NumRampPerSecond, 20.0f)
66 Вызывает InputGain.SnapTo(1.0f)
67 Вызывает OutputGain.SetRampTimeMs(NumRampPerSecond, 20.0f)
68 Вызывает OutputGain.SnapTo(1.0f)
69 Вызывает DCAdjust.SetRampTimeMs(NumRampPerSecond, 20.0f)
70 Вызывает DCAdjust.SnapTo(0.0f)
71 Вызывает DryGain.SetRampTimeMs(NumRampPerSecond, 20.0f)
72 Вызывает DryGain.SnapTo(0.0f)
73 Вызывает WetGain.SetRampTimeMs(NumRampPerSecond, 20.0f)
74 Вызывает WetGain.SnapTo(1.0f)
77 Объявляет — int32 NumFrames = InMaxRenderBufferSize * 4;
78 Вызывает UpsampleBuffer.SetNumUninitialized(NumFrames)
```

<a id="sym-655391"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetInputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 81 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetInputGainDb(float InGainDb,bool Snap)
```

AST · строки 81–84

```
83 Вызывает SetInputGain(HarmonixDsp::DBToLinear(InGainDb), Snap)
```

<a id="sym-655392"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetInputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 86 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetInputGainDb() const
```

Возвращает результат HarmonixDsp::LinearToDB с аргументами InputGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает HarmonixDsp::LinearToDB(InputGain)
```

<a id="sym-655393"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetInputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 91 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetInputGain(float InGain,bool Snap)
```

AST · строки 91–106

```
93 Записывает в InGain значение FMath::Clamp(InGain, 0.0f, 11.0f)
94 Если (InGain == InputGain.GetTarget())
96   Завершает вызов без значения
99 Объявляет — FScopeLock Lock(&SettingsLock);
101 Записывает в InputGain значение InGain
102 Если (Snap)
104   Вызывает InputGain.SnapToTarget()
```

<a id="sym-655394"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOutputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 108 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetOutputGainDb(float InGainDb,bool Snap)
```

AST · строки 108–111

```
110 Вызывает SetOutputGain(HarmonixDsp::DBToLinear(InGainDb), Snap)
```

<a id="sym-655395"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetOutputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 113 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetOutputGainDb() const
```

Возвращает результат HarmonixDsp::LinearToDB с аргументами OutputGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает HarmonixDsp::LinearToDB(OutputGain)
```

<a id="sym-655396"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOutputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 118 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetOutputGain(float InGain,bool Snap)
```

AST · строки 118–130

```
120 Записывает в InGain значение FMath::Clamp(InGain, 0.0f, 11.0f)
121 Если (InGain == OutputGain.GetTarget())
122   Завершает вызов без значения
124 Объявляет — FScopeLock Lock(&SettingsLock);
125 Записывает в OutputGain значение InGain
126 Если (Snap)
128   Вызывает OutputGain.SnapToTarget()
```

<a id="sym-655397"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDryGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 132 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetDryGainDb(float InGainDb,bool InSnap)
```

AST · строки 132–135

```
134 Вызывает SetDryGain(HarmonixDsp::DBToLinear(InGainDb), InSnap)
```

<a id="sym-655398"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetDryGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 137 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetDryGainDb() const
```

Возвращает результат HarmonixDsp::LinearToDB с аргументами DryGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает HarmonixDsp::LinearToDB(DryGain)
```

<a id="sym-655399"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 142 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetDryGain(float InGain,bool Snap)
```

AST · строки 142–157

```
144 Записывает в InGain значение FMath::Clamp(InGain, 0.0f, 1.0f)
145 Если (InGain == DryGain.GetTarget())
147   Завершает вызов без значения
150 Объявляет — FScopeLock Lock(&SettingsLock);
152 Записывает в DryGain значение InGain
153 Если (Snap)
155   Вызывает DryGain.SnapToTarget()
```

<a id="sym-655400"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetWetGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 159 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetWetGainDb(float InGainDb,bool InSnap)
```

AST · строки 159–163

```
161 Вызывает SetWetGain(HarmonixDsp::DBToLinear(InGainDb), InSnap)
```

<a id="sym-655401"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetWetGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 165 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetWetGainDb() const
```

Возвращает результат HarmonixDsp::LinearToDB с аргументами WetGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает HarmonixDsp::LinearToDB(WetGain)
```

<a id="sym-655402"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 170 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetWetGain(float InGain,bool Snap)
```

AST · строки 170–186

```
172 Записывает в InGain значение FMath::Clamp(InGain, 0.0f, 1.0f)
173 Если (InGain == WetGain.GetTarget())
175   Завершает вызов без значения
179 Объявляет — FScopeLock Lock(&SettingsLock);
181 Записывает в WetGain значение InGain
182 Если (Snap)
184   Вызывает WetGain.SnapToTarget()
```

<a id="sym-655403"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetMix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 188 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetMix(float Mix,bool InSnap)
```

AST · строки 188–211

```
190 Объявляет — float NewDry;
191 Объявляет — float NewWet;
192 Вызывает HarmonixDsp::PanToGainsConstantPower(Mix * 2.f - 1.f, NewDry, NewWet)
193 Записывает в NewDry значение FMath::Clamp(NewDry, 0.0f, 1.0f)
194 Записывает в NewWet значение FMath::Clamp(NewWet, 0.0f, 1.0f)
196 Объявляет — FScopeLock Lock(&SettingsLock);
198 Если (NewDry == DryGain.GetTarget() && NewWet == WetGain.GetTarget())
200   Завершает вызов без значения
203 Записывает в DryGain значение NewDry
204 Записывает в WetGain значение NewWet
206 Если (InSnap)
208   Вызывает DryGain.SnapToTarget()
209   Вызывает WetGain.SnapToTarget()
```

<a id="sym-655404"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDCOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 213 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetDCOffset(float Offset,bool InSnap)
```

AST · строки 213–229

```
215 Записывает в Offset значение FMath::Clamp(Offset, -1.0f, 1.0f)
216 Если (Offset == DCAdjust.GetTarget())
218   Завершает вызов без значения
221 Объявляет — FScopeLock Lock(&SettingsLock);
223 Записывает в DCAdjust значение Offset
225 Если (InSnap)
227   Вызывает DCAdjust.SnapToTarget()
```

<a id="sym-655405"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 231 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetType(EDistortionTypeV2 InType)
```

AST · строки 231–242

```
233 Если (Type == InType)
235   Завершает вызов без значения
238 Объявляет — FScopeLock Lock(&SettingsLock);
240 Вызывает check((uint8)Type >= 0 && (uint8)Type <= (uint8)EDistortionTypeV2::Num)
241 Записывает в Type значение InType
```

<a id="sym-655406"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 244 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetType(uint8 InType)
```

AST · строки 244–247

```
246 Вызывает SetType((EDistortionTypeV2)InType)
```

<a id="sym-655407"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetupFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 249 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetupFilter(int32 Index,const FDistortionFilterSettings & InSettings)
```

AST · строки 249–289

```
251 Вызывает check(Index < FDistortionSettingsV2::kNumFilters)
252 Если (FilterSettings[Index] == InSettings.Filter && FilterPreClip[Index] == InSettings.FilterPreClip && FilterPasses[Index] == InSettings.NumPasses)
256   Завершает вызов без значения
259 Объявляет — FScopeLock Lock(&SettingsLock);
261 Если (InSettings.Filter.IsEnabled)
263   Выбор ветви — switch (InSettings.Filter.Type)
265     Ветка EBiquadFilterType::Peaking
266     Ветка EBiquadFilterType::LowShelf
267     Ветка EBiquadFilterType::HighShelf
269       Записывает в FilterGain[Index] значение 1.0f
270       Выходит из ближайшего цикла или switch — break;
272     Ветка default
274       Записывает в FilterGain[Index] значение HarmonixDsp::DBToLinear(InSettings.Filter.DesignedDBGain)
275       Выходит из ближайшего цикла или switch — break;
279   Вызывает FilterCoefs[Index].SetTarget(FBiquadFilterCoefs(InSettings.Filter, (float)SampleRate))
280   Записывает в FilterPreClip[Index] значение InSettings.FilterPreClip
282 Иначе
284   Записывает в FilterGain[Index] значение 1.0f
287 Записывает в FilterSettings[Index] значение InSettings.Filter
288 Записывает в FilterPasses[Index] значение InSettings.NumPasses
```

<a id="sym-655408"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOversample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 291 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetOversample(bool InDoOversample,int32 InRenderBufferSizeFrames)
```

AST · строки 291–311

```
293 Если (InDoOversample == DoOversampling)
295   Завершает вызов без значения
298 Объявляет — FScopeLock Lock(&SettingsLock);
299 Если (InDoOversample && !DoOversampling)
301   Цикл — for (int32 i = 0; i < kMaxChannels; ++i)
303     Вызывает OversampleFilterUp[i].Reset()
304     Вызывает OversampleFilterDown[i].Reset()
308   Вызывает UpsampleBuffer.SetNumUninitialized(InRenderBufferSizeFrames * 4)
310 Записывает в DoOversampling значение InDoOversample
```

<a id="sym-655409"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 313 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::SetSampleRate(uint32 InSampleRate)
```

AST · строки 313–326

```
315 Если (InSampleRate == SampleRate)
317   Завершает вызов без значения
320 Объявляет — FScopeLock Lock(&SettingsLock);
321 Записывает в SampleRate значение InSampleRate
322 Цикл — for (int32 i = 0; i < FDistortionSettingsV2::kNumFilters; ++i)
324   Вызывает FilterCoefs[i].SetTarget(FBiquadFilterCoefs(FilterSettings[i], (float)SampleRate))
```

<a id="sym-655410"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Setup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 328 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::Setup(const FDistortionSettingsV2 & InSettings,uint32 InSampleRate,uint32 InRenderBufferSizeFrames,bool InSnap)
```

AST · строки 328–341

```
330 Вызывает SetInputGainDb(InSettings.InputGainDb, InSnap)
331 Вызывает SetOutputGainDb(InSettings.OutputGainDb, InSnap)
332 Вызывает SetDryGain(InSettings.DryGain, InSnap)
333 Вызывает SetWetGain(InSettings.WetGain, InSnap)
334 Вызывает SetDCOffset(InSettings.DCAdjust, InSnap)
335 Вызывает SetType(InSettings.Type)
336 Вызывает SetupFilter(0, InSettings.Filters[0])
337 Вызывает SetupFilter(1, InSettings.Filters[1])
338 Вызывает SetupFilter(2, InSettings.Filters[2])
339 Вызывает SetOversample(InSettings.Oversample, InRenderBufferSizeFrames)
340 Вызывает SetSampleRate(InSampleRate)
```

<a id="sym-655411"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 343 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::Reset()
```

AST · строки 343–358

```
345 Объявляет — FScopeLock Lock(&SettingsLock);
346 Цикл — for (int32 j = 0; j < FDistortionSettingsV2::kNumFilters; ++j)
348   Цикл — for (int32 i = 0; i < kMaxChannels; ++i)
350     Вызывает Filter[j][i].ResetState()
353 Цикл — for (int32 i = 0; i < kMaxChannels; ++i)
355   Вызывает OversampleFilterUp[i].Reset()
356   Вызывает OversampleFilterDown[i].Reset()
```

<a id="sym-655412"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DistortionV2.cpp, строка 360 · function

```
void Harmonix::Dsp::Effects::FDistortionV2::Process(const TArray<TArrayView<const float>> & InBuffer,const TArray<TArrayView<float>> & OutBuffer)
```

AST · строки 360–640

```
362 Объявляет — FScopeLock Lock(&SettingsLock);
363 Объявляет — TLinearRamper<float> InputGainTemp = InputGain;
364 Объявляет — TLinearRamper<float> OutputGainTemp = OutputGain;
365 Объявляет — TLinearRamper<float> DCAdjustTemp = DCAdjust;
366 Объявляет — TLinearRamper<float> DryGainTemp = DryGain;
367 Объявляет — TLinearRamper<float> WetGainTemp = WetGain;
368 Объявляет — TLinearRamper<FBiquadFilterCoefs> FilterCoefsTemp[FDistortionSettingsV2::kNumFilters];
369 Объявляет — TLinearRamper<float> FilterGainTemp[FDistortionSettingsV2::kNumFilters];
371 Объявляет — const int32 NumChannels = InBuffer.Num();
372 Вызывает check(NumChannels > 0)
373 Вызывает check(OutBuffer.Num() == NumChannels)
375 Объявляет — const int32 NumFrames = InBuffer[0].Num();
376 Вызывает check(OutBuffer[0].Num() == NumFrames)
378 Цикл — for (int32 ch = 0; ch < NumChannels; ++ch)
381   Объявляет — bool DidFilter = false;
382   Цикл — for (int32 i = 0; i < FDistortionSettingsV2::kNumFilters; ++i)
384     Записывает в FilterCoefsTemp[i] значение FilterCoefs[i]
385     Записывает в FilterGainTemp[i] значение FilterGain[i]
386     Если (FilterSettings[i].IsEnabled && FilterPreClip[i])
388       Объявляет — const float* InPtr = InBuffer[ch].GetData();
389       Объявляет — float* OutPtr = OutBuffer[ch].GetData();
391       Цикл — for (int32 f = 0; f < NumFrames; f += kRampHops)
393         Вызывает FilterCoefsTemp[i].Ramp()
394         Вызывает FilterGainTemp[i].Ramp()
395         Вызывает Filter[i][ch].Process(InPtr, OutPtr, kRampHops, FilterCoefsTemp[i], (double)FilterGainTemp[i], FilterPasses[i])
396         Обновляет InPtr операцией += с kRampHops
397         Обновляет OutPtr операцией += с kRampHops
399       Записывает в DidFilter значение true
403   Объявляет — const float* ProcInPtr = (DidFilter) ? OutBuffer[ch].GetData() : InBuffer[ch].GetData();
404   Объявляет — float* ProcOutPtr = OutBuffer[ch].GetData();
405   Объявляет — int32 ProcFrames = NumFrames;
408   Если (DoOversampling)
411     Вызывает check(NumFrames * 4 <= UpsampleBuffer.Num())
412     Объявляет — float* FilterOut = UpsampleBuffer.GetData();
414     Цикл — for (int32 i = 0; i < NumFrames; ++i)
416       Вызывает OversampleFilterUp[ch].Upsample4x(ProcInPtr[i] * 4.0f, FilterOut)
417       Обновляет FilterOut операцией += с 4
420     Записывает в ProcInPtr значение UpsampleBuffer.GetData()
421     Записывает в ProcOutPtr значение UpsampleBuffer.GetData()
422     Записывает в ProcFrames значение NumFrames * 4
425   Записывает в InputGainTemp значение InputGain
426   Записывает в OutputGainTemp значение OutputGain
427   Записывает в DCAdjustTemp значение DCAdjust
428   Записывает в DryGainTemp значение DryGain
429   Записывает в WetGainTemp значение WetGain
431   Выбор ветви — switch (Type)
433     Ветка EDistortionTypeV2::Clip
435       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
437         Если (i % kRampHops == 0)
439           Вызывает DCAdjustTemp.Ramp()
440           Вызывает InputGainTemp.Ramp()
441           Вызывает OutputGainTemp.Ramp()
443         Записывает в ProcOutPtr[i] значение FMath::Clamp((ProcInPtr[i] + DCAdjustTemp) * InputGainTemp, -1.0f, 1.0f) * OutputGainTemp
446       Выходит из ближайшего цикла или switch — break;
447     Ветка EDistortionTypeV2::Clean
449       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
451         Если (i % kRampHops == 0)
453           Вызывает DCAdjustTemp.Ramp()
454           Вызывает InputGainTemp.Ramp()
455           Вызывает OutputGainTemp.Ramp()
457         Записывает в ProcOutPtr[i] значение tanhf((ProcInPtr[i] + DCAdjustTemp) * UE_HALF_PI * InputGainTemp) * OutputGainTemp
460       Выходит из ближайшего цикла или switch — break;
461     Ветка EDistortionTypeV2::Warm
463       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
465         Если (i % kRampHops == 0)
467           Вызывает DCAdjustTemp.Ramp()
468           Вызывает InputGainTemp.Ramp()
469           Вызывает OutputGainTemp.Ramp()
471         Записывает в ProcOutPtr[i] значение FMath::Sin((ProcInPtr[i] + DCAdjustTemp) * UE_HALF_PI * InputGainTemp) * OutputGainTemp
474       Выходит из ближайшего цикла или switch — break;
475     Ветка EDistortionTypeV2::Soft
477       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
479         Если (i % kRampHops == 0)
481           Вызывает DCAdjustTemp.Ramp()
482           Вызывает InputGainTemp.Ramp()
483           Вызывает OutputGainTemp.Ramp()
485         Объявляет — float OutSample = (ProcInPtr[i] + DCAdjustTemp) * InputGainTemp;
486         Если (OutSample > 1)
488           Записывает в OutSample значение 0.66666f
490         Иначе
490           Если (OutSample < -1)
492             Записывает в OutSample значение -0.66666f
494           Иначе
496             Записывает в OutSample значение OutSample - (OutSample * OutSample * OutSample) / 3.0f
498         Записывает в ProcOutPtr[i] значение OutSample * OutputGainTemp
501       Выходит из ближайшего цикла или switch — break;
502     Ветка EDistortionTypeV2::Asymmetric
504       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
506         Если (i % kRampHops == 0)
508           Вызывает DCAdjustTemp.Ramp()
509           Вызывает InputGainTemp.Ramp()
510           Вызывает OutputGainTemp.Ramp()
512         Объявляет — float OutSample = (ProcInPtr[i] + DCAdjustTemp) * InputGainTemp;
513         Если (OutSample >= .320018f)
515           Записывает в OutSample значение .630035f
517         Иначе
517           Если (OutSample >= -.08905f)
519             Записывает в OutSample значение -6.153f * OutSample * OutSample + 3.9375f * OutSample
521           Иначе
521             Если (OutSample >= -1)
523               Записывает в OutSample значение -.75f * (1 - FMath::Pow(1 - (FMath::Abs(OutSample) - .032847f), 12) + .333f * (FMath::Abs(OutSample) - .032847f)) + .01f
525             Иначе
527               Записывает в OutSample значение -.9818f
529         Записывает в ProcOutPtr[i] значение OutSample * OutputGainTemp
532       Выходит из ближайшего цикла или switch — break;
533     Ветка EDistortionTypeV2::Cruncher
535       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
537         Если (i % kRampHops == 0)
539           Вызывает DCAdjustTemp.Ramp()
540           Вызывает InputGainTemp.Ramp()
541           Вызывает OutputGainTemp.Ramp()
543         Объявляет — float OutSample = (ProcInPtr[i] + DCAdjustTemp) * InputGainTemp;
544         Объявляет — float sign = (OutSample < 0.0f) ? -1.0f : 1.0f;
545         Записывает в OutSample значение (FMath::Abs(2.0f * OutSample) - (OutSample * OutSample)) * sign
546         Записывает в ProcOutPtr[i] значение FMath::Clamp(OutSample * OutputGainTemp, -1.0f, 1.0f)
549       Выходит из ближайшего цикла или switch — break;
550     Ветка EDistortionTypeV2::CaptCrunch
552       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
554         Если (i % kRampHops == 0)
556           Вызывает DCAdjustTemp.Ramp()
557           Вызывает InputGainTemp.Ramp()
558           Вызывает OutputGainTemp.Ramp()
560         Объявляет — float OutSample = (ProcInPtr[i] + DCAdjustTemp) * InputGainTemp;
561         Записывает в OutSample значение (3.f * OutSample / 2.f) * (1 - (OutSample * OutSample / 3))
562         Записывает в ProcOutPtr[i] значение FMath::Clamp(OutSample * OutputGainTemp, -1.0f, 1.0f)
565       Выходит из ближайшего цикла или switch — break;
566     Ветка EDistortionTypeV2::Rectifier
568       Цикл — for (int32 i = 0; i < ProcFrames; ++i)
570         Если (i % kRampHops == 0)
572           Вызывает DCAdjustTemp.Ramp()
573           Вызывает InputGainTemp.Ramp()
574           Вызывает OutputGainTemp.Ramp()
576         Объявляет — float OutSample = (ProcInPtr[i] + DCAdjustTemp) * InputGainTemp;
577         Если (OutSample < 0.0f)
579           Обновляет OutSample операцией *= с -1.0f
581         Записывает в OutSample значение (OutSample * 2.0f) - 1.0f
582         Записывает в ProcOutPtr[i] значение FMath::Clamp(OutSample * OutputGainTemp, -1.0f, 1.0f)
585       Выходит из ближайшего цикла или switch — break;
586     Ветка default
587       Вызывает checkNoEntry()
589   Если (DoOversampling)
592     Объявляет — float* FilterIn = UpsampleBuffer.GetData();
593     Цикл — for (int32 i = 0; i < NumFrames; ++i)
595       Вызывает OversampleFilterDown[ch].AddData(FilterIn, 4)
596       Обновляет FilterIn операцией += с 4
597       Записывает в OutBuffer[ch][i] значение OversampleFilterDown[ch].GetSample()
602   Цикл — for (int32 i = 0; i < FDistortionSettingsV2::kNumFilters; ++i)
604     Если (FilterSettings[i].IsEnabled && !FilterPreClip[i])
606       Объявляет — const float* InPtr = OutBuffer[ch].GetData();
607       Объявляет — float* OutPtr = OutBuffer[ch].GetData();
608       Цикл — for (int32 f = 0; f < NumFrames; f += kRampHops)
610         Вызывает FilterCoefsTemp[i].Ramp()
611         Вызывает FilterGainTemp[i].Ramp()
612         Вызывает Filter[i][ch].Process(InPtr, OutPtr, kRampHops, FilterCoefsTemp[i], FilterGainTemp[i], FilterPasses[i])
613         Обновляет InPtr операцией += с kRampHops
614         Обновляет OutPtr операцией += с kRampHops
620   Цикл — for (int32 i = 0; i < NumFrames; ++i)
622     Если (i % kRampHops == 0)
624       Вызывает WetGainTemp.Ramp()
625       Вызывает DryGainTemp.Ramp()
627     Записывает в OutBuffer[ch][i] значение FMath::Clamp(OutBuffer[ch][i] * WetGainTemp + InBuffer[ch][i] * DryGainTemp, -1.0f, 1.0f)
630 Записывает в InputGain значение InputGainTemp
631 Записывает в OutputGain значение OutputGainTemp
632 Записывает в DCAdjust значение DCAdjustTemp
633 Записывает в DryGain значение DryGainTemp
634 Записывает в WetGain значение WetGainTemp
635 Цикл — for (int32 i = 0; i < FDistortionSettingsV2::kNumFilters; ++i)
637   Записывает в FilterGain[i] значение FilterGainTemp[i]
638   Записывает в FilterCoefs[i] значение FilterCoefsTemp[i]
```

<a id="sym-655413"></a>

## Harmonix::Dsp::Effects::FDjFilter::FDjFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DjFilter.cpp, строка 9 · function

```
Harmonix::Dsp::Effects::FDjFilter::FDjFilter(const float InSampleRate)
```

Передаёт управление Reset с аргументами InSampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Reset(InSampleRate)
```

<a id="sym-655414"></a>

## Harmonix::Dsp::Effects::FDjFilter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DjFilter.cpp, строка 14 · function

```
void Harmonix::Dsp::Effects::FDjFilter::Reset(const float InSampleRate)
```

AST · строки 14–32

```
16 Вызывает Filter.Init(InSampleRate, 1 /* NumChannels */)
17 Вызывает Filter.Reset()
18 Вызывает Filter.SetBandStopControl(0)
20 Записывает в Amount значение Amount.Default
21 Записывает в Resonance значение Resonance.Default
22 Записывает в LowPassMinFrequency значение LowPassMinFrequency.Default
23 Записывает в LowPassMaxFrequency значение LowPassMaxFrequency.Default
24 Записывает в HighPassMinFrequency значение HighPassMinFrequency.Default
25 Записывает в HighPassMaxFrequency значение HighPassMaxFrequency.Default
26 Записывает в DeadZoneSize значение DeadZoneSize.Default
28 Записывает в LastFrequency значение -1
29 Записывает в LastQ значение -1
30 Записывает в LastDryGain значение 1
31 Записывает в LastWetGain значение 0
```

<a id="sym-655415"></a>

## Harmonix::Dsp::Effects::AmountToFrequency

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DjFilter.cpp, строка 34 · function

```
float Harmonix::Dsp::Effects::AmountToFrequency(float Amount,float MinFrequency,float MaxFrequency,float DeadZoneSize)
```

AST · строки 34–43

```
37 Если (Amount < 0)
39   Обновляет Amount операцией += с 1
42 Возвращает Audio::GetLogFrequencyClamped(Amount, { DeadZoneSize, 1.0f }, { MinFrequency, MaxFrequency })
```

<a id="sym-655416"></a>

## Harmonix::Dsp::Effects::CalculateCrossFade

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DjFilter.cpp, строка 45 · function

```
void Harmonix::Dsp::Effects::CalculateCrossFade(float Amount,const float DeadZoneSize,float * DryGain,float * WetGain)
```

AST · строки 45–61

```
48 Записывает в Amount значение FMath::Abs(Amount)
51 Если (Amount > DeadZoneSize)
53   Записывает в *DryGain значение 0
54   Записывает в *WetGain значение 1
55   Завершает вызов без значения
59 Обновляет Amount операцией /= с DeadZoneSize
60 Вызывает FMath::SinCos(WetGain, DryGain, Amount * HALF_PI)
```

<a id="sym-655417"></a>

## Harmonix::Dsp::Effects::FDjFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/DjFilter.cpp, строка 63 · function

```
void Harmonix::Dsp::Effects::FDjFilter::Process(const Audio::FAlignedFloatBuffer & InBuffer,Audio::FAlignedFloatBuffer & OutBuffer)
```

AST · строки 63–122

```
66 Объявляет — const float CurrentAmount = Amount.Get();
67 Объявляет — const float CurrentDeadZoneSize = DeadZoneSize.Get();
70 Объявляет — bool NeedsUpdate = false;
72 Объявляет — const float CurrentFrequency = AmountToFrequency( CurrentAmount, CurrentAmount >= 0 ? HighPassMinFrequency : LowPassMinFrequency, CurrentAmount >= 0 ? HighPassMaxFrequency : LowPassMaxFrequency, CurrentDeadZoneSize);
78 Если (CurrentFrequency != LastFrequency)
80   Вызывает Filter.SetFrequency(CurrentFrequency)
81   Записывает в NeedsUpdate значение true
82   Записывает в LastFrequency значение CurrentFrequency
85 Объявляет — const float CurrentQ = Resonance.Get();
87 Если (CurrentQ != LastQ)
89   Вызывает Filter.SetQ(CurrentQ)
90   Записывает в NeedsUpdate значение true
91   Записывает в LastQ значение CurrentQ
94 Если (NeedsUpdate)
96   Вызывает Filter.Update()
100 Вызывает Filter.SetFilterType(Amount > 0 ? Audio::EFilter::HighPass : Audio::EFilter::LowPass)
103 Вызывает check(InBuffer.Num() == OutBuffer.Num())
104 Объявляет — const int32 NumFrames = InBuffer.Num();
105 Вызывает Filter.ProcessAudio(InBuffer.GetData(), OutBuffer.Num(), OutBuffer.GetData())
108 Объявляет — float DryGain, WetGain;
109 Вызывает CalculateCrossFade(CurrentAmount, CurrentDeadZoneSize, &DryGain, &WetGain)
112 Если (DryGain > 0.0f)
115   Вызывает Audio::ArrayFade(OutBuffer, LastWetGain, WetGain)
116   Вызывает Audio::ArrayMixIn(InBuffer, OutBuffer, LastDryGain, DryGain)
120 Записывает в LastWetGain значение WetGain
121 Записывает в LastDryGain значение DryGain
```

<a id="sym-655418"></a>

## Harmonix::Dsp::Effects::FFirFilter::FFirFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 9 · function

```
Harmonix::Dsp::Effects::FFirFilter::FFirFilter()
```

AST · строки 9–15

```
10 Инициализирует — : Taps(nullptr) , TapCount(0) , OwnTaps(false) , History(nullptr) , HistoryIndex(0)
15 Пустое тело функции.
```

<a id="sym-655419"></a>

## Harmonix::Dsp::Effects::FFirFilter::~FFirFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 17 · function

```
Harmonix::Dsp::Effects::FFirFilter::~FFirFilter()
```

AST · строки 17–26

```
19 Если (OwnTaps)
21   Вызывает FMemory::Free((void*)Taps)
22   Записывает в Taps значение nullptr
24 Вызывает FMemory::Free((void*)History)
25 Записывает в History значение nullptr
```

<a id="sym-655420"></a>

## Harmonix::Dsp::Effects::FFirFilter::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 29 · function

```
void Harmonix::Dsp::Effects::FFirFilter::Init(const float * InTaps,int32 InTapCount,bool InCopyTaps)
```

AST · строки 29–56

```
31 Если (OwnTaps && Taps)
33   Вызывает FMemory::Free((void*)Taps)
36 Если (InCopyTaps)
38   Записывает в Taps значение (float*)FMemory::Malloc(sizeof(float) * InTapCount, 0)
39   Вызывает FMemory::Memcpy((void*)Taps, InTaps, sizeof(float) * InTapCount)
40   Записывает в OwnTaps значение true
42 Иначе
44   Записывает в Taps значение InTaps
45   Записывает в OwnTaps значение false
47 Записывает в TapCount значение InTapCount
48 Если (History)
50   Вызывает FMemory::Free(History)
53 Записывает в History значение (float*)FMemory::Malloc(sizeof(float) * InTapCount, 0)
54 Вызывает FMemory::Memset((void*)History, 0, sizeof(float) * InTapCount)
55 Записывает в HistoryIndex значение 0
```

<a id="sym-655421"></a>

## Harmonix::Dsp::Effects::FFirFilter::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 58 · function

```
void Harmonix::Dsp::Effects::FFirFilter::AddData(float * Input,int32 InCount)
```

AST · строки 58–68

```
60 Цикл — for (int32 Idx = 0; Idx < InCount; ++Idx)
62   Записывает в History[HistoryIndex++] значение Input[Idx]
63   Если (HistoryIndex == (uint32)TapCount)
65     Записывает в HistoryIndex значение 0
```

<a id="sym-655422"></a>

## Harmonix::Dsp::Effects::FFirFilter::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 70 · function

```
void Harmonix::Dsp::Effects::FFirFilter::AddData(float Input)
```

AST · строки 70–77

```
72 Записывает в History[HistoryIndex++] значение Input
73 Если (HistoryIndex == (uint32)TapCount)
75   Записывает в HistoryIndex значение 0
```

<a id="sym-655423"></a>

## Harmonix::Dsp::Effects::FFirFilter::GetSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 79 · function

```
float Harmonix::Dsp::Effects::FFirFilter::GetSample()
```

AST · строки 79–89

```
81 Объявляет — float Accumulator = 0.0f;
82 Объявляет — int32 Index = HistoryIndex;
83 Цикл — for (int32 TapIdx = 0; TapIdx < TapCount; ++TapIdx)
85   Записывает в Index значение (Index != 0) ? Index - 1 : TapCount - 1
86   Обновляет Accumulator операцией += с History[Index] * Taps[TapIdx]
88 Возвращает Accumulator
```

<a id="sym-655424"></a>

## Harmonix::Dsp::Effects::FFirFilter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 91 · function

```
void Harmonix::Dsp::Effects::FFirFilter::Reset()
```

AST · строки 91–95

```
93 Вызывает FMemory::Memset(History, 0, sizeof(float) * TapCount)
94 Записывает в HistoryIndex значение 0
```

<a id="sym-655425"></a>

## Harmonix::Dsp::Effects::FFirFilter32::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 97 · function

```
void Harmonix::Dsp::Effects::FFirFilter32::Init(const float * InTaps,int32 InTapCount,bool InCopyTaps)
```

AST · строки 97–101

```
99 Вызывает check(InTapCount == 32)
100 Вызывает FFirFilter::Init(InTaps, InTapCount, InCopyTaps)
```

<a id="sym-655426"></a>

## Harmonix::Dsp::Effects::FFirFilter32::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 103 · function

```
void Harmonix::Dsp::Effects::FFirFilter32::AddData(float * Input,int32 InCount)
```

AST · строки 103–109

```
105 Цикл — for (int32 Idx = 0; Idx < InCount; ++Idx)
107   Записывает в History[(HistoryIndex++) & 31] значение Input[Idx]
```

<a id="sym-655427"></a>

## Harmonix::Dsp::Effects::FFirFilter32::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 111 · function

```
void Harmonix::Dsp::Effects::FFirFilter32::AddData(float Input)
```

AST · строки 111–114

```
113 Записывает в History[(HistoryIndex++) & 31] значение Input
```

<a id="sym-655428"></a>

## Harmonix::Dsp::Effects::FFirFilter32::GetSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 116 · function

```
float Harmonix::Dsp::Effects::FFirFilter32::GetSample()
```

AST · строки 116–153

```
118 Объявляет — float Accumulator = 0.0f;
119 Объявляет — uint32 Index = HistoryIndex;
120 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[0]
121 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[1]
122 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[2]
123 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[3]
124 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[4]
125 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[5]
126 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[6]
127 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[7]
128 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[8]
129 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[9]
130 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[10]
131 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[11]
132 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[12]
133 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[13]
134 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[14]
135 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[15]
136 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[16]
137 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[17]
138 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[18]
139 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[19]
140 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[20]
141 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[21]
142 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[22]
143 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[23]
144 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[24]
145 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[25]
146 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[26]
147 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[27]
148 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[28]
149 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[29]
150 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[30]
151 Обновляет Accumulator операцией += с History[(Index--) & 31] * Taps[31]
152 Возвращает Accumulator
```

<a id="sym-655429"></a>

## Harmonix::Dsp::Effects::FFirFilter32::Upsample4x

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/FirFilter.cpp, строка 155 · function

```
void Harmonix::Dsp::Effects::FFirFilter32::Upsample4x(float InSample,float * OutSamples)
```

AST · строки 155–203

```
157 Записывает в History[HistoryIndex & 31] значение InSample
158 Обновляет HistoryIndex операцией += с 4
160 Объявляет — uint32 Index = HistoryIndex;
161 Записывает в OutSamples[0] значение 0.0f
162 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[0]
163 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[4]
164 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[8]
165 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[12]
166 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[16]
167 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[20]
168 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[24]
169 Обновляет OutSamples[0] операцией += с History[(Index -= 4) & 31] * Taps[28]
171 Записывает в Index значение HistoryIndex
172 Записывает в OutSamples[1] значение 0.0f
173 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[1]
174 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[5]
175 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[9]
176 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[13]
177 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[17]
178 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[21]
179 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[25]
180 Обновляет OutSamples[1] операцией += с History[(Index -= 4) & 31] * Taps[29]
182 Записывает в Index значение HistoryIndex
183 Записывает в OutSamples[2] значение 0.0f
184 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[2]
185 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[6]
186 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[10]
187 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[14]
188 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[18]
189 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[22]
190 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[26]
191 Обновляет OutSamples[2] операцией += с History[(Index -= 4) & 31] * Taps[30]
193 Записывает в Index значение HistoryIndex
194 Записывает в OutSamples[3] значение 0.0f
195 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[3]
196 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[7]
197 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[11]
198 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[15]
199 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[19]
200 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[23]
201 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[27]
202 Обновляет OutSamples[3] операцией += с History[(Index -= 4) & 31] * Taps[31]
```

<a id="sym-655430"></a>

## FBiquadFilterSettings::GetMagnitudeResponse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Settings/BiquadFilterSettings.cpp, строка 7 · function

```
void FBiquadFilterSettings::GetMagnitudeResponse(float const * FrequenciesOfInterest,int32 NumFrequencies,float * MagnitudeResponse,float Fs)
```

AST · строки 7–15

```
13 Объявляет — Harmonix::Dsp::Effects::FBiquadFilterCoefs Coefs(*this, Fs);
14 Вызывает Coefs.GetMagnitudeResponse(FrequenciesOfInterest, NumFrequencies, MagnitudeResponse)
```

<a id="sym-655431"></a>

## FVocoderSettings::FVocoderSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/Settings/VocoderSettings.cpp, строка 6 · function

```
FVocoderSettings::FVocoderSettings()
```

AST · строки 6–15

```
8 Объявляет — uint8 Idx = (uint8)EVocoderBandConfig::Num - 1;
9 Объявляет — int32 MaxBandCount = FVocoderBandConfig::sBandConfigs[Idx].BandCount;
10 Вызывает Bands.Reserve(MaxBandCount)
11 Цикл — for (int32 i = 0; i < MaxBandCount; ++i)
13   Вызывает Bands.Add(FVocoderBand())
```

<a id="sym-655432"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::FTapeStopStart

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 8 · function

```
Harmonix::Dsp::Effects::FTapeStopStart::FTapeStopStart()
```

AST · строки 8–23

```
9 Инициализирует — : MaxNumChannels(0) , ActiveNumChannels(0) , SampleRate(44100.0f) , BufferWritePos(0) , BufferReadPos(0.0f) , NumSamplesInFullRamp(0) , RampProgressInSamples(0) , CurrentState(FTapeStopStart::EState::Play) , DesiredState(FTapeStopStart::EState::Play) , RampTimeSeconds(1.0f)
20 Вызывает SRRamper.SetTarget(1.0f)
21 Вызывает SRRamper.SnapToTarget()
22 Вызывает SRRamper.SetRampTimeMs(SampleRate, 1000.0f)
```

<a id="sym-655433"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 26 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::Prepare(float SampleRateIn,int32 MaxNumChannelsIn,float MaxDecelerationSeconds)
```

AST · строки 26–49

```
28 Записывает в SampleRate значение SampleRateIn
29 Записывает в MaxNumChannels значение MaxNumChannelsIn
30 Записывает в ActiveNumChannels значение MaxNumChannels
32 Вызывает SRRamper.SetTarget(1.0f)
33 Вызывает SRRamper.SnapToTarget()
34 Вызывает SRRamper.SetRampTimeMs(SampleRate / float(kHopNum), RampTimeSeconds * 1000.0f)
36 Записывает в NumSamplesInFullRamp значение FMath::CeilToInt32(RampTimeSeconds * SampleRate)
37 Записывает в RampProgressInSamples значение 0
40 Объявляет — int32 MaxCaptureFrames = FMath::CeilToInt32(MaxDecelerationSeconds / 1.8f * SampleRate);
41 Вызывает Buffer.Configure(MaxNumChannels, MaxCaptureFrames, EAudioBufferCleanupMode::Delete)
42 Вызывает Buffer.ZeroData()
44 Записывает в BufferWritePos значение 0
45 Записывает в DesiredState значение CurrentState = EState::Play
46 Записывает в BufferReadPos значение 0.0f
48 Вызывает CrossfadeFloor.SetNum(MaxNumChannels)
```

<a id="sym-655434"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 51 · function

```
FTapeStopStart::EPhase Harmonix::Dsp::Effects::FTapeStopStart::Process(const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

AST · строки 51–105

```
53 Вызывает check(InChannelData.Num() <= MaxNumChannels)
54 Если (InChannelData.Num() != ActiveNumChannels)
56   Вызывает Clear()
57   Записывает в ActiveNumChannels значение InChannelData.Num()
60 Вызывает CheckForStateUpdates()
62 Объявляет — int32 FrameIndex = 0;
64 Объявляет — EPhase CurrentPhase = EPhase::Playing;
67 Цикл с условием — while (!SRRamper.IsAtTarget() && FrameIndex != NumFrames)
69   Если (SRRamper.GetTarget() > 0.5f)
71     Вызывает SpeedUp(FrameIndex, InChannelData, OutChannelData, NumFrames)
72     Записывает в CurrentPhase значение EPhase::SpeedingUp
74   Иначе
76     Вызывает SlowDown(FrameIndex, InChannelData, OutChannelData, NumFrames)
77     Записывает в CurrentPhase значение EPhase::SlowingDown
82 Если (SRRamper.IsAtTarget() && FrameIndex != NumFrames)
84   Если (SRRamper.GetCurrent() < 1.0f)
87     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
89       Вызывает FMemory::Memset(OutChannelData[ChannelIndex] + FrameIndex, 0, sizeof(float) * (NumFrames - FrameIndex))
91     Записывает в CurrentPhase значение EPhase::Stopped
93   Иначе
96     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
98       Вызывает FMemory::Memcpy(OutChannelData[ChannelIndex] + FrameIndex, InChannelData[ChannelIndex] + FrameIndex, sizeof(float) * (NumFrames - FrameIndex))
100     Записывает в CurrentPhase значение EPhase::Playing
104 Возвращает CurrentPhase
```

<a id="sym-655435"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::CheckForStateUpdates

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 107 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::CheckForStateUpdates()
```

AST · строки 107–127

```
109 Если (CurrentState == DesiredState)
110   Завершает вызов без значения
112 Записывает в CurrentState значение DesiredState
114 Записывает в BufferWritePos значение 0
115 Записывает в BufferReadPos значение 0.0f
117 Объявляет — float AmountDone = (1.0f - FMath::Abs(SRRamper.GetCurrent() - SRRamper.GetTarget()));
118 Вызывает SRRamper.SetRampTimeMs(SampleRate / float(kHopNum), AmountDone * RampTimeSeconds * 1000.0f)
119 Записывает в NumSamplesInFullRamp значение FMath::CeilToInt32(AmountDone * RampTimeSeconds * SampleRate)
120 Записывает в RampProgressInSamples значение 0
122 Вызывает SRRamper.SetRampTimeMs(SampleRate / float(kHopNum), AmountDone * RampTimeSeconds * 1000.0f)
123 Если (CurrentState == EState::Play)
124   Вызывает SRRamper.SetTarget(1.0f)
125 Иначе
126   Вызывает SRRamper.SetTarget(0.0f)
```

<a id="sym-655436"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SnapState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 129 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::SnapState(FTapeStopStart::EState TransportState)
```

AST · строки 129–134

```
131 Записывает в DesiredState значение CurrentState = TransportState
132 Вызывает SRRamper.SetTarget(CurrentState == EState::Play ? 1.0f : 0.0f)
133 Вызывает SRRamper.SnapToTarget()
```

<a id="sym-655437"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 136 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::SetState(FTapeStopStart::EState TransportState,float DurationSeconds)
```

AST · строки 136–140

```
138 Записывает в DesiredState значение TransportState
139 Записывает в RampTimeSeconds значение DurationSeconds
```

<a id="sym-655438"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SpeedUp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 142 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::SpeedUp(int32 & FrameIndex,const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

AST · строки 142–188

```
144 Объявляет — int32 PosB = FMath::CeilToInt32(BufferReadPos);
145 Объявляет — int32 PosA = FMath::Max(0, PosB - 1);
146 Объявляет — float WeightA = (float)PosB - BufferReadPos;
147 Если (RampProgressInSamples < kCrossfadeSamps)
149   Объявляет — float Crossfade = float(RampProgressInSamples) / float(kCrossfadeSamps);
150   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
152     Записывает в Buffer[ChannelIndex][BufferWritePos] значение *(InChannelData[ChannelIndex] + FrameIndex)
153     Объявляет — float NewSample = (Buffer[ChannelIndex][PosA] * WeightA + Buffer[ChannelIndex][PosB] * (1.0f - WeightA)) * Crossfade + CrossfadeFloor[ChannelIndex] * (1.0f - Crossfade);
154     Записывает в *(OutChannelData[ChannelIndex] + FrameIndex) значение NewSample
157 Иначе
157   Если (RampProgressInSamples + kCrossfadeSamps > NumSamplesInFullRamp)
159     Объявляет — float Crossfade = float(NumSamplesInFullRamp - RampProgressInSamples) / float(kCrossfadeSamps);
160     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
162       Записывает в Buffer[ChannelIndex][BufferWritePos] значение *(InChannelData[ChannelIndex] + FrameIndex)
163       Объявляет — float NewSample = (Buffer[ChannelIndex][PosA] * WeightA + Buffer[ChannelIndex][PosB] * (1.0f - WeightA)) * Crossfade + Buffer[ChannelIndex][BufferWritePos] * (1.0f - Crossfade);
164       Записывает в *(OutChannelData[ChannelIndex] + FrameIndex) значение NewSample
167   Иначе
169     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
171       Записывает в Buffer[ChannelIndex][BufferWritePos] значение *(InChannelData[ChannelIndex] + FrameIndex)
172       Записывает в CrossfadeFloor[ChannelIndex] значение Buffer[ChannelIndex][PosA] * WeightA + Buffer[ChannelIndex][PosB] * (1.0f - WeightA)
173       Записывает в *(OutChannelData[ChannelIndex] + FrameIndex) значение CrossfadeFloor[ChannelIndex]
176 Если (FrameIndex % kHopNum == 0)
178   Вызывает SRRamper.Ramp()
180 Записывает в BufferWritePos значение (BufferWritePos + 1) % Buffer.GetNumValidFrames()
181 Обновляет BufferReadPos операцией += с FMath::Abs(SRRamper.GetCurrent())
182 Если (BufferReadPos >= Buffer.GetNumValidFrames())
184   Обновляет BufferReadPos операцией -= с Buffer.GetNumValidFrames()
186 Операция — ++FrameIndex
187 Операция — ++RampProgressInSamples
```

<a id="sym-655439"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SlowDown

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Effects/TapeSS.cpp, строка 190 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::SlowDown(int32 & FrameIndex,const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

AST · строки 190–214

```
192 Объявляет — int32 PosB = FMath::CeilToInt32(BufferReadPos);
193 Объявляет — int32 PosA = FMath::Max(0, PosB - 1);
194 Объявляет — float WeightA = (float)PosB - BufferReadPos;
195 Объявляет — float Crossfade = FMath::Min(float(NumSamplesInFullRamp - RampProgressInSamples) / float(kCrossfadeSamps), 1.0f);
196 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ActiveNumChannels; ++ChannelIndex)
198   Записывает в Buffer[ChannelIndex][BufferWritePos] значение *(InChannelData[ChannelIndex] + FrameIndex)
199   Записывает в CrossfadeFloor[ChannelIndex] значение Crossfade * (Buffer[ChannelIndex][PosA] * WeightA + Buffer[ChannelIndex][PosB] * (1.0f - WeightA))
200   Записывает в *(OutChannelData[ChannelIndex] + FrameIndex) значение CrossfadeFloor[ChannelIndex]
202 Если (FrameIndex % kHopNum == 0)
204   Вызывает SRRamper.Ramp()
206 Записывает в BufferWritePos значение (BufferWritePos + 1) % Buffer.GetNumValidFrames()
207 Обновляет BufferReadPos операцией += с FMath::Abs(SRRamper.GetCurrent())
208 Если (BufferReadPos >= Buffer.GetNumValidFrames())
210   Обновляет BufferReadPos операцией -= с Buffer.GetNumValidFrames()
212 Операция — ++FrameIndex
213 Операция — ++RampProgressInSamples
```

<a id="sym-655440"></a>

## FAliasFusionVoice::FAliasFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 7 · function

```
FAliasFusionVoice::FAliasFusionVoice(FSingletonFusionVoicePool * InPool)
```

AST · строки 7–10

```
8 Инициализирует — : VoicePool(InPool)
9 Пустое тело функции.
```

<a id="sym-655441"></a>

## FAliasFusionVoice::FAliasFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 12 · function

```
FAliasFusionVoice::FAliasFusionVoice(const FAliasFusionVoice & Other)
```

AST · строки 12–16

```
14 Записывает в State значение Other.State
15 Записывает в VoicePool значение Other.VoicePool
```

<a id="sym-655442"></a>

## FAliasFusionVoice::GetPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 18 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FAliasFusionVoice::GetPitchShifter() const
```

AST · строки 18–24

```
22 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
23 Возвращает MyVoice ? VoicePool->GetPitchShifter() : nullptr
```

<a id="sym-655443"></a>

## FAliasFusionVoice::GetAdsrStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 26 · function

```
Harmonix::Dsp::Modulators::EAdsrStage FAliasFusionVoice::GetAdsrStage() const
```

AST · строки 26–31

```
29 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
30 Возвращает MyVoice ? VoicePool->GetAdsrStage(this) : Harmonix::Dsp::Modulators::EAdsrStage::Idle
```

<a id="sym-655444"></a>

## FAliasFusionVoice::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 33 · function

```
void FAliasFusionVoice::SetPitchOffset(double InNumCents)
```

AST · строки 33–43

```
36 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
37 Если (!MyVoice)
39   Завершает вызов без значения
42 Вызывает VoicePool->SetPitchOffset(this, InNumCents)
```

<a id="sym-655445"></a>

## FAliasFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 46 · function

```
void FAliasFusionVoice::AttackWithTargetNote(uint8 MidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs,const char * InFilePath)
```

AST · строки 46–86

```
63 Если (!VoicePool)
65   Завершает вызов без значения
68 Записывает в TargetMidiNote значение MidiNoteNumber
70 Ветка препроцессора — #if FUSION_VOICE_DEBUG_DUMP_ENABLED
71   Вызывает VoicePool->AttackWithTargetNote(this, MidiNoteNumber, InGain, InEventTick, InTriggerTick, InStartPointMs, InFilePath)
78   Ветка препроцессора — #else
79     Вызывает VoicePool->AttackWithTargetNote(this, MidiNoteNumber, InGain, InEventTick, InTriggerTick, InStartPointMs)
```

<a id="sym-655446"></a>

## FAliasFusionVoice::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 88 · function

```
uint32 FAliasFusionVoice::Process(uint32 SliceIndex,uint32 SubsliceIndex,float ** Output,uint32 InNumChannels,uint32 InMaxNumSamples,float InSpeed,float InTempoBPM,bool MaintainPitchWhenSpeedChanges)
```

AST · строки 88–148

```
99 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
100 Если (!MyVoice)
102   Вызывает Kill()
103   Возвращает 0
106 Объявляет — uint32 NumSamples = VoicePool->Process(this, SliceIndex, SubsliceIndex, Output, InNumChannels, InMaxNumSamples, InSpeed, InTempoBPM, MaintainPitchWhenSpeedChanges);
117 Если (State == EState::Starting)
120   Если (!VoicePool->IsDriver(this))
122     Объявляет — int32 NumFadeSamples = FMath::Min((int32)NumSamples, 64);
123     Цикл — for (int32 Ch = 0; Ch < (int32)InNumChannels; ++Ch)
125       Цикл — for (int32 f = 0; f < NumFadeSamples; ++f)
127         Записывает в Output[Ch][f] значение Output[Ch][f] * (float(f) / float(NumFadeSamples))
131   Записывает в State значение EState::Running
133 Если (State == EState::Released && !VoicePool->IsDriver(this))
135   Вызывает Kill()
137   Объявляет — int32 NumFadeSamples = FMath::Min((int32)NumSamples, 64);
138   Цикл — for (int32 Ch = 0; Ch < (int32)InNumChannels; ++Ch)
140     Объявляет — int32 StartFrame = NumSamples - NumFadeSamples;
141     Цикл — for (int32 FrameNum = 0; FrameNum < NumFadeSamples; ++FrameNum)
143       Записывает в Output[Ch][FrameNum + StartFrame] значение Output[Ch][FrameNum + StartFrame] * (float(FrameNum) / float(NumFadeSamples))
147 Возвращает NumSamples
```

<a id="sym-655447"></a>

## FAliasFusionVoice::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 150 · function

```
void FAliasFusionVoice::Release()
```

AST · строки 150–161

```
153 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
154 Если (!MyVoice)
156   Завершает вызов без значения
158 Вызывает check(IsStartingOrRunning())
159 Записывает в State значение EState::Released
160 Вызывает VoicePool->Release(this)
```

<a id="sym-655448"></a>

## FAliasFusionVoice::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 163 · function

```
void FAliasFusionVoice::FastRelease()
```

AST · строки 163–175

```
166 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
167 Если (!MyVoice)
169   Завершает вызов без значения
172 Вызывает check(IsStartingOrRunning())
173 Записывает в State значение EState::Released
174 Вызывает VoicePool->FastRelease(this)
```

<a id="sym-655449"></a>

## FAliasFusionVoice::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 177 · function

```
void FAliasFusionVoice::Kill()
```

AST · строки 177–189

```
180 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
181 Вызывает check(IsInUse())
182 Записывает в State значение EState::Idle
183 Если (RelinquishHandler)
185   Вызывает RelinquishHandler(this)
186   Записывает в RelinquishHandler значение nullptr
188 Вызывает VoicePool->Kill(this)
```

<a id="sym-655450"></a>

## FAliasFusionVoice::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 191 · function

```
bool FAliasFusionVoice::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone)
```

AST · строки 191–211

```
197 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
198 Если (!MyVoice)
200   Возвращает false
203 Если ((VoiceID == InVoiceID || InVoiceID == FMidiVoiceId::Any()) && GetSampler() == InSampler && (InKeyzone == nullptr || &VoicePool->GetKeyzone() == InKeyzone))
207   Возвращает true
210 Возвращает false
```

<a id="sym-655451"></a>

## FAliasFusionVoice::UsesKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 213 · function

```
bool FAliasFusionVoice::UsesKeyzone(const FKeyzoneSettings * InKeyzone) const
```

AST · строки 213–221

```
216 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
217 Если (!MyVoice)
218   Возвращает false
220 Возвращает VoicePool->UsesKeyzone(InKeyzone)
```

<a id="sym-655452"></a>

## FAliasFusionVoice::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 223 · function

```
void FAliasFusionVoice::SetupLfo(uint8 Index,const FLfoSettings & InSettings)
```

AST · строки 223–233

```
226 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
227 Если (!MyVoice)
229   Завершает вызов без значения
232 Вызывает VoicePool->SetupLfo(this, Index, InSettings)
```

<a id="sym-655453"></a>

## FAliasFusionVoice::Activate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/AliasFusionVoice.cpp, строка 235 · function

```
void FAliasFusionVoice::Activate(FFusionSampler * InSampler,FMidiVoiceId InVoiceID,FFusionVoice * RealVoice,FRelinquishHandler Handler)
```

AST · строки 235–248

```
242 Объявляет — FScopeLock Lock(&VoicePool->GetLock());
243 Записывает в VoiceID значение InVoiceID
244 Записывает в MyVoice значение RealVoice
245 Записывает в RelinquishHandler значение Handler
246 Записывает в MySampler значение InSampler
247 Записывает в State значение EState::Starting
```

<a id="sym-655454"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 20 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogFusionPatch,Log,All)
```

Границы Ctags · строки 20–32

```
25 Если (!RenderableFusionPatchData)
27   Записывает в RenderableFusionPatchData значение MakeShared<FFusionPatchDataProxy::QueueType>(FusionPatchData)
29   Вызывает (*RenderableFusionPatchData)->InitProxyData(InitParams)
31 Возвращает MakeShared<FFusionPatchDataProxy>(RenderableFusionPatchData)
```

<a id="sym-655455"></a>

## UFusionPatch::UFusionPatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 34 · function

```
UFusionPatch::UFusionPatch()
```

AST · строки 34–41

```
34 Инициализирует — : Super()
36 Объявляет — FFusionPatchSettings& DefaultSettings = FusionPatchData.Settings;
37 Объявляет — FAdsrSettings& VolumeAdsr = DefaultSettings.Adsr[0];
38 Записывает в VolumeAdsr.Target значение EAdsrTarget::Volume
39 Записывает в VolumeAdsr.Depth значение 1.0f
40 Записывает в VolumeAdsr.IsEnabled значение true
```

<a id="sym-655456"></a>

## UFusionPatch::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 43 · function

```
void UFusionPatch::UpdateRenderableForNonTrivialChange()
```

AST · строки 43–55

```
45 Если (!RenderableFusionPatchData)
47   Завершает вызов без значения
50 Объявляет — Audio::FProxyDataInitParams InitParams;
52 Объявляет — auto NewSettings = FFusionPatchDataProxy::QueueType::SharedNodePtrType::CreateSharedRenderable(FusionPatchData);
53 Вызывает NewSettings->InitProxyData(InitParams)
54 Вызывает RenderableFusionPatchData->SetNewSettings(NewSettings)
```

<a id="sym-655457"></a>

## UFusionPatch::UpdateSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 57 · function

```
void UFusionPatch::UpdateSettings(const FFusionPatchSettings & InSettings)
```

AST · строки 57–61

```
59 Записывает в FusionPatchData.Settings значение InSettings
60 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-655458"></a>

## UFusionPatch::UpdateKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 63 · function

```
void UFusionPatch::UpdateKeyzones(const TArray<FKeyzoneSettings> & NewKeyzones)
```

AST · строки 63–67

```
65 Записывает в FusionPatchData.Keyzones значение NewKeyzones
66 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-655459"></a>

## UFusionPatch::SetUserData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 70 · function

```
void UFusionPatch::SetUserData(TSharedRef<FFusionPatchUserData> UserData)
```

AST · строки 70–74

```
72 Записывает в FusionPatchData.UserData значение UserData
73 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-655460"></a>

## UFusionPatch::UpdatePatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 76 · function

```
void UFusionPatch::UpdatePatch(const FFusionPatchData & InPatchData)
```

AST · строки 76–80

```
78 Записывает в FusionPatchData значение InPatchData
79 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-655461"></a>

## UFusionPatch::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 84 · function

```
void UFusionPatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-655462"></a>

## UFusionPatch::PostEditChangeChainProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 89 · function

```
void UFusionPatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 89–160

```
91 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
94 Объявляет — const FProperty* MemberChanged = PropertyChangedChainEvent.PropertyChain.GetHead()->GetValue();
95 Если (MemberChanged->GetFName() != GET_MEMBER_NAME_CHECKED(UFusionPatch, FusionPatchData))
97   Завершает вызов без значения
100 Объявляет — bool bSettingsChanged = false;
101 Объявляет — const FProperty* ChildChanged = PropertyChangedChainEvent.PropertyChain.GetHead()->GetNextNode()->GetValue();
102 Если (ChildChanged && ChildChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FFusionPatchData, Settings))
104   Вызывает UE_LOGF(LogFusionPatch, Log, "Fusion patch settings changed")
105   Записывает в bSettingsChanged значение true
108 Объявляет — const FFusionPatchSettings& DefaultSettings = FusionPatchData.Settings;
109 Перебор — for (FKeyzoneSettings& Keyzone : FusionPatchData.Keyzones)
111   Объявляет — int8 MinNote = Keyzone.MinNote;
112   Объявляет — int8 MaxNote = Keyzone.MaxNote;
113   Объявляет — int8 MinVelocity = Keyzone.MinVelocity;
114   Объявляет — int8 MaxVelocity = Keyzone.MaxVelocity;
118   Если (MinNote > MaxNote)
120     Записывает в Keyzone.MinNote значение MaxNote
125   Если (MinVelocity > MaxVelocity)
127     Записывает в Keyzone.MinVelocity значение MaxVelocity
133   Если (bSettingsChanged && !Keyzone.bOverrideAdsr)
135     Записывает в Keyzone.Adsr значение DefaultSettings.Adsr[0]
140 Если (!RenderableFusionPatchData)
142   Завершает вызов без значения
145 Объявляет — const FProperty* PropertyChanged = PropertyChangedChainEvent.Property;
146 Объявляет — const EPropertyChangeType::Type PropertyChangeType = PropertyChangedChainEvent.ChangeType;
147 Объявляет — Harmonix::EPostEditAction PostEditAction = Harmonix::GetPropertyPostEditAction(PropertyChanged, PropertyChangeType);
149 Если (PostEditAction == Harmonix::EPostEditAction::UpdateTrivial)
151   Объявляет — FFusionPatchData* CopyToStruct = *RenderableFusionPatchData;
152   Вызывает Harmonix::CopyStructProperty(CopyToStruct, &FusionPatchData, PropertyChangedChainEvent)
154 Иначе
154   Если (PostEditAction == Harmonix::EPostEditAction::UpdateNonTrivial)
156     Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-655463"></a>

## UFusionPatch::PostInitProperties

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 162 · function

```
void UFusionPatch::PostInitProperties()
```

AST · строки 162–170

```
164 Если (!HasAnyFlags(RF_ClassDefaultObject) && !AssetImportData)
166   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
169 Вызывает Super::PostInitProperties()
```

<a id="sym-655464"></a>

## UFusionPatch::GetAssetRegistryTags

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 172 · function

```
void UFusionPatch::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 172–180

```
174 Вызывает Super::GetAssetRegistryTags(Context)
176 Если (AssetImportData)
178   Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-655465"></a>

## UFusionPatch::IsDataValid

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 186 · function

```
EDataValidationResult UFusionPatch::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 186–200

```
188 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
189 Объявляет — const int32 Version = GetLinkerCustomVersion(FFusionPatchCustomVersion::GUID);
191 Если (Version < FFusionPatchCustomVersion::PitchShifterNameRedirects)
193   Вызывает Context.AddWarning(FText::Format(INVTEXT("Asset saved with a version that is no longer supported: {0}. Resave asset to latest version: {1}."), Version, FFusionPatchCustomVersion::LatestVersion))
196   Записывает в Result значение EDataValidationResult::Invalid
199 Возвращает Result
```

<a id="sym-655466"></a>

## UFusionPatch::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 204 · function

```
void UFusionPatch::Serialize(FArchive & Ar)
```

AST · строки 204–265

```
206 Вызывает Super::Serialize(Ar)
208 Вызывает Ar.UsingCustomVersion(FFusionPatchCustomVersion::GUID)
209 Объявляет — const int32 Version = Ar.CustomVer(FFusionPatchCustomVersion::GUID);
211 Если (Ar.IsLoading())
213   Если (Version < FFusionPatchCustomVersion::PitchShifterNameRedirects)
215     Вызывает UE_LOGF(LogFusionPatch, Warning, "Fusion patch was loaded with an outdated version. Asset requires reimport: %ls", *GetPathName())
218   Если (Version < FFusionPatchCustomVersion::DeprecatedPresets)
220     Если (FusionPatchData.Presets_DEPRECATED.IsValidIndex(0))
222       Записывает в FusionPatchData.Settings значение FusionPatchData.Presets_DEPRECATED[0]
225     Если (FusionPatchData.Presets_DEPRECATED.Num() > 1)
227       Вызывает UE_LOGF(LogFusionPatch, Warning, "Fusion patch (%ls) has more than one preset, but presets have been deprecated. Only the first (Default) preset will be loaded", *GetPathName())
231   Если (Version < FFusionPatchCustomVersion::DeprecateTypedSettingsArray)
233     Цикл — for (int32 Idx = 0; Idx < FFusionPatchSettings::kNumAdsrs; ++Idx)
235       Записывает в FusionPatchData.Settings.Adsr[Idx] значение FusionPatchData.Settings.Adsrs_DEPRECATED.Array[Idx]
238     Цикл — for (int32 Idx = 0; Idx < FFusionPatchSettings::kNumLfos; ++Idx)
240       Записывает в FusionPatchData.Settings.Lfo[Idx] значение FusionPatchData.Settings.Lfos_DEPRECATED.Array[Idx]
243     Цикл — for (int32 Idx = 0; Idx < FFusionPatchSettings::kNumRandomizers; ++Idx)
245       Записывает в FusionPatchData.Settings.Randomizer[Idx] значение FusionPatchData.Settings.Randomizers_DEPRECATED.Array[Idx]
249     Цикл — for (int32 Idx = 0; Idx < FFusionPatchSettings::kNumModulators; ++Idx)
251       Записывает в FusionPatchData.Settings.Randomizer[Idx] значение FusionPatchData.Settings.Randomizers_DEPRECATED.Array[Idx]
257 Объявляет — const UStretcherAndPitchShifterFactoryConfig* FactoryConfig = GetDefault<UStretcherAndPitchShifterFactoryConfig>();
258 Перебор — for (FKeyzoneSettings& Keyzone : FusionPatchData.Keyzones)
260   Если (const FPitchShifterNameRedirect* Redirect = FactoryConfig->FindFactoryNameRedirect(Keyzone.TimeStretchConfig.PitchShifter))
262     Записывает в Keyzone.TimeStretchConfig.PitchShifter значение Redirect->NewName
```

<a id="sym-655467"></a>

## UFusionPatch::PostLoad

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 267 · function

```
void UFusionPatch::PostLoad()
```

AST · строки 267–282

```
269 Вызывает Super::PostLoad()
274 Объявляет — const FFusionPatchSettings& DefaultSettings = FusionPatchData.Settings;
275 Перебор — for (FKeyzoneSettings& Keyzone : FusionPatchData.Keyzones)
277   Если (!Keyzone.bOverrideAdsr)
279     Записывает в Keyzone.Adsr значение DefaultSettings.Adsr[0]
```

<a id="sym-655468"></a>

## FFusionPatchData::InitProxyData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 284 · function

```
void FFusionPatchData::InitProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 284–290

```
286 Перебор — for (auto& Keyzone : Keyzones)
288   Вызывает Keyzone.InitProxyData(InitParams)
```

<a id="sym-655469"></a>

## FFusionPatchData::ConnectSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 292 · function

```
void FFusionPatchData::ConnectSampler(const FFusionSampler * Sampler)
```

AST · строки 292–298

```
294 Если (UserData)
296   Вызывает UserData->OnSamplerConnected(Sampler)
```

<a id="sym-655470"></a>

## FFusionPatchData::DisconnectSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatch.cpp, строка 300 · function

```
void FFusionPatchData::DisconnectSampler(const FFusionSampler * Sampler)
```

AST · строки 300–314

```
302 Перебор — for (FKeyzoneSettings& Keyzone : Keyzones)
304   Если (Keyzone.SingletonFusionVoicePool.IsValid())
306     Вызывает Keyzone.SingletonFusionVoicePool->SamplerDisconnecting(Sampler)
310 Если (UserData)
312   Вызывает UserData->OnSamplerDisconnected(Sampler)
```

<a id="sym-655471"></a>

## FFusionPatchCustomVersion::FFusionPatchCustomVersion

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionPatchCustomVersion.h, строка 35 · function

```
FFusionPatchCustomVersion::FFusionPatchCustomVersion()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-655472"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogFusionSampler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655473"></a>

## FFusionSampler::FFusionSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 37 · function

```
FFusionSampler::FFusionSampler(float InSampleRateHz,bool InUsePitchShifters)
```

AST · строки 37–89

```
38 Инициализирует — : RampCallRateHz(1) , Speed(1.0f) , MidiChannelVolume(Defaults::kVolumeDb) , MidiChannelMuted(false) , TrimVolume(Defaults::kVolumeDb) , ExpressionGain(1.0f) , IsPortamentoEnabled(false) , PortamentoMode(EPortamentoMode::Legato) , PortamentoTimeMs(Defaults::kPortamentoTimeMs) , IsPortamentoActive(false) , ExtraPitchBend(0) , PitchBendFactor(1.0f) , FineTuneCents(0.0f) , StartPointMs(0.0f) , MaxNumVoices(Defaults::kMaxNumVoices) , MinPitchBendCents(Defaults::kMinPitchBend) , MaxPitchBendCents(Defaults::kMaxPitchBend) , VoicePool(nullptr) , bUsePitchShifters(InUsePitchShifters) , CurrentTempoBPM(120.0f) , RawPitchMultiplier(1.0f) , Transposition(0) , KeyzoneSelectMode(EKeyzoneSelectMode::Layers)
64 Объявляет — float* BufferStart = VoiceWorkBuffer;
65 Если ((size_t)VoiceWorkBuffer & 0xF)
67   Объявляет — int32 OffsetFloats = (16 - ((size_t)VoiceWorkBuffer % 16)) / sizeof(float);
68   Вызывает check (OffsetFloats > 0 && OffsetFloats < 4)
69   Обновляет BufferStart операцией += с OffsetFloats
72 Цикл — for (int32 Idx = 0; Idx < FAudioBufferConfig::kMaxAudioBufferChannels; ++Idx)
74   Записывает в VoiceWorkBufferChannels[Idx] значение BufferStart + (kScratchBufferFrames * Idx)
77 Вызывает PendingNoteActions.Reserve(16)
78 Вызывает ResetNoteActions(true)
79 Вызывает ResetNoteStatus()
81 Вызывает SetSampleRate(InSampleRateHz)
82 Вызывает ResetInstrumentState()
83 Вызывает ResetPatchRelatedState()
85 Если (bUsePitchShifters)
87   Вызывает IStretcherAndPitchShifterFactory::AddClient(this, InSampleRateHz)
```

<a id="sym-655474"></a>

## FFusionSampler::~FFusionSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 91 · function

```
FFusionSampler::~FFusionSampler()
```

AST · строки 91–99

```
93 Если (FusionPatchData)
95   Вызывает FusionPatchData->DisconnectSampler(this)
97 Вызывает SetVoicePool(nullptr, true)
98 Вызывает IStretcherAndPitchShifterFactory::RemoveClient(this)
```

<a id="sym-655475"></a>

## FFusionSampler::SetVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 101 · function

```
void FFusionSampler::SetVoicePool(FSharedFusionVoicePoolPtr InPool,bool NoCallbacks)
```

AST · строки 101–127

```
103 Если (VoicePool == InPool)
105   Завершает вызов без значения
108 Объявляет — FScopeLock Lock(&GetBusLock());
110 Если (InPool)
112   Вызывает InPool->AddClient(this)
115 Если (VoicePool)
117   Вызывает VoicePool->KillVoices(this, NoCallbacks)
118   Вызывает VoicePool->RemoveClient(this)
121 Записывает в VoicePool значение InPool
123 Если (VoicePool)
125   Вызывает SetSampleRate(VoicePool->GetSampleRate())
```

<a id="sym-655476"></a>

## FFusionSampler::VoicePoolWillDestruct

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 129 · function

```
void FFusionSampler::VoicePoolWillDestruct(const FFusionVoicePool * InPool)
```

AST · строки 129–136

```
131 Если (VoicePool.IsValid() && VoicePool.Get() == InPool)
133   Объявляет — FScopeLock Lock(&GetBusLock());
134   Вызывает SetVoicePool(nullptr, false)
```

<a id="sym-655477"></a>

## FFusionSampler::NoteOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 138 · function

```
void FFusionSampler::NoteOn(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InVelocity,int8 InMidiChannel,int32 InEventTick,int32 InCurrentTick,float InOffsetMs)
```

AST · строки 138–164

```
141 Если (InMidiNoteNumber > Harmonix::Midi::Constants::GMaxNote)
143   Завершает вызов без значения
146 Объявляет — FScopeLock Lock(&sNoteActionCritSec);
148 Объявляет — FPendingNoteAction* ExitingAction = PendingNoteActions.FindByPredicate([=](const FPendingNoteAction& Action){ return Action.VoiceId == InVoiceId;});
149 Объявляет — int8 PendingVelocity = ExitingAction ? ExitingAction->Velocity : 0;
151 Если ( InVelocity > PendingVelocity || InVelocity == kNoteOff)
153   Вызывает PendingNoteActions.Add( { /* .MidiNote = */ InMidiNoteNumber, /* .Velocity = */ InVelocity, /* .EventTick = */ InEventTick, /* .TriggerTick = */ InCurrentTick, /* .OffsetMs = */ InOffsetMs, /* .FrameOffset = */ 0, /* .VoiceId = */ InVoiceId })
```

<a id="sym-655478"></a>

## FFusionSampler::NoteOn::__anon8fa37d300102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 148 · function

```
FFusionSampler::NoteOn::__anon8fa37d300102(const FPendingNoteAction& Action)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [=]
148 Возвращает Action.VoiceId == InVoiceId
```

<a id="sym-655479"></a>

## FFusionSampler::NoteOnWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 166 · function

```
void FFusionSampler::NoteOnWithFrameOffset(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InVelocity,int8 InMidiChannel,int32 InNumFrames)
```

AST · строки 166–192

```
169 Если (InMidiNoteNumber > Harmonix::Midi::Constants::GMaxNote)
171   Завершает вызов без значения
174 Объявляет — FScopeLock Lock(&sNoteActionCritSec);
176 Объявляет — FPendingNoteAction* ExitingAction = PendingNoteActions.FindByPredicate([=](const FPendingNoteAction& Action) { return Action.VoiceId == InVoiceId; });
177 Объявляет — int8 PendingVelocity = ExitingAction ? ExitingAction->Velocity : 0;
179 Если (InVelocity > PendingVelocity || InVelocity == kNoteOff)
181   Вызывает PendingNoteActions.Add( { /* .MidiNote = */ InMidiNoteNumber, /* .Velocity = */ InVelocity, /* .EventTick = */ 0, /* .TriggerTick = */ 0, /* .OffsetMs = */ 0.0f, /* .FrameOffset = */ InNumFrames, /* .VoiceId = */ InVoiceId })
```

<a id="sym-655480"></a>

## FFusionSampler::NoteOnWithFrameOffset::__anon8fa37d300202

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 176 · function

```
FFusionSampler::NoteOnWithFrameOffset::__anon8fa37d300202(const FPendingNoteAction& Action)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [=]
176 Возвращает Action.VoiceId == InVoiceId
```

<a id="sym-655481"></a>

## FFusionSampler::NoteIsOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 194 · function

```
bool FFusionSampler::NoteIsOn(int8 InMidiNoteNumber,int8 InMidiChannel)
```

AST · строки 194–222

```
196 Если (!VoicePool)
198   Возвращает false
202 Объявляет — FScopeLock Lock(&sNoteActionCritSec);
203 Если (PendingNoteActions.FindByPredicate([=](const FPendingNoteAction& Action){ return Action.MidiNote == InMidiNoteNumber; }))
205   Возвращает true
210 Объявляет — FScopeLock Lock(&sNoteStatusCritSec);
211 Если (NoteStatus[InMidiNoteNumber].KeyedOn)
213   Возвращает true
215 Иначе
215   Если (NoteStatus[InMidiNoteNumber].NumActiveVoices > 0)
217     Возвращает true
221 Возвращает false
```

<a id="sym-655482"></a>

## FFusionSampler::NoteIsOn::__anon8fa37d300302

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 203 · function

```
FFusionSampler::NoteIsOn::__anon8fa37d300302(const FPendingNoteAction& Action)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [=]
203 Возвращает Action.MidiNote == InMidiNoteNumber
```

<a id="sym-655483"></a>

## FFusionSampler::NoteOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 224 · function

```
void FFusionSampler::NoteOff(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InMidiChannel)
```

Передаёт управление NoteOn с аргументами InVoiceId, InMidiNoteNumber, kNoteOff. Сам вызов записан как отдельная инструкция.

AST · строки 224–228

```
227 Вызывает NoteOn(InVoiceId, InMidiNoteNumber, kNoteOff)
```

<a id="sym-655484"></a>

## FFusionSampler::NoteOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 230 · function

```
void FFusionSampler::NoteOffWithFrameOffset(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InMidiChannel,int32 InNumFrames)
```

Передаёт управление NoteOnWithFrameOffset с аргументами InVoiceId, InMidiNoteNumber, kNoteOff, InMidiChannel, InNumFrames. Сам вызов записан как отдельная инструкция.

AST · строки 230–234

```
233 Вызывает NoteOnWithFrameOffset(InVoiceId, InMidiNoteNumber, kNoteOff, InMidiChannel, InNumFrames)
```

<a id="sym-655485"></a>

## FFusionSampler::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 236 · function

```
void FFusionSampler::SetSpeed(float InSpeed,bool InMaintainPitch)
```

AST · строки 236–258

```
238 Объявляет — FScopeLock Lock(&GetBusLock());
239 Если (InSpeed <= Defaults::kMinRenderSpeed)
241   Вызывает UE_LOGF(LogFusionSampler, Warning, "Speed value cannot be less than %.8f. Clamping", Defaults::kMinRenderSpeed)
242   Записывает в Speed значение Defaults::kMinRenderSpeed
244 Иначе
244   Если (InSpeed > Defaults::kMaxRenderSpeed)
246     Вызывает UE_LOGF(LogFusionSampler, Warning, "Speed value cannot greater than %.2f. Clamping", Defaults::kMaxRenderSpeed)
247     Записывает в Speed значение Defaults::kMaxRenderSpeed
249   Иначе
251     Записывает в Speed значение InSpeed
255 Вызывает SetPortamentoTime(GetPortamentoTime())
257 Записывает в MaintainPitchWhenSpeedChanges значение InMaintainPitch
```

<a id="sym-655486"></a>

## FFusionSampler::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 260 · function

```
void FFusionSampler::SetTempo(float InBPM)
```

AST · строки 260–276

```
262 Если (CurrentTempoBPM == InBPM)
264   Завершает вызов без значения
267 Записывает в CurrentTempoBPM значение InBPM
269 Цикл — for (int32 LfoIdx = 0; LfoIdx < kNumLfos; ++LfoIdx)
271   Записывает в LfoSettings[LfoIdx].TempoBPM значение InBPM * Speed
272   Вызывает Lfos[LfoIdx].UseSettings(&LfoSettings[LfoIdx])
275 Вызывает UpdateVoiceLfos()
```

<a id="sym-655487"></a>

## FFusionSampler::SetQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 278 · function

```
void FFusionSampler::SetQuarterNote(float QuarterNote)
```

AST · строки 278–282

```
280 Объявляет — FScopeLock Lock(&GetBusLock());
281 Записывает в CurrentQuarterNote значение QuarterNote
```

<a id="sym-655488"></a>

## FFusionSampler::ResetNoteActions

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 284 · function

```
void FFusionSampler::ResetNoteActions(bool ClearNotes)
```

AST · строки 284–295

```
286 Объявляет — FScopeLock Lock(&GetBusLock());
288 Если (ClearNotes)
290   Вызывает PendingNoteActions.Empty(16)
291   Завершает вызов без значения
294 Вызывает PendingNoteActions.RemoveAll([](const FPendingNoteAction& Action){ return Action.FrameOffset <= 0; })
```

<a id="sym-655489"></a>

## FFusionSampler::ResetNoteActions::__anon8fa37d300402

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 294 · function

```
FFusionSampler::ResetNoteActions::__anon8fa37d300402(const FPendingNoteAction& Action)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает Action.FrameOffset <= 0
```

<a id="sym-655490"></a>

## FFusionSampler::ResetNoteStatus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 297 · function

```
void FFusionSampler::ResetNoteStatus()
```

AST · строки 297–305

```
299 Объявляет — FScopeLock Lock(&GetBusLock());
300 Цикл — for (int32 NoteIdx = 0; NoteIdx < Harmonix::Midi::Constants::GMaxNumNotes; ++NoteIdx)
302   Записывает в NoteStatus[NoteIdx].KeyedOn значение false
303   Записывает в NoteStatus[NoteIdx].NumActiveVoices значение 0
```

<a id="sym-655491"></a>

## FFusionSampler::ProcessNoteActions

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 307 · function

```
void FFusionSampler::ProcessNoteActions(int32 InNumFrames)
```

AST · строки 307–378

```
310 Если (!PendingNoteActions.Num())
312   Завершает вызов без значения
316 Объявляет — TArray<FPendingNoteAction> NoteActionsToDo;
318 Объявляет — FScopeLock Lock(&sNoteActionCritSec);
319 Перебор — for (FPendingNoteAction& Action : PendingNoteActions)
321   Если (Action.FrameOffset > 0)
323     Обновляет Action.FrameOffset операцией -= с InNumFrames
324     Если (Action.FrameOffset < 0)
326       Записывает в Action.FrameOffset значение 0
330   Если (Action.FrameOffset == 0)
332     Вызывает NoteActionsToDo.Add(Action)
335 Вызывает ResetNoteActions(false)
339 Объявляет — int32 AvailableNoteOns = MaxNumVoices;
340 Перебор — for (FPendingNoteAction& Action : NoteActionsToDo)
342   Если (Action.Velocity != kNoteIgnore && Action.FrameOffset == 0)
344     Если (Action.Velocity == kNoteOff)
346       Объявляет — TArray<uint8> NotesNeedingStopKeyzoneCheck = StopNote(Action.VoiceId, LastVelocity[Action.MidiNote]);
349       Если (Action.VoiceId == FMidiVoiceId::Any() && NotesNeedingStopKeyzoneCheck.Num())
351         Перебор — for (uint8 MidiNote : NotesNeedingStopKeyzoneCheck)
353           Если (LastVelocity[MidiNote] > 0)
355             Обновляет AvailableNoteOns операцией -= с StartNote(Action.VoiceId, MidiNote, LastVelocity[MidiNote], false, 0, 0, 0.0f)
360       Если (Action.VoiceId != FMidiVoiceId::Any() && LastVelocity[Action.MidiNote] > 0)
362         Обновляет AvailableNoteOns операцией -= с StartNote(Action.VoiceId, Action.MidiNote, LastVelocity[Action.MidiNote], false, 0, 0, 0.0f)
365       Записывает в LastVelocity[Action.MidiNote] значение 0
366       Объявляет — FScopeLock Lock(&sNoteStatusCritSec);
367       Записывает в NoteStatus[Action.MidiNote].KeyedOn значение false
369     Иначе
369       Если (AvailableNoteOns > 0)
371         Обновляет AvailableNoteOns операцией -= с StartNote(Action.VoiceId, Action.MidiNote, Action.Velocity, true, Action.EventTick, Action.TriggerTick, Action.OffsetMs)
372         Записывает в LastVelocity[Action.MidiNote] значение Action.Velocity
373         Объявляет — FScopeLock Lock(&sNoteStatusCritSec);
374         Записывает в NoteStatus[Action.MidiNote].KeyedOn значение true
```

<a id="sym-655492"></a>

## FFusionSampler::GatherMatchingKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 380 · function

```
int32 FFusionSampler::GatherMatchingKeyzones(uint8 TransposedNote,uint8 InVelocity,bool IsNoteOn,const TArray<FKeyzoneSettings> & InKeyzones,uint16 * OutMathingZones)
```

AST · строки 380–412

```
382 Объявляет — int32 OutNumMatchingZones = 0;
383 Цикл — for (int32 KeyzoneIdx = 0; KeyzoneIdx < InKeyzones.Num(); ++KeyzoneIdx)
385   Объявляет — const FKeyzoneSettings& Keyzone = InKeyzones[KeyzoneIdx];
386   Если (!Keyzone.SoundWaveData)
388     Переходит к следующей итерации — continue;
392   Если (!Keyzone.ContainsNoteAndVelocity(TransposedNote, InVelocity))
394     Переходит к следующей итерации — continue;
397   Если (Keyzone.IsNoteOnZone() != IsNoteOn)
399     Переходит к следующей итерации — continue;
403   Если ((KeyzoneSelectMode == EKeyzoneSelectMode::Random || KeyzoneSelectMode == EKeyzoneSelectMode::RandomWithRepetition) && Keyzone.RandomWeight == 0)
407     Переходит к следующей итерации — continue;
409   Записывает в OutMathingZones[OutNumMatchingZones++] значение (uint16)KeyzoneIdx
411 Возвращает OutNumMatchingZones
```

<a id="sym-655493"></a>

## FFusionSampler::StartNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 416 · function

```
int32 FFusionSampler::StartNote(FMidiVoiceId InVoiceId,uint8 InMidiNoteNumber,uint8 InVelocity,bool IsNoteOn,int32 InEventTick,int32 InTriggerTick,float InOffsetMs)
```

AST · строки 416–522

```
418 Вызывает check(InMidiNoteNumber <= Harmonix::Midi::Constants::GMaxNote)
420 Если (VoicePool == nullptr)
422   Вызывает UE_LOGF(LogFusionSampler, Warning, "Cannot \"start note \" on a sampler with no voice pool!")
423   Возвращает 0
426 Объявляет — int32 NumVoicesStarted = 0;
428 Объявляет — uint8 TransposedNote = InMidiNoteNumber + Transposition;
432 Если (FusionPatchData)
434   Объявляет — int8* LayerSelector = (IsNoteOn) ? LastStartLayerSelect : LastStopLayerSelect;
437   Объявляет — const TArray<FKeyzoneSettings>& PatchKeyzones = FusionPatchData->GetKeyzones();
438   Объявляет — uint16 MatchingZones[kMaxLayersPerNote];
439   Объявляет — int32 NumMatchingZones = GatherMatchingKeyzones(TransposedNote, InVelocity, IsNoteOn, PatchKeyzones, MatchingZones);
441   Если (NumMatchingZones != 0)
443     Если (NumMatchingZones == 1 || KeyzoneSelectMode == EKeyzoneSelectMode::Layers)
445       Цикл — for (int32 Idx = 0; Idx < NumMatchingZones; Idx++)
447         Если (TryKeyOnZone(InVoiceId, InMidiNoteNumber, TransposedNote, InVelocity, InEventTick, InTriggerTick, InOffsetMs, &PatchKeyzones[MatchingZones[Idx]]))
449           Операция — ++NumVoicesStarted
453     Иначе
455       Выбор ветви — switch (KeyzoneSelectMode)
457         Ветка EKeyzoneSelectMode::Random
458         Ветка EKeyzoneSelectMode::RandomWithRepetition
460           Вызывает check(NumMatchingZones > 1)
462           Объявляет — uint32 TriggerKeyzone = 0;
463           Объявляет — int32 ExcludedKeyzone = -1;
464           Если (KeyzoneSelectMode == EKeyzoneSelectMode::Random)
466             Записывает в ExcludedKeyzone значение LayerSelector[InMidiNoteNumber]
470           Объявляет — float TotalWeight = 0;
471           Цикл — for (int32 Idx = 0; Idx < NumMatchingZones; ++Idx)
473             Если (Idx != ExcludedKeyzone)
475               Обновляет TotalWeight операцией += с PatchKeyzones[MatchingZones[Idx]].RandomWeight
480           Объявляет — float Rnd = FMath::FRand() * TotalWeight;
481           Цикл — for (int32 Idx = 0; Idx < NumMatchingZones; ++Idx)
483             Если (Idx != ExcludedKeyzone)
486               Записывает в TriggerKeyzone значение Idx
487               Обновляет Rnd операцией -= с PatchKeyzones[MatchingZones[Idx]].RandomWeight
488               Если (Rnd < 0)
490                 Выходит из ближайшего цикла или switch — break;
495           Записывает в LayerSelector[InMidiNoteNumber] значение (int8)TriggerKeyzone
496           Если (TryKeyOnZone(InVoiceId, InMidiNoteNumber, TransposedNote, InVelocity, InEventTick, InTriggerTick, InOffsetMs, &PatchKeyzones[MatchingZones[TriggerKeyzone]]))
498             Операция — ++NumVoicesStarted
501           Выходит из ближайшего цикла или switch — break;
502         Ветка EKeyzoneSelectMode::Cycle
504           Объявляет — uint32 TriggerKeyzone = ((uint32)LayerSelector[InMidiNoteNumber] + 1) % NumMatchingZones;
505           Записывает в LayerSelector[InMidiNoteNumber] значение (int8)TriggerKeyzone
506           Если (TryKeyOnZone(InVoiceId, InMidiNoteNumber, TransposedNote, InVelocity, InEventTick, InTriggerTick, InOffsetMs, &PatchKeyzones[MatchingZones[TriggerKeyzone]]))
508             Операция — ++NumVoicesStarted
511           Выходит из ближайшего цикла или switch — break;
517 Вызывает VoicePool->FastReleaseExcessVoices()
518 Вызывает VoicePool->FastReleaseExcessVoices(this)
519 Вызывает VoiceUsage.Merge((double)ActiveVoices.Num())
521 Возвращает NumVoicesStarted
```

<a id="sym-655494"></a>

## FFusionSampler::TryKeyOnZone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 524 · function

```
bool FFusionSampler::TryKeyOnZone(FMidiVoiceId InVoiceId,uint8 InTriggeredNote,uint8 InTransposedNote,uint8 InVelocity,int32 InEventTick,int32 InTriggerTick,float InOffsetMs,const FKeyzoneSettings * InKeyzone)
```

AST · строки 524–597

```
526 Если (!ensure(VoicePool))
527   Возвращает false
529 Вызывает check(InKeyzone)
531 Объявляет — static float sVelocityNormalizer = 1.0f / 127.0f;
533 Объявляет — IStretcherAndPitchShifterFactory* PitchShifterFactory = nullptr;
534 Если (bUsePitchShifters)
536   Если (InKeyzone->TimeStretchConfig.bMaintainTime)
538     Записывает в PitchShifterFactory значение IStretcherAndPitchShifterFactory::FindBestFactory(InKeyzone->TimeStretchConfig)
545 Объявляет — FFusionVoice* Voice = VoicePool->GetFreeVoice(this, InVoiceId, InKeyzone, [this](FFusionVoice* Voice) { return RelinquishVoice(Voice); }, PitchShifterFactory);
546 Если (Voice == nullptr)
548   Вызывает UE_LOGF(LogFusionSampler, Warning, "Voice pool failed to create voice, can't play note!")
549   Возвращает false
553 Объявляет — FScopeLock Lock(&sNoteStatusCritSec);
554 Обновляет NoteStatus[InTriggeredNote].NumActiveVoices операцией += с 1
557 Вызывает ActiveVoices.AddTail(Voice)
561 Объявляет — float VelocityNorm = (float)InVelocity * sVelocityNormalizer;
563 Объявляет — float AttackGain = VelocityNorm;
564 Если (!InKeyzone->bVelocityToGain)
566   Записывает в AttackGain значение 1.0f
569 Если (GetIsPortamentoEnabled())
571   Вызывает PortamentoPitchRamper.SetTarget(InTransposedNote)
572   Если (!IsPortamentoActive)
574     Вызывает PortamentoPitchRamper.SnapToTarget()
577   Записывает в IsPortamentoActive значение true
580 Объявляет — double AttackStartPointMs = StartPointMs;
581 Обновляет AttackStartPointMs операцией += с (double)InOffsetMs
582 Если (AttackStartPointMs < 0.0)
584   Записывает в AttackStartPointMs значение 0.0
587 Вызывает Voice->SetPitchOffset(FineTuneCents)
593 Вызывает Voice->AttackWithTargetNote(InTransposedNote, AttackGain, InEventTick, InTriggerTick, AttackStartPointMs)
596 Возвращает true
```

<a id="sym-655495"></a>

## FFusionSampler::TryKeyOnZone::__anon8fa37d300502

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 545 · function

```
FFusionSampler::TryKeyOnZone::__anon8fa37d300502(FFusionVoice* Voice)
```

Лямбда AST · строки 545–545

```
545 Захват лямбды — [this]
545 Возвращает RelinquishVoice(Voice)
```

<a id="sym-655496"></a>

## FFusionSampler::StopNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 599 · function

```
TArray<uint8> FFusionSampler::StopNote(FMidiVoiceId InVoiceId,uint8 LastTriggeredVelocity)
```

AST · строки 599–635

```
601 Объявляет — TArray<uint8> MidiNotesToCheckForStopKeyzones;
603 Объявляет — FFusionVoice* Voice = nullptr;
604 Если (VoicePool == nullptr)
606   Возвращает MidiNotesToCheckForStopKeyzones
610 Цикл — for (auto Node = ActiveVoices.GetHead(); Node; Node = Node->GetNextNode())
612   Записывает в Voice значение Node->GetValue()
615   Если (Voice->GetAdsrStage() == Harmonix::Dsp::Modulators::EAdsrStage::Release || Voice->GetAdsrStage() == Harmonix::Dsp::Modulators::EAdsrStage::Idle)
618     Переходит к следующей итерации — continue;
621   Если (Voice->MatchesIDs(this, InVoiceId))
623     Вызывает MidiNotesToCheckForStopKeyzones.Add(Voice->GetTriggeredMidiNote())
625     Вызывает Voice->Release()
628     Если (PortamentoMode == EPortamentoMode::Legato)
630       Записывает в IsPortamentoActive значение false
634 Возвращает MidiNotesToCheckForStopKeyzones
```

<a id="sym-655497"></a>

## FFusionSampler::KillAllVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 637 · function

```
void FFusionSampler::KillAllVoices()
```

AST · строки 637–662

```
639 Объявляет — FScopeLock Lock(&GetBusLock());
643 Объявляет — FScopeLock NoteActionLock(&sNoteActionCritSec);
644 Вызывает ResetNoteActions(true)
647 Объявляет — FScopeLock NoteStatusLock(&sNoteStatusCritSec);
648 Вызывает ResetNoteStatus()
651 Объявляет — auto Node = ActiveVoices.GetHead();
652 Цикл с условием — while (Node)
655   Объявляет — auto NextNode = Node->GetNextNode();
656   Объявляет — FFusionVoice* Voice = Node->GetValue();
657   Вызывает Voice->Kill()
658   Записывает в Node значение NextNode
661 Вызывает ActiveVoices.Empty()
```

<a id="sym-655498"></a>

## FFusionSampler::AllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 665 · function

```
void FFusionSampler::AllNotesOff()
```

AST · строки 665–669

```
667 Объявляет — FScopeLock Lock(&GetBusLock());
668 Вызывает NoteOff(FMidiVoiceId::Any(), 0)
```

<a id="sym-655499"></a>

## FFusionSampler::AllNotesOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 671 · function

```
void FFusionSampler::AllNotesOffWithFrameOffset(int32 InNumFrames)
```

AST · строки 671–675

```
673 Объявляет — FScopeLock Lock(&GetBusLock());
674 Вызывает NoteOffWithFrameOffset(FMidiVoiceId::Any(), 0, 0, InNumFrames)
```

<a id="sym-655500"></a>

## FFusionSampler::SetPatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 677 · function

```
void FFusionSampler::SetPatch(FFusionPatchDataProxy::NodePtr PatchData)
```

AST · строки 677–698

```
679 Если (PatchData == FusionPatchData)
681   Завершает вызов без значения
684 Объявляет — FScopeLock Lock(&GetBusLock());
686 Если (FusionPatchData)
688   Вызывает FusionPatchData->DisconnectSampler(this)
691 Записывает в FusionPatchData значение PatchData
693 Если (FusionPatchData)
695   Вызывает FusionPatchData->ConnectSampler(this)
696   Вызывает ApplyPatchSettings()
```

<a id="sym-655501"></a>

## FFusionSampler::ApplyPatchSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 700 · function

```
void FFusionSampler::ApplyPatchSettings()
```

AST · строки 700–753

```
702 Вызывает check(FusionPatchData)
703 Объявляет — const FFusionPatchSettings& Settings = FusionPatchData->GetSettings();
704 Вызывает SetTrimVolume(Settings.VolumeDb)
705 Вызывает SetMinPitchBendCents(Settings.DownPitchBendCents)
706 Вызывает SetMaxPitchBendCents(Settings.UpPitchBendCents)
707 Вызывает SetMaxNumVoices(Settings.MaxVoices)
708 Вызывает SetStartPointMs(Settings.StartPointOffsetMs)
709 Вызывает SetFineTuneCents(Settings.FineTuneCents)
710 Вызывает SetPan(Settings.PannerDetails)
711 Записывает в KeyzoneSelectMode значение Settings.KeyzoneSelectMode
713 Вызывает AdsrVolumeSettings.CopySettings(Settings.Adsr[0])
714 Вызывает AdsrVolumeSettings.CopyCurveTables(Settings.Adsr[0])
716 Вызывает AdsrAssignableSettings.CopySettings(Settings.Adsr[1])
717 Вызывает AdsrAssignableSettings.CopyCurveTables(Settings.Adsr[1])
722 Записывает в FilterSettings значение Settings.Filter
728 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
730   Вызывает LfoSettings[Idx].CopySettings(Settings.Lfo[Idx])
733 Цикл — for (int32 Idx = 0; Idx < kNumModulators; ++Idx)
735   Записывает в RandomizerSettings[Idx] значение Settings.Randomizer[Idx]
738 Цикл — for (int32 Idx = 0; Idx < kNumModulators; ++Idx)
740   Записывает в VelocityModulatorSettings[Idx] значение Settings.VelocityModulator[Idx]
747 Объявляет — const FPortamentoSettings& Portamento = Settings.Portamento;
748 Вызывает SetIsPortamentoEnabled(Portamento.IsEnabled)
749 Вызывает SetPortamentoMode(Portamento.Mode)
750 Вызывает SetPortamentoTime(Portamento.Seconds)
```

<a id="sym-655502"></a>

## FFusionSampler::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 755 · function

```
void FFusionSampler::Prepare(float InSampleRateHz,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer)
```

AST · строки 755–760

```
757 Вызывает FMusicalAudioBus::Prepare(1.0f, InChannelLayout, InMaxSamples, bInAllocateBuffer)
758 Вызывает SetSpeed(1.0f)
759 Вызывает SetSampleRate(InSampleRateHz)
```

<a id="sym-655503"></a>

## FFusionSampler::SetGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 762 · function

```
void FFusionSampler::SetGainTable(const FGainTable * InGainTable)
```

Выполняет присваивание GainTable из InGainTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 762–765

```
764 Записывает в GainTable значение InGainTable
```

<a id="sym-655504"></a>

## FFusionSampler::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 767 · function

```
void FFusionSampler::SetSampleRate(float InSampleRateHz)
```

AST · строки 767–798

```
769 Если ((float)GetSamplesPerSecond() == InSampleRateHz)
770   Завершает вызов без значения
773 Вызывает FMusicalAudioBus::SetSampleRate(InSampleRateHz)
775 Записывает в RampCallRateHz значение InSampleRateHz / (float)FMusicalAudioBus::GetMaxFramesPerProcessCall()
777 Вызывает ExpressionGainRamper.SetRampTimeMs(RampCallRateHz, AudioRendering::kMicroFadeMs)
778 Вызывает ExpressionGainRamper.SnapToTarget()
780 Вызывает MidiChannelGainRamper.SetRampTimeMs(RampCallRateHz, AudioRendering::kMicroFadeMs)
781 Вызывает MidiChannelGainRamper.SnapToTarget()
783 Вызывает MidiChannelMuteGainRamper.SetRampTimeMs(RampCallRateHz, AudioRendering::kMicroFadeMs)
784 Вызывает MidiChannelMuteGainRamper.SetTarget(MidiChannelMuted ? 0.0f : 1.0f)
785 Вызывает MidiChannelMuteGainRamper.SnapToTarget()
787 Вызывает PitchBendRamper.SetRampTimeMs(RampCallRateHz, 5.0f)
788 Вызывает PitchBendRamper.SetTarget(0.0f)
789 Вызывает PitchBendRamper.SnapToTarget()
791 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
793   Вызывает Lfos[Idx].Prepare(InSampleRateHz)
794   Вызывает Lfos[Idx].UseSettings(&LfoSettings[Idx])
797 Вызывает SetPortamentoTime(GetPortamentoTime())
```

<a id="sym-655505"></a>

## FFusionSampler::ResetInstrumentStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 800 · function

```
void FFusionSampler::ResetInstrumentStateImpl()
```

AST · строки 800–817

```
803 Вызывает SetMidiChannelGain(1.0, AudioRendering::kMicroFadeSec)
804 Вызывает SetMidiExpressionGain(1.0, AudioRendering::kMicroFadeSec)
805 Вызывает SetMidiChannelMute(false)
807 Записывает в Speed значение 1.0f
808 Записывает в CurrentQuarterNote значение 0.0f
809 Записывает в CurrentTempoBPM значение 120.0f
810 Записывает в RawPitchMultiplier значение 1.0f
811 Записывает в Transposition значение 0
812 Цикл — for (int32 Idx = 0; Idx < kMaxSubstreams; ++Idx)
814   Записывает в SubstreamGain[Idx] значение 1.0f
```

<a id="sym-655506"></a>

## FFusionSampler::ResetMidiStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 819 · function

```
void FFusionSampler::ResetMidiStateImpl()
```

AST · строки 819–823

```
821 Вызывает AllNotesOff()
822 Вызывает SetPitchBend(0.0f)
```

<a id="sym-655507"></a>

## FFusionSampler::ResetPatchRelatedState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 825 · function

```
void FFusionSampler::ResetPatchRelatedState()
```

AST · строки 825–886

```
827 Объявляет — FScopeLock Lock(&GetBusLock());
829 Вызывает ResetNoteActions(true)
831 Вызывает PanSettings.Reset()
833 Вызывает SetTrimVolume(Defaults::kVolumeDb)
834 Вызывает SetMidiExpressionGain(1.0f)
836 Вызывает SetPitchBend(0.0f)
837 Вызывает PitchBendRamper.SnapToTarget()
838 Вызывает SetMaxPitchBendCents(Defaults::kMaxPitchBend)
839 Вызывает SetMinPitchBendCents(Defaults::kMinPitchBend)
841 Вызывает FilterSettings.ResetToDefaults()
845 Вызывает AdsrVolumeSettings.ResetToDefaults()
846 Записывает в AdsrVolumeSettings.IsEnabled значение true
847 Записывает в AdsrVolumeSettings.Target значение EAdsrTarget::Volume
849 Вызывает AdsrAssignableSettings.ResetToDefaults()
850 Записывает в AdsrAssignableSettings.IsEnabled значение false
851 Записывает в AdsrAssignableSettings.Target значение EAdsrTarget::FilterFreq
854 Вызывает LfoSettings[0].ResetToDefaults()
855 Записывает в LfoSettings[0].Target значение ELfoTarget::Pan
857 Вызывает LfoSettings[1].ResetToDefaults()
858 Записывает в LfoSettings[1].Target значение ELfoTarget::Pitch
861 Цикл — for (uint8 ModulatorIdx = 0; ModulatorIdx < (uint8)EModulatorTarget::Num; ++ModulatorIdx)
863   Записывает в RandomizerSettings[ModulatorIdx] значение {}
867 Цикл — for (int32 ModulatorIdx = 0; ModulatorIdx < kNumModulators; ++ModulatorIdx)
869   Записывает в VelocityModulatorSettings[ModulatorIdx] значение {}
872 Записывает в MaxNumVoices значение Defaults::kMaxNumVoices
874 Вызывает SetIsPortamentoEnabled(false)
875 Вызывает PortamentoPitchRamper.SnapTo(60)
876 Вызывает SetPortamentoMode(EPortamentoMode::Legato)
877 Вызывает SetPortamentoTime(Defaults::kPortamentoTimeMs / 1000.0f)
879 Вызывает FMemory::Memset(LastStartLayerSelect, -1, sizeof(int8) * Harmonix::Midi::Constants::GMaxNumNotes)
880 Вызывает FMemory::Memset(LastStopLayerSelect, -1, sizeof(int8) * Harmonix::Midi::Constants::GMaxNumNotes)
881 Вызывает FMemory::Memset(LastVelocity, 0, sizeof(int8) * Harmonix::Midi::Constants::GMaxNumNotes)
883 Записывает в TimeStretchEnvelopeOverride значение -1
885 Вызывает SetPatch(nullptr)
```

<a id="sym-655508"></a>

## FFusionSampler::GetMaxNumVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 888 · function

```
int32 FFusionSampler::GetMaxNumVoices() const
```

AST · строки 888–896

```
890 Если (GetIsPortamentoEnabled())
892   Возвращает 1
895 Возвращает MaxNumVoices
```

<a id="sym-655509"></a>

## FFusionSampler::SetMaxNumVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 898 · function

```
void FFusionSampler::SetMaxNumVoices(int32 Num)
```

AST · строки 898–903

```
900 Объявляет — FScopeLock Lock(&GetBusLock());
902 Записывает в MaxNumVoices значение Num
```

<a id="sym-655510"></a>

## FFusionSampler::RelinquishVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 905 · function

```
bool FFusionSampler::RelinquishVoice(FFusionVoice * InVoice)
```

AST · строки 905–922

```
907 Объявляет — FScopeLock Lock(&GetBusLock());
909 Вызывает check(InVoice)
911 Объявляет — uint32 NoteNumber = InVoice->GetTargetMidiNote();
913 Если (auto Node = ActiveVoices.FindNode(InVoice))
915   Вызывает ActiveVoices.RemoveNode(Node)
916   Объявляет — FScopeLock LockNoteStatus(&sNoteStatusCritSec);
917   Обновляет NoteStatus[NoteNumber].NumActiveVoices операцией -= с 1
918   Возвращает true
921 Возвращает false
```

<a id="sym-655511"></a>

## FFusionSampler::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 928 · function

```
int32 FFusionSampler::GetNumVoicesInUse(FFusionVoice ** VoiceArray) const
```

AST · строки 928–942

```
933 Объявляет — FScopeLock Lock(&const_cast<FFusionSampler*>(this)->GetBusLock());
935 Объявляет — int32 OutNum = 0;
936 Цикл — for (auto Node = ActiveVoices.GetHead(); Node; Node = Node->GetNextNode())
938   Записывает в VoiceArray[OutNum] значение Node->GetValue()
939   Операция — ++OutNum
941 Возвращает OutNum
```

<a id="sym-655512"></a>

## FFusionSampler::SetIsPortamentoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 944 · function

```
void FFusionSampler::SetIsPortamentoEnabled(bool InEnabled)
```

AST · строки 944–948

```
946 Объявляет — FScopeLock Lock(&GetBusLock());
947 Записывает в IsPortamentoEnabled значение InEnabled
```

<a id="sym-655513"></a>

## FFusionSampler::SetPortamentoMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 950 · function

```
void FFusionSampler::SetPortamentoMode(EPortamentoMode InMode)
```

AST · строки 950–954

```
952 Объявляет — FScopeLock Lock(&GetBusLock());
953 Записывает в PortamentoMode значение InMode
```

<a id="sym-655514"></a>

## FFusionSampler::GetPortamentoMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 956 · function

```
EPortamentoMode FFusionSampler::GetPortamentoMode() const
```

AST · строки 956–959

```
958 Возвращает PortamentoMode
```

<a id="sym-655515"></a>

## FFusionSampler::SetPortamentoTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 961 · function

```
void FFusionSampler::SetPortamentoTime(float InTimeSec)
```

AST · строки 961–966

```
963 Объявляет — FScopeLock Lock(&GetBusLock());
964 Записывает в PortamentoTimeMs значение InTimeSec * 1000.0f
965 Вызывает PortamentoPitchRamper.SetRampTimeMs(RampCallRateHz, PortamentoTimeMs / Speed)
```

<a id="sym-655516"></a>

## FFusionSampler::GetPortamentoTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 968 · function

```
float FFusionSampler::GetPortamentoTime() const
```

AST · строки 968–971

```
970 Возвращает PortamentoTimeMs * 0.001f
```

<a id="sym-655517"></a>

## FFusionSampler::GetCurrentPortamentoPitch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 973 · function

```
float FFusionSampler::GetCurrentPortamentoPitch() const
```

Возвращает результат PortamentoPitchRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает PortamentoPitchRamper.GetCurrent()
```

<a id="sym-655518"></a>

## FFusionSampler::GetPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 978 · function

```
const FPannerDetails & FFusionSampler::GetPan() const
```

Границы Ctags · строки 978–981

```
980 Возвращает PanSettings
```

<a id="sym-655519"></a>

## FFusionSampler::SetPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 983 · function

```
void FFusionSampler::SetPan(const FPannerDetails & InPannerDetails)
```

AST · строки 983–987

```
985 Объявляет — FScopeLock Lock(&GetBusLock());
986 Записывает в PanSettings значение InPannerDetails
```

<a id="sym-655520"></a>

## FFusionSampler::SetFineTuneCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 989 · function

```
void FFusionSampler::SetFineTuneCents(float InCents)
```

AST · строки 989–999

```
991 Объявляет — FScopeLock Lock(&GetBusLock());
992 Записывает в FineTuneCents значение InCents
993 Цикл — for (auto Node = ActiveVoices.GetHead(); Node; Node = Node->GetNextNode())
995   Объявляет — FFusionVoice* Voice = Node->GetValue();
996   Вызывает check(Voice)
997   Вызывает Voice->SetPitchOffset(FineTuneCents)
```

<a id="sym-655521"></a>

## FFusionSampler::GetFineTuneCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1001 · function

```
float FFusionSampler::GetFineTuneCents() const
```

AST · строки 1001–1004

```
1003 Возвращает FineTuneCents
```

<a id="sym-655522"></a>

## FFusionSampler::GetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1006 · function

```
float FFusionSampler::GetPitchBend(int8 InMidiChannel) const
```

Возвращает результат PitchBendRamper.GetTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1010

```
1009 Возвращает PitchBendRamper.GetTarget()
```

<a id="sym-655523"></a>

## FFusionSampler::SetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1012 · function

```
void FFusionSampler::SetPitchBend(float Value,int8 InMidiChannel)
```

AST · строки 1012–1018

```
1014 Объявляет — FScopeLock Lock(&GetBusLock());
1016 Вызывает check((- 1.0f <= Value) & (Value <= 1.0f))
1017 Вызывает PitchBendRamper.SetTarget(Value)
```

<a id="sym-655524"></a>

## FFusionSampler::GetMinPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1020 · function

```
float FFusionSampler::GetMinPitchBendCents() const
```

AST · строки 1020–1023

```
1022 Возвращает MinPitchBendCents
```

<a id="sym-655525"></a>

## FFusionSampler::SetMinPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1025 · function

```
void FFusionSampler::SetMinPitchBendCents(float Value)
```

AST · строки 1025–1030

```
1027 Объявляет — FScopeLock Lock(&GetBusLock());
1028 Записывает в MinPitchBendCents значение Value
1029 Вызывает UpdatePitchBendFactor()
```

<a id="sym-655526"></a>

## FFusionSampler::GetMaxPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1032 · function

```
float FFusionSampler::GetMaxPitchBendCents() const
```

AST · строки 1032–1035

```
1034 Возвращает MaxPitchBendCents
```

<a id="sym-655527"></a>

## FFusionSampler::SetMaxPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1037 · function

```
void FFusionSampler::SetMaxPitchBendCents(float Value)
```

AST · строки 1037–1044

```
1041 Объявляет — FScopeLock Lock(&GetBusLock());
1042 Записывает в MaxPitchBendCents значение Value
1043 Вызывает UpdatePitchBendFactor()
```

<a id="sym-655528"></a>

## FFusionSampler::GetPitchBendFactor

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1048 · function

```
float FFusionSampler::GetPitchBendFactor() const
```

AST · строки 1048–1051

```
1050 Возвращает PitchBendFactor
```

<a id="sym-655529"></a>

## FFusionSampler::UpdatePitchBendFactor

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1053 · function

```
void FFusionSampler::UpdatePitchBendFactor()
```

AST · строки 1053–1069

```
1055 Объявляет — FScopeLock Lock(&GetBusLock());
1056 Объявляет — float bend = GetRampedPitchBend();
1057 Объявляет — float Cents = 0.0f;
1058 Если (bend > 0.0f)
1060   Записывает в Cents значение bend * MaxPitchBendCents
1062 Иначе
1064   Записывает в Cents значение -bend * MinPitchBendCents
1067 Обновляет Cents операцией += с ExtraPitchBend * 100
1068 Записывает в PitchBendFactor значение FMath::Pow(2.0f, Cents * HarmonixDsp::kOctavesPerCent)
```

<a id="sym-655530"></a>

## FFusionSampler::SetExtraPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1071 · function

```
void FFusionSampler::SetExtraPitchBend(float InSemitones,int8 InChannel)
```

Выполняет присваивание ExtraPitchBend из InSemitones. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1071–1075

```
1074 Записывает в ExtraPitchBend значение InSemitones
```

<a id="sym-655531"></a>

## FFusionSampler::SetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1077 · function

```
void FFusionSampler::SetMidiChannelVolume(float InVolume,float InSeconds,int8 InChannel)
```

AST · строки 1077–1089

```
1079 Объявляет — FScopeLock Lock(&GetBusLock());
1080 Записывает в MidiChannelVolume значение InVolume
1081 Объявляет — float gain = HarmonixDsp::DBToLinear(MidiChannelVolume);
1082 Объявляет — float ms = InSeconds * 1000.0f;
1083 Если (ms < AudioRendering::kMicroFadeMs)
1085   Записывает в ms значение AudioRendering::kMicroFadeMs
1087 Вызывает MidiChannelGainRamper.SetRampTimeMs(RampCallRateHz, ms)
1088 Вызывает MidiChannelGainRamper.SetTarget(gain)
```

<a id="sym-655532"></a>

## FFusionSampler::GetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1091 · function

```
float FFusionSampler::GetMidiChannelVolume(int8 InMidiChannel) const
```

AST · строки 1091–1096

```
1093 Объявляет — float gain = MidiChannelGainRamper.GetCurrent();
1094 Объявляет — float db = HarmonixDsp::LinearToDB(gain);
1095 Возвращает db
```

<a id="sym-655533"></a>

## FFusionSampler::SetMidiExpressionGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1098 · function

```
void FFusionSampler::SetMidiExpressionGain(float gain,float seconds,int8 InMidiChannel)
```

AST · строки 1098–1107

```
1100 Объявляет — FScopeLock Lock(&GetBusLock());
1101 Объявляет — float ms = seconds * 1000.0f;
1102 Если (ms < AudioRendering::kMicroFadeMs)
1103   Записывает в ms значение AudioRendering::kMicroFadeMs
1104 Записывает в ExpressionGain значение gain
1105 Вызывает ExpressionGainRamper.SetRampTimeMs(RampCallRateHz, ms)
1106 Вызывает ExpressionGainRamper.SetTarget(ExpressionGain)
```

<a id="sym-655534"></a>

## FFusionSampler::SetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1109 · function

```
void FFusionSampler::SetMidiChannelGain(float gain,float seconds,int8 InMidiChannel)
```

AST · строки 1109–1118

```
1111 Объявляет — FScopeLock Lock(&GetBusLock());
1112 Записывает в MidiChannelVolume значение HarmonixDsp::LinearToDB(gain)
1113 Объявляет — float ms = seconds * 1000.0f;
1114 Если (ms < AudioRendering::kMicroFadeMs)
1115   Записывает в ms значение AudioRendering::kMicroFadeMs
1116 Вызывает MidiChannelGainRamper.SetRampTimeMs(RampCallRateHz, ms)
1117 Вызывает MidiChannelGainRamper.SetTarget(gain)
```

<a id="sym-655535"></a>

## FFusionSampler::GetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1120 · function

```
float FFusionSampler::GetMidiChannelGain(int8 InMidiChannel) const
```

Возвращает результат MidiChannelGainRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1123

```
1122 Возвращает MidiChannelGainRamper.GetCurrent()
```

<a id="sym-655536"></a>

## FFusionSampler::SetMidiChannelMute

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1125 · function

```
void FFusionSampler::SetMidiChannelMute(bool InMute,int8 InMidiChannel)
```

AST · строки 1125–1139

```
1127 Если (InMute == MidiChannelMuted)
1127   Завершает вызов без значения
1129 Объявляет — FScopeLock Lock(&GetBusLock());
1130 Записывает в MidiChannelMuted значение InMute
1131 Если (InMute)
1133   Вызывает MidiChannelMuteGainRamper.SetTarget(0.0)
1135 Иначе
1137   Вызывает MidiChannelMuteGainRamper.SetTarget(1.0)
```

<a id="sym-655537"></a>

## FFusionSampler::GetTrimVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1141 · function

```
float FFusionSampler::GetTrimVolume() const
```

AST · строки 1141–1144

```
1143 Возвращает TrimVolume
```

<a id="sym-655538"></a>

## FFusionSampler::SetTrimVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1146 · function

```
void FFusionSampler::SetTrimVolume(float InVolume)
```

AST · строки 1146–1151

```
1148 Объявляет — FScopeLock Lock(&GetBusLock());
1149 Записывает в TrimVolume значение InVolume
1150 Записывает в TrimGain значение HarmonixDsp::DBToLinear(TrimVolume)
```

<a id="sym-655539"></a>

## FFusionSampler::GetTrimGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1153 · function

```
float FFusionSampler::GetTrimGain() const
```

AST · строки 1153–1156

```
1155 Возвращает TrimGain
```

<a id="sym-655540"></a>

## FFusionSampler::SetStartPointMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1158 · function

```
void FFusionSampler::SetStartPointMs(float InStartPointOffsetMs)
```

AST · строки 1158–1162

```
1160 Объявляет — FScopeLock Lock(&GetBusLock());
1161 Записывает в StartPointMs значение InStartPointOffsetMs
```

<a id="sym-655541"></a>

## FFusionSampler::GetStartPointMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1164 · function

```
float FFusionSampler::GetStartPointMs() const
```

AST · строки 1164–1167

```
1166 Возвращает StartPointMs
```

<a id="sym-655542"></a>

## FFusionSampler::PrepareToProcess

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1169 · function

```
void FFusionSampler::PrepareToProcess(uint32 InNumSamples)
```

AST · строки 1169–1179

```
1171 Вызывает ExpressionGainRamper.Ramp()
1172 Вызывает PortamentoPitchRamper.Ramp()
1173 Вызывает UpdatePitchBendFactor()
1175 Цикл — for (int32 LfoIdx = 0; LfoIdx < kNumLfos; ++LfoIdx)
1177   Вызывает Lfos[LfoIdx].Advance(static_cast<uint32_t>(InNumSamples * Speed))
```

<a id="sym-655543"></a>

## FFusionSampler::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1181 · function

```
void FFusionSampler::Process(uint32 InSliceIdx,uint32 InSubSliceIdx,TAudioBuffer<float> & Output)
```

AST · строки 1181–1249

```
1183 Объявляет — FScopeLock Lock(&GetBusLock());
1185 Вызывает CallPreProcessCallbacks((int32)Output.GetLengthInFrames(), (float)GetSamplesPerSecond(), -1, -1, true)
1189 Вызывает MidiChannelGainRamper.Ramp()
1190 Вызывает MidiChannelMuteGainRamper.Ramp()
1191 Вызывает PitchBendRamper.Ramp()
1193 Вызывает Output.SetIsSilent(true)
1195 Вызывает ProcessNoteActions(Output.GetMaxNumFrames())
1198 Если (ActiveVoices.Num() == 0)
1200   Вызывает VoiceUsage.Merge(0.0)
1201   Вызывает Output.FillData(0)
1202   Завершает вызов без значения
1208 Объявляет — uint32 NumChannels = Output.GetMaxNumChannels();
1209 Объявляет — uint32 NumSamplesToProcess = Output.GetMaxNumFrames();
1210 Вызывает checkSlow(NumChannels <= kScratchBufferChannels)
1211 Вызывает checkSlow(NumSamplesToProcess <= kScratchBufferFrames)
1213 Если (!VoicePool)
1215   Завершает вызов без значения
1218 Вызывает Output.ZeroData()
1221 Вызывает PrepareToProcess(NumSamplesToProcess)
1223 Цикл — for (auto Node = ActiveVoices.GetHead(); Node;)
1225   Объявляет — FFusionVoice* Voice = Node->GetValue();
1226   Вызывает check(Voice)
1229   Записывает в Node значение Node->GetNextNode()
1233   Объявляет — uint32 NumSamplesProduced = Voice->Process(InSliceIdx, InSubSliceIdx, VoiceWorkBufferChannels, NumChannels, NumSamplesToProcess, Speed, CurrentTempoBPM, MaintainPitchWhenSpeedChanges);
1235   Если (NumSamplesProduced > 0)
1238     Вызывает Output.Accumulate(VoiceWorkBufferChannels, NumChannels, NumSamplesToProcess)
1245 Если (PortamentoMode == EPortamentoMode::Legato && ActiveVoices.Num() == 0)
1247   Записывает в IsPortamentoActive значение false
```

<a id="sym-655544"></a>

## FFusionSampler::GetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1251 · function

```
void FFusionSampler::GetController(Harmonix::Midi::Constants::EControllerID InController,int8 & Msb,int8 & Lsb,int8 InMidiChannel) const
```

AST · строки 1251–1451

```
1255 Объявляет — float Min;
1256 Объявляет — float Max;
1257 Объявляет — float Range;
1260 Объявляет — float ValueF;
1262 Записывает в Lsb значение 0
1264 Объявляет — float ValueP;
1266 Объявляет — using namespace Harmonix::Midi::Constants;
1268 Выбор ветви — switch (InController)
1270   Ветка EControllerID::BankSelection
1272     Выходит из ближайшего цикла или switch — break;
1275   Ветка EControllerID::Volume
1277     Объявляет — float Exp = HarmonixDsp::DBToMidiLinear(MidiChannelVolume);
1278     Записывает в Msb значение (int8)(Exp * 127.0f)
1279     Выходит из ближайшего цикла или switch — break;
1282   Ветка EControllerID::Expression
1284     Объявляет — float Exp = HarmonixDsp::LinearToDB(ExpressionGain);
1285     Записывает в Exp значение HarmonixDsp::DBToMidiLinear(Exp)
1286     Записывает в Msb значение (int8)(Exp * 127.0f)
1287     Выходит из ближайшего цикла или switch — break;
1289   Ветка EControllerID::PanRight
1291     Записывает в Msb значение (int8)((PanSettings.Detail.Pan + 1.0f) * 64.0f)
1292     Выходит из ближайшего цикла или switch — break;
1294   Ветка EControllerID::Release
1296     Записывает в Min значение 0.005f
1297     Записывает в Max значение 2.000f
1298     Записывает в Range значение Max - Min
1299     Записывает в ValueP значение AdsrVolumeSettings.ReleaseTime
1300     Записывает в ValueF значение ((ValueP - Min) / Range)
1301     Записывает в Msb значение (int8)(ValueF * 127.0f)
1302     Выходит из ближайшего цикла или switch — break;
1305   Ветка EControllerID::Attack
1307     Записывает в Min значение 0.005f
1308     Записывает в Max значение 2.000f
1309     Записывает в Range значение Max - Min
1310     Записывает в ValueP значение AdsrVolumeSettings.AttackTime
1311     Записывает в ValueF значение ((ValueP - Min) / Range)
1312     Записывает в Msb значение (int8)(ValueF * 127.0f)
1313     Выходит из ближайшего цикла или switch — break;
1316   Ветка EControllerID::PortamentoSwitch
1318     Записывает в Msb значение GetIsPortamentoEnabled() ? 127 : 0
1319     Выходит из ближайшего цикла или switch — break;
1322   Ветка EControllerID::PortamentoTime
1324     Записывает в Msb значение (int8)(gPortamentoTimeInterp.InverseClamped(PortamentoTimeMs) * 127.0f)
1325     Выходит из ближайшего цикла или switch — break;
1328   Ветка EControllerID::FilterFrequency
1330     Записывает в Msb значение (int8)(gFreqInterp.InverseClamped(FilterSettings.Freq) * 127.0f)
1331     Выходит из ближайшего цикла или switch — break;
1334   Ветка EControllerID::FilterQ
1336     Записывает в Msb значение (int8)(gFilterQInterp.InverseClamped(FilterSettings.Q) * 127.0f)
1337     Выходит из ближайшего цикла или switch — break;
1340   Ветка EControllerID::CoarsePitchBend
1342     Записывает в Msb значение (int8)(GetPitchBend() * 127.0f)
1343     Выходит из ближайшего цикла или switch — break;
1346   Ветка EControllerID::SampleStartTime
1348     Записывает в Msb значение (int8)(gStartPointTimeInterp.InverseClamped(GetStartPointMs()) * 127.0f)
1349     Выходит из ближайшего цикла или switch — break;
1352   Ветка EControllerID::LFO0Frequency
1353   Ветка EControllerID::LFO1Frequency
1355     Объявляет — int32 LfoIdx = (InController == EControllerID::LFO1Frequency);
1357     Объявляет — float Freq = LfoSettings[LfoIdx].Freq;
1358     Записывает в Msb значение (int8)(gLfoFreqInterp.InverseClamped(Freq) * 127.0f)
1359     Выходит из ближайшего цикла или switch — break;
1362   Ветка EControllerID::LFO0Depth
1363   Ветка EControllerID::LFO1Depth
1365     Объявляет — int32 LfoIdx = (InController == EControllerID::LFO1Depth);
1367     Записывает в Msb значение (int8)(LfoSettings[LfoIdx].Depth * 127.0f)
1368     Выходит из ближайшего цикла или switch — break;
1371   Ветка EControllerID::BitCrushWetMix
1373     Выходит из ближайшего цикла или switch — break;
1376   Ветка EControllerID::BitCrushLevel
1378     Выходит из ближайшего цикла или switch — break;
1381   Ветка EControllerID::BitCrushSampleHold
1383     Выходит из ближайшего цикла или switch — break;
1386   Ветка EControllerID::DelayTime
1388     Выходит из ближайшего цикла или switch — break;
1391   Ветка EControllerID::DelayDryGain
1393     Выходит из ближайшего цикла или switch — break;
1396   Ветка EControllerID::DelayWetGain
1398     Выходит из ближайшего цикла или switch — break;
1401   Ветка EControllerID::DelayFeedback
1403     Выходит из ближайшего цикла или switch — break;
1405   Ветка EControllerID::DelayEQEnabled
1407     Выходит из ближайшего цикла или switch — break;
1409   Ветка EControllerID::DelayEQType
1411     Выходит из ближайшего цикла или switch — break;
1413   Ветка EControllerID::DelayEQFreq
1415     Выходит из ближайшего цикла или switch — break;
1417   Ветка EControllerID::DelayEQQ
1419     Выходит из ближайшего цикла или switch — break;
1421   Ветка EControllerID::DelayLFOEnabled
1423     Выходит из ближайшего цикла или switch — break;
1425   Ветка EControllerID::DelayLFOBeatSync
1427     Выходит из ближайшего цикла или switch — break;
1429   Ветка EControllerID::DelayLFORate
1431     Выходит из ближайшего цикла или switch — break;
1433   Ветка EControllerID::DelayLFODepth
1435     Выходит из ближайшего цикла или switch — break;
1437   Ветка EControllerID::DelayStereoType
1439     Выходит из ближайшего цикла или switch — break;
1441   Ветка EControllerID::DelayPanLeft
1443     Выходит из ближайшего цикла или switch — break;
1445   Ветка EControllerID::DelayPanRight
1448   Ветка default
1449     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655545"></a>

## FFusionSampler::SetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1453 · function

```
void FFusionSampler::SetController(Harmonix::Midi::Constants::EControllerID InController,float InValue)
```

AST · строки 1453–1672

```
1455 Объявляет — FScopeLock Lock(&GetBusLock());
1458 Объявляет — using namespace Harmonix::Midi::Constants;
1460 Выбор ветви — switch (InController)
1462   Ветка EControllerID::BankSelection
1467     Выходит из ближайшего цикла или switch — break;
1469   Ветка EControllerID::Volume
1471     Вызывает SetMidiChannelVolume(InValue)
1472     Выходит из ближайшего цикла или switch — break;
1474   Ветка EControllerID::Expression
1476     Вызывает SetMidiExpressionGain(InValue)
1477     Выходит из ближайшего цикла или switch — break;
1479   Ветка EControllerID::PanRight
1481     Записывает в PanSettings.Detail.Pan значение InValue
1482     Выходит из ближайшего цикла или switch — break;
1484   Ветка EControllerID::Release
1486     Записывает в AdsrVolumeSettings.ReleaseTime значение InValue
1487     Вызывает AdsrVolumeSettings.BuildReleaseTable()
1488     Выходит из ближайшего цикла или switch — break;
1490   Ветка EControllerID::Attack
1492     Записывает в AdsrVolumeSettings.AttackTime значение InValue
1493     Вызывает AdsrVolumeSettings.BuildAttackTable()
1494     Выходит из ближайшего цикла или switch — break;
1496   Ветка EControllerID::PortamentoSwitch
1498     Вызывает SetIsPortamentoEnabled(InValue > 0.0f)
1499     Выходит из ближайшего цикла или switch — break;
1501   Ветка EControllerID::PortamentoTime
1503     Вызывает SetPortamentoTime(gPortamentoTimeInterp.EvalClamped(InValue) / 1000)
1504     Выходит из ближайшего цикла или switch — break;
1506   Ветка EControllerID::FilterFrequency
1508     Записывает в FilterSettings.Freq значение gFreqInterp.EvalClamped(InValue)
1509     Выходит из ближайшего цикла или switch — break;
1511   Ветка EControllerID::FilterQ
1513     Записывает в FilterSettings.Q значение gFilterQInterp.EvalClamped(InValue)
1514     Выходит из ближайшего цикла или switch — break;
1516   Ветка EControllerID::CoarsePitchBend
1518     Вызывает SetPitchBend(InValue)
1519     Выходит из ближайшего цикла или switch — break;
1521   Ветка EControllerID::SampleStartTime
1523     Вызывает SetStartPointMs(gStartPointTimeInterp.EvalClamped(InValue))
1524     Выходит из ближайшего цикла или switch — break;
1526   Ветка EControllerID::LFO0Frequency
1527   Ветка EControllerID::LFO1Frequency
1529     Объявляет — int32 LfoIdx = (InController == EControllerID::LFO1Frequency);
1531     Если (LfoSettings[LfoIdx].Freq != InValue)
1533       Записывает в LfoSettings[LfoIdx].Freq значение InValue
1534       Вызывает Lfos[LfoIdx].UseSettings(&LfoSettings[LfoIdx])
1535       Вызывает UpdateVoiceLfos()
1537     Выходит из ближайшего цикла или switch — break;
1539   Ветка EControllerID::LFO0Depth
1540   Ветка EControllerID::LFO1Depth
1542     Объявляет — int32 LfoIdx = (InController == EControllerID::LFO1Depth);
1543     Если (LfoSettings[LfoIdx].Depth != InValue)
1545       Записывает в LfoSettings[LfoIdx].Depth значение InValue
1546       Вызывает Lfos[LfoIdx].UseSettings(&LfoSettings[LfoIdx])
1547       Вызывает UpdateVoiceLfos()
1549     Выходит из ближайшего цикла или switch — break;
1551   Ветка EControllerID::BitCrushWetMix
1553     Выходит из ближайшего цикла или switch — break;
1555   Ветка EControllerID::BitCrushLevel
1557     Выходит из ближайшего цикла или switch — break;
1559   Ветка EControllerID::BitCrushSampleHold
1561     Выходит из ближайшего цикла или switch — break;
1563   Ветка EControllerID::DelayTime
1565     Выходит из ближайшего цикла или switch — break;
1567   Ветка EControllerID::DelayDryGain
1569     Выходит из ближайшего цикла или switch — break;
1571   Ветка EControllerID::DelayWetGain
1573     Выходит из ближайшего цикла или switch — break;
1575   Ветка EControllerID::DelayFeedback
1577     Выходит из ближайшего цикла или switch — break;
1579   Ветка EControllerID::DelayEQEnabled
1581     Выходит из ближайшего цикла или switch — break;
1583   Ветка EControllerID::DelayEQType
1585     Выходит из ближайшего цикла или switch — break;
1587   Ветка EControllerID::DelayEQFreq
1589     Выходит из ближайшего цикла или switch — break;
1591   Ветка EControllerID::DelayEQQ
1593     Выходит из ближайшего цикла или switch — break;
1595   Ветка EControllerID::DelayLFOEnabled
1597     Выходит из ближайшего цикла или switch — break;
1599   Ветка EControllerID::DelayLFOBeatSync
1601     Выходит из ближайшего цикла или switch — break;
1603   Ветка EControllerID::DelayLFORate
1605     Выходит из ближайшего цикла или switch — break;
1607   Ветка EControllerID::DelayLFODepth
1609     Выходит из ближайшего цикла или switch — break;
1611   Ветка EControllerID::DelayStereoType
1613     Выходит из ближайшего цикла или switch — break;
1615   Ветка EControllerID::DelayPanLeft
1617     Выходит из ближайшего цикла или switch — break;
1619   Ветка EControllerID::DelayPanRight
1621     Выходит из ближайшего цикла или switch — break;
1623   Ветка EControllerID::TimeStretchEnvelopeOrder
1625     Записывает в TimeStretchEnvelopeOverride значение (int16)InValue
1626     Вызывает UpdateVoicesForEnvelopeOrderChange()
1627     Выходит из ближайшего цикла или switch — break;
1629   Ветка EControllerID::SubStreamVol1
1631     Вызывает SetSubstreamMidiGain(0, (int32)InValue)
1632     Выходит из ближайшего цикла или switch — break;
1634   Ветка EControllerID::SubStreamVol2
1636     Вызывает SetSubstreamMidiGain(1, (int32)InValue)
1637     Выходит из ближайшего цикла или switch — break;
1639   Ветка EControllerID::SubStreamVol3
1641     Вызывает SetSubstreamMidiGain(2, (int32)InValue)
1642     Выходит из ближайшего цикла или switch — break;
1644   Ветка EControllerID::SubStreamVol4
1646     Вызывает SetSubstreamMidiGain(3, (int32)InValue)
1647     Выходит из ближайшего цикла или switch — break;
1649   Ветка EControllerID::SubStreamVol5
1651     Вызывает SetSubstreamMidiGain(4, (int32)InValue)
1652     Выходит из ближайшего цикла или switch — break;
1654   Ветка EControllerID::SubStreamVol6
1656     Вызывает SetSubstreamMidiGain(5, (int32)InValue)
1657     Выходит из ближайшего цикла или switch — break;
1659   Ветка EControllerID::SubStreamVol7
1661     Вызывает SetSubstreamMidiGain(6, (int32)InValue)
1662     Выходит из ближайшего цикла или switch — break;
1664   Ветка EControllerID::SubStreamVol8
1666     Вызывает SetSubstreamMidiGain(7, (int32)InValue)
1667     Выходит из ближайшего цикла или switch — break;
1669   Ветка default
1670     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655546"></a>

## FFusionSampler::Set7BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1674 · function

```
void FFusionSampler::Set7BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int8 InValue,int8 InMidiChannel)
```

AST · строки 1674–1803

```
1676 Объявляет — FScopeLock Lock(&GetBusLock());
1679 Объявляет — float Min;
1680 Объявляет — float Max;
1681 Объявляет — float Range;
1683 Объявляет — float ValueP = 0.0f;
1685 Объявляет — using namespace Harmonix::Midi::Constants;
1687 Выбор ветви — switch (InController)
1689   Ветка EControllerID::BankSelection
1691     Записывает в ValueP значение (float)InValue
1692     Выходит из ближайшего цикла или switch — break;
1694   Ветка EControllerID::Volume
1696     Записывает в ValueP значение HarmonixDsp::MidiLinearToDB(InValue)
1697     Выходит из ближайшего цикла или switch — break;
1699   Ветка EControllerID::Expression
1701     Записывает в ValueP значение HarmonixDsp::DBToLinear(HarmonixDsp::MidiLinearToDB(InValue))
1702     Выходит из ближайшего цикла или switch — break;
1704   Ветка EControllerID::PanRight
1706     Записывает в ValueP значение ((float)InValue / 64.0f) - 1.0f
1707     Выходит из ближайшего цикла или switch — break;
1709   Ветка EControllerID::Release
1711     Записывает в Min значение 0.005f
1711     Записывает в Max значение 2.000f
1711     Записывает в Range значение Max - Min
1712     Записывает в ValueP значение (float)InValue / 127.0f
1713     Записывает в ValueP значение ValueP * Range + Min
1714     Выходит из ближайшего цикла или switch — break;
1716   Ветка EControllerID::Attack
1718     Записывает в Min значение 0.005f
1718     Записывает в Max значение 2.000f
1718     Записывает в Range значение Max - Min
1719     Записывает в ValueP значение (float)InValue / 127.0f
1720     Записывает в ValueP значение ValueP * Range + Min
1721     Выходит из ближайшего цикла или switch — break;
1723   Ветка EControllerID::PortamentoSwitch
1725     Записывает в ValueP значение (InValue > 0) ? 1.0f : 0.0f
1726     Выходит из ближайшего цикла или switch — break;
1728   Ветка EControllerID::PortamentoTime
1729   Ветка EControllerID::FilterFrequency
1730   Ветка EControllerID::FilterQ
1731   Ветка EControllerID::CoarsePitchBend
1732   Ветка EControllerID::SampleStartTime
1734     Записывает в ValueP значение (float)InValue / 127.0f
1735     Выходит из ближайшего цикла или switch — break;
1737   Ветка EControllerID::LFO0Frequency
1738   Ветка EControllerID::LFO1Frequency
1740     Записывает в ValueP значение gLfoFreqInterp.EvalClamped((float)InValue / 127.0f)
1741     Выходит из ближайшего цикла или switch — break;
1743   Ветка EControllerID::LFO0Depth
1744   Ветка EControllerID::LFO1Depth
1746     Записывает в ValueP значение (float)InValue / 127.0f
1747     Выходит из ближайшего цикла или switch — break;
1749   Ветка EControllerID::BitCrushWetMix
1751     Записывает в ValueP значение (float)InValue * 100.0f / 127.0f
1752     Выходит из ближайшего цикла или switch — break;
1754   Ветка EControllerID::BitCrushLevel
1756     Записывает в ValueP значение (float)InValue * 15.0f / 127.0f
1757     Выходит из ближайшего цикла или switch — break;
1759   Ветка EControllerID::BitCrushSampleHold
1761     Записывает в ValueP значение (1.5f + (((float)InValue / 127.0f) * 15))
1762     Выходит из ближайшего цикла или switch — break;
1764   Ветка EControllerID::DelayTime
1765   Ветка EControllerID::DelayDryGain
1766   Ветка EControllerID::DelayWetGain
1767   Ветка EControllerID::DelayEQEnabled
1768   Ветка EControllerID::DelayEQType
1769   Ветка EControllerID::DelayEQFreq
1770   Ветка EControllerID::DelayEQQ
1771   Ветка EControllerID::DelayLFOEnabled
1772   Ветка EControllerID::DelayLFOBeatSync
1773   Ветка EControllerID::DelayLFORate
1774   Ветка EControllerID::DelayLFODepth
1775   Ветка EControllerID::DelayStereoType
1776   Ветка EControllerID::DelayPanLeft
1777   Ветка EControllerID::DelayPanRight
1778   Ветка EControllerID::DelayFeedback
1780     Записывает в ValueP значение (float)InValue / 127.0f
1781     Выходит из ближайшего цикла или switch — break;
1783   Ветка EControllerID::TimeStretchEnvelopeOrder
1785     Записывает в ValueP значение (float)InValue
1786     Выходит из ближайшего цикла или switch — break;
1788   Ветка EControllerID::SubStreamVol1
1789   Ветка EControllerID::SubStreamVol2
1790   Ветка EControllerID::SubStreamVol3
1791   Ветка EControllerID::SubStreamVol4
1792   Ветка EControllerID::SubStreamVol5
1793   Ветка EControllerID::SubStreamVol6
1794   Ветка EControllerID::SubStreamVol7
1795   Ветка EControllerID::SubStreamVol8
1797     Записывает в ValueP значение (float)InValue
1798     Выходит из ближайшего цикла или switch — break;
1800   Ветка default
1800     Выходит из ближайшего цикла или switch — break;
1802 Вызывает SetController(InController, ValueP)
```

<a id="sym-655547"></a>

## FFusionSampler::Set14BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1805 · function

```
void FFusionSampler::Set14BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int16 InValue,int8 InMidiChannel)
```

AST · строки 1805–1938

```
1807 Объявляет — FScopeLock Lock(&GetBusLock());
1810 Объявляет — float Min;
1811 Объявляет — float Max;
1812 Объявляет — float Range;
1814 Объявляет — float ValueP;
1816 Объявляет — using namespace Harmonix::Midi::Constants;
1818 Выбор ветви — switch (InController)
1820   Ветка EControllerID::BankSelection
1822     Записывает в ValueP значение (float)InValue
1823     Выходит из ближайшего цикла или switch — break;
1825   Ветка EControllerID::Volume
1827     Записывает в ValueP значение HarmonixDsp::Midi14BitLinearToDB(InValue)
1828     Выходит из ближайшего цикла или switch — break;
1830   Ветка EControllerID::Expression
1832     Записывает в ValueP значение HarmonixDsp::DBToLinear(HarmonixDsp::Midi14BitLinearToDB(InValue))
1833     Выходит из ближайшего цикла или switch — break;
1835   Ветка EControllerID::PanRight
1837     Записывает в ValueP значение ((float)InValue / 8191.0f) - 1.0f
1838     Выходит из ближайшего цикла или switch — break;
1840   Ветка EControllerID::Release
1842     Записывает в Min значение 0.005f
1842     Записывает в Max значение 2.000f
1843     Записывает в Range значение Max - Min
1844     Записывает в ValueP значение (float)InValue / 16383.0f
1845     Записывает в ValueP значение ValueP * Range + Min
1846     Выходит из ближайшего цикла или switch — break;
1848   Ветка EControllerID::Attack
1850     Записывает в Min значение 0.005f
1850     Записывает в Max значение 2.000f
1851     Записывает в Range значение Max - Min
1852     Записывает в ValueP значение (float)InValue / 16383.0f
1853     Записывает в ValueP значение ValueP * Range + Min
1854     Выходит из ближайшего цикла или switch — break;
1856   Ветка EControllerID::PortamentoSwitch
1858     Записывает в ValueP значение (InValue > 0) ? 1.0f : 0.0f
1859     Выходит из ближайшего цикла или switch — break;
1861   Ветка EControllerID::PortamentoTime
1862   Ветка EControllerID::FilterFrequency
1863   Ветка EControllerID::FilterQ
1864   Ветка EControllerID::CoarsePitchBend
1865   Ветка EControllerID::SampleStartTime
1867     Записывает в ValueP значение (float)InValue / 16383.0f
1868     Выходит из ближайшего цикла или switch — break;
1870   Ветка EControllerID::LFO0Frequency
1871   Ветка EControllerID::LFO1Frequency
1873     Записывает в ValueP значение gLfoFreqInterp.EvalClamped((float)InValue / 16383.0f)
1874     Выходит из ближайшего цикла или switch — break;
1876   Ветка EControllerID::LFO0Depth
1877   Ветка EControllerID::LFO1Depth
1879     Записывает в ValueP значение (float)InValue / 16383.0f
1880     Выходит из ближайшего цикла или switch — break;
1882   Ветка EControllerID::BitCrushWetMix
1884     Записывает в ValueP значение (float)InValue * 100.0f / 16383.0f
1885     Выходит из ближайшего цикла или switch — break;
1887   Ветка EControllerID::BitCrushLevel
1889     Записывает в ValueP значение (float)InValue * 15.0f / 16383.0f
1890     Выходит из ближайшего цикла или switch — break;
1892   Ветка EControllerID::BitCrushSampleHold
1894     Записывает в ValueP значение (1.5f + (((float)InValue / 16383.0f) * 15))
1895     Выходит из ближайшего цикла или switch — break;
1897   Ветка EControllerID::DelayTime
1898   Ветка EControllerID::DelayDryGain
1899   Ветка EControllerID::DelayWetGain
1900   Ветка EControllerID::DelayEQEnabled
1901   Ветка EControllerID::DelayEQType
1902   Ветка EControllerID::DelayEQFreq
1903   Ветка EControllerID::DelayEQQ
1904   Ветка EControllerID::DelayLFOEnabled
1905   Ветка EControllerID::DelayLFOBeatSync
1906   Ветка EControllerID::DelayLFORate
1907   Ветка EControllerID::DelayLFODepth
1908   Ветка EControllerID::DelayStereoType
1909   Ветка EControllerID::DelayPanLeft
1910   Ветка EControllerID::DelayPanRight
1911   Ветка EControllerID::DelayFeedback
1913     Записывает в ValueP значение (float)InValue / 16383.0f
1914     Выходит из ближайшего цикла или switch — break;
1916   Ветка EControllerID::TimeStretchEnvelopeOrder
1918     Записывает в ValueP значение (float)(InValue >> 7)
1919     Выходит из ближайшего цикла или switch — break;
1921   Ветка EControllerID::SubStreamVol1
1922   Ветка EControllerID::SubStreamVol2
1923   Ветка EControllerID::SubStreamVol3
1924   Ветка EControllerID::SubStreamVol4
1925   Ветка EControllerID::SubStreamVol5
1926   Ветка EControllerID::SubStreamVol6
1927   Ветка EControllerID::SubStreamVol7
1928   Ветка EControllerID::SubStreamVol8
1930     Записывает в ValueP значение (float)(InValue >> 7)
1931     Выходит из ближайшего цикла или switch — break;
1933   Ветка default
1934     Записывает в ValueP значение 0.0f
1935     Выходит из ближайшего цикла или switch — break;
1937 Вызывает SetController(InController, ValueP)
```

<a id="sym-655548"></a>

## FFusionSampler::UpdateVoiceLfos

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1940 · function

```
void FFusionSampler::UpdateVoiceLfos()
```

AST · строки 1940–1954

```
1942 Объявляет — FScopeLock Lock(&GetBusLock());
1944 Цикл — for (auto Node = ActiveVoices.GetHead(); Node; Node = Node->GetNextNode())
1947   Объявляет — FFusionVoice* Voice = Node->GetValue();
1948   Вызывает check(Voice)
1949   Цикл — for (int32 LfoIdx = 0; LfoIdx < kNumLfos; ++LfoIdx)
1951     Вызывает Voice->SetupLfo(LfoIdx, LfoSettings[LfoIdx])
```

<a id="sym-655549"></a>

## FFusionSampler::UpdateVoicesForEnvelopeOrderChange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1956 · function

```
void FFusionSampler::UpdateVoicesForEnvelopeOrderChange()
```

AST · строки 1956–1971

```
1958 Объявляет — FScopeLock Lock(&GetBusLock());
1959 Цикл — for (auto Node = ActiveVoices.GetHead(); Node; Node = Node->GetNextNode())
1961   Объявляет — FFusionVoice* Voice = Node->GetValue();
1962   Вызывает check(Voice)
1964   Если (TSharedPtr<IStretcherAndPitchShifter, ESPMode::ThreadSafe> Shifter = Voice->GetPitchShifter())
1966     Объявляет — TMap<FName, FTypedParameter> Options;
1967     Вызывает Options.Add("EnvelopeOrder", TimeStretchEnvelopeOverride)
1968     Вызывает Shifter->UpdateOptions(Options)
```

<a id="sym-655550"></a>

## FFusionSampler::GetPatchPath

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1973 · function

```
FString FFusionSampler::GetPatchPath() const
```

AST · строки 1973–1977

```
1975 Вызывает unimplemented()
1976 Возвращает FString()
```

<a id="sym-655551"></a>

## FFusionSampler::GetActiveKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 1980 · function

```
TSet<int32> FFusionSampler::GetActiveKeyzones()
```

AST · строки 1980–2008

```
1982 Объявляет — FScopeLock Lock(&GetBusLock());
1984 Вызывает check(FusionPatchData)
1986 Объявляет — const TArray<FKeyzoneSettings>& KeyzonesRef = FusionPatchData->GetKeyzones();
1988 Объявляет — TSet<int32> OutIndices;
1989 Если (!VoicePool)
1991   Возвращает OutIndices
1994 Перебор — for (FFusionVoice* Voice : ActiveVoices)
1996   Вызывает check(Voice)
1998   Цикл — for (int32 Idx = 0; Idx < KeyzonesRef.Num(); ++Idx)
2000     Если (Voice->UsesKeyzone(&KeyzonesRef[Idx]))
2002       Вызывает OutIndices.Add(Idx)
2007 Возвращает OutIndices
```

<a id="sym-655552"></a>

## FFusionSampler::SetSubstreamMidiGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSampler.cpp, строка 2011 · function

```
void FFusionSampler::SetSubstreamMidiGain(int32 Idx,uint8 InMidiGain)
```

AST · строки 2011–2021

```
2013 Если (Idx >= kMaxSubstreams)
2015   Вызывает UE_LOGF(LogFusionSampler, Error, "Substream index out of range!")
2016   Завершает вызов без значения
2019 Объявляет — float VolumeDb = HarmonixDsp::LinearToDB(InMidiGain);
2020 Записывает в SubstreamGain[Idx] значение HarmonixDsp::DBToLinear(VolumeDb)
```

<a id="sym-655553"></a>

## UFusionSamplerConfig::GetVoiceConfigForPoolName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionSamplerConfig.cpp, строка 7 · function

```
FFusionVoiceConfig UFusionSamplerConfig::GetVoiceConfigForPoolName(FName PoolName) const
```

AST · строки 7–21

```
9 Если (PoolName == NAME_None)
11   Возвращает DefaultVoicePoolConfig
14 Объявляет — const FFusionVoiceConfig* FoundConfig = VoicePoolConfigs.Find(PoolName);
15 Если (!FoundConfig)
17   Возвращает DefaultVoicePoolConfig
20 Возвращает *FoundConfig
```

<a id="sym-655554"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogFusionVoice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655555"></a>

## FFusionVoice::FFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 30 · function

```
FFusionVoice::FFusionVoice()
```

AST · строки 30–39

```
33 Записывает в ActiveRenderer значение MakeShared<FStreamingAudioRendererV2>()
38 Вызывает SetSampleRate(48000.0)
```

<a id="sym-655556"></a>

## FFusionVoice::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 41 · function

```
void FFusionVoice::SetSampleRate(double InSampleRate)
```

AST · строки 41–63

```
43 Записывает в SamplesPerSecond значение InSampleRate
44 Записывает в SecondsPerSample значение 1.0 / SamplesPerSecond
46 Объявляет — float fSamplesPerSecond = (float)SamplesPerSecond;
48 Вызывает AdsrAssignable.Prepare(fSamplesPerSecond)
49 Вызывает AdsrVolume.Prepare(fSamplesPerSecond)
50 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
52   Вызывает Lfo[Idx].Prepare(fSamplesPerSecond)
55 Объявляет — static float sRampTime = 15.0f;
56 Вызывает FilterCoefsRamper.SetRampTimeMs(fSamplesPerSecond / AudioRendering::kMicroSliceSize, sRampTime)
57 Вызывает FilterGainRamper.SetRampTimeMs(fSamplesPerSecond / AudioRendering::kMicroSliceSize, 10.0f)
59 Объявляет — float bufferSize = (MySampler) ? MySampler->GetMaxFramesPerProcessCall() : (float)AudioRendering::kFramesPerRenderBuffer;
61 Вызывает Panner.SetRampTimeMs(fSamplesPerSecond / bufferSize, AudioRendering::kMicroFadeMs)
62 Вызывает BuildGainMatrix(true)
```

<a id="sym-655557"></a>

## FFusionVoice::AssignIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 65 · function

```
bool FFusionVoice::AssignIDs(FFusionSampler * InSampler,const FKeyzoneSettings * InKeyZone,FMidiVoiceId InVoiceID,FRelinquishHandler Handler,TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> Shifter)
```

AST · строки 65–149

```
67 Вызывает check(InSampler)
68 Вызывает check(InKeyZone)
69 Вызывает check(InKeyZone->SoundWaveData)
71 Записывает в KeyZone значение InKeyZone
73 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
74   Объявляет — const IConsoleVariable* ProfilingAllGraphsCheat = IConsoleManager::Get().FindConsoleVariable(TEXT("au.MetaSound.ProfileAllGraphs"));
75   Записывает в bProfiling значение (ProfilingAllGraphsCheat && ProfilingAllGraphsCheat->GetBool())
76   Если (bProfiling)
78     Записывает в ProfileString значение FString::Printf(TEXT("FusionVoice::Process Stretch: %s"), Shifter ? *Shifter->GetFactoryName().ToString() : TEXT("(none)"))
80   Иначе
82     Вызывает ProfileString.Empty()
86 Если (InKeyZone->TimeStretchConfig.bMaintainTime)
88   Вызывает check(InKeyZone->TimeStretchConfig.OriginalTempo > 0.0f)
91 Записывает в RelinquishHandler значение Handler
93 Записывает в MySampler значение InSampler
94 Записывает в PitchShifter значение Shifter
96 Если (InKeyZone->bOverrideAdsr)
98   Вызывает AdsrVolume.UseSettings(&(InKeyZone->Adsr))
100 Иначе
102   Вызывает AdsrVolume.UseSettings(&(MySampler->AdsrVolumeSettings))
105 Вызывает AdsrAssignable.UseSettings(&(MySampler->AdsrAssignableSettings))
106 Записывает в VelocityGain значение 0.0f
108 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
110   Вызывает Lfo[Idx].UseSettings(&MySampler->LfoSettings[Idx])
113 Вызывает SetSampleRate(MySampler->GetSamplesPerSecond())
120 Объявляет — int32 NumInChannels = InKeyZone->TrackMap.Num() == 0 ? InKeyZone->SoundWaveData->GetNumChannels() : 0;
121 Объявляет — EAudioBufferChannelLayout ChannelLayout = HarmonixDsp::FAudioBuffer::GetDefaultChannelLayoutForChannelCount(NumInChannels);
122 Объявляет — ESpeakerMask::Type ChannelMask = HarmonixDsp::FAudioBuffer::GetChannelMaskForNumChannels(NumInChannels);
123 Вызывает Panner.Setup(InKeyZone->Pan, NumInChannels, MySampler->GetNumAudioOutputChannels(), ChannelLayout, ChannelMask, 1.0f, MySampler->GetGainTable())
133 Объявляет — double FileSamplesPerSecond = InKeyZone->SoundWaveData->GetSampleRate();
134 Записывает в FileToOutputSampleRatio значение FileSamplesPerSecond * SecondsPerSample
136 Объявляет — IAudioDataRenderer::FSettings Settings;
137 Записывает в Settings.Shifter значение PitchShifter
138 Записывает в Settings.ShifterSettings значение &InKeyZone->TimeStretchConfig
139 Записывает в Settings.TrackChannelInfo значение &InKeyZone->TrackMap
140 Записывает в Settings.Sampler значение MySampler
142 Вызывает ActiveRenderer->SetSoundWaveData(InKeyZone->SoundWaveData.ToSharedRef(), Settings)
144 Вызывает OutputBuffer.SetNumValidChannels(InKeyZone->SoundWaveData->GetNumChannels())
146 Записывает в VoiceID значение InVoiceID
147 Записывает в bWaitingForAttack значение true
148 Возвращает true
```

<a id="sym-655558"></a>

## FFusionVoice::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 151 · function

```
void FFusionVoice::SetupLfo(uint8 Index,const FLfoSettings & InSettings)
```

AST · строки 151–156

```
153 Вызывает check(Index < kNumLfos)
155 Вызывает Lfo[Index].UseSettings(&InSettings)
```

<a id="sym-655559"></a>

## FFusionVoice::Attack

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 158 · function

```
void FFusionVoice::Attack()
```

AST · строки 158–168

```
160 Вызывает check(MySampler)
161 Вызывает checkSlow(KeyZone)
162 Вызывает checkSlow(KeyZone->SoundWaveData)
164 Вызывает AdsrVolume.Attack()
165 Вызывает AdsrAssignable.Attack()
166 Записывает в bWaitingForAttack значение false
167 Записывает в bHasRenderedAnySamples значение false
```

<a id="sym-655560"></a>

## FFusionVoice::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 170 · function

```
void FFusionVoice::Release()
```

AST · строки 170–174

```
172 Вызывает AdsrVolume.Release()
173 Вызывает AdsrAssignable.Release()
```

<a id="sym-655561"></a>

## FFusionVoice::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 176 · function

```
void FFusionVoice::FastRelease()
```

AST · строки 176–180

```
178 Вызывает AdsrVolume.FastRelease()
179 Вызывает AdsrAssignable.FastRelease()
```

<a id="sym-655562"></a>

## FFusionVoice::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 182 · function

```
void FFusionVoice::Kill()
```

AST · строки 182–226

```
184 Если (VoicePool)
186   Вызывает VoicePool->Lock()
189 Записывает в CachedFilterFrequency значение 0.0f
190 Записывает в MaxAudioLevel значение 0.0f
191 Записывает в VoiceID значение FMidiVoiceId::None()
193 Если (RelinquishHandler)
195   Вызывает RelinquishHandler(this)
198 Записывает в RelinquishHandler значение nullptr
200 Если (VoicePool && PitchShifter)
202   Вызывает VoicePool->ReleaseShifter(PitchShifter)
204 Записывает в PitchShifter значение nullptr
206 Вызывает AdsrVolume.Kill()
207 Вызывает AdsrAssignable.Kill()
208 Записывает в SamplePos значение 0.0f
209 Записывает в bWaitingForAttack значение false
210 Записывает в PitchOffsetCents значение 0.0f
211 Записывает в EndOfSampleData значение 0.0f
212 Записывает в bIsRendererForAlias значение false
213 Записывает в MySampler значение nullptr
214 Записывает в KeyZone значение nullptr
215 Вызывает ModulatedFilterSettings.ResetToDefaults()
217 Если (ActiveRenderer.IsValid())
219   Вызывает ActiveRenderer->Reset()
222 Если (VoicePool)
224   Вызывает VoicePool->Unlock()
```

<a id="sym-655563"></a>

## FFusionVoice::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 228 · function

```
void FFusionVoice::Init(FFusionVoicePool * InOwner,uint32 InDebugID)
```

AST · строки 228–248

```
230 Записывает в VoicePool значение InOwner
231 Записывает в DebugID значение InDebugID
232 Записывает в VoiceID значение FMidiVoiceId::None()
233 Записывает в MySampler значение nullptr
234 Записывает в PitchShifter значение nullptr
236 Записывает в SamplePos значение 0.0f
238 Если (OutputBuffer.GetMaxConfig().GetNumFrames() < AudioRendering::kMicroSliceSize || OutputBuffer.GetMaxConfig().GetNumChannels() < FAudioBufferConfig::kMaxAudioBufferChannels)
241   Вызывает OutputBuffer.Configure( FAudioBufferConfig::kMaxAudioBufferChannels, AudioRendering::kMicroSliceSize, EAudioBufferCleanupMode::DontDelete)
247 Записывает в bWaitingForAttack значение false
```

<a id="sym-655564"></a>

## FFusionVoice::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 250 · function

```
void FFusionVoice::SetPitchOffset(double InNumCents)
```

AST · строки 250–257

```
252 Записывает в PitchOffsetCents значение InNumCents
253 Если (!bWaitingForAttack)
255   Вызывает SetPitchShiftForMidiNote((uint8)TargetMidiNote)
```

<a id="sym-655565"></a>

## FFusionVoice::SetSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 260 · function

```
void FFusionVoice::SetSampler(FFusionSampler * InSampler)
```

AST · строки 260–282

```
262 Вызывает check(InSampler)
264 Если (!MySampler || MySampler == InSampler)
266   Записывает в MySampler значение InSampler
267   Завершает вызов без значения
270 Записывает в MySampler значение InSampler
271 Вызывает AdsrVolume.UseSettings(&MySampler->AdsrVolumeSettings, false)
272 Вызывает AdsrAssignable.UseSettings(&MySampler->AdsrAssignableSettings, false)
273 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
275   Вызывает Lfo[Idx].UseSettings(&MySampler->LfoSettings[Idx])
278 Если (ActiveRenderer)
280   Вызывает ActiveRenderer->MigrateToSampler(MySampler)
```

<a id="sym-655566"></a>

## FFusionVoice::SetPitchShiftForMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 285 · function

```
void FFusionVoice::SetPitchShiftForMidiNote(uint8 InNote)
```

AST · строки 285–304

```
287 Вызывает check(KeyZone && KeyZone->SoundWaveData)
291 Записывает в TargetMidiNote значение (float)InNote
293 Объявляет — uint8 RootNote = KeyZone->RootNote;
294 Объявляет — int8 SemitoneOffset = InNote - RootNote;
297 Если (KeyZone->bUnpitched)
299   Записывает в SemitoneOffset значение 0
301 Объявляет — double NewPitchOffsetCents = (double)SemitoneOffset * 100.0 + PitchModulation * 100 + PitchOffsetCents;
303 Записывает в PitchShift значение FMath::Pow(2.0, NewPitchOffsetCents * HarmonixDsp::kOctavesPerCent)
```

<a id="sym-655567"></a>

## FFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 307 · function

```
void FFusionVoice::AttackWithTargetNote(uint8 InMidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs=0.0f,const char * InFilePath)
```

AST · строки 307–417

```
314 Ветка препроцессора — #if FUSION_VOICE_DEBUG_DUMP_ENABLED
334 Объявляет — uint8 RootNote = KeyZone->RootNote;
335 Объявляет — int8 SemitoneOffset = InMidiNoteNumber - RootNote;
338 Если (KeyZone->bUnpitched)
340   Записывает в SemitoneOffset значение 0
343 Записывает в PitchModulation значение 0.0
344 Объявляет — float StartPointMsModulation = 0.0f;
345 Цикл — for (int32 Idx = 0; Idx < FFusionPatchSettings::kNumModulators; ++Idx)
347   Объявляет — const FModulatorSettings& Settings = MySampler->RandomizerSettings[Idx];
348   Если (Settings.Target == EModulatorTarget::Pitch)
350     Объявляет — float X = FMath::FRand();
351     Обновляет PitchModulation операцией += с FMath::Clamp(FMath::Lerp(-Settings.Range, Settings.Range, X * Settings.Depth), -Settings.Range, Settings.Range)
353   Иначе
353     Если (Settings.Target == EModulatorTarget::StartPoint)
355       Объявляет — float X = FMath::FRand();
356       Обновляет StartPointMsModulation операцией += с FMath::Clamp(FMath::Lerp(0, Settings.Range, X * Settings.Depth), 0, Settings.Range)
362 Записывает в TargetMidiNote значение (float)InMidiNoteNumber
363 Записывает в TriggeredMidiNote значение InMidiNoteNumber
365 Если (InEventTick == InTriggerTick)
367   Если (KeyZone->TimeStretchConfig.bMaintainTime)
369     Объявляет — float EventQuarterNote = (float)InEventTick / MySampler->GetTicksPerQuarterNote();
370     Объявляет — float SamplerQuarterNote = MySampler->GetQuarterNote();
371     Объявляет — float ErrorBeats = SamplerQuarterNote - EventQuarterNote;
372     Объявляет — float ErrorMs = ErrorBeats * 60000.0f / KeyZone->TimeStretchConfig.OriginalTempo;
373     Если (ErrorMs > 10.0f)
376       Записывает в StartQuarterNote значение (float)InEventTick / Harmonix::Midi::Constants::GTicksPerQuarterNote
378     Иначе
380       Записывает в StartQuarterNote значение SamplerQuarterNote
383   Иначе
385     Записывает в StartQuarterNote значение MySampler->GetQuarterNote()
388 Иначе
390   Записывает в StartQuarterNote значение (float)InEventTick / Harmonix::Midi::Constants::GTicksPerQuarterNote
393 Вызывает PrepareWithPitchOffsetAndGain(SemitoneOffset * 100.0 + PitchModulation * 100.0 + PitchOffsetCents, InGain)
395 Объявляет — double OutputSampleOffset = 0.001 * (InStartPointMs + StartPointMsModulation) * MySampler->GetSamplesPerSecond();
396 Объявляет — double KeyzoneStartOffset = (KeyZone->SampleStartOffset == -1) ? 0 : KeyZone->SampleStartOffset;
400 Записывает в SamplePos значение KeyzoneStartOffset + (OutputSampleOffset * FileToOutputSampleRatio)
401 Записывает в StartPos значение SamplePos
402 Записывает в EndOfSampleData значение (KeyZone->SampleEndOffset == -1) ? KeyZone->SoundWaveData->GetNumFrames() : KeyZone->SampleEndOffset
406 Объявляет — bool HasLoopSection = KeyZone->SoundWaveData->GetLoopRegions().Num() > 0;
407 Если (SamplePos > EndOfSampleData && !HasLoopSection)
409   Вызывает Kill()
410   Завершает вызов без значения
413 Записывает в CurrentVso значение 0.0f
414 Записывает в LastVsoPos значение SamplePos
416 Вызывает Attack()
```

<a id="sym-655568"></a>

## FFusionVoice::BuildGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 419 · function

```
void FFusionVoice::BuildGainMatrix(bool InSnap)
```

AST · строки 419–431

```
421 Объявляет — float TotalGain = 0.0f;
422 Если (MySampler)
424   Объявляет — float MixGain = MySampler->GetMidiChannelGain() * MySampler->GetMidiChannelMuteGain();
425   Объявляет — float TrimGain = MySampler->GetTrimGain();
426   Объявляет — float ExpressionGain = MySampler->GetRampedExpression();
427   Записывает в TotalGain значение VelocityGain * MixGain * TrimGain * ExpressionGain * FusionVoice::kInternalTrimGain
430 Вызывает AggregatePansSetTargetAndRamp(TotalGain, InSnap)
```

<a id="sym-655569"></a>

## FFusionVoice::PrepareWithPitchOffsetAndGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 433 · function

```
void FFusionVoice::PrepareWithPitchOffsetAndGain(double InPitchOffsetCents,float InGain)
```

AST · строки 433–488

```
437 Вызывает checkSlow(MySampler)
438 Вызывает checkSlow(KeyZone)
439 Вызывает checkSlow(KeyZone->SoundWaveData)
441 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
443   Если (Lfo[Idx].GetSettings()->ShouldRetrigger)
445     Вызывает Lfo[Idx].Retrigger()
447   Иначе
449     Вызывает Lfo[Idx].SetPhase(MySampler->Lfos[Idx].GetPhase())
453 Записывает в InPitchOffsetCents значение FMath::Clamp(InPitchOffsetCents, -kMaxPitchOffsetCents, kMaxPitchOffsetCents)
454 Записывает в PitchShift значение FMath::Pow(2.0f, InPitchOffsetCents * HarmonixDsp::kOctavesPerCent)
455 Записывает в ResampleRate значение FileToOutputSampleRatio
458 Вызывает check(0.0f <= InGain && InGain <= 2.0f)
460 Записывает в VelocityGain значение InGain * KeyZone->Gain
465 Вызывает BuildGainMatrix(true)
467 Вызывает FilterGainRamper.SetTarget(1.0f)
468 Вызывает FilterGainRamper.SnapToTarget()
470 Цикл — for (int32 idx = 0; idx < FAudioBufferConfig::kMaxAudioBufferChannels; ++idx)
472   Вызывает Filters[idx].ResetState()
475 Записывает в CachedFilterFrequency значение MySampler->FilterSettings.Freq
476 Записывает в OctaveShift значение ComputeOctaveShift()
477 Вызывает ApplyModsToFilter(true)
478 Вызывает FilterCoefsRamper.SnapToTarget()
479 Вызывает FilterGainRamper.SetTarget(1.0f)
480 Вызывает FilterGainRamper.SnapToTarget()
482 Записывает в MaxAudioLevel значение 0.0f
484 Если (ActiveRenderer)
486   Вызывает ActiveRenderer->SetFrame(0)
```

<a id="sym-655570"></a>

## FFusionVoice::AggregatePansSetTargetAndRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 490 · function

```
void FFusionVoice::AggregatePansSetTargetAndRamp(float InTotalGain,bool InSnap)
```

AST · строки 490–550

```
492 Если (!MySampler)
494   Вызывает Panner.SetPanOffset_Radians(0.0f)
495   Вызывает Panner.SetEdgeProximityOffset(1.0f)
496   Завершает вызов без значения
499 Вызывает checkSlow(KeyZone)
501 Если (InSnap)
503   Вызывает Panner.SetStartingPan(KeyZone->Pan, InTotalGain, true)
505 Иначе
507   Вызывает Panner.SetOverallGain(InTotalGain)
510 Объявляет — float PanOffset = MySampler->PanSettings.GetBasicPan();
511 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
513   Если (Lfo[Idx].GetSettings()->Target == ELfoTarget::Pan)
515     Обновляет PanOffset операцией += с Lfo[Idx].GetValue()
519 Если (KeyZone->Pan.Mode == EPannerMode::LegacyStereo || KeyZone->Pan.Mode == EPannerMode::Stereo)
521   Цикл с условием — while (PanOffset < -1.0f)
523     Обновляет PanOffset операцией += с 2.0f
525   Цикл с условием — while (PanOffset > 1.0f)
527     Обновляет PanOffset операцией -= с 2.0f
529   Если (InSnap)
531     Вызывает Panner.SetPanOffset_Stereo(-PanOffset)
533   Иначе
535     Вызывает Panner.SetPanOffsetTarget_Stereo(-PanOffset)
538 Иначе
540   Если (InSnap)
542     Вызывает Panner.SetPanOffset_Radians(-PanOffset * (float)UE_PI)
544   Иначе
546     Вызывает Panner.SetPanOffsetTarget_Radians(-PanOffset * (float)UE_PI)
549 Вызывает Panner.Ramp()
```

<a id="sym-655571"></a>

## FFusionVoice::IsWaitingForAttack

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 552 · function

```
bool FFusionVoice::IsWaitingForAttack() const
```

AST · строки 552–555

```
554 Возвращает bWaitingForAttack
```

<a id="sym-655572"></a>

## FFusionVoice::IsInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 557 · function

```
bool FFusionVoice::IsInUse() const
```

AST · строки 557–562

```
559 Объявляет — bool IsAdsrIdle = AdsrVolume.GetStage() == Harmonix::Dsp::Modulators::EAdsrStage::Idle;
560 Объявляет — bool IsAudioActive = MaxAudioLevel > 0.0f;
561 Возвращает !IsAdsrIdle || IsAudioActive
```

<a id="sym-655573"></a>

## FFusionVoice::ComputeOctaveShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 564 · function

```
float FFusionVoice::ComputeOctaveShift()
```

AST · строки 564–584

```
566 Объявляет — static const float kMaxOctaveSwing = 5.0f;
568 Объявляет — float OutOctaveShift = 0.0f;
570 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
572   Если (Lfo[Idx].GetSettings()->Target == ELfoTarget::FilterFreq)
574     Обновляет OutOctaveShift операцией += с kMaxOctaveSwing * Lfo[Idx].GetValue()
578 Если (AdsrAssignable.GetSettings()->Target == EAdsrTarget::FilterFreq && AdsrAssignable.GetSettings()->IsEnabled)
580   Обновляет OutOctaveShift операцией += с 2 * kMaxOctaveSwing * AdsrAssignable.GetValue()
583 Возвращает OutOctaveShift
```

<a id="sym-655574"></a>

## FFusionVoice::ApplyModsToFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 586 · function

```
void FFusionVoice::ApplyModsToFilter(bool InForceApply)
```

AST · строки 586–660

```
595 Объявляет — float NewOctaveShift = ComputeOctaveShift();
596 Объявляет — float OctaveDiff = FMath::Abs(NewOctaveShift - OctaveShift);
597 Записывает в OctaveShift значение NewOctaveShift
598 Объявляет — float ShiftFactor = FMath::Pow(2.0f, OctaveShift);
606 Записывает в ModulatedFilterSettings значение MySampler->FilterSettings
607 Объявляет — float NewBaseFreq = ModulatedFilterSettings.Freq;
608 Объявляет — float BaseFreqDiff = CachedFilterFrequency / NewBaseFreq;
609 Записывает в CachedFilterFrequency значение NewBaseFreq
614 Объявляет — float NewFreq = CachedFilterFrequency * ShiftFactor;
615 Если (NewFreq != CachedFilterFrequency || InForceApply)
617   Записывает в ModulatedFilterSettings.Freq значение NewFreq
620 Объявляет — float TargetGain = 1.0f;
623 Объявляет — bool ShouldDuck = false;
624 Если (BaseFreqDiff > 1.0f)
626   Записывает в BaseFreqDiff значение 1.0f / BaseFreqDiff
629 Если (BaseFreqDiff < 0.5f)
631   Обновляет TargetGain операцией *= с BaseFreqDiff * BaseFreqDiff
632   Записывает в ShouldDuck значение true
635 Если (OctaveDiff > 1.0f)
637   Обновляет TargetGain операцией -= с (OctaveDiff - 1.0f)
638   Если (TargetGain < 0.0f)
640     Записывает в TargetGain значение 0.0f
642   Записывает в ShouldDuck значение true
645 Если (ShouldDuck)
648   Если (FilterGainRamper.IsAtTarget())
650     Вызывает FilterGainRamper.SetTarget(TargetGain, &UpdateFilterSettings, this)
653 Иначе
655   Если (FilterGainRamper.IsAtTarget() && FilterCoefsRamper.IsAtTarget())
657     Вызывает FilterCoefsRamper.SetTarget(Harmonix::Dsp::Effects::FBiquadFilterCoefs(ModulatedFilterSettings, (float)SamplesPerSecond))
```

<a id="sym-655575"></a>

## FFusionVoice::UpdateFilterSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 662 · function

```
void FFusionVoice::UpdateFilterSettings(void * ThisPtr)
```

AST · строки 662–666

```
664 Объявляет — FFusionVoice* ThisVoice = static_cast<FFusionVoice*>(ThisPtr);
665 Вызывает ThisVoice->FilterCoefsRamper.SetTarget(Harmonix::Dsp::Effects::FBiquadFilterCoefs(ThisVoice->ModulatedFilterSettings, (float)ThisVoice->SamplesPerSecond), &RestoreFilterGain, ThisVoice)
```

<a id="sym-655576"></a>

## FFusionVoice::RestoreFilterGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 668 · function

```
void FFusionVoice::RestoreFilterGain(void * ThisPtr)
```

AST · строки 668–672

```
670 Объявляет — FFusionVoice* ThisVoice = static_cast<FFusionVoice*>(ThisPtr);
671 Вызывает ThisVoice->FilterGainRamper.SetTarget(1.0f)
```

<a id="sym-655577"></a>

## FFusionVoice::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 674 · function

```
uint32 FFusionVoice::Process(uint32 InSliceIndex,uint32 InSubsliceIndex,float ** OutData,uint32 InNumChannels,uint32 InMaxNumSamples,float InSpeed,float InTempoBPM,bool MaintainPitchWhenSpeedChanges)
```

AST · строки 674–964

```
676 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(*ProfileString, bProfiling)
678 Объявляет — using namespace Harmonix::Dsp::Modulators;
680 Если (!IsInUse() || !MySampler || !KeyZone || !KeyZone->SoundWaveData)
682   Возвращает 0
685 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
687   Вызывает Lfo[Idx].Advance(static_cast<uint32> (InMaxNumSamples * InSpeed))
692 Объявляет — double ResampleInc = ResampleRate;
693 Объявляет — double PitchBend = MySampler->GetPitchBendFactor();
695 Объявляет — double SemiTonesBend = 0;
697 Если (MySampler->GetIsPortamentoEnabled())
699   Объявляет — double PortaPitch = MySampler->GetCurrentPortamentoPitch();
700   Объявляет — double PortaDiffInSemitones = PortaPitch - TargetMidiNote;
701   Обновляет SemiTonesBend операцией += с PortaDiffInSemitones
704 Цикл — for (int32 Idx = 0; Idx < kNumLfos; ++Idx)
706   Если (Lfo[Idx].GetSettings()->Target == ELfoTarget::Pitch)
708     Обновляет SemiTonesBend операцией += с 2.0 * Lfo[Idx].GetValue()
714 Обновляет SemiTonesBend операцией += с KeyZone->FineTuneCents / 100.0f
717 Обновляет PitchBend операцией *= с FMath::Pow(2.0, SemiTonesBend / 12.0)
718 Обновляет ResampleInc операцией *= с PitchBend
719 Вызывает check(ResampleInc > 0.0)
721 Вызывает OutputBuffer.SetAliasedChannelData(OutData, InNumChannels)
726 Вызывает ApplyModsToFilter(false)
728 Объявляет — double PitchThisSlice = PitchShift * MySampler->GetRawPitchMultiplier();
730 Объявляет — bool bSkipFilter = (FilterCoefsRamper.GetCurrent().IsNoop() && FilterCoefsRamper.GetTarget().IsNoop() && FilterGainRamper.GetCurrent() == 1 && FilterGainRamper.GetTarget() == 1);
738 Объявляет — uint32 NumProcessed = 0;
739 Объявляет — uint32 NumRemaining = InMaxNumSamples;
740 Объявляет — uint32 NumToProcessThisPass;
742 Объявляет — float RenderSpeed = InSpeed;
744 Если (KeyZone->TimeStretchConfig.bMaintainTime && KeyZone->TimeStretchConfig.bSyncTempo && InTempoBPM > 0.0f)
746   Записывает в RenderSpeed значение (InTempoBPM * InSpeed) / KeyZone->TimeStretchConfig.OriginalTempo
747   Записывает в MaintainPitchWhenSpeedChanges значение true
750   Объявляет — float CurrentMidiQuarterNote = MySampler->GetQuarterNote();
752   Если (CurrentMidiQuarterNote > StartQuarterNote && (SamplePos > LastVsoPos || !bHasRenderedAnySamples))
754     Записывает в LastVsoPos значение SamplePos
756     Объявляет — float ElapsedBeats = CurrentMidiQuarterNote - StartQuarterNote;
757     Объявляет — float ExpectedElapsedMs = ElapsedBeats * 60000.0f / KeyZone->TimeStretchConfig.OriginalTempo;
759     Объявляет — float CurrentSampleFrame = (PitchShifter->HasCurrentSampleFrame() && bHasRenderedAnySamples) ? (float)StartPos + (float)PitchShifter->GetCurrentSampleFrame() : (float)SamplePos;
760     Если (KeyZone->SampleStartOffset != -1)
762       Обновляет CurrentSampleFrame операцией -= с KeyZone->SampleStartOffset
765     Объявляет — float ActualElapsedMs = (CurrentSampleFrame * 1000.0f) / FMath::Max(1, KeyZone->SoundWaveData->GetSampleRate());
766     Объявляет — float ErrorMs = ActualElapsedMs - ExpectedElapsedMs;
768     Если (!bHasRenderedAnySamples)
770       Если (ErrorMs > 40.0f)
772         Вызывает UE_LOGF(LogFusionVoice, Verbose, "Adjusting start time due to error of %f ms", ErrorMs)
775       Записывает в SamplePos значение ExpectedElapsedMs / 1000.0f * (float)KeyZone->SoundWaveData->GetSampleRate()
777       Если (SamplePos > 0.0)
779         Вызывает UE_LOGF(LogFusionVoice, Verbose, "SHAVING %f ms from the beginning of %ls", ErrorMs, *KeyZone->SoundWaveData->GetFName().ToString())
782       Если (SamplePos < 0.0)
784         Записывает в SamplePos значение 0.0
786       Если (KeyZone->SampleStartOffset != -1)
788         Обновляет SamplePos операцией += с KeyZone->SampleStartOffset
790       Если (SamplePos > EndOfSampleData && KeyZone->SoundWaveData->GetLoopRegions().IsEmpty())
792         Вызывает Kill()
793         Возвращает 0
795       Записывает в StartPos значение SamplePos
796       Записывает в CurrentVso значение 0.0f
798     Иначе
798       Если (ErrorMs > FusionVoice::kVsoThresholdMs)
800         Если (ErrorMs > 20.0f)
802           Вызывает UE_LOGF(LogFusionVoice, Verbose, "Fixing %ls offset -> %f\n", *KeyZone->SoundWaveData->GetFName().ToString(), ErrorMs)
804         Записывает в CurrentVso значение -(FusionVoice::kVsoAmount * RenderSpeed)
806       Иначе
806         Если (ErrorMs < -FusionVoice::kVsoThresholdMs)
808           Если (ErrorMs < -20.0f)
810             Вызывает UE_LOGF(LogFusionVoice, Verbose, "Fixing %ls offset -> %f\n", *KeyZone->SoundWaveData->GetFName().ToString(), ErrorMs)
812           Записывает в CurrentVso значение FusionVoice::kVsoAmount * RenderSpeed
814         Иначе
816           Записывает в CurrentVso значение 0.0f
833   Обновляет RenderSpeed операцией += с CurrentVso
834   Если (RenderSpeed < 0.000f)
836     Записывает в RenderSpeed значение 0.000f
842 Объявляет — int32 NumInChannels = KeyZone->SoundWaveData->GetNumChannels();
843 Если (NumInChannels != Panner.GetCurrentGainMatrix().GetNumInChannels())
845   Вызывает Panner.Configure(NumInChannels, OutputBuffer)
846   Вызывает BuildGainMatrix(true)
851 Объявляет — FGainMatrix PrevGain = Panner.GetCurrentGainMatrix();
852 Вызывает BuildGainMatrix(false)
853 Объявляет — FGainMatrix WorkingGain = Panner.GetCurrentGainMatrix();
855 Цикл с условием — while (NumProcessed < InMaxNumSamples)
857   Записывает в NumToProcessThisPass значение FMath::Min((uint32)AudioRendering::kMicroSliceSize, NumRemaining)
858   Вызывает OutputBuffer.SetNumValidFrames(NumToProcessThisPass)
859   Вызывает OutputBuffer.ZeroData()
864   Вызывает AdsrVolume.Advance(static_cast<uint32> (NumToProcessThisPass * InSpeed))
865   Вызывает AdsrAssignable.Advance(static_cast<uint32> (NumToProcessThisPass * InSpeed))
868   Вызывает WorkingGain.Lerp(PrevGain, Panner.GetCurrentGainMatrix(), (float)NumProcessed / (float)InMaxNumSamples)
869   Обновляет WorkingGain операцией *= с AdsrVolume.GetValue()
872   Записывает в SamplePos значение ActiveRenderer->Render( OutputBuffer, SamplePos, KeyZone->SampleEndOffset, ResampleInc, PitchThisSlice, static_cast<double>(RenderSpeed), MaintainPitchWhenSpeedChanges, WorkingGain)
882   Вызывает ActiveRenderer->SetFrame((uint32)SamplePos)
883   Записывает в bHasRenderedAnySamples значение true
887   Если (!bSkipFilter)
891     Вызывает FilterCoefsRamper.Ramp()
892     Вызывает FilterGainRamper.Ramp()
894     Цикл — for (uint32 Ch = 0; Ch < InNumChannels; ++Ch)
896       Вызывает Filters[Ch].Process(OutputBuffer[Ch], OutputBuffer[Ch], NumToProcessThisPass, FilterCoefsRamper.GetCurrent(), FilterGainRamper.GetCurrent())
903   Вызывает OutputBuffer.IncrementChannelDataPointers(NumToProcessThisPass)
904   Обновляет NumProcessed операцией += с NumToProcessThisPass
905   Обновляет NumRemaining операцией -= с NumToProcessThisPass
913 Объявляет — float MaxLevel = 0.0f;
914 Цикл — for (uint32 SampleNum = 0; SampleNum < InMaxNumSamples; ++SampleNum)
916   Цикл — for (uint32 Ch = 0; Ch < InNumChannels; ++Ch)
918     Объявляет — float Level = FMath::Abs(OutData[Ch][SampleNum]);
919     Если (Level > MaxLevel)
921       Записывает в MaxLevel значение Level
925 Записывает в MaxAudioLevel значение MaxLevel
938 Объявляет — bool IsPortamentoEnabled = MySampler->GetIsPortamentoEnabled();
940 Объявляет — bool IsAudioLevelLow = MaxAudioLevel < 0.0001;
941 Объявляет — bool IsOutOfSampleData = AdsrVolume.GetStage() == EAdsrStage::Idle || SamplePos >= EndOfSampleData;
943 Если (IsAudioLevelLow && IsOutOfSampleData)
945   Если (!IsPortamentoEnabled || AdsrVolume.GetStage() == EAdsrStage::Idle)
947     Вызывает Kill()
963 Возвращает InMaxNumSamples
```

<a id="sym-655578"></a>

## FFusionVoice::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoice.cpp, строка 966 · function

```
bool FFusionVoice::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone)
```

AST · строки 966–976

```
968 Если ((VoiceID == InVoiceID || InVoiceID == FMidiVoiceId::Any()) && (MySampler == InSampler) && (InKeyzone == nullptr || KeyZone == InKeyzone))
972   Возвращает true
975 Возвращает false
```

<a id="sym-655579"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogFusionVoicePool)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655580"></a>

## FFusionVoicePool::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 17 · function

```
void FFusionVoicePool::SetSampleRate(float InSampleRate)
```

AST · строки 17–32

```
19 Если (SampleRate == InSampleRate)
21   Завершает вызов без значения
24 Объявляет — FScopeLock Lock(&PoolLock);
25 Вызывает KillVoices()
26 Вызывает FreeVoices()
27 Записывает в SampleRate значение InSampleRate
28 Если (!DynamicAllocAndFree || ClientSamplers.Num() > 0)
30   Вызывает AllocVoices()
```

<a id="sym-655581"></a>

## FFusionVoicePool::Lock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 34 · function

```
void FFusionVoicePool::Lock()
```

Передаёт управление PoolLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает PoolLock.Lock()
```

<a id="sym-655582"></a>

## FFusionVoicePool::Unlock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 39 · function

```
void FFusionVoicePool::Unlock()
```

Передаёт управление PoolLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает PoolLock.Unlock()
```

<a id="sym-655583"></a>

## FFusionVoicePool::GetDefault

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 44 · function

```
FSharedFusionVoicePoolPtr FFusionVoicePool::GetDefault(float InSampleRate)
```

Возвращает результат GetNamedPool с аргументами NAME_None, InSampleRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetNamedPool(NAME_None, InSampleRate)
```

<a id="sym-655584"></a>

## FFusionVoicePool::GetNamedPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 49 · function

```
FSharedFusionVoicePoolPtr FFusionVoicePool::GetNamedPool(FName InPoolName,float InSampleRate)
```

AST · строки 49–77

```
51 Объявляет — static FCriticalSection sVoicePoolLock;
52 Объявляет — FScopeLock Lock(&sVoicePoolLock);
54 Записывает в GVoicePools значение GVoicePools.FilterByPredicate([](const FPoolMap::ElementType& Pair) { if (FSharedFusionVoicePoolPtr SharedPool = (Pair.Value).Pin()) { return true; } return false; })
63 Объявляет — FPoolMapKey Key = MakeTuple(InPoolName, FMath::FloorToInt32(InSampleRate));
64 Если (TWeakPtr<FFusionVoicePool, ESPMode::ThreadSafe>* WeakPoolPtr = GVoicePools.Find(Key))
66   Если (FSharedFusionVoicePoolPtr SharedPool = (*WeakPoolPtr).Pin())
68     Возвращает SharedPool
72 Объявляет — const UFusionSamplerConfig* FusionConfig = ::GetDefault<UFusionSamplerConfig>();
74 Объявляет — FSharedFusionVoicePoolPtr NewPool = Create(FusionConfig->GetVoiceConfigForPoolName(InPoolName), InSampleRate);
75 Вызывает GVoicePools.Add(Key, NewPool.ToWeakPtr())
76 Возвращает NewPool
```

<a id="sym-655585"></a>

## FFusionVoicePool::GetNamedPool::__anon78491d8c0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 55 · function

```
FFusionVoicePool::GetNamedPool::__anon78491d8c0102(const FPoolMap::ElementType& Pair)
```

Лямбда AST · строки 55–61

```
54 Захват лямбды — []
56 Если (FSharedFusionVoicePoolPtr SharedPool = (Pair.Value).Pin())
58   Возвращает true
60 Возвращает false
```

<a id="sym-655586"></a>

## FFusionVoicePool::Create

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 79 · function

```
FSharedFusionVoicePoolPtr FFusionVoicePool::Create(const FFusionVoiceConfig & InConfig,float InSampleRate)
```

AST · строки 79–92

```
81 Объявляет — FSharedFusionVoicePoolPtr NewVoicePool = MakeShared<FFusionVoicePool, ESPMode::ThreadSafe>(InSampleRate);
83 Вызывает NewVoicePool->SetHardVoiceLimit(InConfig.NumTotalVoices)
84 Вызывает NewVoicePool->SetSoftVoiceLimit(InConfig.SoftVoiceLimit)
85 Вызывает NewVoicePool->SetFormantVolumeCorrection( InConfig.FormantDbCorrectionPerHalfStepDown, InConfig.FormantDbCorrectionPerHalfStepDown, InConfig.FormantDbCorrectionMaxUp, InConfig.FormantDbCorrectionMaxDown)
90 Вызывает NewVoicePool->SetIsMultithreading(true)
91 Возвращает NewVoicePool
```

<a id="sym-655587"></a>

## FFusionVoicePool::~FFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 94 · function

```
FFusionVoicePool::~FFusionVoicePool()
```

AST · строки 94–112

```
96 Объявляет — FScopeLock Lock(&PoolLock);
101 Объявляет — auto ClientsCopy = ClientSamplers;
103 Перебор — for (FFusionSampler* Sampler : ClientsCopy)
105   Вызывает Sampler->VoicePoolWillDestruct(this)
109 Операция — delete[]Voices
110 Записывает в Voices значение nullptr
```

<a id="sym-655588"></a>

## FFusionVoicePool::HardAllocatateVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 114 · function

```
void FFusionVoicePool::HardAllocatateVoices()
```

AST · строки 114–123

```
116 Если (!DynamicAllocAndFree)
118   Завершает вызов без значения
121 Вызывает AllocVoices()
122 Записывает в DynamicAllocAndFree значение false
```

<a id="sym-655589"></a>

## FFusionVoicePool::ReleaseHardAllocation

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 125 · function

```
void FFusionVoicePool::ReleaseHardAllocation()
```

AST · строки 125–140

```
127 Если (DynamicAllocAndFree)
129   Завершает вызов без значения
132 Записывает в DynamicAllocAndFree значение true
134 Объявляет — FScopeLock Lock(&PoolLock);
136 Если (ClientSamplers.Num() == 0)
138   Вызывает FreeVoices()
```

<a id="sym-655590"></a>

## FFusionVoicePool::SetIsMultithreading

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 142 · function

```
void FFusionVoicePool::SetIsMultithreading(bool InIsMultithreading)
```

AST · строки 142–147

```
144 Объявляет — FScopeLock Lock(&PoolLock);
146 Записывает в IsMultithreading значение InIsMultithreading
```

<a id="sym-655591"></a>

## FFusionVoicePool::AddClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 150 · function

```
void FFusionVoicePool::AddClient(FFusionSampler * InSampler)
```

AST · строки 150–169

```
152 Объявляет — FScopeLock Lock(&PoolLock);
156 Если (ClientSamplers.Contains(InSampler))
158   Завершает вызов без значения
161 Вызывает ClientSamplers.Add(InSampler)
163 Если (ClientSamplers.Num() == 1 && NumVoicesSetting > 0 && DynamicAllocAndFree)
167   Вызывает AllocVoices()
```

<a id="sym-655592"></a>

## FFusionVoicePool::RemoveClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 172 · function

```
void FFusionVoicePool::RemoveClient(FFusionSampler * InSampler)
```

AST · строки 172–188

```
174 Объявляет — FScopeLock Lock(&PoolLock);
176 Объявляет — int32 Index = ClientSamplers.Find(InSampler);
177 Если (Index == INDEX_NONE)
179   Завершает вызов без значения
182 Вызывает ClientSamplers.RemoveAt(Index)
184 Если (ClientSamplers.IsEmpty() && DynamicAllocAndFree)
186   Вызывает FreeVoices()
```

<a id="sym-655593"></a>

## FFusionVoicePool::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 190 · function

```
uint32 FFusionVoicePool::GetNumVoicesInUse()
```

AST · строки 190–209

```
192 Объявляет — FScopeLock Lock(&PoolLock);
194 Объявляет — uint32 NumInUse = 0;
195 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
197   Если (Voices[VoiceIdx].IsInUse())
199     Операция — NumInUse++
203 Если (NumInUse > PeakVoiceUsage)
205   Записывает в PeakVoiceUsage значение NumInUse
208 Возвращает NumInUse
```

<a id="sym-655594"></a>

## FFusionVoicePool::SetSoftVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 211 · function

```
void FFusionVoicePool::SetSoftVoiceLimit(uint32 NewSoftLimit)
```

AST · строки 211–222

```
213 Объявляет — FScopeLock Lock(&PoolLock);
215 Записывает в NewSoftLimit значение FMath::Clamp(NewSoftLimit, kMinPoolSize, NumVoicesSetting)
216 Записывает в SoftVoiceLimit значение NewSoftLimit
218 Если (NumAllocatedVoices > 0)
220   Вызывает FastReleaseExcessVoices()
```

<a id="sym-655595"></a>

## FFusionVoicePool::SetHardVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 224 · function

```
void FFusionVoicePool::SetHardVoiceLimit(uint32 NewPolyphony)
```

AST · строки 224–249

```
226 Объявляет — FScopeLock Lock(&PoolLock);
228 Если (NewPolyphony < kMinPoolSize)
230   Записывает в NewPolyphony значение kMinPoolSize
233 Если (NewPolyphony > kMaxPoolSize)
235   Записывает в NewPolyphony значение kMaxPoolSize
238 Записывает в NumVoicesSetting значение NewPolyphony
240 Если (SoftVoiceLimit > NumVoicesSetting)
242   Записывает в SoftVoiceLimit значение NumVoicesSetting
245 Если (ClientSamplers.Num() > 0 || !DynamicAllocAndFree)
247   Вызывает CreateVoices(NumVoicesSetting)
```

<a id="sym-655596"></a>

## FFusionVoicePool::SetFormantVolumeCorrection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 251 · function

```
void FFusionVoicePool::SetFormantVolumeCorrection(float DBPerHalfStepUp,float DBPerHalfStepDown,float DBMaxUp,float DBMaxDown)
```

AST · строки 251–257

```
253 Перебор — for (IStretcherAndPitchShifterFactory* Factory : IStretcherAndPitchShifterFactory::GetAllRegisteredFactories())
255   Вызывает Factory->SetFormantVolumeCorrection(DBPerHalfStepUp, DBPerHalfStepDown, DBMaxUp, DBMaxDown)
```

<a id="sym-655597"></a>

## FFusionVoicePool::ReleaseShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 259 · function

```
void FFusionVoicePool::ReleaseShifter(TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> InShifter)
```

AST · строки 259–264

```
261 Объявляет — FScopeLock Lock(&PoolLock);
262 Объявляет — IStretcherAndPitchShifterFactory* Factory = IStretcherAndPitchShifterFactory::FindFactory(InShifter->GetFactoryName());
263 Вызывает Factory->ReleasePitchShifter(InShifter)
```

<a id="sym-655598"></a>

## FFusionVoicePool::GetFreeVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 266 · function

```
FFusionVoice * FFusionVoicePool::GetFreeVoice(FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone,TFunction<bool (FFusionVoice *)> Handler,IStretcherAndPitchShifterFactory * PitchShifterFactory,bool AllowAlias,bool IsRendererForAlias)
```

AST · строки 266–482

```
275 Ветка препроцессора — #if 0
276   Если (AllowAlias && InKeyzone->IsSingleton())
278     Возвращает InKeyzone->SingletonFusionVoicePool->AllocateAlias(this, InSampler, InVoiceID, Handler, PitchShifterFactory)
282 Объявляет — FScopeLock Lock(&PoolLock);
285 Если (NumAllocatedVoices < 1)
287   Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Can't get free voice! NumAllocatedVoices <= 0!")
288   Возвращает nullptr
291 Если (InSampler == nullptr)
293   Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Can't get free voice! Passed in a null sampler!")
294   Возвращает nullptr
297 Если (!InKeyzone->SoundWaveData)
299   Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Asked to allocate a InSampler voice for an invalid sample")
300   Возвращает nullptr
304 Если (InKeyzone->TimeStretchConfig.bMaintainTime)
306   Если (!PitchShifterFactory)
308     Объявляет — FName FactoryName = InKeyzone->TimeStretchConfig.PitchShifter.Name;
309     Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Attempting to play a fusion InKeyzone that is set to \"maintain time\", but no shifter factory was available for assigned Pitch Shifter: %ls. Check project configuration! (%ls)", *FactoryName.ToString(), *InKeyzone->SoundWaveData->GetFName().ToString())
312     Возвращает nullptr
315   Если (InKeyzone->TimeStretchConfig.OriginalTempo <= 0.0f)
317     Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Attempting to play a fusion InKeyzone that is set to \"maintain time\", but the original tempo for the keyzone is invalid (OriginalTempo = %.2f)! Unable to perform pitch shifting or time stretching.", InKeyzone->TimeStretchConfig.OriginalTempo)
320     Возвращает nullptr
324 Объявляет — FFusionVoice* Voice = nullptr;
325 Объявляет — FFusionVoice* BestVoice = nullptr;
326 Объявляет — bool BestVoiceIsInUse = true;
329 Объявляет — uint32 VoiceIdx = 0;
330 Цикл — for (; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
332   Записывает в Voice значение &Voices[VoiceIdx]
339   Если (Voice->IsWaitingForAttack())
341     Переходит к следующей итерации — continue;
346   Если (Voice->MatchesIDs(InSampler, InVoiceID, InKeyzone) && Voice->IsInUse())
348     Вызывает Voice->Release()
354   Если (Voice->IsRendererForAlias())
356     Переходит к следующей итерации — continue;
362   Если (IsMultithreading && Voice->GetSampler() && !Voice->UsesSampler(InSampler))
364     Переходит к следующей итерации — continue;
370   Если (!Voice->IsInUse())
372     Записывает в BestVoiceIsInUse значение false
373     Записывает в BestVoice значение Voice
377     Выходит из ближайшего цикла или switch — break;
382   Если (Voice->Priority() == UFusionPatch::kVoicePriorityNoSteal || Voice->Priority() < InKeyzone->Priority)
385     Переходит к следующей итерации — continue;
389   Если (!BestVoice)
391     Записывает в BestVoice значение Voice
392     Переходит к следующей итерации — continue;
396   Объявляет — int32 BestPriority = BestVoice->Priority();
397   Объявляет — int32 VoicePriority = Voice->Priority();
398   Если (BestPriority > VoicePriority)
400     Переходит к следующей итерации — continue;
403   Если (BestPriority < VoicePriority)
405     Записывает в BestVoice значение Voice
406     Переходит к следующей итерации — continue;
409   Объявляет — using namespace Harmonix::Dsp::Modulators;
412   Объявляет — EAdsrStage BestStage = BestVoice->GetAdsrStage();
413   Объявляет — EAdsrStage VoiceStage = Voice->GetAdsrStage();
416   Если ((BestStage == EAdsrStage::Release && VoiceStage != EAdsrStage::Release) || (BestStage != EAdsrStage::Release && VoiceStage == EAdsrStage::Release))
419     Если (VoiceStage == EAdsrStage::Release)
421       Записывает в BestVoice значение Voice
423     Переходит к следующей итерации — continue;
428   Объявляет — uint32 BestAge = BestVoice->GetAge();
429   Объявляет — uint32 VoiceAge = Voice->GetAge();
430   Если (VoiceAge > BestAge || (VoiceAge == BestAge && Voice->GetCombinedAudioLevel() < BestVoice->GetCombinedAudioLevel()))
433     Записывает в BestVoice значение Voice
434     Переходит к следующей итерации — continue;
439 Цикл — for (++VoiceIdx; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
441   Записывает в Voice значение &Voices[VoiceIdx]
442   Если (Voice->MatchesIDs(InSampler, InVoiceID, InKeyzone) && Voice->IsInUse())
444     Вызывает Voice->Release()
449 Если (!BestVoice)
451   Вызывает UE_LOGF(LogFusionVoicePool, Verbose, "Can't get free voice! Failed to find an available voice.")
452   Возвращает nullptr
456 Если (InKeyzone->TimeStretchConfig.bMaintainTime && !BestVoice->GetPitchShifter() && !PitchShifterFactory->HasFreePitchShifters(InKeyzone->TimeStretchConfig))
458   Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Can't get free voice! Voice needs a shifter but we don't have one!")
459   Возвращает nullptr
463 Вызывает BestVoice->Kill()
464 Объявляет — TSharedPtr<IStretcherAndPitchShifter, ESPMode::ThreadSafe> ShifterToUse = nullptr;
465 Если (InKeyzone->TimeStretchConfig.bMaintainTime)
467   Записывает в ShifterToUse значение PitchShifterFactory->GetFreePitchShifter(InKeyzone->TimeStretchConfig)
468   Вызывает check(ShifterToUse)
471 Если (BestVoice->AssignIDs(InSampler, InKeyzone, InVoiceID, Handler, ShifterToUse))
473   Вызывает UE_LOGF(LogFusionVoicePool, Verbose, "Successfully returning fusion voice from fusion voice pool.")
474   Вызывает BestVoice->SetIsRendererForAlias(IsRendererForAlias)
475   Возвращает BestVoice
477 Иначе
479   Вызывает UE_LOGF(LogFusionVoicePool, Warning, "Can't get free voice! Failed to Assign IDs!")
480   Возвращает nullptr
```

<a id="sym-655599"></a>

## FFusionVoicePool::HasVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 484 · function

```
bool FFusionVoicePool::HasVoice(FFusionSampler * InOwner,FMidiVoiceId InVoiceId)
```

AST · строки 484–495

```
486 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < GetHardVoiceLimit(); ++VoiceIdx)
488   Объявляет — FFusionVoice* Voice = GetVoice(VoiceIdx);
489   Если (Voice->IsInUse() && Voice->MatchesIDs(InOwner, InVoiceId))
491     Возвращает true
494 Возвращает false
```

<a id="sym-655600"></a>

## FFusionVoicePool::FastReleaseExcessVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 497 · function

```
uint32 FFusionVoicePool::FastReleaseExcessVoices(FFusionSampler * InSampler)
```

AST · строки 497–590

```
499 Объявляет — FScopeLock Lock(&PoolLock);
502 Объявляет — FFusionVoice* VoicesInUse[kMaxPoolSize];
503 Объявляет — uint32 NumVoicesInUse = 0;
505 Если (InSampler)
507   Записывает в NumVoicesInUse значение InSampler->GetNumVoicesInUse(VoicesInUse)
509 Иначе
511   Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < GetHardVoiceLimit(); ++VoiceIdx)
513     Объявляет — FFusionVoice* Voice = GetVoice(VoiceIdx);
515     Если (!Voice->IsWaitingForAttack() && !Voice->IsInUse())
517       Переходит к следующей итерации — continue;
520     Записывает в VoicesInUse[NumVoicesInUse] значение Voice
521     Операция — NumVoicesInUse++
528 Если (IsMultithreading)
530   Возвращает NumVoicesInUse
534 Объявляет — uint32 SoftLimit = 0;
535 Если (InSampler)
537   Записывает в SoftLimit значение InSampler->GetMaxNumVoices()
539 Иначе
541   Записывает в SoftLimit значение GetSoftVoiceLimit()
544 Объявляет — int32 NumVoicesOverLimit = NumVoicesInUse - SoftLimit;
546 Объявляет — FFusionVoice* BestVoiceToRelease = nullptr;
547 Объявляет — int32 BestVoiceIdx = 0;
548 Цикл с условием — while (NumVoicesOverLimit > 0)
550   Записывает в BestVoiceToRelease значение nullptr
553   Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumVoicesInUse; ++VoiceIdx)
555     Объявляет — FFusionVoice* Voice = VoicesInUse[VoiceIdx];
558     Если (VoicesInUse[VoiceIdx] == nullptr)
560       Переходит к следующей итерации — continue;
564     Если (BestVoiceToRelease == nullptr)
566       Записывает в BestVoiceToRelease значение Voice
567       Записывает в BestVoiceIdx значение VoiceIdx
571     Если (Voice->Priority() > BestVoiceToRelease->Priority() || (Voice->Priority() == BestVoiceToRelease->Priority() && Voice->GetAge() > BestVoiceToRelease->GetAge()))
574       Записывает в BestVoiceToRelease значение Voice
575       Записывает в BestVoiceIdx значение VoiceIdx
579   Если (BestVoiceToRelease)
581     Вызывает BestVoiceToRelease->FastRelease()
583     Записывает в VoicesInUse[BestVoiceIdx] значение nullptr
584     Операция — --NumVoicesOverLimit
585     Записывает в BestVoiceToRelease значение nullptr
589 Возвращает NumVoicesInUse
```

<a id="sym-655601"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 592 · function

```
void FFusionVoicePool::KillVoices()
```

AST · строки 592–602

```
595 Объявляет — FScopeLock Lock(&PoolLock);
597 Объявляет — FFusionVoice* Voice = nullptr;
598 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
600   Вызывает Voices[VoiceIdx].Kill()
```

<a id="sym-655602"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 604 · function

```
void FFusionVoicePool::KillVoices(const FFusionSampler * InSampler,bool NoCallbacks)
```

AST · строки 604–622

```
606 Вызывает check(InSampler != nullptr)
608 Объявляет — FScopeLock Lock(&PoolLock);
610 Объявляет — FFusionVoice* Voice = nullptr;
611 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
613   Если (Voices[VoiceIdx].UsesSampler(InSampler))
615     Если (NoCallbacks)
617       Вызывает Voices[VoiceIdx].SetRelinquishHandler(nullptr)
619     Вызывает Voices[VoiceIdx].Kill()
```

<a id="sym-655603"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 625 · function

```
void FFusionVoicePool::KillVoices(const FKeyzoneSettings * InKeyzone)
```

AST · строки 625–639

```
627 Вызывает check(InKeyzone != nullptr)
629 Объявляет — FScopeLock Lock(&PoolLock);
631 Объявляет — FFusionVoice* Voice = nullptr;
632 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
634   Если (Voices[VoiceIdx].UsesKeyzone(InKeyzone))
636     Вызывает Voices[VoiceIdx].Kill()
```

<a id="sym-655604"></a>

## FFusionVoicePool::GetVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 641 · function

```
FFusionVoice * FFusionVoicePool::GetVoice(uint32 VoiceIdx)
```

AST · строки 641–645

```
643 Вызывает check(VoiceIdx < NumAllocatedVoices)
644 Возвращает &Voices[VoiceIdx]
```

<a id="sym-655605"></a>

## FFusionVoicePool::AllocVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 648 · function

```
void FFusionVoicePool::AllocVoices()
```

AST · строки 648–652

```
650 Вызывает CreateVoices(NumVoicesSetting)
651 Вызывает CreateShifters()
```

<a id="sym-655606"></a>

## FFusionVoicePool::CreateVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 655 · function

```
void FFusionVoicePool::CreateVoices(uint16 InNumToAllocate)
```

AST · строки 655–682

```
657 Вызывает check(InNumToAllocate > 0)
661 Объявляет — FScopeLock Lock(&PoolLock);
662 Вызывает KillVoices()
663 Записывает в NumAllocatedVoices значение 0
667 Операция — delete[]Voices
668 Записывает в Voices значение nullptr
669 Записывает в Voices значение new FFusionVoice[InNumToAllocate]
671 Цикл — for (uint16 VoiceIdx = 0; VoiceIdx < InNumToAllocate; ++VoiceIdx)
673   Вызывает Voices[VoiceIdx].Init(this, VoiceIdx)
676 Записывает в PeakVoiceUsage значение 0
681 Записывает в NumAllocatedVoices значение InNumToAllocate
```

<a id="sym-655607"></a>

## FFusionVoicePool::CreateShifters

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 684 · function

```
void FFusionVoicePool::CreateShifters()
```

Передаёт управление KillVoices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает KillVoices()
```

<a id="sym-655608"></a>

## FFusionVoicePool::FreeVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/FusionVoicePool.cpp, строка 689 · function

```
void FFusionVoicePool::FreeVoices()
```

AST · строки 689–705

```
691 Объявляет — bool FoundVoiceInUse = false;
692 Цикл — for (uint32 VoiceIdx = 0; VoiceIdx < NumAllocatedVoices; ++VoiceIdx)
694   Если (Voices[VoiceIdx].IsInUse())
696     Записывает в FoundVoiceInUse значение true
697     Выходит из ближайшего цикла или switch — break;
700 Вызывает check(!FoundVoiceInUse)
701 Записывает в NumAllocatedVoices значение 0
703 Операция — delete[]Voices
704 Записывает в Voices значение nullptr
```

<a id="sym-655609"></a>

## FFusionPatchSettings::FFusionPatchSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/FusionPatchSettings.cpp, строка 6 · function

```
FFusionPatchSettings::FFusionPatchSettings()
```

AST · строки 6–19

```
7 Инициализирует — : VolumeDb(0.0f) , DownPitchBendCents(-200.0f) , UpPitchBendCents(200.0f) , FineTuneCents(0.0f) , StartPointOffsetMs(0.0f) , MaxVoices(32) , KeyzoneSelectMode(EKeyzoneSelectMode::Layers)
15 Записывает в Adsr[0].Target значение EAdsrTarget::Volume
16 Записывает в Adsr[1].Target значение EAdsrTarget::FilterFreq
17 Записывает в Lfo[0].Target значение ELfoTarget::Pan
18 Записывает в Lfo[1].Target значение ELfoTarget::Pitch
```

<a id="sym-655610"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogKeyzoneSettings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655611"></a>

## FKeyzoneSettings::FKeyzoneSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 15 · function

```
FKeyzoneSettings::FKeyzoneSettings()
```

Выполняет присваивание Adsr.Target из EAdsrTarget::Volume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Adsr.Target значение EAdsrTarget::Volume
```

<a id="sym-655612"></a>

## FKeyzoneSettings::~FKeyzoneSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 20 · function

```
FKeyzoneSettings::~FKeyzoneSettings()
```

AST · строки 20–26

```
22 Если (SoundWaveData.IsValid() && SoundWaveData->GetLoadingBehavior() == ESoundWaveLoadingBehavior::ForceInline)
24   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveForceInlineSoundWave(SoundWaveData.ToSharedRef())
```

<a id="sym-655613"></a>

## FKeyzoneSettings::InitProxyData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 28 · function

```
void FKeyzoneSettings::InitProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 28–72

```
30 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FKeyzoneSettings_InitProxyData)
32 Вызывает UE_LOGF(LogKeyzoneSettings, Verbose, "Initializing new KeyzoneSettings proxy")
35 Если (!ensure(SoundWave))
37   Завершает вызов без значения
40 Если (SoundWaveData.IsValid() && SoundWaveData->GetLoadingBehavior() == ESoundWaveLoadingBehavior::ForceInline)
43   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveForceInlineSoundWave(SoundWaveData.ToSharedRef())
46 Объявляет — TSharedPtr<Audio::IProxyData> AudioProxy = SoundWave->CreateProxyData(InitParams);
47 Объявляет — TSharedPtr<FSoundWaveProxy> TempSoundWaveProxy = StaticCastSharedPtr<FSoundWaveProxy>(AudioProxy);
48 Если (!ensureMsgf(TempSoundWaveProxy, TEXT("FKeyzoneSettings::InitProxyData: CreateProxyData did not return an FSoundWaveProxy for '%s'"), *SoundWave->GetName()))
50   Завершает вызов без значения
52 Записывает в SoundWaveData значение TempSoundWaveProxy->GetSoundWaveDataRef()
53 Вызывает check(SoundWaveData)
55 Если (SoundWaveData->GetLoadingBehavior() == ESoundWaveLoadingBehavior::ForceInline)
57   Вызывает IStreamingManager::Get().GetAudioStreamingManager().AddForceInlineSoundWave(SoundWaveData.ToSharedRef())
62 Записывает в SoundWave значение nullptr
64 Если (UseSingletonVoicePool && !SingletonFusionVoicePool)
66   Записывает в SingletonFusionVoicePool значение MakeShared<FSingletonFusionVoicePool>(FSingletonFusionVoicePool::kMaxSingletonAliases, *this)
68 Иначе
68   Если (SingletonFusionVoicePool)
70     Вызывает SingletonFusionVoicePool.Reset()
```

<a id="sym-655614"></a>

## FKeyzoneSettings::ContainsNoteAndVelocity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 74 · function

```
bool FKeyzoneSettings::ContainsNoteAndVelocity(uint8 InNote,uint8 InVelocity) const
```

AST · строки 74–78

```
76 Возвращает (InNote >= MinNote && InNote <= MaxNote) && (InVelocity >= MinVelocity && InVelocity <= MaxVelocity)
```

<a id="sym-655615"></a>

## FKeyzoneSettings::SetVolumeDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 80 · function

```
void FKeyzoneSettings::SetVolumeDb(float Db)
```

AST · строки 80–84

```
82 Записывает в Db значение HarmonixDsp::ClampDB(Db)
83 Записывает в Gain значение HarmonixDsp::DBToLinear(Db)
```

<a id="sym-655616"></a>

## FKeyzoneSettings::GetVolumeDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.cpp, строка 86 · function

```
float FKeyzoneSettings::GetVolumeDb() const
```

AST · строки 86–89

```
88 Возвращает HarmonixDsp::LinearToDB(FMath::Clamp(Gain, 0.0f, 1.0f))
```

<a id="sym-655617"></a>

## FSingletonFusionVoicePool::FSingletonFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 8 · function

```
FSingletonFusionVoicePool::FSingletonFusionVoicePool(int32 InMaxInstances,FKeyzoneSettings & InKeyzoneRef)
```

AST · строки 8–28

```
9 Инициализирует — : KeyzoneRef(InKeyzoneRef)
11 Вызывает PrimaryTracker.CachedBuffer.Configure( EAudioBufferChannelLayout::Raw, AudioRendering::kFramesPerRenderBuffer, EAudioBufferCleanupMode::Delete )
17 Вызывает ReleasingTracker.CachedBuffer.Configure( EAudioBufferChannelLayout::Raw, AudioRendering::kFramesPerRenderBuffer, EAudioBufferCleanupMode::Delete )
23 Вызывает Aliases.Reserve(InMaxInstances)
24 Цикл — for (int32 idx = 0; idx < InMaxInstances; ++idx)
26   Вызывает Aliases.Add(this)
```

<a id="sym-655618"></a>

## FSingletonFusionVoicePool::SamplerDisconnecting

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 31 · function

```
void FSingletonFusionVoicePool::SamplerDisconnecting(const FFusionSampler * Sampler)
```

AST · строки 31–40

```
33 Перебор — for (FAliasFusionVoice& AliasVoice : Aliases)
35   Если (AliasVoice.IsInUse() && AliasVoice.GetSampler() == Sampler)
37     Вызывает AliasVoice.Kill()
```

<a id="sym-655619"></a>

## FSingletonFusionVoicePool::AllocateAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 43 · function

```
FFusionVoice * FSingletonFusionVoicePool::AllocateAlias(FFusionVoicePool * InPool,FFusionSampler * InSampler,FMidiVoiceId InVoiceID,TFunction<bool (FFusionVoice *)> Handler,IStretcherAndPitchShifterFactory * PitchShifterFactory)
```

AST · строки 43–139

```
50 Объявляет — FScopeLock Lock(&PoolLock);
52 Если (InPool)
54   Вызывает InPool->Lock()
60 Перебор — for (FAliasFusionVoice& AliasVoice : Aliases)
62   Если (AliasVoice.IsInUse() && AliasVoice.MatchesIDs(InSampler, InVoiceID, &KeyzoneRef))
64     Вызывает AliasVoice.Kill()
70 Объявляет — FFusionVoice* PrimaryVoice = PrimaryTracker.Voice;
71 Объявляет — bool IsInSetupStage = PrimaryVoice ? PrimaryVoice->GetAdsrStage() == Harmonix::Dsp::Modulators::EAdsrStage::Setup : false;
72 Объявляет — bool HasProducedSamples = PrimaryVoice ? PrimaryVoice->GetPlaybackPos() > (PrimaryVoice->GetEndOfSampleData() - (double)AudioRendering::kFramesPerRenderBuffer) : false;
73 Если (PrimaryVoice && !IsInSetupStage && HasProducedSamples)
75   Если (ReleasingTracker.Voice)
77     Вызывает ReleasingTracker.Voice->Kill()
80   Записывает в ReleasingTracker значение PrimaryTracker
81   Записывает в PrimaryTracker.Voice значение nullptr
82   Вызывает PrimaryVoice->Release()
83   Записывает в PrimaryVoice значение nullptr
84   Записывает в DriverVoice значение nullptr
87 Иначе
87   Если (!PrimaryVoice)
89     Если (!ensure(InPool))
91       Возвращает nullptr
94     Записывает в PrimaryVoice значение PrimaryTracker.Voice = InPool->GetFreeVoice( InSampler, InVoiceID, &KeyzoneRef, [this](FFusionVoice* HandleVoice) { return Relinquish(HandleVoice); }, PitchShifterFactory, false, true)
106     Если (!ensure(PrimaryVoice))
108       Вызывает InPool->Unlock()
109       Возвращает nullptr
113 Перебор — for (FAliasFusionVoice& AliasVoice : Aliases)
115   Если (!AliasVoice.IsInUse())
117     Вызывает AliasVoice.Activate(InSampler, InVoiceID, PrimaryVoice, Handler)
118     Если (!DriverVoice)
120       Записывает в DriverVoice значение &AliasVoice
122     Операция — NumActiveAliases++
123     Если (InPool)
125       Вызывает InPool->Unlock()
128     Возвращает &AliasVoice
132 Если (InPool)
134   Вызывает InPool->Unlock()
137 Вызывает ensureMsgf(false, TEXT("failed to allocate an alias voice"))
138 Возвращает nullptr
```

<a id="sym-655620"></a>

## FSingletonFusionVoicePool::AllocateAlias::__anond40c64bf0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 99 · function

```
FSingletonFusionVoicePool::AllocateAlias::__anond40c64bf0102(FFusionVoice* HandleVoice)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Возвращает Relinquish(HandleVoice)
```

<a id="sym-655621"></a>

## FSingletonFusionVoicePool::GetPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 141 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSingletonFusionVoicePool::GetPitchShifter() const
```

AST · строки 141–144

```
143 Возвращает (PrimaryTracker.Voice) ? PrimaryTracker.Voice->GetPitchShifter() : nullptr
```

<a id="sym-655622"></a>

## FSingletonFusionVoicePool::GetAdsrStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 146 · function

```
Harmonix::Dsp::Modulators::EAdsrStage FSingletonFusionVoicePool::GetAdsrStage(const FAliasFusionVoice * InAlias) const
```

AST · строки 146–165

```
148 Объявляет — using namespace Harmonix::Dsp::Modulators;
151 Если (!InAlias->GetRealVoice())
153   Возвращает EAdsrStage::Idle
158 Если (InAlias != DriverVoice && InAlias->GetState() == FAliasFusionVoice::EState::Released)
160   Возвращает EAdsrStage::Idle
164 Возвращает InAlias->GetRealVoice()->GetAdsrStage()
```

<a id="sym-655623"></a>

## FSingletonFusionVoicePool::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 167 · function

```
void FSingletonFusionVoicePool::SetPitchOffset(FAliasFusionVoice * InAlias,double InNumCents)
```

AST · строки 167–175

```
169 Объявляет — FFusionVoice* RealVoice = InAlias->GetRealVoice();
170 Если (!RealVoice)
172   Завершает вызов без значения
174 Вызывает RealVoice->SetPitchOffset(InNumCents)
```

<a id="sym-655624"></a>

## FSingletonFusionVoicePool::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 179 · function

```
void FSingletonFusionVoicePool::AttackWithTargetNote(FAliasFusionVoice * InAlias,uint8 MidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs,const char * InFilePath)
```

AST · строки 179–226

```
197 Объявляет — FFusionVoice* RealVoice = InAlias->GetRealVoice();
198 Если (!RealVoice)
200   Завершает вызов без значения
203 Если (RealVoice->IsWaitingForAttack())
205   Ветка препроцессора — #if FUSION_VOICE_DEBUG_DUMP_ENABLED
206     Вызывает RealVoice->AttackWithTargetNote( MidiNoteNumber, InGain, InEventTick, InTriggerTick, InStartPointMs, InFilePath)
213     Ветка препроцессора — #else
214       Вызывает RealVoice->AttackWithTargetNote( MidiNoteNumber, InGain, InEventTick, InTriggerTick, InStartPointMs)
222 Иначе
224   Вызывает RealVoice->SetPitchShiftForMidiNote(MidiNoteNumber)
```

<a id="sym-655625"></a>

## FSingletonFusionVoicePool::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 228 · function

```
void FSingletonFusionVoicePool::Release(FAliasFusionVoice * InAlias)
```

AST · строки 228–251

```
230 Если (InAlias != DriverVoice)
232   Завершает вызов без значения
237 Перебор — for (auto& Alias : Aliases)
239   Если (&Alias != DriverVoice && Alias.IsStartingOrRunning() && Alias.GetRealVoice() == InAlias->GetRealVoice())
242     Записывает в DriverVoice значение &Alias
243     Вызывает InAlias->GetRealVoice()->SetSampler(DriverVoice->GetSampler())
244     Завершает вызов без значения
250 Вызывает InAlias->GetRealVoice()->Release()
```

<a id="sym-655626"></a>

## FSingletonFusionVoicePool::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 253 · function

```
void FSingletonFusionVoicePool::FastRelease(FAliasFusionVoice * InAlias)
```

AST · строки 253–276

```
255 Если (InAlias != DriverVoice)
257   Завершает вызов без значения
262 Перебор — for (auto& Alias : Aliases)
264   Если (&Alias != DriverVoice && Alias.IsStartingOrRunning() && Alias.GetRealVoice() == InAlias->GetRealVoice())
267     Записывает в DriverVoice значение &Alias
268     Вызывает InAlias->GetRealVoice()->SetSampler(DriverVoice->GetSampler())
269     Завершает вызов без значения
275 Вызывает InAlias->GetRealVoice()->FastRelease()
```

<a id="sym-655627"></a>

## FSingletonFusionVoicePool::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 278 · function

```
void FSingletonFusionVoicePool::Kill(FAliasFusionVoice * InAlias)
```

AST · строки 278–332

```
280 Вызывает check(NumActiveAliases > 0)
281 Операция — NumActiveAliases--
283 Если (InAlias != DriverVoice)
288   Если (ReleasingTracker.Voice && InAlias->GetRealVoice() == ReleasingTracker.Voice)
291     Перебор — for (auto& Alias : Aliases)
293       Если (&Alias != InAlias && Alias.GetRealVoice() == ReleasingTracker.Voice)
295         Завершает вызов без значения
299     Вызывает ReleasingTracker.Voice->Kill()
300     Записывает в ReleasingTracker.Voice значение nullptr
302   Завершает вызов без значения
305 Если (!InAlias->GetRealVoice())
307   Завершает вызов без значения
313 Записывает в DriverVoice значение nullptr
314 Если (NumActiveAliases)
316   Перебор — for (auto& Alias : Aliases)
318     Если (&Alias != DriverVoice && Alias.IsStartingOrRunning() && Alias.GetRealVoice() == InAlias->GetRealVoice())
322       Записывает в DriverVoice значение &Alias
323       Вызывает InAlias->GetRealVoice()->SetSampler(DriverVoice->GetSampler())
324       Завершает вызов без значения
331 Вызывает InAlias->GetRealVoice()->Kill()
```

<a id="sym-655628"></a>

## FSingletonFusionVoicePool::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 334 · function

```
bool FSingletonFusionVoicePool::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone)
```

AST · строки 334–342

```
336 Объявляет — bool DoesPrimaryMatch = (PrimaryTracker.Voice) ? PrimaryTracker.Voice->MatchesIDs(InSampler, InVoiceID, InKeyzone) : false;
338 Объявляет — bool DoesReleasingMatch = (ReleasingTracker.Voice) ? ReleasingTracker.Voice->MatchesIDs(InSampler, InVoiceID, InKeyzone) : false;
341 Возвращает DoesPrimaryMatch || DoesReleasingMatch
```

<a id="sym-655629"></a>

## FSingletonFusionVoicePool::UsesKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 344 · function

```
bool FSingletonFusionVoicePool::UsesKeyzone(const FKeyzoneSettings * InKeyzone) const
```

AST · строки 344–348

```
347 Возвращает (&KeyzoneRef == InKeyzone) && (PrimaryTracker.Voice || ReleasingTracker.Voice)
```

<a id="sym-655630"></a>

## FSingletonFusionVoicePool::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 350 · function

```
void FSingletonFusionVoicePool::SetupLfo(const FAliasFusionVoice * InAlias,int32 Index,const FLfoSettings & InSettings)
```

AST · строки 350–358

```
352 Если (InAlias != DriverVoice || !PrimaryTracker.Voice)
354   Завершает вызов без значения
357 Вызывает PrimaryTracker.Voice->SetupLfo(Index, InSettings)
```

<a id="sym-655631"></a>

## FSingletonFusionVoicePool::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 360 · function

```
uint32 FSingletonFusionVoicePool::Process(FAliasFusionVoice * InAlias,uint32 SliceIndex,uint32 SubsliceIndex,float ** Output,uint32 InNumChannels,uint32 InMaxNumSamples,float InSpeed,float InTempoBPM,bool MaintainPitchWhenSpeedChanges)
```

AST · строки 360–399

```
371 Объявляет — FCachedVoiceTracker& VoiceTracker = (InAlias->GetRealVoice() == PrimaryTracker.Voice) ? PrimaryTracker : ReleasingTracker;
373 Если (VoiceTracker.SliceIndex != SliceIndex || VoiceTracker.SubsliceIndex != SubsliceIndex)
376   Записывает в VoiceTracker.NumFramesLastRendered значение VoiceTracker.Voice->Process( SliceIndex, SubsliceIndex, VoiceTracker.CachedBuffer.GetData(), InNumChannels, InMaxNumSamples, InSpeed, InTempoBPM, MaintainPitchWhenSpeedChanges)
386   Записывает в VoiceTracker.SliceIndex значение SliceIndex
387   Записывает в VoiceTracker.SubsliceIndex значение SubsliceIndex
391 Вызывает check(InNumChannels <= (uint32)VoiceTracker.CachedBuffer.GetMaxNumChannels())
392 Вызывает check(InMaxNumSamples <= (uint32)VoiceTracker.CachedBuffer.GetMaxNumFrames())
394 Цикл — for (uint32 ch = 0; ch < InNumChannels; ++ch)
396   Вызывает FMemory::Memcpy(Output[ch], VoiceTracker.CachedBuffer.GetData()[ch], sizeof(float) * InMaxNumSamples)
398 Возвращает VoiceTracker.NumFramesLastRendered
```

<a id="sym-655632"></a>

## FSingletonFusionVoicePool::Relinquish

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.cpp, строка 401 · function

```
bool FSingletonFusionVoicePool::Relinquish(FFusionVoice * InVoice)
```

AST · строки 401–421

```
403 Объявляет — FScopeLock Lock(&PoolLock);
405 Объявляет — FCachedVoiceTracker& VoiceTracker = (InVoice == PrimaryTracker.Voice) ? PrimaryTracker : ReleasingTracker;
407 Перебор — for (auto& Ailas : Aliases)
409   Если (Ailas.IsInUse() && Ailas.GetRealVoice() == InVoice)
411     Вызывает Ailas.ClearVoice()
415 Записывает в VoiceTracker.Voice значение nullptr
416 Если (&VoiceTracker == &PrimaryTracker)
418   Записывает в DriverVoice значение nullptr
420 Возвращает true
```

<a id="sym-655633"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogGainMatrix)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655634"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 12 · prototype

```
LLM_DEFINE_TAG(Harmonix_GainMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-655635"></a>

## FGainMatrix::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 18 · function

```
void FGainMatrix::Init()
```

AST · строки 18–30

```
20 Вызывает LLM_SCOPE_BYTAG(Harmonix_GainMatrix)
22 Объявляет — void* Mem = FMemory::Malloc(sizeof(FGainMatrix), 16);
23 Записывает в sUnity значение new(Mem) FGainMatrix(FAudioBuffer::kMaxChannelsInAudioBuffer, FAudioBuffer::kMaxChannelsInAudioBuffer, EAudioBufferChannelLayout::Raw, 0.0f)
25 Объявляет — FGainMatrix& GainMatrix = *sUnity;
26 Цикл — for (int32 Idx = 0; Idx < FAudioBuffer::kMaxChannelsInAudioBuffer; ++Idx)
28   Записывает в GainMatrix[Idx].f[Idx] значение 1.0f
```

<a id="sym-655636"></a>

## FGainMatrix::SetFromLegacyStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 32 · function

```
void FGainMatrix::SetFromLegacyStereo(float InGain,float InPan)
```

AST · строки 32–61

```
34 Объявляет — float RtoR = FMath::Min(1.0f, InPan + 1.0f);
35 Объявляет — float RtoL = 1.0f - RtoR;
36 Объявляет — float LtoL = FMath::Min(1.0f, 1.0f - InPan);
37 Объявляет — float LtoR = 1.0f - LtoL;
39 Если (NumInChannels > 1)
42   Записывает в GainsArray[0].f[0] значение InGain * LtoL
45   Записывает в GainsArray[0].f[1] значение InGain * LtoR
48   Записывает в GainsArray[1].f[1] значение InGain * RtoR
51   Записывает в GainsArray[1].f[0] значение InGain * RtoL
53 Иначе
56   Записывает в GainsArray[0].f[0] значение InGain * LtoL
59   Записывает в GainsArray[0].f[1] значение InGain * RtoR
```

<a id="sym-655637"></a>

## FGainMatrix::SetFromNewStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 63 · function

```
void FGainMatrix::SetFromNewStereo(float InGain,float InPan,float InMax,const FGainTable * InGainTable)
```

AST · строки 63–73

```
65 Если (NumInChannels == 1)
68   Возвращает Set(InGain, -InPan, InGainTable)
72 Возвращает SetFromLegacyStereo(InGain, InPan / InMax)
```

<a id="sym-655638"></a>

## FGainMatrix::SetFromMinusOneToOneSurroundPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 75 · function

```
void FGainMatrix::SetFromMinusOneToOneSurroundPan(float InGain,float InPan,const FGainTable * InGainTable)
```

AST · строки 75–82

```
80 Обновляет InPan операцией *= с (float)(-UE_PI)
81 Вызывает Set(InGain, InPan, InGainTable)
```

<a id="sym-655639"></a>

## FGainMatrix::SetFromPolarDegrees

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 84 · function

```
void FGainMatrix::SetFromPolarDegrees(float InGain,float InPan,const FGainTable * InGainTable)
```

AST · строки 84–88

```
86 Записывает в InPan значение (InPan / 180.0f) * (float)(-UE_PI)
87 Вызывает Set(InGain, InPan, InGainTable)
```

<a id="sym-655640"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 90 · function

```
void FGainMatrix::Set(float InGain,ESpeakerChannelAssignment InChannelAssignment,const FGainTable * InGainTable)
```

AST с фрагментами · строки 90–140

```
92 Фрагмент с неоднозначным синтаксисом — operator=(0.0f)
92 Операция — ;
94 Если (!InGainTable)
96   Записывает в InGainTable значение &FGainTable::Get()
99 Выбор ветви — switch (InChannelAssignment)
101   Ветка ESpeakerChannelAssignment::Center
102   Ветка ESpeakerChannelAssignment::LFE
103   Ветка ESpeakerChannelAssignment::LeftFront
104   Ветка ESpeakerChannelAssignment::RightFront
105   Ветка ESpeakerChannelAssignment::LeftSurround
106   Ветка ESpeakerChannelAssignment::RightSurround
107   Ветка ESpeakerChannelAssignment::LeftRear
108   Ветка ESpeakerChannelAssignment::RightRear
109   Ветка ESpeakerChannelAssignment::AmbisonicW
110   Ветка ESpeakerChannelAssignment::AmbisonicX
111   Ветка ESpeakerChannelAssignment::AmbisonicY
112   Ветка ESpeakerChannelAssignment::AmbisonicZ
113     Вызывает InGainTable->GetGainsForDirectAssignment(InChannelAssignment, GainsArray[0])
114     Выходит из ближайшего цикла или switch — break;
115   Ветка ESpeakerChannelAssignment::FrontPair
116     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::LeftFront, GainsArray[0])
117     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::RightFront, GainsArray[1])
118     Выходит из ближайшего цикла или switch — break;
119   Ветка ESpeakerChannelAssignment::CenterAndLFE
120     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::Center, GainsArray[0])
121     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::LFE, GainsArray[1])
122     Выходит из ближайшего цикла или switch — break;
123   Ветка ESpeakerChannelAssignment::SurroundPair
124     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::LeftSurround, GainsArray[0])
125     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::RightSurround, GainsArray[1])
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ESpeakerChannelAssignment::RearPair
128     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::LeftRear, GainsArray[0])
129     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::RightRear, GainsArray[1])
130     Выходит из ближайшего цикла или switch — break;
131   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
132     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::AmbisonicW, GainsArray[0])
133     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::AmbisonicX, GainsArray[1])
134     Выходит из ближайшего цикла или switch — break;
135   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
136     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::AmbisonicY, GainsArray[0])
137     Вызывает InGainTable->GetGainsForDirectAssignment(ESpeakerChannelAssignment::AmbisonicZ, GainsArray[1])
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655641"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 142 · function

```
void FGainMatrix::Set(float InGain,float InPan,const FGainTable * InGainTable)
```

AST с фрагментами · строки 142–180

```
144 Если (!InGainTable)
146   Записывает в InGainTable значение &FGainTable::Get()
149 Если (NumInChannels == 1 && ChannelMask == ESpeakerMask::UnspecifiedMono)
151   Записывает в GainsArray[0] значение InGainTable->GetGains(InPan)
153 Иначе
155   Цикл — for (int32 Idx = 0, MaskWalk = 0; Idx < NumInChannels; ++Idx)
157     Цикл с условием — while (MaskWalk < FAudioBuffer::kMaxChannelsInAudioBuffer)
159       Если (ChannelMask & (1L << MaskWalk))
161         Выходит из ближайшего цикла или switch — break;
163       Операция — ++MaskWalk
165     Если (MaskWalk < FAudioBuffer::kMaxChannelsInAudioBuffer)
170       Объявляет — float ChPan = InPan + InGainTable->GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment(MaskWalk));
171       Операция — MaskWalk++
173       Записывает в GainsArray[Idx] значение InGainTable->GetGains(ChPan)
179 Фрагмент с неоднозначным синтаксисом — operator*=(InGain)
179 Операция — ;
```

<a id="sym-655642"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 182 · function

```
void FGainMatrix::Set(float InGain,const FPannerDetails & InPannerDetails,const FGainTable * InGainTable)
```

AST · строки 182–205

```
184 Выбор ветви — switch (InPannerDetails.Mode)
186   Ветка EPannerMode::LegacyStereo
187   Ветка EPannerMode::Stereo
189     Вызывает SetFromLegacyStereo(InGain, InPannerDetails.Detail.Pan)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EPannerMode::Surround
192     Вызывает SetFromMinusOneToOneSurroundPan(InGain, InPannerDetails.Detail.Pan, InGainTable)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка EPannerMode::PolarSurround
195     Вызывает SetFromPolarDegrees(InGain, InPannerDetails.Detail.Pan, InGainTable)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка EPannerMode::DirectAssignment
198     Вызывает Set(InGain, InPannerDetails.Detail.ChannelAssignment, InGainTable)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка default
201     Вызывает UE_LOGF(LogGainMatrix, Warning, "Unrecogized Pan mode!")
202     Вызывает SetFromMinusOneToOneSurroundPan(InGain, 0.0f, InGainTable)
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655643"></a>

## FGainMatrix::SpeakerChannelAssignmentMapsToOneSpeaker

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 208 · function

```
bool FGainMatrix::SpeakerChannelAssignmentMapsToOneSpeaker(ESpeakerChannelAssignment InChannelAssignment,EAudioBufferChannelLayout InChannelLayout)
```

AST · строки 208–242

```
210 Выбор ветви — switch (InChannelLayout)
212   Ветка EAudioBufferChannelLayout::Raw
213     Возвращает true
214   Ветка EAudioBufferChannelLayout::Mono
215     Возвращает true
216   Ветка EAudioBufferChannelLayout::Stereo
217   Ветка EAudioBufferChannelLayout::Quad
218     Возвращает InChannelAssignment != ESpeakerChannelAssignment::Center && InChannelAssignment != ESpeakerChannelAssignment::LFE
220   Ветка EAudioBufferChannelLayout::StereoPointOne
221   Ветка EAudioBufferChannelLayout::QuadPointOne
222     Возвращает InChannelAssignment != ESpeakerChannelAssignment::Center && InChannelAssignment != ESpeakerChannelAssignment::LeftRear && InChannelAssignment != ESpeakerChannelAssignment::RightRear
225   Ветка EAudioBufferChannelLayout::Five
226     Возвращает InChannelAssignment != ESpeakerChannelAssignment::LFE && InChannelAssignment != ESpeakerChannelAssignment::LeftRear && InChannelAssignment != ESpeakerChannelAssignment::RightRear
229   Ветка EAudioBufferChannelLayout::FivePointOne
230     Возвращает InChannelAssignment != ESpeakerChannelAssignment::LeftRear && InChannelAssignment != ESpeakerChannelAssignment::RightRear
232   Ветка EAudioBufferChannelLayout::SevenPointOne
233     Возвращает true
234   Ветка EAudioBufferChannelLayout::AmbisonicOrderOne
235     Возвращает true
236   Ветка EAudioBufferChannelLayout::Num
237   Ветка EAudioBufferChannelLayout::UnsupportedFormat
238   Ветка default
239     Вызывает UE_LOGF(LogGainMatrix, Warning, "Unrecognized speaker channel enum value! returning true!")
240     Возвращает true
```

<a id="sym-655644"></a>

## FGainMatrix::SpeakerChannelAssignmentToChannelIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 244 · function

```
int32 FGainMatrix::SpeakerChannelAssignmentToChannelIndex(ESpeakerChannelAssignment InChannelAssignment,EAudioBufferChannelLayout InChannelLayout)
```

AST · строки 244–274

```
246 Выбор ветви — switch (InChannelLayout)
248   Ветка EAudioBufferChannelLayout::Raw
249     Возвращает (int32)InChannelAssignment
250   Ветка EAudioBufferChannelLayout::Mono
251     Возвращает 0
252   Ветка EAudioBufferChannelLayout::Stereo
253     Возвращает SpeakerToStereo(InChannelAssignment)
254   Ветка EAudioBufferChannelLayout::StereoPointOne
255     Возвращает SpeakerToStereoPointOne(InChannelAssignment)
256   Ветка EAudioBufferChannelLayout::Quad
257     Возвращает SpeakerToQuad(InChannelAssignment)
258   Ветка EAudioBufferChannelLayout::QuadPointOne
259     Возвращает SpeakerToQuadPointOne(InChannelAssignment)
260   Ветка EAudioBufferChannelLayout::Five
261     Возвращает SpeakerToFive(InChannelAssignment)
262   Ветка EAudioBufferChannelLayout::FivePointOne
263     Возвращает SpeakerToFivePointOne(InChannelAssignment)
264   Ветка EAudioBufferChannelLayout::SevenPointOne
265     Возвращает SpeakerToSevenPointOne(InChannelAssignment)
266   Ветка EAudioBufferChannelLayout::AmbisonicOrderOne
267     Возвращает (int32)InChannelAssignment - (int32)ESpeakerChannelAssignment::AmbisonicW
268   Ветка EAudioBufferChannelLayout::Num
269   Ветка EAudioBufferChannelLayout::UnsupportedFormat
270   Ветка default
271     Вызывает UE_LOGF(LogGainMatrix, Warning, "Unrecognized speaker channel enum value! returning index 0!")
272     Возвращает 0
```

<a id="sym-655645"></a>

## FGainMatrix::SpeakerToStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 276 · function

```
int32 FGainMatrix::SpeakerToStereo(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 276–309

```
278 Выбор ветви — switch (InChannelAssignment)
280   Ветка ESpeakerChannelAssignment::LeftFront
281   Ветка ESpeakerChannelAssignment::LeftSurround
282   Ветка ESpeakerChannelAssignment::LeftRear
283     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
285   Ветка ESpeakerChannelAssignment::RightFront
286   Ветка ESpeakerChannelAssignment::RightSurround
287   Ветка ESpeakerChannelAssignment::RightRear
288     Возвращает (int32)ESpeakerChannelAssignment::RightFront
290   Ветка ESpeakerChannelAssignment::Center
291   Ветка ESpeakerChannelAssignment::LFE
292   Ветка ESpeakerChannelAssignment::FrontPair
293   Ветка ESpeakerChannelAssignment::CenterAndLFE
294   Ветка ESpeakerChannelAssignment::SurroundPair
295   Ветка ESpeakerChannelAssignment::RearPair
296   Ветка ESpeakerChannelAssignment::AmbisonicW
297   Ветка ESpeakerChannelAssignment::AmbisonicX
298   Ветка ESpeakerChannelAssignment::AmbisonicY
299   Ветка ESpeakerChannelAssignment::AmbisonicZ
300   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
301   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
302   Ветка ESpeakerChannelAssignment::Num
303   Ветка ESpeakerChannelAssignment::Invalid
305     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
306     Вызывает checkNoEntry()
308 Возвращает -1
```

<a id="sym-655646"></a>

## FGainMatrix::SpeakerToStereoPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 311 · function

```
int32 FGainMatrix::SpeakerToStereoPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 311–346

```
313 Выбор ветви — switch (InChannelAssignment)
315   Ветка ESpeakerChannelAssignment::LeftFront
316   Ветка ESpeakerChannelAssignment::LeftSurround
317   Ветка ESpeakerChannelAssignment::LeftRear
318     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
320   Ветка ESpeakerChannelAssignment::RightFront
321   Ветка ESpeakerChannelAssignment::RightSurround
322   Ветка ESpeakerChannelAssignment::RightRear
323     Возвращает (int32)ESpeakerChannelAssignment::RightFront
325   Ветка ESpeakerChannelAssignment::LFE
326     Возвращает (int32)ESpeakerChannelAssignment::LFE
328   Ветка ESpeakerChannelAssignment::Center
329   Ветка ESpeakerChannelAssignment::FrontPair
330   Ветка ESpeakerChannelAssignment::CenterAndLFE
331   Ветка ESpeakerChannelAssignment::SurroundPair
332   Ветка ESpeakerChannelAssignment::RearPair
333   Ветка ESpeakerChannelAssignment::AmbisonicW
334   Ветка ESpeakerChannelAssignment::AmbisonicX
335   Ветка ESpeakerChannelAssignment::AmbisonicY
336   Ветка ESpeakerChannelAssignment::AmbisonicZ
337   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
338   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
339   Ветка ESpeakerChannelAssignment::Num
340   Ветка ESpeakerChannelAssignment::Invalid
342     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
343     Вызывает checkNoEntry()
345 Возвращает -1
```

<a id="sym-655647"></a>

## FGainMatrix::SpeakerToQuad

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 348 · function

```
int32 FGainMatrix::SpeakerToQuad(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 348–385

```
350 Выбор ветви — switch (InChannelAssignment)
352   Ветка ESpeakerChannelAssignment::LeftFront
353     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
355   Ветка ESpeakerChannelAssignment::LeftSurround
356   Ветка ESpeakerChannelAssignment::LeftRear
357     Возвращает (int32)ESpeakerChannelAssignment::LeftSurround
359   Ветка ESpeakerChannelAssignment::RightFront
360     Возвращает (int32)ESpeakerChannelAssignment::RightFront
362   Ветка ESpeakerChannelAssignment::RightSurround
363   Ветка ESpeakerChannelAssignment::RightRear
364     Возвращает (int32)ESpeakerChannelAssignment::RightSurround
366   Ветка ESpeakerChannelAssignment::Center
367   Ветка ESpeakerChannelAssignment::LFE
368   Ветка ESpeakerChannelAssignment::FrontPair
369   Ветка ESpeakerChannelAssignment::CenterAndLFE
370   Ветка ESpeakerChannelAssignment::SurroundPair
371   Ветка ESpeakerChannelAssignment::RearPair
372   Ветка ESpeakerChannelAssignment::AmbisonicW
373   Ветка ESpeakerChannelAssignment::AmbisonicX
374   Ветка ESpeakerChannelAssignment::AmbisonicY
375   Ветка ESpeakerChannelAssignment::AmbisonicZ
376   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
377   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
378   Ветка ESpeakerChannelAssignment::Num
379   Ветка ESpeakerChannelAssignment::Invalid
381     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
382     Вызывает checkNoEntry()
384 Возвращает -1
```

<a id="sym-655648"></a>

## FGainMatrix::SpeakerToQuadPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 387 · function

```
int32 FGainMatrix::SpeakerToQuadPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 387–426

```
389 Выбор ветви — switch (InChannelAssignment)
391   Ветка ESpeakerChannelAssignment::LeftFront
392     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
394   Ветка ESpeakerChannelAssignment::LeftSurround
395   Ветка ESpeakerChannelAssignment::LeftRear
396     Возвращает (int32)ESpeakerChannelAssignment::LeftSurround
398   Ветка ESpeakerChannelAssignment::RightFront
399     Возвращает (int32)ESpeakerChannelAssignment::RightFront
401   Ветка ESpeakerChannelAssignment::RightSurround
402   Ветка ESpeakerChannelAssignment::RightRear
403     Возвращает (int32)ESpeakerChannelAssignment::RightSurround
405   Ветка ESpeakerChannelAssignment::LFE
406     Возвращает (int32)ESpeakerChannelAssignment::LFE
408   Ветка ESpeakerChannelAssignment::Center
409   Ветка ESpeakerChannelAssignment::FrontPair
410   Ветка ESpeakerChannelAssignment::CenterAndLFE
411   Ветка ESpeakerChannelAssignment::SurroundPair
412   Ветка ESpeakerChannelAssignment::RearPair
413   Ветка ESpeakerChannelAssignment::AmbisonicW
414   Ветка ESpeakerChannelAssignment::AmbisonicX
415   Ветка ESpeakerChannelAssignment::AmbisonicY
416   Ветка ESpeakerChannelAssignment::AmbisonicZ
417   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
418   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
419   Ветка ESpeakerChannelAssignment::Num
420   Ветка ESpeakerChannelAssignment::Invalid
422     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
423     Вызывает checkNoEntry()
425 Возвращает -1
```

<a id="sym-655649"></a>

## FGainMatrix::SpeakerToFive

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 428 · function

```
int32 FGainMatrix::SpeakerToFive(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 428–467

```
430 Выбор ветви — switch (InChannelAssignment)
432   Ветка ESpeakerChannelAssignment::LeftFront
433     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
435   Ветка ESpeakerChannelAssignment::LeftSurround
436   Ветка ESpeakerChannelAssignment::LeftRear
437     Возвращает (int32)ESpeakerChannelAssignment::LeftSurround
439   Ветка ESpeakerChannelAssignment::RightFront
440     Возвращает (int32)ESpeakerChannelAssignment::RightFront
442   Ветка ESpeakerChannelAssignment::RightSurround
443   Ветка ESpeakerChannelAssignment::RightRear
444     Возвращает (int32)ESpeakerChannelAssignment::RightSurround
446   Ветка ESpeakerChannelAssignment::Center
447     Возвращает (int32)ESpeakerChannelAssignment::Center
449   Ветка ESpeakerChannelAssignment::LFE
450   Ветка ESpeakerChannelAssignment::FrontPair
451   Ветка ESpeakerChannelAssignment::CenterAndLFE
452   Ветка ESpeakerChannelAssignment::SurroundPair
453   Ветка ESpeakerChannelAssignment::RearPair
454   Ветка ESpeakerChannelAssignment::AmbisonicW
455   Ветка ESpeakerChannelAssignment::AmbisonicX
456   Ветка ESpeakerChannelAssignment::AmbisonicY
457   Ветка ESpeakerChannelAssignment::AmbisonicZ
458   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
459   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
460   Ветка ESpeakerChannelAssignment::Num
461   Ветка ESpeakerChannelAssignment::Invalid
463     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
464     Вызывает checkNoEntry()
466 Возвращает -1
```

<a id="sym-655650"></a>

## FGainMatrix::SpeakerToFivePointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 469 · function

```
int32 FGainMatrix::SpeakerToFivePointOne(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 469–510

```
471 Выбор ветви — switch (InChannelAssignment)
473   Ветка ESpeakerChannelAssignment::LeftFront
474     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
476   Ветка ESpeakerChannelAssignment::LeftSurround
477   Ветка ESpeakerChannelAssignment::LeftRear
478     Возвращает (int32)ESpeakerChannelAssignment::LeftSurround
480   Ветка ESpeakerChannelAssignment::RightFront
481     Возвращает (int32)ESpeakerChannelAssignment::RightFront
483   Ветка ESpeakerChannelAssignment::RightSurround
484   Ветка ESpeakerChannelAssignment::RightRear
485     Возвращает (int32)ESpeakerChannelAssignment::RightSurround
487   Ветка ESpeakerChannelAssignment::Center
488     Возвращает (int32)ESpeakerChannelAssignment::Center
490   Ветка ESpeakerChannelAssignment::LFE
491     Возвращает (int32)ESpeakerChannelAssignment::LFE
493   Ветка ESpeakerChannelAssignment::FrontPair
494   Ветка ESpeakerChannelAssignment::CenterAndLFE
495   Ветка ESpeakerChannelAssignment::SurroundPair
496   Ветка ESpeakerChannelAssignment::RearPair
497   Ветка ESpeakerChannelAssignment::AmbisonicW
498   Ветка ESpeakerChannelAssignment::AmbisonicX
499   Ветка ESpeakerChannelAssignment::AmbisonicY
500   Ветка ESpeakerChannelAssignment::AmbisonicZ
501   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
502   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
503   Ветка ESpeakerChannelAssignment::Num
504   Ветка ESpeakerChannelAssignment::Invalid
506     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
507     Вызывает checkNoEntry()
509 Возвращает -1
```

<a id="sym-655651"></a>

## FGainMatrix::SpeakerToSevenPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainMatrix.cpp, строка 512 · function

```
int32 FGainMatrix::SpeakerToSevenPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 512–557

```
514 Выбор ветви — switch (InChannelAssignment)
516   Ветка ESpeakerChannelAssignment::LeftFront
517     Возвращает (int32)ESpeakerChannelAssignment::LeftFront
519   Ветка ESpeakerChannelAssignment::LeftSurround
520     Возвращает (int32)ESpeakerChannelAssignment::LeftSurround
522   Ветка ESpeakerChannelAssignment::LeftRear
523     Возвращает (int32)ESpeakerChannelAssignment::LeftRear
525   Ветка ESpeakerChannelAssignment::RightFront
526     Возвращает (int32)ESpeakerChannelAssignment::RightFront
528   Ветка ESpeakerChannelAssignment::RightSurround
529     Возвращает (int32)ESpeakerChannelAssignment::RightSurround
531   Ветка ESpeakerChannelAssignment::RightRear
532     Возвращает (int32)ESpeakerChannelAssignment::RightRear
534   Ветка ESpeakerChannelAssignment::Center
535     Возвращает (int32)ESpeakerChannelAssignment::Center
537   Ветка ESpeakerChannelAssignment::LFE
538     Возвращает (int32)ESpeakerChannelAssignment::LFE
540   Ветка ESpeakerChannelAssignment::FrontPair
541   Ветка ESpeakerChannelAssignment::CenterAndLFE
542   Ветка ESpeakerChannelAssignment::SurroundPair
543   Ветка ESpeakerChannelAssignment::RearPair
544   Ветка ESpeakerChannelAssignment::AmbisonicW
545   Ветка ESpeakerChannelAssignment::AmbisonicX
546   Ветка ESpeakerChannelAssignment::AmbisonicY
547   Ветка ESpeakerChannelAssignment::AmbisonicZ
548   Ветка ESpeakerChannelAssignment::AmbisonicWXPair
549   Ветка ESpeakerChannelAssignment::AmbisonicYZPair
550   Ветка ESpeakerChannelAssignment::Num
551   Ветка ESpeakerChannelAssignment::Invalid
553     Вызывает UE_LOGF(LogGainMatrix, Error, "Invalid channel assignment!")
554     Вызывает checkNoEntry()
556 Возвращает -1
```

<a id="sym-655652"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogGainTable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655653"></a>

## FGainTable::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 10 · function

```
void FGainTable::Init(EAudioBufferChannelLayout ChannelLayout)
```

AST · строки 10–18

```
12 Если (gGainTable)
13   Завершает вызов без значения
15 Записывает в gGainTable значение new FGainTable()
16 Вызывает check(gGainTable)
17 Вызывает gGainTable->SetChannelLayout(ChannelLayout)
```

<a id="sym-655654"></a>

## FGainTable::SetupPrimaryGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 20 · function

```
void FGainTable::SetupPrimaryGainTable(EAudioBufferChannelLayout ChannelLayout)
```

Передаёт управление gGainTable->SetChannelLayout с аргументами ChannelLayout. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает gGainTable->SetChannelLayout(ChannelLayout)
```

<a id="sym-655655"></a>

## FGainTable::FGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 25 · function

```
FGainTable::FGainTable()
```

Передаёт управление SetChannelLayout с аргументами EAudioBufferChannelLayout::Stereo. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает SetChannelLayout(EAudioBufferChannelLayout::Stereo)
```

<a id="sym-655656"></a>

## FGainTable::SetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 42 · function

```
void FGainTable::SetChannelLayout(EAudioBufferChannelLayout ChannelLayout)
```

AST · строки 42–93

```
44 Объявляет — using namespace HarmonixDsp;
46 Если (ChannelLayout == CurrentLayout)
48   Завершает вызов без значения
51 Записывает в CurrentLayout значение ChannelLayout
52 Вызывает FMemory::Memset(&Entries[0], 0, sizeof(FChannelGains) * kGainTableSize)
54 Выбор ветви — switch (ChannelLayout)
56   Ветка EAudioBufferChannelLayout::Raw
57     Вызывает UE_LOGF(LogGainTable, Error, "Can't pan across 'Raw' channel ChannelLayout!")
58     Вызывает checkNoEntry()
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EAudioBufferChannelLayout::Mono
62     Записывает в SpeakerCount значение 1
63     Цикл — for (uint32 i = 0; i < kGainTableSize; ++i)
65       Записывает в Entries[i].f[(uint8)ESpeakerChannelAssignment::Center] значение 1.0f
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EAudioBufferChannelLayout::AmbisonicOrderOne
70     Вызывает UE_LOGF(LogGainTable, Warning, "Can't currently pan across 'AmbisonicOrderOne' channel ChannelLayout. Stereo panning will be used. Direct mapped ambisonic channels WILL be preserved.")
71   Ветка EAudioBufferChannelLayout::Stereo
72   Ветка EAudioBufferChannelLayout::StereoPointOne
73     Вызывает BuildPanEntriesFromPannableSpeakerAzimuths(2, FAudioBuffer::kDefaultSpeakerAzimuths[(uint8)EAudioBufferChannelLayout::Stereo], kStereoRemap)
74     Выходит из ближайшего цикла или switch — break;
75   Ветка EAudioBufferChannelLayout::Quad
76   Ветка EAudioBufferChannelLayout::QuadPointOne
77     Вызывает BuildPanEntriesFromPannableSpeakerAzimuths(4, FAudioBuffer::kDefaultSpeakerAzimuths[(uint8)EAudioBufferChannelLayout::Quad], kQuadRemap)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка EAudioBufferChannelLayout::Five
80   Ветка EAudioBufferChannelLayout::FivePointOne
81     Вызывает BuildPanEntriesFromPannableSpeakerAzimuths(4, FAudioBuffer::kDefaultSpeakerAzimuths[(uint8)EAudioBufferChannelLayout::Five], kFiveRemap)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EAudioBufferChannelLayout::SevenPointOne
84     Вызывает BuildPanEntriesFromPannableSpeakerAzimuths(6, FAudioBuffer::kDefaultSpeakerAzimuths[(uint8)EAudioBufferChannelLayout::SevenPointOne], kSevenDotOneRemap)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EAudioBufferChannelLayout::Num
87   Ветка EAudioBufferChannelLayout::UnsupportedFormat
88   Ветка default
89     Вызывает UE_LOGF(LogGainTable, Error, "Unrecognized channel ChannelLayout!")
90     Вызывает checkNoEntry()
91     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655657"></a>

## FGainTable::BuildPanEntriesFromPannableSpeakerAzimuths

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 95 · function

```
void FGainTable::BuildPanEntriesFromPannableSpeakerAzimuths(int32 NumSpeakers,const float * SpeakerAzimuths,const uint8 * InRemap)
```

AST · строки 95–161

```
97 Цикл — for (int32 Idx = 0; Idx < kGainTableSize; ++Idx)
99   Объявляет — float CurrentRadian = ((float)Idx * (2.0f * (float)UE_PI / (float)kGainTableSize));
101   Если (CurrentRadian > (2.0f * (float)UE_PI))
103     Обновляет CurrentRadian операцией -= с (2.0f * (float)UE_PI)
106   Объявляет — int32 SpeakerOne = 0;
107   Цикл с условием — while (SpeakerOne < NumSpeakers && CurrentRadian > SpeakerAzimuths[InRemap[SpeakerOne]])
109     Операция — SpeakerOne++
112   Если (SpeakerOne == NumSpeakers)
114     Записывает в SpeakerOne значение 0
117   Объявляет — int32 SpeakerTwo = SpeakerOne - 1;
118   Если (SpeakerTwo < 0)
120     Записывает в SpeakerTwo значение NumSpeakers - 1
123   Объявляет — float RadianOne = SpeakerAzimuths[InRemap[SpeakerOne]];
124   Объявляет — float RadianTwo = SpeakerAzimuths[InRemap[SpeakerTwo]];
126   Если (RadianTwo > RadianOne)
128     Обновляет RadianTwo операцией -= с (UE_PI * 2.0f)
129     Если (CurrentRadian > RadianOne)
131       Обновляет CurrentRadian операцией -= с (UE_PI * 2.0f)
134   Если (RadianTwo < 0.0f)
136     Обновляет RadianOne операцией += с (RadianTwo * -1.0f)
137     Обновляет CurrentRadian операцией += с (RadianTwo * -1.0f)
139   Иначе
141     Обновляет RadianOne операцией -= с RadianTwo
142     Обновляет CurrentRadian операцией -= с RadianTwo
145   Объявляет — float PanA = FMath::Sin((CurrentRadian / RadianOne) * ((float)UE_HALF_PI));
146   Объявляет — float PanB = FMath::Cos((CurrentRadian / RadianOne) * ((float)UE_HALF_PI));
148   Если (PanA < HarmonixDsp::kTinyGain)
150     Записывает в PanA значение 0.0f
153   Если (PanB < HarmonixDsp::kTinyGain)
155     Записывает в PanB значение 0.0f
158   Записывает в Entries[Idx].f[InRemap[SpeakerOne]] значение PanA
159   Записывает в Entries[Idx].f[InRemap[SpeakerTwo]] значение PanB
```

<a id="sym-655658"></a>

## FGainTable::CurrentLayoutHasSpeaker

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/GainTable.cpp, строка 163 · function

```
bool FGainTable::CurrentLayoutHasSpeaker(ESpeakerChannelAssignment ChannelAssignment) const
```

AST · строки 163–167

```
165 Объявляет — using namespace HarmonixDsp;
166 Возвращает (FAudioBuffer::kLayoutHasSpeakerMasks[(uint8)CurrentLayout] & (1L << (uint8)ChannelAssignment)) != 0
```

<a id="sym-655659"></a>

## HarmonixDsp::GenerateA220Sawtooth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Generate.cpp, строка 9 · function

```
void HarmonixDsp::GenerateA220Sawtooth(float * Output,uint32 NumFrames,uint32 SampleRate)
```

AST · строки 9–27

```
11 Объявляет — static float sPhase = 0.0f;
12 Объявляет — static float sCyclesPerSample = 220.0f / (float)SampleRate;
13 Объявляет — static float sPhaseIncrementPerSample = 2 * sCyclesPerSample;
15 Объявляет — float Phase = sPhase;
16 Цикл — for (uint32 FrameNum = 0; FrameNum < NumFrames; ++FrameNum)
18   Записывает в Output[FrameNum] значение Phase
19   Обновляет Phase операцией += с sPhaseIncrementPerSample
20   Если (Phase >= 1.0)
22     Обновляет Phase операцией -= с 2.0
26 Записывает в sPhase значение Phase
```

<a id="sym-655660"></a>

## HarmonixDsp::GenerateWhiteNoise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Generate.cpp, строка 29 · function

```
void HarmonixDsp::GenerateWhiteNoise(float * Output,uint32 NumFrames,float Gain)
```

AST · строки 29–35

```
31 Цикл — for (uint32 FrameNum = 0; FrameNum < NumFrames; ++FrameNum)
33   Записывает в Output[FrameNum] значение Gain * HarmonixDsp::FRandSample()
```

<a id="sym-655661"></a>

## HarmonixDsp::GenerateWhiteNoise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Generate.cpp, строка 37 · function

```
void HarmonixDsp::GenerateWhiteNoise(int16 * Output,uint32 NumFrames,float Gain)
```

AST · строки 37–43

```
39 Цикл — for (uint32 FrameNum = 0; FrameNum < NumFrames; ++FrameNum)
41   Записывает в Output[FrameNum] значение (int16)(Gain * HarmonixDsp::FRandSample() * (float)MAX_int16)
```

<a id="sym-655662"></a>

## HarmonixDsp::GenerateSine

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Generate.cpp, строка 45 · function

```
void HarmonixDsp::GenerateSine(float * Output,const uint32 NumFrames,const float Frequency,const float SampleRate,float & Phase)
```

AST · строки 45–56

```
47 Объявляет — const float PhaseInc = Frequency / SampleRate;
48 Записывает в Phase значение FMath::Fmod(Phase, 1.0f)
50 Цикл — for (uint32 FrameNum = 0; FrameNum < NumFrames; ++FrameNum)
52   Объявляет — const float Sample = FMath::Sin(Phase * UE_TWO_PI);
53   Записывает в Output[FrameNum] значение Sample
54   Записывает в Phase значение FMath::Fmod(Phase + PhaseInc, 1.0f)
```

<a id="sym-655663"></a>

## FVirtualInstrument::ResetInstrumentState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 9 · function

```
void FVirtualInstrument::ResetInstrumentState()
```

AST · строки 9–13

```
11 Вызывает FMemory::Memset(LastCcVals, -1, 16 * 128)
12 Вызывает ResetInstrumentStateImpl()
```

<a id="sym-655664"></a>

## FVirtualInstrument::ResetMidiState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 15 · function

```
void FVirtualInstrument::ResetMidiState()
```

AST · строки 15–19

```
17 Вызывает FMemory::Memset(LastCcVals, -1, 16 * 128)
18 Вызывает ResetMidiStateImpl()
```

<a id="sym-655665"></a>

## FVirtualInstrument::Set7BitController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 21 · function

```
void FVirtualInstrument::Set7BitController(Harmonix::Midi::Constants::EControllerID InController,int8 InByteValue,int8 InMidiChannel)
```

AST · строки 21–25

```
23 Записывает в LastCcVals[InMidiChannel][(uint8)InController] значение InByteValue
24 Вызывает Set7BitControllerImpl(InController, InByteValue, InMidiChannel)
```

<a id="sym-655666"></a>

## FVirtualInstrument::Set14BitController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 27 · function

```
void FVirtualInstrument::Set14BitController(Harmonix::Midi::Constants::EControllerID InController,int16 InByteValue,int8 InMidiChannel)
```

AST · строки 27–37

```
29 Объявляет — int32 LsbIdx;
30 Объявляет — int32 MsbIdx;
31 Если (GetMsbLsbIndexes(InController, MsbIdx, LsbIdx))
33   Записывает в LastCcVals[InMidiChannel][MsbIdx] значение (InByteValue >> 7) & 0x7F
34   Записывает в LastCcVals[InMidiChannel][LsbIdx] значение InByteValue & 0x7F
35   Вызывает Set14BitControllerImpl((Harmonix::Midi::Constants::EControllerID)MsbIdx, InByteValue, InMidiChannel)
```

<a id="sym-655667"></a>

## FVirtualInstrument::HandleMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 39 · function

```
void FVirtualInstrument::HandleMidiMessage(FMidiVoiceId InVoiceId,int8 InStatus,int8 InData1,int8 InData2,int32 InEventTick,int32 InCurrentTick,float InMsOffset)
```

AST · строки 39–64

```
41 Объявляет — using namespace Harmonix::Midi::Constants;
42 Объявляет — int8 InChannel = InStatus & 0xF;
43 Выбор ветви — switch (InStatus & 0xF0)
45   Ветка GNoteOff
46     Вызывает NoteOff(InVoiceId, InData1, InChannel)
47     Выходит из ближайшего цикла или switch — break;
48   Ветка GNoteOn
49     Вызывает NoteOn(InVoiceId, InData1, InData2, InChannel, InEventTick, InCurrentTick, InMsOffset)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка GPolyPres
52     Вызывает PolyPressure(InVoiceId, InData1, InData2, InChannel)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка GChanPres
55     Вызывает ChannelPressure(InData1, InData2, InChannel)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка GControl
58     Вызывает SetHighOrLowControllerByte((EControllerID)InData1, InData2, InChannel)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка GPitch
61     Вызывает SetPitchBend(FMidiMsg::GetPitchBendFromData(InData1, InData2), InChannel)
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655668"></a>

## FVirtualInstrument::IsHighResController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 66 · function

```
bool FVirtualInstrument::IsHighResController(Harmonix::Midi::Constants::EControllerID InControllerId,bool & bIsHighResLowByte)
```

AST · строки 66–90

```
68 Объявляет — uint8 Id = (uint8)InControllerId;
69 Если (Id < 32)
71   Записывает в bIsHighResLowByte значение false
72   Возвращает true
74 Если (Id < 64)
76   Записывает в bIsHighResLowByte значение true
77   Возвращает true
79 Если (Id == 98 || Id == 100)
81   Записывает в bIsHighResLowByte значение true
82   Возвращает true
84 Если (Id == 99 || Id == 101)
86   Записывает в bIsHighResLowByte значение false
87   Возвращает true
89 Возвращает false
```

<a id="sym-655669"></a>

## FVirtualInstrument::GetMsbLsbIndexes

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 92 · function

```
bool FVirtualInstrument::GetMsbLsbIndexes(Harmonix::Midi::Constants::EControllerID InControllerId,int & InMsb,int & InLsb)
```

AST · строки 92–116

```
94 Объявляет — uint8 Id = (uint8)InControllerId;
95 Если (Id < 32)
97   Записывает в InMsb значение Id
97   Записывает в InLsb значение Id + 32
98   Возвращает true
100 Если (Id < 64)
102   Записывает в InMsb значение Id - 32
102   Записывает в InLsb значение Id
103   Возвращает true
105 Если (Id == 98 || Id == 100)
107   Записывает в InMsb значение Id + 1
107   Записывает в InLsb значение Id
108   Возвращает true
110 Если (Id == 99 || Id == 101)
112   Записывает в InMsb значение Id
112   Записывает в InLsb значение Id - 1
113   Возвращает true
115 Возвращает false
```

<a id="sym-655670"></a>

## FVirtualInstrument::ConvertCCValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 119 · function

```
float FVirtualInstrument::ConvertCCValue(Harmonix::Midi::Constants::EControllerID InController,uint8 InValue)
```

AST · строки 119–136

```
121 Объявляет — using namespace Harmonix::Midi::Constants;
122 Вызывает check(InValue <= 127)
123 Выбор ветви — switch (InController)
125   Ветка EControllerID::PanRight
126   Ветка EControllerID::CoarsePitchBend
128     Возвращает FMath::Max(-1.0f, ((float)InValue - 64) / 63)
129   Ветка EControllerID::PortamentoSwitch
131     Возвращает InValue >= 64 ? 1.0f : 0.0f
132   Ветка default
134     Возвращает (float)InValue / 127
```

<a id="sym-655671"></a>

## FVirtualInstrument::SetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 138 · function

```
void FVirtualInstrument::SetController(Harmonix::Midi::Constants::EControllerID InController,float InValue,int8 InMidiChannel)
```

AST · строки 138–150

```
140 Объявляет — int32 MsbIndex;
141 Объявляет — int32 LsbIndex;
142 Если (GetMsbLsbIndexes(InController, MsbIndex, LsbIndex))
144   Вызывает Set14BitController(InController, (int16)(InValue * 16383.0f), InMidiChannel)
146 Иначе
148   Вызывает Set7BitController(InController, (int8)(InValue * 127.0f), InMidiChannel)
```

<a id="sym-655672"></a>

## FVirtualInstrument::SetHighOrLowControllerByte

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Instruments/VirtualInstrument.cpp, строка 152 · function

```
void FVirtualInstrument::SetHighOrLowControllerByte(Harmonix::Midi::Constants::EControllerID InController,int8 InValue,int8 InMidiChannel)
```

AST · строки 152–172

```
154 Записывает в LastCcVals[InMidiChannel][(uint8)InController] значение InValue
155 Объявляет — int32 HighByteIdx;
156 Объявляет — int32 LowByteIdx;
157 Если (GetMsbLsbIndexes(InController, HighByteIdx, LowByteIdx))
159   Если (LastCcVals[InMidiChannel][LowByteIdx] == -1)
161     Вызывает Set7BitController(InController, InValue, InMidiChannel)
163   Иначе
163     Если (LastCcVals[InMidiChannel][HighByteIdx] != -1)
165       Вызывает Set14BitController((Harmonix::Midi::Constants::EControllerID)HighByteIdx, (LastCcVals[InMidiChannel][HighByteIdx] << 7 | LastCcVals[InMidiChannel][LowByteIdx]), InMidiChannel)
168 Иначе
170   Вызывает Set7BitController(InController, InValue, InMidiChannel)
```

<a id="sym-655673"></a>

## TComplex::TComplex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 11 · function

```
TComplex::TComplex()
```

AST · строки 11–11

```
11 Инициализирует — : Real(0), Imag(0)
11 Пустое тело функции.
```

<a id="sym-655674"></a>

## TComplex::TComplex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 15 · function

```
TComplex::TComplex(T X,T Y)
```

AST · строки 15–15

```
15 Инициализирует — : Real(X), Imag(Y)
15 Пустое тело функции.
```

<a id="sym-655675"></a>

## TComplex::TComplex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 19 · function

```
TComplex::TComplex(T X)
```

AST · строки 19–19

```
19 Инициализирует — : Real(X), Imag(0)
19 Пустое тело функции.
```

<a id="sym-655676"></a>

## TComplex::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 21 · function

```
TComplex TComplex::operator *(const TComplex & Z) const
```

Возвращает результат TComplex с аргументами Real * Z.Real - Imag * Z.Imag, Real * Z.Imag + Imag * Z.Real. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TComplex(Real * Z.Real - Imag * Z.Imag, Real * Z.Imag + Imag * Z.Real)
```

<a id="sym-655677"></a>

## TComplex::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 26 · function

```
TComplex TComplex::operator *(T S) const
```

AST · строки 26–29

```
28 Возвращает (*this) * TComplex<T>(S, 0)
```

<a id="sym-655678"></a>

## TComplex::operator +

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 31 · function

```
TComplex TComplex::operator +(const TComplex & Z) const
```

Возвращает результат TComplex с аргументами Real + Z.Real, Imag + Z.Imag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TComplex(Real + Z.Real, Imag + Z.Imag)
```

<a id="sym-655679"></a>

## TComplex::operator -

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 36 · function

```
TComplex TComplex::operator -(const TComplex & Z) const
```

Возвращает результат TComplex с аргументами Real - Z.Real, Imag - Z.Imag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TComplex(Real - Z.Real, Imag - Z.Imag)
```

<a id="sym-655680"></a>

## TComplex::operator -

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 41 · function

```
TComplex TComplex::operator -() const
```

AST · строки 41–44

```
43 Возвращает (*this) * T(-1)
```

<a id="sym-655681"></a>

## TComplex::operator /

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 46 · function

```
TComplex TComplex::operator /(const TComplex & Z) const
```

AST · строки 46–49

```
48 Возвращает (*this) * Z.Inverse()
```

<a id="sym-655682"></a>

## TComplex::SetRect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 51 · function

```
TComplex & TComplex::SetRect(T X,T Y)
```

Границы Ctags · строки 51–56

```
53 Записывает в Real значение X
54 Записывает в Imag значение Y
55 Возвращает *this
```

<a id="sym-655683"></a>

## TComplex::SetPolar

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 58 · function

```
TComplex & TComplex::SetPolar(T R,T Theta)
```

Границы Ctags · строки 58–61

```
60 Возвращает SetRect(R * FMath::Cos(Theta), R * FMath::Sin(Theta))
```

<a id="sym-655684"></a>

## TComplex::Conjugate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 63 · function

```
TComplex TComplex::Conjugate() const
```

Возвращает результат TComplex с аргументами Real, -Imag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TComplex(Real, -Imag)
```

<a id="sym-655685"></a>

## TComplex::Inverse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 68 · function

```
TComplex TComplex::Inverse() const
```

AST · строки 68–73

```
70 Объявляет — T NewMagnitude = T(1) / Magnitude();
71 Объявляет — T NewAngle = -Angle();
72 Возвращает TComplex<T>().SetPolar(NewMagnitude, NewAngle)
```

<a id="sym-655686"></a>

## TComplex::Sqrt

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 75 · function

```
TComplex TComplex::Sqrt() const
```

AST · строки 75–92

```
78 Объявляет — T Mag = Magnitude();
81 Объявляет — T Gamma = FMath::Sqrt((Mag + Real) * T(0.5));
84 Объявляет — T Delta = FMath::Sqrt((Mag - Real) * T(0.5));
86 Если (Imag < 0)
88   Обновляет Delta операцией *= с T(-1.0)
91 Возвращает TComplex<T>(Gamma, Delta)
```

<a id="sym-655687"></a>

## TComplex::GetReal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 94 · function

```
T TComplex::GetReal() const
```

AST · строки 94–94

```
94 Возвращает Real
```

<a id="sym-655688"></a>

## TComplex::GetImag

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 95 · function

```
T TComplex::GetImag() const
```

AST · строки 95–95

```
95 Возвращает Imag
```

<a id="sym-655689"></a>

## TComplex::X

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 96 · function

```
T TComplex::X() const
```

AST · строки 96–96

```
96 Возвращает Real
```

<a id="sym-655690"></a>

## TComplex::Y

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 97 · function

```
T TComplex::Y() const
```

AST · строки 97–97

```
97 Возвращает Imag
```

<a id="sym-655691"></a>

## TComplex::Magnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 99 · function

```
T TComplex::Magnitude() const
```

Возвращает результат FMath::Sqrt с аргументами Real * Real + Imag * Imag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FMath::Sqrt(Real * Real + Imag * Imag)
```

<a id="sym-655692"></a>

## TComplex::Angle

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 100 · function

```
T TComplex::Angle() const
```

AST · строки 100–122

```
103 Если (Magnitude() == T(0))
105   Возвращает 0
109 Если (Real >= T(0))
111   Возвращает FMath::Atan(Imag / Real)
115 Если (Imag >= T(0))
117   Возвращает UE_PI + FMath::Atan(Imag / Real)
121 Возвращает FMath::Atan(Imag / Real) - UE_PI
```

<a id="sym-655693"></a>

## TComplex::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 124 · function

```
bool TComplex::operator ==(const TComplex & Other) const
```

AST · строки 124–127

```
126 Возвращает Real == Other.Real && Imag == Other.Imag
```

<a id="sym-655694"></a>

## TComplex::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 129 · function

```
bool TComplex::operator !=(const TComplex & Other) const
```

AST · строки 129–132

```
131 Возвращает !(operator==(Other))
```

<a id="sym-655695"></a>

## operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Complex.h, строка 141 · function

```
TComplex<T> operator *(T S,const TComplex<T> & Z)
```

AST · строки 141–144

```
143 Возвращает Z * S
```

<a id="sym-655696"></a>

## FInterp::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 10 · function

```
float FInterp::operator ()(float Alpha)
```

Возвращает результат Eval с аргументами Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает Eval(Alpha)
```

<a id="sym-655697"></a>

## FInterp::Eval

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 14 · prototype

```
float FInterp::Eval(float Alpha) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-655698"></a>

## FInterp::Inverse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 18 · prototype

```
float FInterp::Inverse(float Value) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-655699"></a>

## FInterp::EvalClamped

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 22 · function

```
float FInterp::EvalClamped(float Alpha) const
```

AST · строки 22–25

```
24 Возвращает FMath::Clamp(Eval(Alpha), MinValue, MaxValue)
```

<a id="sym-655700"></a>

## FInterp::InverseClamped

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 29 · function

```
float FInterp::InverseClamped(float Value) const
```

AST · строки 29–32

```
31 Возвращает FMath::Clamp(Inverse(Value), MinAlpha, MaxAlpha)
```

<a id="sym-655701"></a>

## FLerp::FLerp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 45 · function

```
FLerp::FLerp(float A,float B)
```

AST · строки 45–49

```
47 Записывает в MinValue значение A
48 Записывает в MaxValue значение B
```

<a id="sym-655702"></a>

## FLerp::Eval

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 51 · function

```
float FLerp::Eval(float Alpha) const
```

Возвращает результат FMath::Lerp с аргументами MinValue, MaxValue, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FMath::Lerp(MinValue, MaxValue, Alpha)
```

<a id="sym-655703"></a>

## FLerp::Inverse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 56 · function

```
float FLerp::Inverse(float Value) const
```

AST · строки 56–59

```
58 Возвращает FMath::GetRangePct<float>(MinValue, MaxValue, Value)
```

<a id="sym-655704"></a>

## FInterpEaseIn::FInterpEaseIn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 69 · function

```
FInterpEaseIn::FInterpEaseIn(float A,float B,float InExp)
```

AST · строки 69–74

```
71 Записывает в MinValue значение A
72 Записывает в MaxValue значение B
73 Записывает в Exp значение InExp
```

<a id="sym-655705"></a>

## FInterpEaseIn::Eval

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 76 · function

```
float FInterpEaseIn::Eval(float Alpha) const
```

Возвращает результат FMath::InterpEaseIn с аргументами MinValue, MaxValue, Alpha, Exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–80

```
79 Возвращает FMath::InterpEaseIn(MinValue, MaxValue, Alpha, Exp)
```

<a id="sym-655706"></a>

## FInterpEaseIn::Inverse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Interp.h, строка 82 · function

```
float FInterpEaseIn::Inverse(float Value) const
```

AST · строки 82–87

```
85 Объявляет — float Alpha = FMath::Pow((Value - MinValue) / (MaxValue - MinValue), 1.0f / Exp);
86 Возвращает Alpha
```

<a id="sym-655707"></a>

## FPolynomial::ComputeRootsOfQuadratic

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Math/Polynomial.h, строка 26 · function

```
int32 FPolynomial::ComputeRootsOfQuadratic(TComplex<double> InA,TComplex<double> InB,TComplex<double> InC,TComplex<double> & OutX1,TComplex<double> & OutX2)
```

AST · строки 26–71

```
29 Объявляет — static const TComplex<double> sZero(0, 0);
30 Объявляет — static const TComplex<double> sOne(1, 0);
32 Вызывает OutX1.SetRect(0, 0)
33 Вызывает OutX2.SetRect(0, 0)
35 Если (InA == sZero && InB == sZero)
37   Возвращает 0
40 Если (InA == sZero)
44   Записывает в OutX1 значение -InC / InB
45   Возвращает 1
55 Объявляет — TComplex<double> OneOver2A = sOne / (2.0 * InA);
58 Объявляет — TComplex<double> Discr = (InB * InB) - (4.0 * InA * InC);
59 Если (Discr == sZero)
61   Записывает в OutX1 значение -InB * OneOver2A
62   Возвращает 1
66 Объявляет — TComplex<double> SqrtDiscr = Discr.Sqrt();
67 Записывает в OutX1 значение (-InB + SqrtDiscr) * OneOver2A
68 Записывает в OutX2 значение (-InB - SqrtDiscr) * OneOver2A
70 Возвращает 2
```

<a id="sym-655708"></a>

## Harmonix::Dsp::Modulators::FAdsr::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Adsr.cpp, строка 7 · function

```
float Harmonix::Dsp::Modulators::FAdsr::GetValue() const
```

AST · строки 7–37

```
9 Объявляет — float Sample = Gain;
10 Вызывает checkSlow(0.0 <= Sample && Sample <= 1.0)
12 Объявляет — float Depth = 0;
13 Если (Settings->IsEnabled)
15   Записывает в Depth значение Settings->Depth
19 Выбор ветви — switch (Mode)
21   Ветка EAdsrMode::MinUp
22     Обновляет Sample операцией *= с Depth
23     Выходит из ближайшего цикла или switch — break;
25   Ветка EAdsrMode::MaxDown
26     Записывает в Sample значение 1.0f - Sample * Depth + Depth
27     Выходит из ближайшего цикла или switch — break;
29   Ветка EAdsrMode::SustainOut
30     Записывает в Sample значение Sample * Depth - 0.5f * (Depth - 1.0f)
31     Выходит из ближайшего цикла или switch — break;
34 Вызывает check(0.0 <= Sample && Sample <= 1.0)
36 Возвращает Sample
```

<a id="sym-655709"></a>

## Harmonix::Dsp::Modulators::FAdsr::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Adsr.cpp, строка 39 · function

```
void Harmonix::Dsp::Modulators::FAdsr::Advance(uint32 InNumSamples)
```

AST · строки 39–162

```
41 Вызывает check(Settings != nullptr)
42 Выбор ветви — switch (Stage)
44   Ветка EAdsrStage::Idle
45     Завершает вызов без значения
47   Ветка EAdsrStage::Attack
49     Обновляет Age операцией += с InNumSamples
50     Обновляет CurveAge операцией += с (float)InNumSamples
52     Если (Settings->IsAttackLinear())
54       Обновляет Gain операцией += с InNumSamples * AttackIncrement
56     Иначе
58       Объявляет — float TableIdx = CurveAge / (SamplesPerSecond * Settings->AttackTime) * (float)FAdsrSettings::kCurveTableSize;
59       Если (TableIdx >= (float)FAdsrSettings::kCurveTableSize)
61         Записывает в Gain значение 1.0f
63       Иначе
65         Записывает в Gain значение Settings->LerpAttackCurve(TableIdx)
69     Записывает в Gain значение FMath::Clamp(Gain, 0.0f, 1.0f)
70     Объявляет — int32 CurveEndFrame = Settings->AttackTime * SamplesPerSecond;
71     Если (CurveAge >= CurveEndFrame)
73       Если (Settings->HasDecayStage())
75         Записывает в Gain значение 1.0
76         Записывает в CurveAge значение 0.0f
77         Записывает в Stage значение EAdsrStage::Decay
78         Объявляет — float InNumSamplesFloat = Settings->DecayTime * SamplesPerSecond;
79         Если (InNumSamplesFloat < 1.0f)
81           Записывает в InNumSamplesFloat значение 1.0f
83         Записывает в DecayDecrement значение (1.0f - (Settings->SustainLevel)) / InNumSamplesFloat
85       Иначе
87         Записывает в Gain значение Settings->SustainLevel
88         Записывает в Stage значение EAdsrStage::Sustain
91     Выходит из ближайшего цикла или switch — break;
94   Ветка EAdsrStage::Decay
96     Обновляет Age операцией += с InNumSamples
97     Обновляет CurveAge операцией += с InNumSamples
98     Если (Settings->IsDecayLinear())
100       Обновляет Gain операцией -= с InNumSamples * DecayDecrement
102     Иначе
104       Объявляет — float TableIdx = CurveAge / (SamplesPerSecond * Settings->DecayTime) * (float)FAdsrSettings::kCurveTableSize;
105       Если (TableIdx >= (float)FAdsrSettings::kCurveTableSize)
107         Записывает в Gain значение Settings->SustainLevel
109       Иначе
111         Записывает в Gain значение Settings->SustainLevel + ((1.0f - Settings->SustainLevel) * Settings->LerpDecayCurve(TableIdx))
114     Если (Gain <= Settings->SustainLevel)
116       Записывает в Gain значение Settings->SustainLevel
117       Если (Gain < 0.00008f)
119         Вызывает Kill()
121       Иначе
123         Записывает в Stage значение EAdsrStage::Sustain
126     Выходит из ближайшего цикла или switch — break;
129   Ветка EAdsrStage::Sustain
131     Обновляет Age операцией += с InNumSamples
132     Выходит из ближайшего цикла или switch — break;
135   Ветка EAdsrStage::Release
137     Обновляет Age операцией += с InNumSamples
138     Обновляет CurveAge операцией += с InNumSamples
139     Если (Settings->IsReleaseLinear() || bIsFastRelease)
141       Обновляет Gain операцией -= с InNumSamples * ReleaseDecrement
143     Иначе
145       Объявляет — float TableIdx = CurveAge / (SamplesPerSecond * Settings->ReleaseTime) * (float)FAdsrSettings::kCurveTableSize;
146       Если (TableIdx >= (float)FAdsrSettings::kCurveTableSize)
148         Записывает в Gain значение 0.0f
150       Иначе
152         Записывает в Gain значение ReleaseStartingGain * Settings->LerpReleaseCurve(TableIdx)
155     Если (Gain <= 0.0f)
157       Вызывает Kill()
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-655710"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogHarmonixDsp_Lfo)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-655711"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Sine

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 21 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::Sine(float x)
```

AST · строки 21–36

```
25 Объявляет — static const float PhaseOffset = 0.75f;
27 Объявляет — float Rad = (x + PhaseOffset) * UE_TWO_PI;
28 Вызывает checkSlow(!FGenericPlatformMath::IsNaN(Rad))
29 Объявляет — float Result = (x + 0.75f) * (UE_TWO_PI);
30 Вызывает checkSlow(!FGenericPlatformMath::IsNaN(Result))
31 Записывает в Result значение FMath::Sin(Result)
32 Вызывает checkSlow(!FGenericPlatformMath::IsNaN(Result))
33 Записывает в Result значение 0.5f + (0.5f * Result)
35 Возвращает Result
```

<a id="sym-655712"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Square

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 38 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::Square(float X)
```

AST · строки 38–50

```
40 Если (X > 0.5f)
42   Записывает в X значение 1.0f
44 Иначе
46   Записывает в X значение 0.0f
49 Возвращает X
```

<a id="sym-655713"></a>

## Harmonix::Dsp::Modulators::FWaveShape::SawtoothUp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 52 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::SawtoothUp(float X)
```

AST · строки 52–55

```
54 Возвращает X
```

<a id="sym-655714"></a>

## Harmonix::Dsp::Modulators::FWaveShape::SawtoothDown

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 57 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::SawtoothDown(float X)
```

AST · строки 57–60

```
59 Возвращает 1.0f - X
```

<a id="sym-655715"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Triangle

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 62 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::Triangle(float X)
```

AST · строки 62–71

```
64 Обновляет X операцией *= с 2.0f
65 Если (X > 1.0f)
67   Записывает в X значение 2.0f - X
70 Возвращает X
```

<a id="sym-655716"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Noise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 73 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::Noise(float X)
```

Возвращает результат FMath::FRand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FMath::FRand()
```

<a id="sym-655717"></a>

## Harmonix::Dsp::Modulators::FLfo::FLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 79 · function

```
Harmonix::Dsp::Modulators::FLfo::FLfo()
```

AST · строки 79–90

```
80 Инициализирует — : Phase(0.0f) , Range(TInterval<float>(0, 1)) , Mode(ELfoMode::CenterOut) , Settings(nullptr) , CyclesPerSample(0) , SecondsPerSample(1) , TempoWhenCalculated(0)
88 Вызывает SetPhase(0.0f)
89 Вызывает SetRangeAndMode(TInterval<float>(-1, 1), ELfoMode::CenterOut)
```

<a id="sym-655718"></a>

## Harmonix::Dsp::Modulators::FLfo::UseSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 92 · function

```
void Harmonix::Dsp::Modulators::FLfo::UseSettings(const FLfoSettings * InSettings)
```

AST · строки 92–96

```
94 Записывает в Settings значение InSettings
95 Вызывает ComputeCyclesPerSample()
```

<a id="sym-655719"></a>

## Harmonix::Dsp::Modulators::FLfo::ComputeCyclesPerSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 98 · function

```
void Harmonix::Dsp::Modulators::FLfo::ComputeCyclesPerSample()
```

AST · строки 98–109

```
100 Если (Settings)
102   Записывает в CyclesPerSample значение Settings->Freq * SecondsPerSample
103   Если (Settings->BeatSync)
105     Обновляет CyclesPerSample операцией *= с (Settings->TempoBPM / 60)
107   Записывает в TempoWhenCalculated значение Settings->TempoBPM
```

<a id="sym-655720"></a>

## Harmonix::Dsp::Modulators::FLfo::SetPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 111 · function

```
void Harmonix::Dsp::Modulators::FLfo::SetPhase(double InPhase)
```

AST · строки 111–115

```
113 Вызывает check(0.0 <= InPhase && InPhase <= 1.0)
114 Записывает в Phase значение InPhase
```

<a id="sym-655721"></a>

## Harmonix::Dsp::Modulators::FLfo::GetPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 117 · function

```
double Harmonix::Dsp::Modulators::FLfo::GetPhase() const
```

AST · строки 117–120

```
119 Возвращает Phase
```

<a id="sym-655722"></a>

## Harmonix::Dsp::Modulators::FLfo::Retrigger

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 122 · function

```
void Harmonix::Dsp::Modulators::FLfo::Retrigger()
```

AST · строки 122–129

```
124 Вызывает check(Settings)
125 Объявляет — float PhaseDegrees = Settings->InitialPhase;
126 Вызывает check(-180 <= PhaseDegrees && PhaseDegrees <= 180)
127 Объявляет — float PhaseNormalized = (PhaseDegrees + 180) / 360;
128 Вызывает SetPhase(PhaseNormalized)
```

<a id="sym-655723"></a>

## Harmonix::Dsp::Modulators::FLfo::GetRange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 131 · function

```
TInterval<float> Harmonix::Dsp::Modulators::FLfo::GetRange() const
```

AST · строки 131–134

```
133 Возвращает Range
```

<a id="sym-655724"></a>

## Harmonix::Dsp::Modulators::FLfo::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 136 · function

```
void Harmonix::Dsp::Modulators::FLfo::Advance(uint32 InNumSamples)
```

AST · строки 136–149

```
138 Вызывает check(Settings)
139 Если (TempoWhenCalculated != Settings->TempoBPM && Settings->BeatSync)
141   Вызывает ComputeCyclesPerSample()
143 Обновляет Phase операцией += с InNumSamples * CyclesPerSample
145 Цикл с условием — while (Phase >= 1.0)
147   Обновляет Phase операцией -= с 1.0
```

<a id="sym-655725"></a>

## Harmonix::Dsp::Modulators::FLfo::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 151 · function

```
void Harmonix::Dsp::Modulators::FLfo::Prepare(float InSampleRate)
```

AST · строки 151–155

```
153 Записывает в SecondsPerSample значение 1.0f / InSampleRate
154 Вызывает ComputeCyclesPerSample()
```

<a id="sym-655726"></a>

## Harmonix::Dsp::Modulators::FLfo::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 157 · function

```
float Harmonix::Dsp::Modulators::FLfo::GetValue() const
```

AST · строки 157–224

```
159 Вызывает check(0.0 <= Phase && Phase <= 1.0)
160 Вызывает check(Settings)
166 Объявляет — float Sample = FWaveShape::Apply(Settings->Shape, float(Phase));
194 Вызывает check(0.0f <= Sample && Sample <= 1.0f)
196 Объявляет — float Depth = 0;
198 Если (!Settings)
200   Вызывает UE_LOGF(LogHarmonixDsp_Lfo, Log, "Setting is null!!")
203 Если (Settings && Settings->IsEnabled)
205   Записывает в Depth значение Settings->Depth
208 Выбор ветви — switch (Mode)
210   Ветка ELfoMode::MinUp
211     Обновляет Sample операцией *= с Depth
212     Выходит из ближайшего цикла или switch — break;
213   Ветка ELfoMode::MaxDown
214     Записывает в Sample значение 1.0f - Sample * Depth + Depth
215     Выходит из ближайшего цикла или switch — break;
216   Ветка ELfoMode::CenterOut
217     Записывает в Sample значение Sample * Depth - 0.5f * (Depth - 1.0f)
218     Выходит из ближайшего цикла или switch — break;
221 Вызывает check(0.0 <= Sample && Sample <= 1.0)
223 Возвращает Range.Interpolate(Sample)
```

<a id="sym-655727"></a>

## Harmonix::Dsp::Modulators::FLfo::SetRangeAndMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Lfo.cpp, строка 226 · function

```
void Harmonix::Dsp::Modulators::FLfo::SetRangeAndMode(const TInterval<float> & InRange,ELfoMode InMode)
```

AST · строки 226–230

```
228 Записывает в Range значение InRange
229 Записывает в Mode значение InMode
```

<a id="sym-655728"></a>

## Harmonix::Dsp::Modulators::FModulator::FModulator

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 8 · function

```
Harmonix::Dsp::Modulators::FModulator::FModulator()
```

AST · строки 8–16

```
9 Инициализирует — : Target(nullptr) , Depth(0.5f) , RangeMagnitude(1.0f) , Range(0, 1)
14 Вызывает SetTarget(nullptr)
15 Вызывает SetRangeMagnitude(1.0f)
```

<a id="sym-655729"></a>

## Harmonix::Dsp::Modulators::FModulator::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 18 · function

```
void Harmonix::Dsp::Modulators::FModulator::SetTarget(const FModulatorTarget * InTarget)
```

AST · строки 18–28

```
20 Если (InTarget == nullptr)
22   Записывает в InTarget значение &FModulatorTarget::kDummyTarget
25 Записывает в Target значение InTarget
27 Вызывает SetRangeMagnitude(Target->GetDefaultRangeMagnitude())
```

<a id="sym-655730"></a>

## Harmonix::Dsp::Modulators::FModulator::GetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 30 · function

```
const FModulatorTarget * Harmonix::Dsp::Modulators::FModulator::GetTarget() const
```

AST · строки 30–33

```
32 Возвращает Target
```

<a id="sym-655731"></a>

## Harmonix::Dsp::Modulators::FModulator::SetDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 35 · function

```
void Harmonix::Dsp::Modulators::FModulator::SetDepth(float InDepth)
```

Выполняет присваивание Depth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Depth значение InDepth
```

<a id="sym-655732"></a>

## Harmonix::Dsp::Modulators::FModulator::GetDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 40 · function

```
float Harmonix::Dsp::Modulators::FModulator::GetDepth() const
```

AST · строки 40–43

```
42 Возвращает Depth
```

<a id="sym-655733"></a>

## Harmonix::Dsp::Modulators::FModulator::SetRangeMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 45 · function

```
void Harmonix::Dsp::Modulators::FModulator::SetRangeMagnitude(float Magnitude)
```

AST · строки 45–49

```
47 Записывает в RangeMagnitude значение Magnitude
48 Записывает в Range значение Target->GetRangeWithMagnitude(RangeMagnitude)
```

<a id="sym-655734"></a>

## Harmonix::Dsp::Modulators::FModulator::GetRangeMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 51 · function

```
float Harmonix::Dsp::Modulators::FModulator::GetRangeMagnitude() const
```

AST · строки 51–54

```
53 Возвращает RangeMagnitude
```

<a id="sym-655735"></a>

## Harmonix::Dsp::Modulators::FModulator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 56 · function

```
void Harmonix::Dsp::Modulators::FModulator::Reset()
```

AST · строки 56–60

```
58 Записывает в Depth значение 0.5f
59 Вызывает SetTarget(nullptr)
```

<a id="sym-655736"></a>

## Harmonix::Dsp::Modulators::FModulator::Modulate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Modulator.cpp, строка 62 · function

```
void Harmonix::Dsp::Modulators::FModulator::Modulate(float InputNorm)
```

AST · строки 62–74

```
64 Если (Target == nullptr)
66   Завершает вызов без значения
69 Объявляет — float* TargetFloatPtr = Target->GetTargetFloat();
71 Объявляет — float X = Target->ApplyDepthToNormalizedValue(InputNorm, Depth);
72 Записывает в X значение Range.Interpolate(X)
73 Обновляет *TargetFloatPtr операцией += с X
```

<a id="sym-655737"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/ModulatorTarget.cpp, строка 13 · function

```
Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget(FName InName,float InDefaultRangeMag,const FString & InUnits,EDepthMode InDepthMode,float * ValueToTarget)
```

AST · строки 13–20

```
14 Инициализирует — : Name(InName) , DefaultRangeMag(InDefaultRangeMag) , Units(InUnits) , TargetFloat(ValueToTarget) , DepthMode(InDepthMode)
19 Пустое тело функции.
```

<a id="sym-655738"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::ApplyDepthToNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/ModulatorTarget.cpp, строка 22 · function

```
float Harmonix::Dsp::Modulators::FModulatorTarget::ApplyDepthToNormalizedValue(float InX,float InDepth) const
```

AST · строки 22–42

```
24 Вызывает ensure(0.0f <= InX && InX <= 1.0f)
25 Вызывает ensure(0.0f <= InDepth && InDepth <= 1.0f)
27 Выбор ветви — switch (DepthMode)
29   Ветка EDepthMode::MinUp
30     Обновляет InX операцией *= с InDepth
31     Выходит из ближайшего цикла или switch — break;
33   Ветка EDepthMode::MaxDown
34     Записывает в InX значение 1.0f - InX * InDepth
35     Выходит из ближайшего цикла или switch — break;
37   Ветка EDepthMode::CenterOut
38     Записывает в InX значение InX * InDepth - 0.5f * (InDepth - 1.0f)
39     Выходит из ближайшего цикла или switch — break;
41 Возвращает InX
```

<a id="sym-655739"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetRangeWithMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/ModulatorTarget.cpp, строка 44 · function

```
TInterval<float> Harmonix::Dsp::Modulators::FModulatorTarget::GetRangeWithMagnitude(float InMagnitude) const
```

AST · строки 44–53

```
46 Выбор ветви — switch (DepthMode)
48   Ветка EDepthMode::MinUp
48     Возвращает TInterval<float>(0.0f, InMagnitude)
49   Ветка EDepthMode::MaxDown
49     Возвращает TInterval<float>(-InMagnitude, 0.0f)
50   Ветка EDepthMode::CenterOut
50     Возвращает TInterval<float>(-InMagnitude, InMagnitude)
52 Возвращает TInterval<float>(0.0f, 1.0f)
```

<a id="sym-655740"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::FMorphingLFO

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 9 · function

```
Harmonix::Dsp::Modulators::FMorphingLFO::FMorphingLFO(const float InSampleRate)
```

Передаёт управление Reset с аргументами InSampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Reset(InSampleRate)
```

<a id="sym-655741"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 14 · function

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetSampleRate() const
```

AST · строки 14–17

```
16 Возвращает SampleRate
```

<a id="sym-655742"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 19 · function

```
void Harmonix::Dsp::Modulators::FMorphingLFO::Reset(const float InSampleRate)
```

AST · строки 19–24

```
21 Записывает в SampleRate значение InSampleRate
22 Записывает в Phase значение 0
23 Записывает в LastFrequency значение -1
```

<a id="sym-655743"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 26 · function

```
void Harmonix::Dsp::Modulators::FMorphingLFO::Advance(const int32 DeltaFrames,float & Output,const FMusicTimingInfo * MusicTimingInfo)
```

AST · строки 26–61

```
28 Если (DeltaFrames <= 0)
30   Завершает вызов без значения
34 Объявляет — const ETimeSyncOption CachedSyncType = SyncType;
35 Объявляет — const float CachedFrequency = Frequency;
36 Объявляет — const float CachedShape = Shape;
37 Объявляет — const bool CachedInvert = Invert;
39 Объявляет — const float FrequencyHz = GetFrequencyHz( CachedSyncType, CachedFrequency, nullptr != MusicTimingInfo ? MusicTimingInfo->Tempo : 0, nullptr != MusicTimingInfo ? MusicTimingInfo->Speed : 0);
44 Объявляет — const float PhaseInc = FrequencyHz / SampleRate;
47 Если (CachedSyncType != ETimeSyncOption::None && nullptr != MusicTimingInfo)
49   Записывает в Phase значение GetClockSyncedPhase(CachedFrequency, *MusicTimingInfo)
52 Записывает в Phase значение FMath::Fmod(Phase + PhaseInc * DeltaFrames, 1.0f)
54 Записывает в Output значение GetValue(CachedShape, Phase)
57 Если (CachedInvert)
59   Записывает в Output значение 1 - Output
```

<a id="sym-655744"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 63 · function

```
void Harmonix::Dsp::Modulators::FMorphingLFO::Advance(float * OutputBuffer,int32 NumFrames,const FMusicTimingInfo * MusicTimingInfo)
```

AST · строки 63–134

```
65 Вызывает check(nullptr != OutputBuffer)
67 Если (NumFrames <= 0)
69   Завершает вызов без значения
73 Объявляет — const ETimeSyncOption CachedSyncType = SyncType;
74 Объявляет — const float CachedFrequency = Frequency;
75 Объявляет — const float CachedShape = Shape;
76 Объявляет — const bool CachedInvert = Invert;
78 Объявляет — const float FrequencyHz = GetFrequencyHz( CachedSyncType, CachedFrequency, nullptr != MusicTimingInfo ? MusicTimingInfo->Tempo : 0, nullptr != MusicTimingInfo ? MusicTimingInfo->Speed : 0);
83 Объявляет — float PhaseInc = FrequencyHz / SampleRate;
87 Если (LastFrequency < 0)
89   Записывает в LastFrequency значение CachedFrequency
92 Объявляет — float PhaseIncInc = 0;
94 Если (LastFrequency != CachedFrequency)
96   Объявляет — const float LastFrequencyHz = GetFrequencyHz( CachedSyncType, LastFrequency, nullptr != MusicTimingInfo ? MusicTimingInfo->Tempo : 0, nullptr != MusicTimingInfo ? MusicTimingInfo->Speed : 0);
101   Объявляет — const float LastPhaseInc = LastFrequencyHz / SampleRate;
102   Записывает в PhaseIncInc значение (PhaseInc - LastPhaseInc) / NumFrames
103   Записывает в LastFrequency значение CachedFrequency
107 Если (CachedSyncType != ETimeSyncOption::None && nullptr != MusicTimingInfo)
109   Записывает в Phase значение GetClockSyncedPhase(CachedFrequency, *MusicTimingInfo)
113 Цикл — for (int32 Idx = 0; Idx < NumFrames; ++Idx)
115   Записывает в OutputBuffer[Idx] значение GetValue(CachedShape, Phase)
117   Обновляет Phase операцией += с PhaseInc
119   Цикл с условием — while (Phase > 1.0f)
121     Обновляет Phase операцией -= с 1.0f
124   Обновляет PhaseInc операцией += с PhaseIncInc
128 Если (CachedInvert)
130   Объявляет — const TArrayView<float> View{ OutputBuffer, NumFrames };
131   Вызывает Audio::ArrayMultiplyByConstantInPlace(View, -1)
132   Вызывает Audio::ArrayAddConstantInplace(View, 1)
```

<a id="sym-655745"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 136 · function

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetValue(const float Shape,const float Phase)
```

AST · строки 136–180

```
139 Если (Shape <= 0.001f)
141   Возвращает Phase < 0.5f ? 0 : 1
145 Если (Shape <= 1.0f)
147   Объявляет — const float Slope = 2 / Shape;
149   Если (Phase < Shape / 2)
151     Возвращает 1 - Slope * Phase
153   Если (Phase < 0.5f)
155     Возвращает 0
157   Если (Phase < 0.5f + Shape / 2)
159     Возвращает Slope * (Phase - 0.5f)
161   Возвращает 1
165 Если (Shape < 1.999f)
167   Объявляет — const float Slope1 = 2 / Shape;
168   Объявляет — const float Slope2 = 2 / (2 - Shape);
170   Если (Phase < Shape / 2)
172     Возвращает 1 - Slope1 * Phase
175   Возвращает 1 - Slope2 * (1 - Phase)
179 Возвращает 1 - Phase
```

<a id="sym-655746"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetFrequencyHz

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 182 · function

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetFrequencyHz(const ETimeSyncOption SyncType,const float Frequency,const float Tempo,const float Speed)
```

AST · строки 182–197

```
184 Выбор ветви — switch (SyncType)
186   Ветка ETimeSyncOption::None
187     Возвращает Frequency
188   Ветка ETimeSyncOption::TempoSync
190     Возвращает Frequency * (Tempo / 60.0f)
191   Ветка ETimeSyncOption::SpeedScale
192     Возвращает Frequency * Speed
193   Ветка default
194     Вызывает checkNoEntry()
195     Возвращает 0
```

<a id="sym-655747"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetClockSyncedPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/MorphingLfo.cpp, строка 199 · function

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetClockSyncedPhase(const float CyclesPerQuarter,const FMusicTimingInfo & MusicTimingInfo)
```

AST · строки 199–210

```
201 Если (MusicTimingInfo.Timestamp.IsValid())
203   Объявляет — const float CyclesPerBeat = CyclesPerQuarter * (4.0f / MusicTimingInfo.TimeSignature.Denominator);
204   Объявляет — const float CyclesPerBar = CyclesPerBeat * MusicTimingInfo.TimeSignature.Numerator;
205   Объявляет — const float TotalPhase = (MusicTimingInfo.Timestamp.Bar - 1) * CyclesPerBar + (MusicTimingInfo.Timestamp.Beat - 1) * CyclesPerBeat;
206   Возвращает FMath::Fmod(TotalPhase, 1.0f)
209 Возвращает 0
```

<a id="sym-655748"></a>

## FAdsrSettings::CopyCurveTables

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Settings/AdsrSettings.cpp, строка 6 · function

```
void FAdsrSettings::CopyCurveTables(const FAdsrSettings & Other)
```

AST · строки 6–11

```
8 Вызывает FMemory::Memcpy(AttackCurveTable, Other.AttackCurveTable, sizeof(float) * kCurveTableSize)
9 Вызывает FMemory::Memcpy(DecayCurveTable, Other.DecayCurveTable, sizeof(float) * kCurveTableSize)
10 Вызывает FMemory::Memcpy(ReleaseCurveTable, Other.ReleaseCurveTable, sizeof(float) * kCurveTableSize)
```

<a id="sym-655749"></a>

## FAdsrSettings::BuildCurveTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Settings/AdsrSettings.cpp, строка 13 · function

```
void FAdsrSettings::BuildCurveTable(float InCurve,bool InDown,float * InTable)
```

AST · строки 13–44

```
15 Если (IsCurveLinear(InCurve))
17   Завершает вызов без значения
19 Записывает в InCurve значение FMath::Clamp(InCurve, -0.99999f, 0.99999f)
20 Объявляет — float Coeff = (InCurve + 1.0f) / 2.0f;
21 Объявляет — float OneMinusCoeff = 1.0f - Coeff;
22 Объявляет — float OneMinus2Coeff = OneMinusCoeff - Coeff;
23 Объявляет — float CoeffSquared = Coeff * Coeff;
24 Объявляет — float CurveS = OneMinusCoeff / Coeff;
25 Объявляет — float CurveSquaredS = CurveS * CurveS;
26 Объявляет — float B = CoeffSquared / OneMinus2Coeff;
27 Объявляет — const float ConstA = -B;
30 Объявляет — const float ConstB = 2.0f * FMath::Loge(CurveS);
31 Объявляет — const float ConstC = FMath::Loge(FMath::Abs(B));
33 Объявляет — float Sign = (B < 0.0f) ? -1.0f : 1.0f;
35 Цикл — for (int32 Idx = 0; Idx < kCurveTableSize; ++Idx)
37   Объявляет — float Position = (float)Idx / (float)kCurveTableSize;
38   Если (InDown)
40     Записывает в Position значение 1.0f - Position
42   Записывает в InTable[Idx] значение ConstA + (Sign * FMath::Exp(ConstB * Position + ConstC))
```

<a id="sym-655750"></a>

## FAdsrSettings::LerpCurve

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Settings/AdsrSettings.cpp, строка 46 · function

```
float FAdsrSettings::LerpCurve(float InIndex,bool InDown,const float * InCurve) const
```

AST · строки 46–54

```
48 Объявляет — int32 C1 = (int32)InIndex;
49 Объявляет — int32 C2 = C1 + 1;
50 Объявляет — float R1 = InCurve[C1];
51 Объявляет — float R2 = (C2 < kCurveTableSize) ? InCurve[C2] : (InDown) ? 0.0f : 1.0f;
52 Объявляет — float Frac = InIndex - (float)C1;
53 Возвращает R1 * (1.0f - Frac) + R2 * Frac
```

<a id="sym-655751"></a>

## FModulatorSettings::FModulatorSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Modulators/Settings/ModulatorSettings.cpp, строка 7 · function

```
FModulatorSettings::FModulatorSettings()
```

AST · строки 7–11

```
8 Инициализирует — : Target(EModulatorTarget::None) , Range(0.0f) , Depth(0.0f)
11 Пустое тело функции.
```

<a id="sym-655752"></a>

## FMusicalAudioBus::FMusicalAudioBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 8 · function

```
FMusicalAudioBus::FMusicalAudioBus()
```

AST · строки 8–15

```
9 Инициализирует — : AudioLevel(0) , AudioLevelDecay(0) , SamplesPerSecond(0) , SecondsPerSample(0) , Owner(nullptr)
14 Пустое тело функции.
```

<a id="sym-655753"></a>

## FMusicalAudioBus::~FMusicalAudioBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 17 · function

```
FMusicalAudioBus::~FMusicalAudioBus()
```

AST · строки 17–25

```
19 Если (Owner)
21   Вызывает Owner->BusWillDestruct(this)
24 Вызывает TearDown()
```

<a id="sym-655754"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 27 · function

```
void FMusicalAudioBus::Prepare(float InSampleRateHz,uint32 InNumChannels,uint32 InMaxSamples,bool bInAllocateBuffer)
```

Передаёт управление Prepare с аргументами InSampleRateHz, InNumChannels, EAudioBufferChannelLayout::Raw, InMaxSamples, bInAllocateBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Prepare(InSampleRateHz, InNumChannels, EAudioBufferChannelLayout::Raw, InMaxSamples, bInAllocateBuffer)
```

<a id="sym-655755"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 32 · function

```
void FMusicalAudioBus::Prepare(float InSampleRateHz,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer)
```

AST · строки 32–35

```
34 Вызывает Prepare(InSampleRateHz, FAudioBuffer::GetNumChannelsInChannelLayout(InChannelLayout), InChannelLayout, InMaxSamples, bInAllocateBuffer)
```

<a id="sym-655756"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 37 · function

```
void FMusicalAudioBus::Prepare(float InSampleRateHz,uint32 InNumChannels,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer)
```

AST · строки 37–62

```
39 Вызывает check(InNumChannels <= (uint32)FAudioBuffer::GetNumChannelsInChannelLayout(InChannelLayout))
40 Вызывает check(InSampleRateHz > 0.0f)
42 Записывает в SamplesPerSecond значение (double)InSampleRateHz
43 Записывает в SecondsPerSample значение 1.0 / SamplesPerSecond
45 Записывает в AudioLevel значение 0
51 Записывает в AudioLevelDecay значение 0.0f
53 Записывает в MaxSamples значение InMaxSamples
54 Записывает в NumAudioOutputChannels значение InNumChannels
55 Записывает в ChannelLayout значение InChannelLayout
57 Если (MaxSamples > 0 && bInAllocateBuffer)
59   Объявляет — FAudioBufferConfig BufferConfig(ChannelLayout, NumAudioOutputChannels, MaxSamples, InSampleRateHz);
60   Вызывает BusBuffer.Configure(BufferConfig, EAudioBufferCleanupMode::Delete)
```

<a id="sym-655757"></a>

## FMusicalAudioBus::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 64 · function

```
void FMusicalAudioBus::SetSampleRate(float InSampleRateHz)
```

AST · строки 64–71

```
66 Вызывает check(InSampleRateHz > 0.0f)
67 Записывает в SamplesPerSecond значение (double)InSampleRateHz
68 Записывает в SecondsPerSample значение 1.0 / SamplesPerSecond
70 Вызывает BusBuffer.SetSampleRate(InSampleRateHz)
```

<a id="sym-655758"></a>

## FMusicalAudioBus::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/MusicalAudioBus.cpp, строка 73 · function

```
void FMusicalAudioBus::Process(uint32 InSliceIndex,uint32 InSubsliceIndex,TAudioBuffer<float> & OutBuffer)
```

AST · строки 73–82

```
76 Обновляет AudioLevel операцией *= с AudioLevelDecay
79 Вызывает OutBuffer.Saturate(-1.0f, 1.0f)
80 Объявляет — float PeakLevel = OutBuffer.GetPeak();
81 Записывает в AudioLevel значение FMath::Max(AudioLevel, PeakLevel)
```

<a id="sym-655759"></a>

## FPanner::SetPanOffset_Stereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Panner.cpp, строка 4 · function

```
void FPanner::SetPanOffset_Stereo(float InMinusOneToOne)
```

AST · строки 4–11

```
6 Объявляет — float LeftRad = -FGainTable::Get().GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment::LeftFront);
7 Объявляет — float RightRad = -LeftRad;
8 Записывает в OffsetPan значение (((InMinusOneToOne + 1.0f) / 2.0f) * (RightRad - LeftRad)) + LeftRad
9 Вызывает UpdatePanRamper(true)
10 Вызывает UpdateGainMatrix()
```

<a id="sym-655760"></a>

## FPanner::SetPanOffsetTarget_Stereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Panner.cpp, строка 13 · function

```
void FPanner::SetPanOffsetTarget_Stereo(float InMinusOneToOne)
```

AST · строки 13–19

```
15 Объявляет — float LeftRad = -FGainTable::Get().GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment::LeftFront);
16 Объявляет — float RightRad = -LeftRad;
17 Записывает в OffsetPan значение (((InMinusOneToOne + 1.0f) / 2.0f) * (RightRad - LeftRad)) + LeftRad
18 Вызывает UpdatePanRamper(false)
```

<a id="sym-655761"></a>

## FPanner::UpdatePanRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Panner.cpp, строка 21 · function

```
void FPanner::UpdatePanRamper(bool Snap)
```

AST · строки 21–32

```
23 Объявляет — float newPanTarget = OffsetPan + StartingPolarPan;
24 Если (Snap)
26   Вызывает AggregatedPanRamper.SnapTo(newPanTarget, OriginalPannerDetails.IsCircular())
28 Иначе
30   Вызывает AggregatedPanRamper.SetTarget(newPanTarget, OriginalPannerDetails.IsCircular())
```

<a id="sym-655762"></a>

## FPanner::UpdateEdgeProximityRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Panner.cpp, строка 34 · function

```
void FPanner::UpdateEdgeProximityRamper(bool Snap)
```

AST · строки 34–45

```
36 Объявляет — float newEdgeProxTarget = OffsetEdgeProximity * StartingEdgeProximity;
37 Если (Snap)
39   Вызывает EdgeProximityRamper.SnapTo(newEdgeProxTarget)
41 Иначе
43   Вызывает EdgeProximityRamper.SetTarget(newEdgeProxTarget)
```

<a id="sym-655763"></a>

## FPanner::UpdateGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Panner.cpp, строка 47 · function

```
void FPanner::UpdateGainMatrix()
```

AST · строки 47–66

```
49 Если (!OriginalPannerDetails.IsPannable())
51   Вызывает CurrentGainMatrix.Set(OverallGain, OriginalPannerDetails, GainTable)
53 Иначе
53   Если (OriginalPannerDetails.Mode == EPannerMode::Stereo)
55     Вызывает CurrentGainMatrix.SetFromNewStereo(OverallGain, -AggregatedPanRamper.GetCurrent(), AggregatedPanRamper.GetMax(), GainTable)
57   Иначе
57     Если (OriginalPannerDetails.Mode == EPannerMode::LegacyStereo)
59       Вызывает CurrentGainMatrix.SetFromLegacyStereo(OverallGain, -AggregatedPanRamper.GetCurrent() / AggregatedPanRamper.GetMax())
61     Иначе
64       Вызывает CurrentGainMatrix.Set(OverallGain, AggregatedPanRamper.GetCurrent(), GainTable)
```

<a id="sym-655764"></a>

## FPannerDetails::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/PannerDetails.cpp, строка 9 · function

```
bool FPannerDetails::Serialize(FArchive & Ar)
```

AST · строки 9–25

```
11 Объявляет — uint8 Version = kVersion;
12 Операция — Ar << Version
13 Операция — Ar << Mode
15 Если (Mode == EPannerMode::DirectAssignment)
17   Операция — Ar << Detail.ChannelAssignment
19 Иначе
21   Операция — Ar << Detail.Pan
22   Операция — Ar << Detail.EdgeProximity
24 Возвращает true
```

<a id="sym-655765"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 6 · function

```
FTrackChannelInfo::FTrackChannelInfo()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-655766"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 10 · function

```
FTrackChannelInfo::FTrackChannelInfo(int32 InRealIndex)
```

AST · строки 10–13

```
11 Инициализирует — : RealTrackIndex(InRealIndex)
12 Пустое тело функции.
```

<a id="sym-655767"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 15 · function

```
FTrackChannelInfo::FTrackChannelInfo(FTrackChannelInfo && Other)
```

AST · строки 15–24

```
17 Записывает в RealTrackIndex значение Other.RealTrackIndex
18 Записывает в Name значение Other.Name
19 Записывает в Routing значение Other.Routing
20 Записывает в Channels значение Other.Channels
22 Записывает в PresetChannels значение Other.PresetChannels
```

<a id="sym-655768"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 26 · function

```
FTrackChannelInfo::FTrackChannelInfo(const FTrackChannelInfo & Other)
```

AST · строки 26–33

```
28 Записывает в RealTrackIndex значение Other.RealTrackIndex
29 Записывает в Name значение Other.Name
30 Записывает в Routing значение Other.Routing
31 Записывает в Channels значение Other.Channels
32 Записывает в PresetChannels значение Other.PresetChannels
```

<a id="sym-655769"></a>

## FTrackChannelInfo::GetNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 35 · function

```
int32 FTrackChannelInfo::GetNumChannels() const
```

Возвращает результат Channels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Channels.Num()
```

<a id="sym-655770"></a>

## FTrackChannelInfo::GetStreamChannelIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 40 · function

```
int32 FTrackChannelInfo::GetStreamChannelIndex(int32 ChannelIndex) const
```

AST · строки 40–44

```
42 Вызывает check(Channels.IsValidIndex(ChannelIndex))
43 Возвращает Channels[ChannelIndex].StreamIndex
```

<a id="sym-655771"></a>

## FTrackChannelInfo::GetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 46 · function

```
bool FTrackChannelInfo::GetStreamIndexesPan(int32 StreamIndex,FPannerDetails & OutPan) const
```

AST · строки 46–54

```
48 Если (const FStreamingChannelParams* ChannelParams = FindStreamingChannelParams(StreamIndex))
50   Записывает в OutPan значение ChannelParams->Pan
51   Возвращает true
53 Возвращает false
```

<a id="sym-655772"></a>

## FTrackChannelInfo::GetStreamIndexesGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 56 · function

```
bool FTrackChannelInfo::GetStreamIndexesGain(int32 StreamIndex,float & OutGain) const
```

AST · строки 56–64

```
58 Если (const FStreamingChannelParams* ChannelParams = FindStreamingChannelParams(StreamIndex))
60   Записывает в OutGain значение ChannelParams->Gain
61   Возвращает true
63 Возвращает false
```

<a id="sym-655773"></a>

## FTrackChannelInfo::GetStreamIndexesPresetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 66 · function

```
bool FTrackChannelInfo::GetStreamIndexesPresetGain(FName PresetName,int32 StreamIndex,float & OutGain,bool DefaultIfNotFound) const
```

AST · строки 66–91

```
69 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < Channels.Num(); ++ChannelIdx)
71   Объявляет — const FStreamingChannelParams& ChannelParams = Channels[ChannelIdx];
72   Если (ChannelParams.StreamIndex == StreamIndex)
74     Если (const FStreamingChannelParamsArray* Preset = PresetChannels.Find(PresetName))
76       Записывает в OutGain значение Preset->ChannelParams[ChannelIdx].Gain
77       Возвращает true
79     Иначе
79       Если (!DefaultIfNotFound)
82         Возвращает false
86     Записывает в OutGain значение Channels[ChannelIdx].Gain
87     Возвращает true
90 Возвращает false
```

<a id="sym-655774"></a>

## FTrackChannelInfo::SetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 93 · function

```
bool FTrackChannelInfo::SetStreamIndexesPan(int32 StreamIndex,float InPan)
```

AST · строки 93–101

```
95 Если (FStreamingChannelParams* ChannelParams = FindStreamingChannelParams(StreamIndex))
97   Записывает в ChannelParams->Pan значение InPan
98   Возвращает true
100 Возвращает false
```

<a id="sym-655775"></a>

## FTrackChannelInfo::SetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 103 · function

```
bool FTrackChannelInfo::SetStreamIndexesPan(int32 StreamIndex,const FPannerDetails & InPan)
```

AST · строки 103–111

```
105 Если (FStreamingChannelParams* ChannelParams = FindStreamingChannelParams(StreamIndex))
107   Записывает в ChannelParams->Pan значение InPan
108   Возвращает true
110 Возвращает false
```

<a id="sym-655776"></a>

## FTrackChannelInfo::SetStreamIndexesGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 113 · function

```
bool FTrackChannelInfo::SetStreamIndexesGain(int32 StreamIndex,float InGain)
```

AST · строки 113–121

```
115 Если (FStreamingChannelParams* ChannelParams = FindStreamingChannelParams(StreamIndex))
117   Записывает в ChannelParams->Gain значение InGain
118   Возвращает true
120 Возвращает false
```

<a id="sym-655777"></a>

## FTrackChannelInfo::SetStreamIndexesPresetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 123 · function

```
bool FTrackChannelInfo::SetStreamIndexesPresetGain(FName PresetName,int32 StreamIndex,float InGain)
```

AST · строки 123–141

```
125 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < Channels.Num(); ++ChannelIdx)
127   Объявляет — FStreamingChannelParams& ChannelParams = Channels[ChannelIdx];
129   Если (ChannelParams.StreamIndex == StreamIndex)
131     Если (!PresetChannels.Find(PresetName))
133       Записывает в PresetChannels[PresetName] значение Channels
136     Записывает в PresetChannels[PresetName][ChannelIdx].Gain значение InGain
137     Возвращает true
140 Возвращает false
```

<a id="sym-655778"></a>

## FTrackChannelInfo::FindStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 143 · function

```
const FStreamingChannelParams * FTrackChannelInfo::FindStreamingChannelParams(int32 StreamIndex) const
```

AST · строки 143–153

```
145 Перебор — for (const FStreamingChannelParams& ChannelParams : Channels)
147   Если (ChannelParams.StreamIndex == StreamIndex)
149     Возвращает &ChannelParams
152 Возвращает nullptr
```

<a id="sym-655779"></a>

## FTrackChannelInfo::FindStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Streaming/TrackChannelInfo.cpp, строка 155 · function

```
FStreamingChannelParams * FTrackChannelInfo::FindStreamingChannelParams(int32 StreamIndex)
```

AST · строки 155–158

```
157 Возвращает const_cast<FStreamingChannelParams*>(const_cast<const FTrackChannelInfo*>(this)->FindStreamingChannelParams(StreamIndex))
```

<a id="sym-655780"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStretcherAndPitchShifterFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-655781"></a>

## GetModularFeatureName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 64 · prototype

```
FAudioStreamCacheMemoryHandle IStretcherAndPitchShifterFactory::MemoryHandle (,0) GetModularFeatureName()
```

Реализация для этой записи пока не установлена.

<a id="sym-655782"></a>

## IStretcherAndPitchShifterFactory::IStretcherAndPitchShifterFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 66 · function

```
IStretcherAndPitchShifterFactory::IStretcherAndPitchShifterFactory()
```

AST · строки 66–69

```
68 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-655783"></a>

## IStretcherAndPitchShifterFactory::~IStretcherAndPitchShifterFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 71 · function

```
IStretcherAndPitchShifterFactory::~IStretcherAndPitchShifterFactory()
```

AST · строки 71–74

```
73 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-655784"></a>

## IStretcherAndPitchShifterFactory::GetModularFeatureName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 76 · function

```
FName IStretcherAndPitchShifterFactory::GetModularFeatureName()
```

AST · строки 76–80

```
78 Объявляет — static FName FeatureName = FName(TEXT("StretcherAndPitchShifter Factory"));
79 Возвращает FeatureName
```

<a id="sym-655785"></a>

## IStretcherAndPitchShifterFactory::AddClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 82 · function

```
void IStretcherAndPitchShifterFactory::AddClient(IFeatureClient * Client,float SampleRate)
```

AST · строки 82–123

```
84 Объявляет — FScopeLock Lock(&ClientLock);
86 Если (Clients.Contains(Client))
87   Завершает вызов без значения
89 Вызывает Clients.Add(Client)
90 Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Adding client. Num Clients: %d", Clients.Num())
92 Если (ReserveMemoryKBCvar > 0 && TotalMemoryUsed == 0)
96   Объявляет — const uint64 ReserveMemoryBytes = ReserveMemoryKBCvar * 1024;
97   Вызывает MemoryHandle.ResetMemoryUseInBytes(ReserveMemoryBytes)
100 Объявляет — size_t NewMemoryUsed = 0;
101 Перебор — for (IStretcherAndPitchShifterFactory* Factory : GetAllRegisteredFactories())
103   Вызывает Factory->OnClientAdded(Client, SampleRate)
104   Объявляет — const TArray<FName>& SupportedNames = Factory->GetFactoryNames();
105   Перебор — for (FName FactoryName : SupportedNames)
107     Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Updating Factory: \"%ls\"", *FactoryName.ToString())
109   Обновляет NewMemoryUsed операцией += с Factory->GetMemoryUsedByPool()
112 Если (NewMemoryUsed != TotalMemoryUsed)
114   Записывает в TotalMemoryUsed значение NewMemoryUsed
115   Вызывает ResetMemoryUsageBytes(TotalMemoryUsed)
117 Иначе
117   Если (ReserveMemoryKBCvar > 0 && NewMemoryUsed == 0)
120     Вызывает MemoryHandle.ResetMemoryUseInBytes(0)
```

<a id="sym-655786"></a>

## IStretcherAndPitchShifterFactory::RemoveClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 125 · function

```
void IStretcherAndPitchShifterFactory::RemoveClient(IFeatureClient * Client)
```

AST · строки 125–150

```
127 Объявляет — FScopeLock Lock(&ClientLock);
129 Если (Clients.Remove(Client) == 0)
130   Завершает вызов без значения
132 Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Removed client. Num Clients: %d", Clients.Num())
134 Объявляет — size_t NewMemoryUsed = 0;
135 Перебор — for (IStretcherAndPitchShifterFactory* Factory : GetAllRegisteredFactories())
137   Вызывает Factory->OnClientRemoved(Client)
138   Объявляет — const TArray<FName>& SupportedNames = Factory->GetFactoryNames();
139   Перебор — for (FName FactoryName : SupportedNames)
141     Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Updating Factory: \"%ls\"", *FactoryName.ToString())
143   Обновляет NewMemoryUsed операцией += с Factory->GetMemoryUsedByPool()
145 Если (NewMemoryUsed != TotalMemoryUsed)
147   Записывает в TotalMemoryUsed значение NewMemoryUsed
148   Вызывает ResetMemoryUsageBytes(TotalMemoryUsed)
```

<a id="sym-655787"></a>

## IStretcherAndPitchShifterFactory::HasClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 152 · function

```
bool IStretcherAndPitchShifterFactory::HasClient(IFeatureClient * Client)
```

AST · строки 152–157

```
154 Объявляет — FScopeLock Lock(&ClientLock);
156 Возвращает Clients.Contains(Client)
```

<a id="sym-655788"></a>

## IStretcherAndPitchShifterFactory::GetNumClients

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 159 · function

```
int32 IStretcherAndPitchShifterFactory::GetNumClients()
```

AST · строки 159–164

```
161 Объявляет — FScopeLock Lock(&ClientLock);
163 Возвращает Clients.Num()
```

<a id="sym-655789"></a>

## IStretcherAndPitchShifterFactory::GetAllRegisteredFactories

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 166 · function

```
TArray<IStretcherAndPitchShifterFactory * > IStretcherAndPitchShifterFactory::GetAllRegisteredFactories()
```

AST · строки 166–170

```
168 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
169 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<IStretcherAndPitchShifterFactory>(GetModularFeatureName())
```

<a id="sym-655790"></a>

## IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 172 · function

```
TArray<FName> IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames()
```

AST · строки 172–181

```
174 Объявляет — TArray<FName> Names;
175 Объявляет — TArray<IStretcherAndPitchShifterFactory*> AllFactories = GetAllRegisteredFactories();
176 Перебор — for (IStretcherAndPitchShifterFactory* Factory : AllFactories)
178   Вызывает Names.Append(Factory->GetFactoryNames())
180 Возвращает Names
```

<a id="sym-655791"></a>

## IStretcherAndPitchShifterFactory::FindBestFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 183 · function

```
IStretcherAndPitchShifterFactory * IStretcherAndPitchShifterFactory::FindBestFactory(const FTimeStretchConfig & InConfig)
```

AST · строки 183–241

```
185 Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Finding best factory for FactoryName: \"%ls\"", *InConfig.PitchShifter.Name.ToString())
187 Объявляет — const UStretcherAndPitchShifterFactoryConfig* Config = GetDefault<UStretcherAndPitchShifterFactoryConfig>();
189 Объявляет — FName FactoryName = InConfig.PitchShifter.Name;
190 Объявляет — const TArray<FName>& FactoryPriority = Config->FactoryPriority;
191 Объявляет — int32 PriorityIndex = FactoryPriority.Find(FactoryName);
193 Объявляет — FName DefaultFactoryName = Config->DefaultFactory;
194 Если (FactoryName == NAME_None)
196   Записывает в FactoryName значение DefaultFactoryName
197   Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "FactoryName is NONE, using DefaultFactoryName: \"%ls\"", *FactoryName.ToString())
200 Цикл с условием — while (FactoryName != NAME_None)
202   Если (IStretcherAndPitchShifterFactory* Factory = FindFactory(FactoryName))
204     Если (Factory->HasFreePitchShifters(InConfig))
206       Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Found available factory for FactoryName: \"%ls\"", *FactoryName.ToString())
207       Возвращает Factory
210     Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Factory for FactoryName: \"%ls\" has no free pitch shifters. Falling back to next in line.", *FactoryName.ToString())
213   Если (FactoryPriority.IsValidIndex(PriorityIndex))
215     Если (FactoryPriority.IsValidIndex(++PriorityIndex))
217       Записывает в FactoryName значение FactoryPriority[PriorityIndex]
218       Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Fallback: Finding factory for FactoryName: \"%ls\"", *FactoryName.ToString())
220     Иначе
222       Записывает в FactoryName значение NAME_None
223       Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Fallback: No more factories to fall back to!")
227   Иначе
227     Если (DefaultFactoryName != FactoryName)
229       Записывает в FactoryName значение DefaultFactoryName
230       Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Fallback: Unable to determine a factory to fallback to (the factory name passed in is not in the Priority List!). Using DefaultFactoryName: \"%ls\"", *FactoryName.ToString())
232     Иначе
235       Записывает в FactoryName значение NAME_None
236       Вызывает UE_LOGF(LogStretcherAndPitchShifterFactory, Verbose, "Fallback: Unable to determine a factory to fallback to (the factory name passed in is not in the Priority List!), and we already tried the DefaultFactory: \"%ls\", so there's nothing left to try!", *DefaultFactoryName.ToString())
240 Возвращает nullptr
```

<a id="sym-655792"></a>

## IStretcherAndPitchShifterFactory::FindFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 243 · function

```
IStretcherAndPitchShifterFactory * IStretcherAndPitchShifterFactory::FindFactory(const FName InFactoryName)
```

AST · строки 243–251

```
245 Объявляет — TArray<IStretcherAndPitchShifterFactory*> Factories = GetAllRegisteredFactories();
246 Если (IStretcherAndPitchShifterFactory** Found = Factories.FindByPredicate([InFactoryName](IStretcherAndPitchShifterFactory* Factory) { return Factory->GetFactoryNames().Contains(InFactoryName); }))
248   Возвращает *Found
250 Возвращает nullptr
```

<a id="sym-655793"></a>

## IStretcherAndPitchShifterFactory::FindFactory::__anon50df54dd0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 246 · function

```
IStretcherAndPitchShifterFactory::FindFactory::__anon50df54dd0102(IStretcherAndPitchShifterFactory* Factory)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [InFactoryName]
246 Возвращает Factory->GetFactoryNames().Contains(InFactoryName)
```

<a id="sym-655794"></a>

## IStretcherAndPitchShifterFactory::ResetMemoryUsageBytes

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactory.cpp, строка 253 · function

```
void IStretcherAndPitchShifterFactory::ResetMemoryUsageBytes(uint64 MemoryUsageBytes)
```

AST · строки 253–291

```
255 Если (GetNumClients() == 0)
257   Вызывает ensureMsgf(MemoryUsageBytes == 0, TEXT("All clients to StretchAndPitchShifterFactory were removed, but memory usage has not gone down to 0!"))
260 Если (MemoryUsageBytes > 0 && OverrideMemoryUsageKBCvar > -1)
263   Записывает в MemoryUsageBytes значение OverrideMemoryUsageKBCvar * 1024
265 Иначе
265   Если (MemoryUsageBytes > 0)
268     Если (MemoryUsageScaleFactorCvar > -1)
270       Обновляет MemoryUsageBytes операцией *= с MemoryUsageScaleFactorCvar
274     Объявляет — int32 AdditionalMemoryBytes = AdditionalMemoryUsageKBCvar * 1024;
275     Если (AdditionalMemoryUsageKBCvar < 0 && FMath::Abs(AdditionalMemoryBytes) >= MemoryUsageBytes)
277       Записывает в MemoryUsageBytes значение 0
279     Иначе
281       Обновляет MemoryUsageBytes операцией += с AdditionalMemoryBytes
284     Если (MaxMemoryUsageKBCvar > -1)
286       Записывает в MemoryUsageBytes значение FMath::Min(MemoryUsageBytes, static_cast<uint64>(MaxMemoryUsageKBCvar) * 1024)
290 Вызывает MemoryHandle.ResetMemoryUseInBytes(MemoryUsageBytes)
```

<a id="sym-655795"></a>

## UStretcherAndPitchShifterFactoryConfig::UStretcherAndPitchShifterFactoryConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 10 · function

```
UStretcherAndPitchShifterFactoryConfig::UStretcherAndPitchShifterFactoryConfig()
```

AST · строки 10–15

```
11 Инициализирует — : UHarmonixDeveloperSettings()
14 Записывает в DefaultFactory значение FSmbPitchShifterFactory::Name
```

<a id="sym-655796"></a>

## UStretcherAndPitchShifterFactoryConfig::PostInitProperties

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 17 · function

```
void UStretcherAndPitchShifterFactoryConfig::PostInitProperties()
```

AST · строки 17–22

```
19 Вызывает Super::PostInitProperties()
21 Вызывает PruneDuplicatesAndAddMissingNames(FactoryPriority)
```

<a id="sym-655797"></a>

## UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 24 · function

```
void UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect(FName OldName,FName NewName)
```

AST · строки 24–33

```
26 Если (!FactoryNameRedirects.FindByPredicate([&OldName](const FPitchShifterNameRedirect& Redirect) { return Redirect.OldName == OldName; }))
31   Вызывает FactoryNameRedirects.Add(FPitchShifterNameRedirect(OldName, NewName))
```

<a id="sym-655798"></a>

## UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect::__anonb8ce64730102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 27 · function

```
UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect::__anonb8ce64730102(const FPitchShifterNameRedirect& Redirect)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&OldName]
28 Возвращает Redirect.OldName == OldName
```

<a id="sym-655799"></a>

## UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 36 · function

```
const FPitchShifterNameRedirect * UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect(FName OldName) const
```

AST · строки 36–47

```
38 Если (OldName == NAME_None)
40   Возвращает nullptr
43 Возвращает FactoryNameRedirects.FindByPredicate([&OldName](const FPitchShifterNameRedirect& Redirect) { return Redirect.OldName == OldName; })
```

<a id="sym-655800"></a>

## UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect::__anonb8ce64730202

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 44 · function

```
UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect::__anonb8ce64730202(const FPitchShifterNameRedirect& Redirect)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&OldName]
45 Возвращает Redirect.OldName == OldName
```

<a id="sym-655801"></a>

## UStretcherAndPitchShifterFactoryConfig::PruneDuplicatesAndAddMissingNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 49 · function

```
void UStretcherAndPitchShifterFactoryConfig::PruneDuplicatesAndAddMissingNames(TArray<FName> & InOutNames)
```

AST · строки 49–84

```
51 Если (InOutNames.IsEmpty())
53   Перебор — for (FName FactoryName : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
55     Вызывает InOutNames.Add(FactoryName)
57   Завершает вызов без значения
60 Перебор — for (FName FactoryName : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
62   Объявляет — int32 Count = Algo::Count(InOutNames, FactoryName);
63   Цикл с условием — while (Count > 1)
66     Цикл — for (int32 Index = InOutNames.Num() - 1; Index >= 0; --Index)
68       Если (InOutNames[Index] == FactoryName)
70         Вызывает InOutNames.RemoveAt(Index)
71         Если (--Count == 1)
73           Выходит из ближайшего цикла или switch — break;
79   Если (Count < 1)
81     Вызывает InOutNames.Add(FactoryName)
```

<a id="sym-655802"></a>

## UStretcherAndPitchShifterFactoryConfig::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.cpp, строка 88 · function

```
void UStretcherAndPitchShifterFactoryConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–93

```
90 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
92 Вызывает PruneDuplicatesAndAddMissingNames(FactoryPriority)
```

<a id="sym-655803"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::EnableAll

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 17 · function

```
void Harmonix::Dsp::ConsoleCommands::FPitchShifter::EnableAll()
```

Передаёт управление DisabledPitchShifters.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает DisabledPitchShifters.Empty()
```

<a id="sym-655804"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::DisableAll

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 22 · function

```
void Harmonix::Dsp::ConsoleCommands::FPitchShifter::DisableAll()
```

AST · строки 22–28

```
24 Перебор — for (FName Name : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
26   Вызывает DisabledPitchShifters.AddUnique(Name)
```

<a id="sym-655805"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::Enable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 30 · function

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::Enable(FName Name)
```

AST · строки 30–39

```
32 Если (!IStretcherAndPitchShifterFactory::FindFactory(Name))
34   Возвращает false
37 Вызывает DisabledPitchShifters.Remove(Name)
38 Возвращает true
```

<a id="sym-655806"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::Disable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 41 · function

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::Disable(FName Name)
```

AST · строки 41–49

```
43 Если (!IStretcherAndPitchShifterFactory::FindFactory(Name))
45   Возвращает false
47 Вызывает DisabledPitchShifters.AddUnique(Name)
48 Возвращает true
```

<a id="sym-655807"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::IsEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 51 · function

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::IsEnabled(FName Name)
```

AST · строки 51–54

```
53 Возвращает !DisabledPitchShifters.Contains(Name)
```

<a id="sym-655808"></a>

## Harmonix::Dsp::ConsoleCommands::__anon961faecc0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 61 · function

```
Harmonix::Dsp::ConsoleCommands::__anon961faecc0102(const TArray<FString>& Args)
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — []
62 Перебор — for (const FName& Name : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
64   Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Log, "%ls %ls", *Name.ToString(), FPitchShifter::IsEnabled(Name) ? TEXT("") : TEXT("(disabled)"))
```

<a id="sym-655809"></a>

## Harmonix::Dsp::ConsoleCommands::__anon961faecc0202

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.cpp, строка 79 · function

```
Harmonix::Dsp::ConsoleCommands::__anon961faecc0202(const TArray<FString>& Args)
```

Лямбда AST · строки 79–147

```
78 Захват лямбды — []
80 Если (Args.Num() < 2)
82   Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Warning, "USAGE: hmx.pitchShifters ('enable'|'disable') ('all'|($PitchShifterName)+)")
84   Завершает вызов без значения
87 Объявляет — const FString& Toggle = Args[0];
89 Если (!(Toggle == "enable" || Toggle == "disable"))
91   Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Warning, "USAGE: hmx.pitchShifters ('enable'|'disable') ('all'|($PitchShifterName)+)")
93   Завершает вызов без значения
96 Объявляет — bool Enable = Toggle == "enable";
98 Если (Args.Num() == 2 && Args[1] == "all")
100   Если (Enable)
102     Вызывает FPitchShifter::EnableAll()
104   Иначе
106     Вызывает FPitchShifter::DisableAll()
110   Перебор — for (const FName& Name : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
112     Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Log, "%ls %ls", *Name.ToString(), FPitchShifter::IsEnabled(Name) ? TEXT("(enabled)") : TEXT("(disabled)"))
115   Завершает вызов без значения
118 Цикл — for (int ArgIdx = 1; ArgIdx < Args.Num(); ++ArgIdx)
120   Объявляет — const FString& Name = Args[ArgIdx];
122   Если (Enable)
124     Если (FPitchShifter::Enable(FName(Name)))
126       Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Log, "%ls %ls", *Name, TEXT("(enabled)"))
128     Иначе
130       Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Warning, "Invalid pitch shifter name: %ls", *Name)
134   Иначе
136     Если (FPitchShifter::Disable(FName(Name)))
138       Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Log, "%ls %ls", *Name, TEXT("(disabled)"))
140     Иначе
142       Вызывает UE_LOGF(LogHarmonixDspConsoleCommands, Warning, "invalid name: %ls", *Name)
```

<a id="sym-655810"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::EnableAll

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 11 · prototype

```
void Harmonix::Dsp::ConsoleCommands::FPitchShifter::EnableAll()
```

[Разбор связанной реализации](symbols-0656.md#sym-655803)

<a id="sym-655811"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::DisableAll

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 12 · prototype

```
void Harmonix::Dsp::ConsoleCommands::FPitchShifter::DisableAll()
```

[Разбор связанной реализации](symbols-0656.md#sym-655804)

<a id="sym-655812"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::Enable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 14 · prototype

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::Enable(FName Name)
```

[Разбор связанной реализации](symbols-0656.md#sym-655805)

<a id="sym-655813"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::Disable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 16 · prototype

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::Disable(FName Name)
```

[Разбор связанной реализации](symbols-0656.md#sym-655806)

<a id="sym-655814"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::IsEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 18 · prototype

```
bool Harmonix::Dsp::ConsoleCommands::FPitchShifter::IsEnabled(FName Name)
```

[Разбор связанной реализации](symbols-0656.md#sym-655807)

<a id="sym-655815"></a>

## Harmonix::Dsp::ConsoleCommands::FPitchShifter::FPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/ConsoleCommands.h, строка 24 · function

```
Harmonix::Dsp::ConsoleCommands::FPitchShifter::FPitchShifter()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-655816"></a>

## FSmbPitchShifter::FChannelBuffer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 73 · function

```
void FSmbPitchShifter::FChannelBuffer::Reset()
```

Границы Ctags · строки 73–82

```
75 Записывает в OutWriteIndex значение 0
76 Вызывает FMemory::Memset(InPCMBuffer, 0, EWindowSize::Max * sizeof(float))
77 Вызывает FMemory::Memset(OutPCMBuffer, 0, EWindowSize::Max * sizeof(float))
78 Вызывает FMemory::Memset(FftBuffer, 0, EWindowSize::MaxImag * sizeof(float))
79 Вызывает FMemory::Memset(LastPhase, 0, EWindowSize::MaxReal * sizeof(float))
80 Вызывает FMemory::Memset(SummedPhase, 0, EWindowSize::MaxReal * sizeof(float))
81 Вызывает FMemory::Memset(OutputAccumulator, 0, EWindowSize::MaxImag * sizeof(float))
```

<a id="sym-655817"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 84 · function

```
FSmbPitchShifter::FSmbPitchShifter(FName InFactoryName)
```

AST · строки 84–92

```
85 Инициализирует — : IStretcherAndPitchShifter(InFactoryName)
87 Если (!WindowsInitialized)
89   Вызывает InitializeWindows()
91 Вызывает Reset()
```

<a id="sym-655818"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 94 · function

```
FSmbPitchShifter::FSmbPitchShifter(FName InFactoryName,float InSampleRate)
```

AST · строки 94–102

```
95 Инициализирует — : IStretcherAndPitchShifter(InFactoryName)
97 Если (!WindowsInitialized)
99   Вызывает InitializeWindows()
101 Вызывает FSmbPitchShifter::SetSampleRateAndReset(InSampleRate)
```

<a id="sym-655819"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 104 · function

```
FSmbPitchShifter::FSmbPitchShifter()
```

AST · строки 104–106

```
105 Инициализирует — : FSmbPitchShifter(NAME_None)
106 Пустое тело функции.
```

<a id="sym-655820"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 108 · function

```
FSmbPitchShifter::FSmbPitchShifter(float InSampleRate)
```

AST · строки 108–110

```
109 Инициализирует — : FSmbPitchShifter(NAME_None, InSampleRate)
110 Пустое тело функции.
```

<a id="sym-655821"></a>

## FSmbPitchShifter::~FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 112 · function

```
FSmbPitchShifter::~FSmbPitchShifter()
```

AST · строки 112–120

```
114 Если (ChannelBuffers)
116   Операция — delete[] ChannelBuffers
117   Записывает в ChannelBuffers значение nullptr
118   Записывает в NumChannels значение 0
```

<a id="sym-655822"></a>

## FSmbPitchShifter::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 122 · function

```
void FSmbPitchShifter::Configure(int32 InNumChannels,int32 InWindowSize,int32 InOverlapFactor)
```

AST · строки 122–163

```
124 Вызывает check(EWindowSize::IsValid(InWindowSize))
126 Записывает в MemoryUsed значение sizeof(FSmbPitchShifter)
128 Если (InNumChannels != NumChannels)
130   Если (ChannelBuffers)
132     Операция — delete[] ChannelBuffers
134   Записывает в ChannelBuffers значение new FChannelBuffer[InNumChannels + 1]
135   Обновляет MemoryUsed операцией += с sizeof(FChannelBuffer) * (InNumChannels + 1)
136   Записывает в NumChannels значение InNumChannels
139 Записывает в BottomStereoBin значение 0
140 Записывает в FftFrameSize значение InWindowSize
141 Записывает в HalfFftFrameSize значение InWindowSize / 2
142 Записывает в FreqPerFftBin значение (double)SampleRate / (double)FftFrameSize
143 Записывает в OverlapFactor значение InOverlapFactor
144 Записывает в StepSize значение InWindowSize / InOverlapFactor
145 Записывает в ExpectedPhaseDifferent значение 2.0 * UE_PI * (double)StepSize / (double)FftFrameSize
146 Записывает в InFifoLatency значение InWindowSize - StepSize
147 Если (!WindowsInitialized)
149   Вызывает InitializeWindows()
152 Выбор ветви — switch (InWindowSize)
154   Ветка EWindowSize::k128
154     Записывает в Window значение Window128
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EWindowSize::k256
155     Записывает в Window значение Window256
155     Выходит из ближайшего цикла или switch — break;
156   Ветка EWindowSize::k512
156     Записывает в Window значение Window512
156     Выходит из ближайшего цикла или switch — break;
157   Ветка EWindowSize::k1024
157     Записывает в Window значение Window1024
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EWindowSize::k2048
158     Записывает в Window значение Window2048
158     Выходит из ближайшего цикла или switch — break;
159   Ветка EWindowSize::k4096
159     Записывает в Window значение Window4096
159     Выходит из ближайшего цикла или switch — break;
162 Вызывает Reset()
```

<a id="sym-655823"></a>

## FSmbPitchShifter::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 165 · function

```
void FSmbPitchShifter::Configure(int32 InNumChannels,int32 InWindowSize,int32 InOverlapFactor,int32 MaxInputSamplesToCache)
```

AST · строки 165–171

```
167 Вызывает Configure(InNumChannels, InWindowSize, InOverlapFactor)
168 Вызывает InputBuffer.Configure(InNumChannels, MaxInputSamplesToCache, EAudioBufferCleanupMode::Delete, 48000, false)
169 Обновляет MemoryUsed операцией += с InputBuffer.GetFreeableSize()
170 Записывает в InputFrameOffset значение 0
```

<a id="sym-655824"></a>

## FSmbPitchShifter::GetLatencySamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 173 · function

```
int32 FSmbPitchShifter::GetLatencySamples() const
```

AST · строки 173–176

```
175 Возвращает InFifoLatency
```

<a id="sym-655825"></a>

## FSmbPitchShifter::SetMonoCutoff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 178 · function

```
void FSmbPitchShifter::SetMonoCutoff(float FreqHz)
```

AST · строки 178–181

```
180 Записывает в BottomStereoBin значение (int32)(FreqHz / (float)FreqPerFftBin)
```

<a id="sym-655826"></a>

## FSmbPitchShifter::SetSampleRateAndReset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 183 · function

```
void FSmbPitchShifter::SetSampleRateAndReset(float InSampleRate)
```

AST · строки 183–188

```
185 Записывает в SampleRate значение InSampleRate
186 Записывает в FreqPerFftBin значение (double)InSampleRate / (double)FftFrameSize
187 Вызывает Reset()
```

<a id="sym-655827"></a>

## FSmbPitchShifter::SetupAndResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 190 · function

```
void FSmbPitchShifter::SetupAndResetImpl(const FTimeStretchConfig * ShifterSettings)
```

AST · строки 190–196

```
192 Вызывает check(MySoundWaveData)
193 Записывает в SampleRate значение MySoundWaveData->GetSampleRate()
194 Записывает в FreqPerFftBin значение (double)MySoundWaveData->GetSampleRate() / (double)FftFrameSize
195 Вызывает Reset()
```

<a id="sym-655828"></a>

## FSmbPitchShifter::InitializeWindows

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 207 · function

```
void FSmbPitchShifter::InitializeWindows()
```

AST · строки 207–216

```
209 Вызывает INIT_WINDOW(128)
210 Вызывает INIT_WINDOW(256)
211 Вызывает INIT_WINDOW(512)
212 Вызывает INIT_WINDOW(1024)
213 Вызывает INIT_WINDOW(2048)
214 Вызывает INIT_WINDOW(4096)
215 Записывает в WindowsInitialized значение true
```

<a id="sym-655829"></a>

## FSmbPitchShifter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 218 · function

```
void FSmbPitchShifter::Reset()
```

AST · строки 218–226

```
220 Если (!ChannelBuffers)
220   Завершает вызов без значения
222 Цикл — for (int32 ChIdx = 0; ChIdx <= NumChannels; ++ChIdx) // there is +1 buffer for mono analysis
224   Вызывает ChannelBuffers[ChIdx].Reset()
```

<a id="sym-655830"></a>

## FSmbPitchShifter::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 228 · function

```
double FSmbPitchShifter::Render(TAudioBuffer<float> & OutputData,double InPos,int32 InMaxFrame,double ResampleInc,double InPitchShift,double InSpeed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & InGain)
```

AST · строки 228–260

```
230 Объявляет — double NewPos = MyAudioRenderer->RenderUnshifted(OutputData, InPos, InMaxFrame, ResampleInc * InSpeed, InGain);
231 Объявляет — float ActualPitchShift = MaintainPitchWhenSpeedChanges ? (float)(InPitchShift / InSpeed) : InPitchShift;
232 Объявляет — int32 NumOutSamples = OutputData.GetNumValidFrames();
233 Объявляет — int32 NumOutChannels = OutputData.GetNumValidChannels();
235 Объявляет — float* InDataL = OutputData.GetValidChannelData(0);
236 Объявляет — float* OutDataL = InDataL;
237 Объявляет — float* InDataR = nullptr;
238 Объявляет — float* OutDataR = nullptr;
239 Объявляет — int32 Stride = 1;
240 Если (OutputData.GetIsInterleaved())
242   Записывает в Stride значение NumOutChannels
243   Записывает в InDataR значение InDataL + 1
244   Записывает в OutDataR значение InDataR
246 Иначе
246   Если (NumOutChannels > 1)
248     Записывает в Stride значение 1
249     Записывает в InDataR значение OutputData.GetValidChannelData(1)
250     Записывает в OutDataR значение InDataR
253 Вызывает PitchShift(ActualPitchShift, NumOutSamples, InDataL, OutDataL, 0, Stride)
254 Если (NumOutChannels > 1)
256   Вызывает PitchShift(ActualPitchShift, NumOutSamples, InDataR, OutDataR, 1, Stride)
259 Возвращает NewPos
```

<a id="sym-655831"></a>

## FSmbPitchShifter::TakeInput

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 262 · function

```
bool FSmbPitchShifter::TakeInput(TAudioBuffer<float> & InBuffer)
```

AST · строки 262–274

```
264 Вызывает check(!InBuffer.GetIsInterleaved())
265 Вызывает check(InBuffer.GetNumValidChannels() == InputBuffer.GetNumValidChannels())
266 Объявляет — int32 SpaceInCache = InputBuffer.GetMaxNumFrames() - InputFrameOffset;
267 Объявляет — int32 FramesToTake = SpaceInCache < InBuffer.GetNumValidFrames() ? SpaceInCache : InBuffer.GetNumValidFrames();
268 Объявляет — TAudioBuffer<float> AliasBuffer;
269 Вызывает AliasBuffer.Alias(InputBuffer, InputFrameOffset)
270 Вызывает AliasBuffer.SetNumValidFrames(FramesToTake)
271 Вызывает AliasBuffer.Copy(InBuffer)
272 Обновляет InputFrameOffset операцией += с InBuffer.GetNumValidFrames()
273 Возвращает FramesToTake == InBuffer.GetNumValidFrames()
```

<a id="sym-655832"></a>

## FSmbPitchShifter::InputSilence

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 276 · function

```
bool FSmbPitchShifter::InputSilence(int32 InNumFrames)
```

AST · строки 276–286

```
278 Объявляет — int32 SpaceInCache = InputBuffer.GetMaxNumFrames() - InputFrameOffset;
279 Объявляет — int32 DoFrames = InNumFrames > SpaceInCache ? SpaceInCache : InNumFrames;
280 Объявляет — TAudioBuffer<float> AliasBuffer;
281 Вызывает AliasBuffer.Alias(InputBuffer, InputFrameOffset)
282 Вызывает AliasBuffer.SetNumValidFrames(DoFrames)
283 Вызывает AliasBuffer.ZeroData()
284 Обновляет InputFrameOffset операцией += с InNumFrames
285 Возвращает DoFrames == InNumFrames
```

<a id="sym-655833"></a>

## FSmbPitchShifter::PitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 288 · function

```
void FSmbPitchShifter::PitchShift(float InPitchShift,int32 InNumSamples,float * InData,float * OutData,int32 InChannelIdx,int32 InStride)
```

AST · строки 288–447

```
290 Объявляет — double Magnitude;
291 Объявляет — double Phase;
292 Объявляет — double Temp;
293 Объявляет — double Real;
294 Объявляет — double Image;
295 Объявляет — int32 Idx;
296 Объявляет — int32 K;
297 Объявляет — int32 Qpd;
298 Объявляет — int32 Index;
300 Вызывает check(FftFrameSize > 8)
302 Вызывает check(InChannelIdx < NumChannels)
303 Объявляет — FChannelBuffer& ChannelBuffer = ChannelBuffers[InChannelIdx];
305 Если (ChannelBuffer.OutWriteIndex == 0)
307   Записывает в ChannelBuffer.OutWriteIndex значение InFifoLatency
311 Цикл — for (Idx = 0; Idx < InNumSamples; Idx++)
314   Записывает в ChannelBuffer.InPCMBuffer[ChannelBuffer.OutWriteIndex] значение InData[Idx * InStride]
315   Записывает в OutData[Idx * InStride] значение ChannelBuffer.OutPCMBuffer[ChannelBuffer.OutWriteIndex - InFifoLatency]
316   Операция — ChannelBuffer.OutWriteIndex++
319   Если (ChannelBuffer.OutWriteIndex >= FftFrameSize)
321     Записывает в ChannelBuffer.OutWriteIndex значение InFifoLatency
324     Цикл — for (K = 0; K < FftFrameSize; K++)
326       Записывает в ChannelBuffer.FftBuffer[2 * K] значение float(ChannelBuffer.InPCMBuffer[K] * Window[K])
327       Записывает в ChannelBuffer.FftBuffer[2 * K + 1] значение 0.
332     Вызывает Fft(ChannelBuffer.FftBuffer, -1)
335     Объявляет — int32 StartBin = (InChannelIdx > 0) ? BottomStereoBin : 0;
337     Цикл — for (K = StartBin; K <= HalfFftFrameSize; K++)
340       Записывает в Real значение ChannelBuffer.FftBuffer[2 * K]
341       Записывает в Image значение ChannelBuffer.FftBuffer[2 * K + 1]
344       Записывает в Magnitude значение 2. * FMath::Sqrt(Real * Real + Image * Image)
345       Записывает в Phase значение FMath::Atan2(Image, Real)
348       Записывает в Temp значение Phase - ChannelBuffer.LastPhase[K]
349       Записывает в ChannelBuffer.LastPhase[K] значение float(Phase)
352       Обновляет Temp операцией -= с (double)K * ExpectedPhaseDifferent
355       Записывает в Qpd значение int32(Temp / UE_PI)
356       Если (Qpd >= 0)
358         Обновляет Qpd операцией += с Qpd & 1
360       Иначе
362         Обновляет Qpd операцией -= с Qpd & 1
364       Обновляет Temp операцией -= с UE_PI * (double)Qpd
367       Записывает в Temp значение OverlapFactor * Temp / (2. * UE_PI)
370       Записывает в Temp значение (double)K * FreqPerFftBin + Temp * FreqPerFftBin
373       Записывает в MeasuredBinMagnitude[K] значение float(Magnitude)
374       Записывает в MeasuredBinFreq[K] значение float(Temp)
379     Вызывает FMemory::Memset(SynthesizedBinMagnitude, 0, FftFrameSize * sizeof(float))
380     Вызывает FMemory::Memset(SynthesizedBinFreq, 0, FftFrameSize * sizeof(float))
381     Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
383       Записывает в Index значение int32(K * InPitchShift)
384       Если (Index <= HalfFftFrameSize)
386         Обновляет SynthesizedBinMagnitude[Index] операцией += с MeasuredBinMagnitude[K]
387         Записывает в SynthesizedBinFreq[Index] значение MeasuredBinFreq[K] * InPitchShift
393     Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
396       Записывает в Magnitude значение SynthesizedBinMagnitude[K]
397       Записывает в Temp значение SynthesizedBinFreq[K]
400       Обновляет Temp операцией -= с (double)K * FreqPerFftBin
403       Обновляет Temp операцией /= с FreqPerFftBin
406       Записывает в Temp значение 2. * UE_PI * Temp / OverlapFactor
409       Обновляет Temp операцией += с (double)K * ExpectedPhaseDifferent
412       Обновляет ChannelBuffer.SummedPhase[K] операцией += с float(Temp)
413       Записывает в Phase значение ChannelBuffer.SummedPhase[K]
416       Записывает в ChannelBuffer.FftBuffer[2 * K] значение float(Magnitude * FMath::Cos(Phase))
417       Записывает в ChannelBuffer.FftBuffer[2 * K + 1] значение float(Magnitude * FMath::Sin(Phase))
421     Цикл — for (K = FftFrameSize + 2; K < 2 * FftFrameSize; K++)
423       Записывает в ChannelBuffer.FftBuffer[K] значение 0.
427     Вызывает Fft(ChannelBuffer.FftBuffer, 1)
430     Цикл — for (K = 0; K < FftFrameSize; K++)
432       Обновляет ChannelBuffer.OutputAccumulator[K] операцией += с float(2.0 * Window[K] * ChannelBuffer.FftBuffer[2 * K] / (HalfFftFrameSize * OverlapFactor))
435     Цикл — for (K = 0; K < StepSize; K++)
437       Записывает в ChannelBuffer.OutPCMBuffer[K] значение ChannelBuffer.OutputAccumulator[K]
441     Вызывает FMemory::Memmove(ChannelBuffer.OutputAccumulator, ChannelBuffer.OutputAccumulator + StepSize, FftFrameSize * sizeof(float))
444     Вызывает FMemory::Memmove(ChannelBuffer.InPCMBuffer, ChannelBuffer.InPCMBuffer + StepSize, InFifoLatency * sizeof(float))
```

<a id="sym-655834"></a>

## FSmbPitchShifter::PitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 449 · function

```
void FSmbPitchShifter::PitchShift(float InPitchShift,float InSpeed,TAudioBuffer<float> & OutBuffer)
```

AST · строки 449–632

```
451 Вызывает check(OutBuffer.GetNumValidChannels() == InputBuffer.GetNumValidChannels())
452 Вызывает check(InSpeed == 1.0f)
453 Вызывает check(OutBuffer.GetNumValidFrames() == InputBuffer.GetNumValidFrames())
454 Вызывает check(FftFrameSize > 8)
456 Объявляет — double Magnitude;
457 Объявляет — double Phase;
458 Объявляет — double Temp;
459 Объявляет — double Real;
460 Объявляет — double Image;
461 Объявляет — int32 Idx;
462 Объявляет — int32 K;
463 Объявляет — int32 Qpd;
464 Объявляет — int32 Index;
466 Если (ChannelBuffers[0].OutWriteIndex == 0)
468   Записывает в ChannelBuffers[0].OutWriteIndex значение InFifoLatency
470 Объявляет — int32 InNumSamples = InputBuffer.GetNumValidFrames();
471 Объявляет — int32 NumInChannels = InputBuffer.GetNumValidChannels();
474 Цикл — for (Idx = 0; Idx < InNumSamples; Idx++)
477   Записывает в ChannelBuffers[NumInChannels].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] значение 0.0f
478   Цикл — for (int32 ChIdx = 0; ChIdx < NumInChannels; ++ChIdx)
480     Записывает в ChannelBuffers[ChIdx].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] значение InputBuffer.GetData()[ChIdx][Idx]
481     Обновляет ChannelBuffers[NumInChannels].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] операцией += с InputBuffer.GetData()[ChIdx][Idx]
482     Записывает в OutBuffer.GetData()[ChIdx][Idx] значение ChannelBuffers[ChIdx].OutPCMBuffer[ChannelBuffers[0].OutWriteIndex - InFifoLatency]
484   Операция — ChannelBuffers[0].OutWriteIndex++
487   Если (ChannelBuffers[0].OutWriteIndex >= FftFrameSize)
489     Записывает в ChannelBuffers[0].OutWriteIndex значение InFifoLatency
491     Цикл — for (int32 ChIdx = 0; ChIdx < NumInChannels + 1; ChIdx++)
494       Цикл — for (K = 0; K < FftFrameSize; K++)
496         Записывает в ChannelBuffers[ChIdx].FftBuffer[2 * K] значение float(ChannelBuffers[ChIdx].InPCMBuffer[K] * Window[K])
497         Записывает в ChannelBuffers[ChIdx].FftBuffer[2 * K + 1] значение 0.
502       Вызывает Fft(ChannelBuffers[ChIdx].FftBuffer, -1)
505     Цикл — for (int32 ChIdx = 0; ChIdx < NumInChannels; ChIdx++)
507       Объявляет — FChannelBuffer& ChannelBuffer = ChannelBuffers[ChIdx];
510       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
513         Если (K < BottomStereoBin)
515           Записывает в Real значение ChannelBuffers[NumInChannels].FftBuffer[2 * K]
516           Записывает в Image значение ChannelBuffers[NumInChannels].FftBuffer[2 * K + 1]
518         Иначе
520           Записывает в Real значение ChannelBuffer.FftBuffer[2 * K]
521           Записывает в Image значение ChannelBuffer.FftBuffer[2 * K + 1]
525         Записывает в Magnitude значение 2. * FMath::Sqrt(Real * Real + Image * Image)
526         Записывает в Phase значение FMath::Atan2(Image, Real)
529         Записывает в Temp значение Phase - ChannelBuffer.LastPhase[K]
530         Записывает в ChannelBuffer.LastPhase[K] значение float(Phase)
533         Обновляет Temp операцией -= с (double)K * ExpectedPhaseDifferent
536         Записывает в Qpd значение int32(Temp / UE_PI)
537         Если (Qpd >= 0)
539           Обновляет Qpd операцией += с Qpd & 1
541         Иначе
543           Обновляет Qpd операцией -= с Qpd & 1
545         Обновляет Temp операцией -= с UE_PI * (double)Qpd
548         Записывает в Temp значение OverlapFactor * Temp / (2. * UE_PI)
551         Записывает в Temp значение (double)K * FreqPerFftBin + Temp * FreqPerFftBin
554         Записывает в MeasuredBinMagnitude[K] значение float(Magnitude)
555         Записывает в MeasuredBinFreq[K] значение float(Temp)
560       Вызывает FMemory::Memset(SynthesizedBinMagnitude, 0, FftFrameSize * sizeof(float))
561       Вызывает FMemory::Memset(SynthesizedBinFreq, 0, FftFrameSize * sizeof(float))
562       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
564         Записывает в Index значение int32(K * InPitchShift)
565         Если (Index <= HalfFftFrameSize)
567           Обновляет SynthesizedBinMagnitude[Index] операцией += с MeasuredBinMagnitude[K]
568           Записывает в SynthesizedBinFreq[Index] значение MeasuredBinFreq[K] * InPitchShift
574       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
577         Записывает в Magnitude значение SynthesizedBinMagnitude[K]
578         Записывает в Temp значение SynthesizedBinFreq[K]
581         Обновляет Temp операцией -= с (double)K * FreqPerFftBin
584         Обновляет Temp операцией /= с FreqPerFftBin
587         Записывает в Temp значение 2. * UE_PI * Temp / OverlapFactor
590         Обновляет Temp операцией += с (double)K * ExpectedPhaseDifferent
593         Обновляет ChannelBuffer.SummedPhase[K] операцией += с float(Temp)
594         Записывает в Phase значение ChannelBuffer.SummedPhase[K]
597         Записывает в ChannelBuffer.FftBuffer[2 * K] значение float(Magnitude * FMath::Cos(Phase))
598         Записывает в ChannelBuffer.FftBuffer[2 * K + 1] значение float(Magnitude * FMath::Sin(Phase))
602       Цикл — for (K = FftFrameSize + 2; K < 2 * FftFrameSize; K++)
604         Записывает в ChannelBuffer.FftBuffer[K] значение 0.
608       Вызывает Fft(ChannelBuffer.FftBuffer, 1)
611       Цикл — for (K = 0; K < FftFrameSize; K++)
613         Обновляет ChannelBuffer.OutputAccumulator[K] операцией += с float(2.0 * Window[K] * ChannelBuffer.FftBuffer[2 * K] / (HalfFftFrameSize * OverlapFactor))
616       Цикл — for (K = 0; K < StepSize; K++)
618         Записывает в ChannelBuffer.OutPCMBuffer[K] значение ChannelBuffer.OutputAccumulator[K]
622       Вызывает FMemory::Memmove(ChannelBuffer.OutputAccumulator, ChannelBuffer.OutputAccumulator + StepSize, FftFrameSize * sizeof(float))
625       Вызывает FMemory::Memmove(ChannelBuffer.InPCMBuffer, ChannelBuffer.InPCMBuffer + StepSize, InFifoLatency * sizeof(float))
628     Вызывает FMemory::Memmove(ChannelBuffers[NumInChannels].InPCMBuffer, ChannelBuffers[NumInChannels].InPCMBuffer + StepSize, InFifoLatency * sizeof(float))
631 Записывает в InputFrameOffset значение 0
```

<a id="sym-655835"></a>

## FSmbPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 634 · function

```
void FSmbPitchShifter::StereoPitchShift(float InPitchShift,int32 InNumSamples,float * inLeftData,float * inRightData,float * outLeftData,float * outRightData)
```

AST · строки 634–806

```
638 Объявляет — double Magnitude;
639 Объявляет — double Phase;
640 Объявляет — double Temp;
641 Объявляет — double Real;
642 Объявляет — double Image;
643 Объявляет — int32 Idx;
644 Объявляет — int32 K;
645 Объявляет — int32 Qpd;
646 Объявляет — int32 Index;
648 Вызывает check(NumChannels == 2)
649 Вызывает check(FftFrameSize > 8)
651 Если (ChannelBuffers[0].OutWriteIndex == 0)
653   Записывает в ChannelBuffers[0].OutWriteIndex значение InFifoLatency
657 Цикл — for (Idx = 0; Idx < InNumSamples; Idx++)
660   Записывает в ChannelBuffers[0].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] значение inLeftData[Idx]
661   Записывает в ChannelBuffers[1].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] значение inRightData[Idx]
662   Записывает в ChannelBuffers[2].InPCMBuffer[ChannelBuffers[0].OutWriteIndex] значение (inLeftData[Idx] + inRightData[Idx]) * 0.5f
663   Записывает в outLeftData[Idx] значение ChannelBuffers[0].OutPCMBuffer[ChannelBuffers[0].OutWriteIndex - InFifoLatency]
664   Записывает в outRightData[Idx] значение ChannelBuffers[1].OutPCMBuffer[ChannelBuffers[0].OutWriteIndex - InFifoLatency]
665   Операция — ChannelBuffers[0].OutWriteIndex++
668   Если (ChannelBuffers[0].OutWriteIndex >= FftFrameSize)
670     Записывает в ChannelBuffers[0].OutWriteIndex значение InFifoLatency
672     Цикл — for (int32 ChIdx = 0; ChIdx < 3; ChIdx++)
675       Цикл — for (K = 0; K < FftFrameSize; K++)
677         Записывает в ChannelBuffers[ChIdx].FftBuffer[2 * K] значение float(ChannelBuffers[ChIdx].InPCMBuffer[K] * Window[K])
678         Записывает в ChannelBuffers[ChIdx].FftBuffer[2 * K + 1] значение 0.
683       Вызывает Fft(ChannelBuffers[ChIdx].FftBuffer, -1)
686     Цикл — for (int32 ChIdx = 0; ChIdx < 2; ChIdx++)
688       Объявляет — FChannelBuffer& ChannelBuffer = ChannelBuffers[ChIdx];
691       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
694         Если (K < BottomStereoBin)
696           Записывает в Real значение ChannelBuffers[2].FftBuffer[2 * K]
697           Записывает в Image значение ChannelBuffers[2].FftBuffer[2 * K + 1]
699         Иначе
701           Записывает в Real значение ChannelBuffer.FftBuffer[2 * K]
702           Записывает в Image значение ChannelBuffer.FftBuffer[2 * K + 1]
706         Записывает в Magnitude значение 2. * FMath::Sqrt(Real * Real + Image * Image)
707         Записывает в Phase значение FMath::Atan2(Image, Real)
710         Записывает в Temp значение Phase - ChannelBuffer.LastPhase[K]
711         Записывает в ChannelBuffer.LastPhase[K] значение float(Phase)
714         Обновляет Temp операцией -= с (double)K * ExpectedPhaseDifferent
717         Записывает в Qpd значение int32(Temp / UE_PI)
718         Если (Qpd >= 0)
718           Обновляет Qpd операцией += с Qpd & 1
719         Иначе
719           Обновляет Qpd операцией -= с Qpd & 1
720         Обновляет Temp операцией -= с UE_PI * (double)Qpd
723         Записывает в Temp значение OverlapFactor * Temp / (2. * UE_PI)
726         Записывает в Temp значение (double)K * FreqPerFftBin + Temp * FreqPerFftBin
729         Записывает в MeasuredBinMagnitude[K] значение float(Magnitude)
730         Записывает в MeasuredBinFreq[K] значение float(Temp)
735       Вызывает FMemory::Memset(SynthesizedBinMagnitude, 0, FftFrameSize * sizeof(float))
736       Вызывает FMemory::Memset(SynthesizedBinFreq, 0, FftFrameSize * sizeof(float))
737       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
739         Записывает в Index значение int32(K * InPitchShift)
740         Если (Index <= HalfFftFrameSize)
742           Обновляет SynthesizedBinMagnitude[Index] операцией += с MeasuredBinMagnitude[K]
743           Записывает в SynthesizedBinFreq[Index] значение MeasuredBinFreq[K] * InPitchShift
749       Цикл — for (K = 0; K <= HalfFftFrameSize; K++)
752         Записывает в Magnitude значение SynthesizedBinMagnitude[K]
753         Записывает в Temp значение SynthesizedBinFreq[K]
756         Обновляет Temp операцией -= с (double)K * FreqPerFftBin
759         Обновляет Temp операцией /= с FreqPerFftBin
762         Записывает в Temp значение 2. * UE_PI * Temp / OverlapFactor
765         Обновляет Temp операцией += с (double)K * ExpectedPhaseDifferent
768         Обновляет ChannelBuffer.SummedPhase[K] операцией += с float(Temp)
769         Записывает в Phase значение ChannelBuffer.SummedPhase[K]
772         Записывает в ChannelBuffer.FftBuffer[2 * K] значение float(Magnitude * FMath::Cos(Phase))
773         Записывает в ChannelBuffer.FftBuffer[2 * K + 1] значение float(Magnitude * FMath::Sin(Phase))
777       Цикл — for (K = FftFrameSize + 2; K < 2 * FftFrameSize; K++)
779         Записывает в ChannelBuffer.FftBuffer[K] значение 0.
783       Вызывает Fft(ChannelBuffer.FftBuffer, 1)
786       Цикл — for (K = 0; K < FftFrameSize; K++)
788         Обновляет ChannelBuffer.OutputAccumulator[K] операцией += с float(2.0 * Window[K] * ChannelBuffer.FftBuffer[2 * K] / (HalfFftFrameSize * OverlapFactor))
791       Цикл — for (K = 0; K < StepSize; K++)
793         Записывает в ChannelBuffer.OutPCMBuffer[K] значение ChannelBuffer.OutputAccumulator[K]
797       Вызывает FMemory::Memmove(ChannelBuffer.OutputAccumulator, ChannelBuffer.OutputAccumulator + StepSize, FftFrameSize * sizeof(float))
800       Вызывает FMemory::Memmove(ChannelBuffer.InPCMBuffer, ChannelBuffer.InPCMBuffer + StepSize, InFifoLatency * sizeof(float))
803     Вызывает FMemory::Memmove(ChannelBuffers[2].InPCMBuffer, ChannelBuffers[2].InPCMBuffer + StepSize, InFifoLatency * sizeof(float))
```

<a id="sym-655836"></a>

## FSmbPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 808 · function

```
void FSmbPitchShifter::StereoPitchShift(float InPitchShift,int32 numOutputFrame,float * outLeftData,float * outRightData)
```

AST · строки 808–811

```
810 Вызывает StereoPitchShift(InPitchShift, numOutputFrame, InputBuffer.GetRawChannelData(0), InputBuffer.GetRawChannelData(1), outLeftData, outRightData)
```

<a id="sym-655837"></a>

## FSmbPitchShifter::Fft

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.cpp, строка 813 · function

```
void FSmbPitchShifter::Fft(float * FftBuffer,int32 InSign)
```

AST · строки 813–878

```
816 Объявляет — float RealW, ImagW, Angle, *DataPtr1, *DataPtr2, Temp;
817 Объявляет — float RealT, ImagT, RealU, ImagU, *DataPtr1R, *DataPtr1I, *DataPtr2R, *DataPtr2I;
818 Объявляет — int32 Idx, BitMask, j, le, le2, K;
820 Цикл — for (Idx = 2; Idx < 2 * FftFrameSize - 2; Idx += 2)
822   Цикл — for (BitMask = 2, j = 0; BitMask < 2 * FftFrameSize; BitMask <<= 1)
824     Если (Idx & BitMask)
824       Операция — j++
825     Обновляет j операцией <<= с 1
827   Если (Idx < j)
829     Записывает в DataPtr1 значение FftBuffer + Idx
830     Записывает в DataPtr2 значение FftBuffer + j
832     Записывает в Temp значение *DataPtr1
834     Записывает в *(DataPtr1++) значение *DataPtr2
835     Записывает в *(DataPtr2++) значение Temp
837     Записывает в Temp значение *DataPtr1
839     Записывает в *DataPtr1 значение *DataPtr2
840     Записывает в *DataPtr2 значение Temp
843 Цикл — for (K = 0, le = 2; K < (int32)(FMath::Log2((double)FftFrameSize) + .5); K++)
845   Обновляет le операцией <<= с 1
846   Записывает в le2 значение le >> 1
847   Записывает в RealU значение 1.0
848   Записывает в ImagU значение 0.0
849   Записывает в Angle значение UE_PI / (le2 >> 1)
850   Записывает в RealW значение FMath::Cos(Angle)
851   Записывает в ImagW значение InSign * FMath::Sin(Angle)
852   Цикл — for (j = 0; j < le2; j += 2)
854     Записывает в DataPtr1R значение FftBuffer + j
855     Записывает в DataPtr1I значение DataPtr1R + 1
857     Записывает в DataPtr2R значение DataPtr1R + le2
858     Записывает в DataPtr2I значение DataPtr2R + 1
860     Цикл — for (Idx = j; Idx < 2 * FftFrameSize; Idx += le)
862       Записывает в RealT значение *DataPtr2R * RealU - *DataPtr2I * ImagU
863       Записывает в ImagT значение *DataPtr2R * ImagU + *DataPtr2I * RealU
864       Записывает в *DataPtr2R значение *DataPtr1R - RealT
865       Записывает в *DataPtr2I значение *DataPtr1I - ImagT
866       Обновляет *DataPtr1R операцией += с RealT
867       Обновляет *DataPtr1I операцией += с ImagT
868       Обновляет DataPtr1R операцией += с le
869       Обновляет DataPtr1I операцией += с le
870       Обновляет DataPtr2R операцией += с le
871       Обновляет DataPtr2I операцией += с le
873     Записывает в RealT значение RealU * RealW - ImagU * ImagW
874     Записывает в ImagU значение RealU * ImagW + ImagU * RealW
875     Записывает в RealU значение RealT
```

<a id="sym-655838"></a>

## EWindowSize::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 76 · function

```
bool EWindowSize::IsValid(int32 Size)
```

AST · строки 76–79

```
78 Возвращает Size == k128 || Size == k256 || Size == k512 || Size == k1024 || Size == k2048 || Size == k4096
```

<a id="sym-655839"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 86 · prototype

```
UE_API FSmbPitchShifter::FSmbPitchShifter(FName InFactoryName)
```

[Разбор связанной реализации](symbols-0656.md#sym-655817)

<a id="sym-655840"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 87 · prototype

```
UE_API FSmbPitchShifter::FSmbPitchShifter(FName InFactoryName,float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655818)

<a id="sym-655841"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 89 · prototype

```
UE_API FSmbPitchShifter::FSmbPitchShifter()
```

[Разбор связанной реализации](symbols-0656.md#sym-655819)

<a id="sym-655842"></a>

## FSmbPitchShifter::FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 90 · prototype

```
UE_API FSmbPitchShifter::FSmbPitchShifter(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655820)

<a id="sym-655843"></a>

## FSmbPitchShifter::~FSmbPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 92 · prototype

```
UE_API FSmbPitchShifter::~FSmbPitchShifter()
```

[Разбор связанной реализации](symbols-0656.md#sym-655821)

<a id="sym-655844"></a>

## FSmbPitchShifter::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 94 · prototype

```
UE_API void FSmbPitchShifter::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-655845"></a>

## FSmbPitchShifter::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 96 · function

```
void FSmbPitchShifter::Configure()
```

Передаёт управление Configure с аргументами kDefaultNumChannels, EWindowSize::Default, kDefaultOverlapFactor. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает Configure(kDefaultNumChannels, EWindowSize::Default, kDefaultOverlapFactor)
```

<a id="sym-655846"></a>

## FSmbPitchShifter::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 97 · prototype

```
UE_API void FSmbPitchShifter::Configure(int32 InNumChannels,int32 InWindowSize,int32 InOverlapFactor)
```

[Разбор связанной реализации](symbols-0656.md#sym-655822)

<a id="sym-655847"></a>

## FSmbPitchShifter::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 98 · prototype

```
UE_API void FSmbPitchShifter::Configure(int32 InNumChannels,int32 InWindowSize,int32 InOverlapFactor,int32 MaxInputSamplesToCache)
```

[Разбор связанной реализации](symbols-0656.md#sym-655823)

<a id="sym-655848"></a>

## FSmbPitchShifter::GetLatencySamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 100 · prototype

```
UE_API int32 FSmbPitchShifter::GetLatencySamples() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655824)

<a id="sym-655849"></a>

## FSmbPitchShifter::SetMonoCutoff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 102 · prototype

```
UE_API void FSmbPitchShifter::SetMonoCutoff(float FreqHz)
```

[Разбор связанной реализации](symbols-0656.md#sym-655825)

<a id="sym-655850"></a>

## FSmbPitchShifter::SetSampleRateAndReset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 103 · prototype

```
UE_API void FSmbPitchShifter::SetSampleRateAndReset(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655826)

<a id="sym-655851"></a>

## FSmbPitchShifter::GetInputFramesNeeded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 104 · function

```
int32 FSmbPitchShifter::GetInputFramesNeeded(int32 InNumOutFramesNeeded,float PitchShift,float SpeedShift)
```

AST · строки 104–104

```
104 Возвращает InNumOutFramesNeeded
```

<a id="sym-655852"></a>

## FSmbPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 105 · prototype

```
UE_API void FSmbPitchShifter::StereoPitchShift(float InPitchShift,int32 InNumSampsToProcess,float * InLeftData,float * InRightData,float * OutLeftData,float * OutRightData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655835)

<a id="sym-655853"></a>

## FSmbPitchShifter::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 109 · prototype

```
UE_API double FSmbPitchShifter::Render(TAudioBuffer<float> & OutputData,double Pos,int32 MaxFrame,double ResampleInc,double PitchShift,double Speed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & Gain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655830)

<a id="sym-655854"></a>

## FSmbPitchShifter::TakeInput

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 111 · prototype

```
UE_API bool FSmbPitchShifter::TakeInput(TAudioBuffer<float> & InBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655831)

<a id="sym-655855"></a>

## FSmbPitchShifter::InputSilence

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 112 · prototype

```
UE_API bool FSmbPitchShifter::InputSilence(int32 NumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655832)

<a id="sym-655856"></a>

## FSmbPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 113 · prototype

```
UE_API void FSmbPitchShifter::StereoPitchShift(float InPitchShift,int32 InNumOutputFrame,float * OutLeftData,float * OutRightData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655836)

<a id="sym-655857"></a>

## FSmbPitchShifter::PitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 115 · prototype

```
UE_API void FSmbPitchShifter::PitchShift(float InPitchShift,int32 InNumSampsToProcess,float * InData,float * OutData,int32 ChannelIndex,int32 Stride)
```

[Разбор связанной реализации](symbols-0656.md#sym-655833)

<a id="sym-655858"></a>

## FSmbPitchShifter::PitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 117 · prototype

```
UE_API void FSmbPitchShifter::PitchShift(float InPitchShift,float InSpeed,TAudioBuffer<float> & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655834)

<a id="sym-655859"></a>

## FSmbPitchShifter::GetMemoryUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 122 · function

```
size_t FSmbPitchShifter::GetMemoryUsage() const
```

AST · строки 122–122

```
122 Возвращает MemoryUsed
```

<a id="sym-655860"></a>

## FSmbPitchShifter::Cleanup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 124 · function

```
void FSmbPitchShifter::Cleanup()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-655861"></a>

## FSmbPitchShifter::SetupAndResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 127 · prototype

```
UE_API void FSmbPitchShifter::SetupAndResetImpl(const FTimeStretchConfig * ShifterSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655827)

<a id="sym-655862"></a>

## FSmbPitchShifter::FChannelBuffer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 141 · prototype

```
void FSmbPitchShifter::FChannelBuffer::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655816)

<a id="sym-655863"></a>

## FSmbPitchShifter::InitializeWindows

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 176 · prototype

```
UE_API void FSmbPitchShifter::InitializeWindows()
```

[Разбор связанной реализации](symbols-0656.md#sym-655828)

<a id="sym-655864"></a>

## FSmbPitchShifter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 177 · prototype

```
UE_API void FSmbPitchShifter::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655829)

<a id="sym-655865"></a>

## FSmbPitchShifter::Fft

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifter.h, строка 185 · prototype

```
UE_API void FSmbPitchShifter::Fft(float * FftBuffer,int32 Sign)
```

[Разбор связанной реализации](symbols-0656.md#sym-655837)

Комментарий исходника

```
The function Fft is a Fast Fourier Transform (FFT) implementation. 
It takes an array of floats FftBuffer representing the time-domain input signal, 
and an integer sign indicating whether the FFT should be performed in the forward or inverse direction. 
The function modifies the input array FftBuffer to store the output frequency-domain signal.
```

<a id="sym-655866"></a>

## USmbPitchShifterConfig::GetNumAllocatedStretchersForPlatform

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterConfig.h, строка 42 · function

```
uint32 USmbPitchShifterConfig::GetNumAllocatedStretchersForPlatform() const
```

AST · строки 42–59

```
44 Ветка препроцессора — #if defined(PLATFORM_SWITCH) && PLATFORM_SWITCH
45   Возвращает SwitchAllocatedStretchers
46   Ветка препроцессора — #elif defined(PLATFORM_PS4) && PLATFORM_PS4
47     Возвращает PS4AllocatedStretchers
48     Ветка препроцессора — #elif defined(PLATFORM_PS5) && PLATFORM_PS5
49       Возвращает PS5AllocatedStretchers
50       Ветка препроцессора — #elif (defined(PLATFORM_XB1) && PLATFORM_XB1) || (defined(PLATFORM_XBOXONE) && PLATFORM_XBOXONE) || (defined(PLATFORM_XBOXONEGDK) && PLATFORM_XBOXONEGDK)
51         Возвращает XboxOneAllocatedStretchers
52         Ветка препроцессора — #elif defined(PLATFORM_XSX) && PLATFORM_XSX
53           Возвращает XSXAllocatedStretchers
54           Ветка препроцессора — #elif defined(PLATFORM_ANDROID) && PLATFORM_ANDROID
55             Возвращает AndroidAllocatedStretchers
56             Ветка препроцессора — #else
57               Возвращает DefaultAllocatedStretchers
```

<a id="sym-655867"></a>

## USmbPitchShifterConfig::ShouldAllowPoolGrowth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterConfig.h, строка 61 · function

```
bool USmbPitchShifterConfig::ShouldAllowPoolGrowth() const
```

AST · строки 61–68

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Возвращает bAllowPoolGrowthInEditor
65   Ветка препроцессора — #else
66     Возвращает false
```

<a id="sym-655868"></a>

## FSmbPitchShifterFactory::GetFactoryNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 12 · function

```
const TArray<FName> & FSmbPitchShifterFactory::GetFactoryNames() const
```

Границы Ctags · строки 12–20

```
14 Объявляет — static TArray<FName> FactoryNames;
15 Если (FactoryNames.IsEmpty())
17   Вызывает FactoryNames.Add(FSmbPitchShifterFactory::Name)
19 Возвращает FactoryNames
```

<a id="sym-655869"></a>

## FSmbPitchShifterFactory::CreateStretcherAndPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 22 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSmbPitchShifterFactory::CreateStretcherAndPitchShifter(float InSampleRate)
```

AST · строки 22–27

```
24 Объявляет — TSharedPtr<FSmbPitchShifter, ESPMode::ThreadSafe> SmbShifter = MakeShared<FSmbPitchShifter>(Name, InSampleRate);
25 Вызывает SmbShifter->Configure()
26 Возвращает SmbShifter
```

<a id="sym-655870"></a>

## FSmbPitchShifterFactory::OnClientAdded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 29 · function

```
void FSmbPitchShifterFactory::OnClientAdded(void * Client,float InSampleRate)
```

AST · строки 29–51

```
31 Если (PitchShifterPool.IsInitialized())
33   Вызывает check(FactorySampleRate == InSampleRate)
34   Завершает вызов без значения
37 Записывает в FactorySampleRate значение InSampleRate
38 Объявляет — const USmbPitchShifterConfig* Config = GetDefault<USmbPitchShifterConfig>();
39 Вызывает check(Config)
41 Если (!PitchShifterPool.IsInitialized() && Config->GetNumAllocatedStretchersForPlatform() > 0)
43   Объявляет — auto FactoryMethod = [SampleRate = FactorySampleRate]() -> TSharedPtr<IStretcherAndPitchShifter, ESPMode::ThreadSafe> { return CreateStretcherAndPitchShifter(SampleRate); };
49   Вызывает PitchShifterPool.Allocate(Config->GetNumAllocatedStretchersForPlatform(), FactoryMethod, Config->ShouldAllowPoolGrowth())
```

<a id="sym-655871"></a>

## FSmbPitchShifterFactory::OnClientAdded::__anon42f126ee0102

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 44 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSmbPitchShifterFactory::OnClientAdded::__anon42f126ee0102()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [SampleRate = FactorySampleRate]
45 Возвращает CreateStretcherAndPitchShifter(SampleRate)
```

<a id="sym-655872"></a>

## FSmbPitchShifterFactory::OnClientRemoved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 53 · function

```
void FSmbPitchShifterFactory::OnClientRemoved(void * Client)
```

AST · строки 53–59

```
55 Если (GetNumClients() == 0)
57   Вызывает PitchShifterPool.Reset()
```

<a id="sym-655873"></a>

## FSmbPitchShifterFactory::GetFreePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 61 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSmbPitchShifterFactory::GetFreePitchShifter(const FTimeStretchConfig & InConfig)
```

Возвращает результат PitchShifterPool.GetFreeShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает PitchShifterPool.GetFreeShared()
```

<a id="sym-655874"></a>

## FSmbPitchShifterFactory::ReleasePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 66 · function

```
void FSmbPitchShifterFactory::ReleasePitchShifter(TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> InShifter)
```

Передаёт управление PitchShifterPool.ReturnToPool с аргументами InShifter. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает PitchShifterPool.ReturnToPool(InShifter)
```

<a id="sym-655875"></a>

## FSmbPitchShifterFactory::HasFreePitchShifters

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 71 · function

```
bool FSmbPitchShifterFactory::HasFreePitchShifters(const FTimeStretchConfig & InConfig) const
```

AST · строки 71–74

```
73 Возвращает (PitchShifterPool.GetNumFree() > 0) || PitchShifterPool.CanGrow()
```

<a id="sym-655876"></a>

## FSmbPitchShifterFactory::GetMemoryUsedByPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 76 · function

```
size_t FSmbPitchShifterFactory::GetMemoryUsedByPool() const
```

AST · строки 76–81

```
78 Объявляет — size_t TotalBytes = 0;
79 Вызывает PitchShifterPool.ForEachObject([&TotalBytes](FShifterPool::FSharedObjectPtr Shifter){ TotalBytes += Shifter->GetMemoryUsage();})
80 Возвращает TotalBytes
```

<a id="sym-655877"></a>

## FSmbPitchShifterFactory::GetMemoryUsedByPool::__anon42f126ee0202

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.cpp, строка 79 · function

```
FSmbPitchShifterFactory::GetMemoryUsedByPool::__anon42f126ee0202(FShifterPool::FSharedObjectPtr Shifter)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [&TotalBytes]
79 Обновляет TotalBytes операцией += с Shifter->GetMemoryUsage()
```

<a id="sym-655878"></a>

## FSmbPitchShifterFactory::GetFactoryNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 14 · prototype

```
const TArray<FName> & FSmbPitchShifterFactory::GetFactoryNames() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655868)

<a id="sym-655879"></a>

## FSmbPitchShifterFactory::GetFreePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 16 · prototype

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSmbPitchShifterFactory::GetFreePitchShifter(const FTimeStretchConfig & InConfig)
```

[Разбор связанной реализации](symbols-0656.md#sym-655873)

<a id="sym-655880"></a>

## FSmbPitchShifterFactory::ReleasePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 18 · prototype

```
void FSmbPitchShifterFactory::ReleasePitchShifter(TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> InShifter)
```

[Разбор связанной реализации](symbols-0656.md#sym-655874)

<a id="sym-655881"></a>

## FSmbPitchShifterFactory::HasFreePitchShifters

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 20 · prototype

```
bool FSmbPitchShifterFactory::HasFreePitchShifters(const FTimeStretchConfig & InConfig) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655875)

<a id="sym-655882"></a>

## FSmbPitchShifterFactory::GetMemoryUsedByPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 22 · prototype

```
size_t FSmbPitchShifterFactory::GetMemoryUsedByPool() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655876)

<a id="sym-655883"></a>

## FSmbPitchShifterFactory::OnClientAdded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 25 · prototype

```
void FSmbPitchShifterFactory::OnClientAdded(void * Client,float SampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655870)

<a id="sym-655884"></a>

## FSmbPitchShifterFactory::OnClientRemoved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 27 · prototype

```
void FSmbPitchShifterFactory::OnClientRemoved(void * Client)
```

[Разбор связанной реализации](symbols-0656.md#sym-655872)

<a id="sym-655885"></a>

## FSmbPitchShifterFactory::CreateStretcherAndPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDsp/Stretchers/SmbPitchShifterFactory.h, строка 35 · prototype

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSmbPitchShifterFactory::CreateStretcherAndPitchShifter(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655869)

<a id="sym-655886"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDspModule.cpp, строка 10 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixDspModule,Log,Log)
```

Границы Ctags · строки 10–16

```
14 Вызывает FGainMatrix::Init()
15 Вызывает FGainTable::Init()
```

<a id="sym-655887"></a>

## FHarmonixDspModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDspModule.cpp, строка 18 · function

```
void FHarmonixDspModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-655888"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Private/HarmonixDspModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FHarmonixDspModule,HarmonixDsp)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-655889"></a>

## Harmonix::Dsp::AudioAnalysis::SmoothEnergy

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/AnalysisUtilities.h, строка 20 · prototype

```
float Harmonix::Dsp::AudioAnalysis::SmoothEnergy(float TargetEnergyLinear,float PreviousEnergyLinear,float ElapsedMs,const FHarmonixAudioAnalyzerOutputSettings & Settings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655244)

Комментарий исходника

```
@brief Smooth a value based on some input settings
@param TargetEnergyLinear - The current target should be an energy rather than amplitude (squared and non-negative)
@param PreviousEnergyLinear - The previous energy
@param ElapsedMs - The amount of time elapsed since the last call to this function
@param Settings - The settings to use for the scaling and smoothing
@return The smoothed value
```

<a id="sym-655890"></a>

## Harmonix::Dsp::AudioAnalysis::CalculatePSNR

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/AnalysisUtilities.h, строка 35 · function

```
float Harmonix::Dsp::AudioAnalysis::CalculatePSNR(const T * InterleavedInA,const T * InterleavedInB,const int32 NumChannels,const int32 NumSampleFrames)
```

AST · строки 35–71

```
38 Операция — static_assert(!std::is_integral<T>::value || sizeof(T) == 2);
40 Объявляет — double WorstSNR = 96.0f;
41 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
43   Объявляет — double ChannelSumSquares = 0.0f;
44   Объявляет — const T* SampleSrc1 = InterleavedInA + ChannelIndex;
45   Объявляет — const T* SampleSrc2 = InterleavedInB + ChannelIndex;
46   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSampleFrames; ++SampleIndex)
48     Если (std::is_integral<T>::value)
50       Объявляет — double S1 = static_cast<double>(*SampleSrc1) / 32768.0;
51       Объявляет — double S2 = static_cast<double>(*SampleSrc2) / 32768.0;
52       Обновляет ChannelSumSquares операцией += с (double)((S1 - S2) * (S1 - S2))
54     Иначе
56       Объявляет — double S1 = static_cast<double>(*SampleSrc1);
57       Объявляет — double S2 = static_cast<double>(*SampleSrc2);
58       Обновляет ChannelSumSquares операцией += с (double)((S1 - S2) * (S1 - S2))
60     Обновляет SampleSrc1 операцией += с NumChannels
61     Обновляет SampleSrc2 операцией += с NumChannels
63   Обновляет ChannelSumSquares операцией /= с static_cast<double>(NumSampleFrames)
64   Объявляет — double SNR = ChannelSumSquares == 0.0 ? 96.0f : FMath::Clamp(10.0f * FMath::LogX(10.0, 4.0 / ChannelSumSquares), 0.0, 96.0);
65   Если (SNR < WorstSNR)
67     Записывает в WorstSNR значение SNR
70 Возвращает WorstSNR
```

<a id="sym-655891"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 50 · function

```
uint32 GetTypeHash(const FHarmonixFFTAnalyzerResults & InAnalyzerResults)
```

Возвращает результат GetTypeHash с аргументами InAnalyzerResults.Spectrum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetTypeHash(InAnalyzerResults.Spectrum)
```

<a id="sym-655892"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FMath::IsPowerOfTwo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 62 · prototype

```
static_assert (,"Min FFT size should be a power of two.") Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FMath::IsPowerOfTwo(MinFFTSize)
```

[Одноимённые определения макроса](macros.md#macro-711)

<a id="sym-655893"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FMath::IsPowerOfTwo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 64 · prototype

```
static_assert (,"Max FFT size should be a power of two.") Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FMath::IsPowerOfTwo(MaxFFTSize)
```

[Одноимённые определения макроса](macros.md#macro-711)

<a id="sym-655894"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FFFTAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 73 · prototype

```
UE_API Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::FFFTAnalyzer(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655245)

<a id="sym-655895"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::SetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 79 · prototype

```
UE_API void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::SetSettings(const FHarmonixFFTAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655248)

Комментарий исходника

```
@brief Set the settings for this analyzer
@param InSettings - The settings to use
```

<a id="sym-655896"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 84 · prototype

```
UE_API void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655249)

Комментарий исходника

```
@brief Reset the analyzer to its initial state
```

<a id="sym-655897"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 91 · prototype

```
UE_API void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Process(const Audio::FAlignedFloatBuffer & InBuffer,FHarmonixFFTAnalyzerResults & InOutResults)
```

[Разбор связанной реализации](symbols-0656.md#sym-655250)

Комментарий исходника

```
@brief Process a buffer and get the analyzer results
@param InBuffer - The audio buffer to analyze
@param InOutResults - The results from the analysis
```

<a id="sym-655898"></a>

## Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Recalculate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/FFTAnalyzer.h, строка 114 · prototype

```
UE_API void Harmonix::Dsp::AudioAnalysis::FFFTAnalyzer::Recalculate(float SampleRate,FHarmonixFFTAnalyzerSettings & InOutSettings,FState & InOutState)
```

[Разбор связанной реализации](symbols-0656.md#sym-655255)

<a id="sym-655899"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/WaveFileComparison.h, строка 16 · prototype

```
UE_API bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare(const FString & Wave1FilePath,const FString & Wave2FilePath)
```

[Разбор связанной реализации](symbols-0656.md#sym-655257)

<a id="sym-655900"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/WaveFileComparison.h, строка 17 · prototype

```
UE_API bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::LoadForCompare(FArchive & Wave1Archive,FArchive & Wave2Archive)
```

[Разбор связанной реализации](symbols-0656.md#sym-655258)

<a id="sym-655901"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::GetPSNR

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/WaveFileComparison.h, строка 19 · prototype

```
UE_API float Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::GetPSNR(bool bCommonSizeOnly=true) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655259)

<a id="sym-655902"></a>

## Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::FOneWaveFile::Load

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioAnalysis/WaveFileComparison.h, строка 27 · prototype

```
bool Harmonix::Dsp::AudioAnalysis::FWaveFileComparison::FOneWaveFile::Load(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0656.md#sym-655260)

<a id="sym-655903"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioBuffer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-655904"></a>

## HarmonixDsp::FAudioBuffer::DebugLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 29 · prototype

```
void HarmonixDsp::FAudioBuffer::DebugLog(const int16 * InData,uint64 InNumSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655264)

<a id="sym-655905"></a>

## HarmonixDsp::FAudioBuffer::DebugLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 30 · prototype

```
void HarmonixDsp::FAudioBuffer::DebugLog(const float * InData,uint64 InNumSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655265)

<a id="sym-655906"></a>

## TAudioBuffer::TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 45 · function

```
TAudioBuffer::TAudioBuffer()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Initialize()
```

<a id="sym-655907"></a>

## TAudioBuffer::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 50 · function

```
void TAudioBuffer::Initialize()
```

AST · строки 50–66

```
52 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FAudioBufferConfig::kMaxAudioBufferChannels; ++ChannelIndex)
54   Записывает в MyData[ChannelIndex] значение nullptr
57 Записывает в MaxConfig значение FAudioBufferConfig(EAudioBufferChannelLayout::UnsupportedFormat, 0)
58 Записывает в CleanupMode значение EAudioBufferCleanupMode::DontDelete
59 Записывает в NumValidChannels значение 0
60 Записывает в ChannelLayout значение EAudioBufferChannelLayout::UnsupportedFormat
61 Записывает в NumValidFrames значение 0
62 Записывает в FirstFrame значение 0
63 Записывает в NumFrames значение 0
64 Записывает в LastFrame значение 0
65 Записывает в IsSilent значение true
```

<a id="sym-655908"></a>

## TAudioBuffer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 71 · function

```
void TAudioBuffer::Reset()
```

AST · строки 71–89

```
73 Если (CleanupMode == EAudioBufferCleanupMode::Delete)
75   Объявляет — char* DataPtr = (char*)MyData[0];
76   Вызывает check(DataPtr)
83   Обновляет DataPtr операцией -= с 16
85   Вызывает FMemory::Free(DataPtr)
86   Записывает в MyData[0] значение nullptr
88 Вызывает Initialize()
```

<a id="sym-655909"></a>

## TAudioBuffer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 91 · function

```
void TAudioBuffer::Configure(int32 InNumChannels,int32 InNumFrames,EAudioBufferCleanupMode InCleanupMode,float InSampleRate=0.0f,bool InInterleaved=false)
```

AST · строки 91–94

```
93 Вызывает Configure(FAudioBufferConfig(InNumChannels, InNumFrames, InSampleRate, InInterleaved), InCleanupMode)
```

<a id="sym-655910"></a>

## TAudioBuffer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 96 · function

```
void TAudioBuffer::Configure(EAudioBufferChannelLayout InChannelLayout,int32 InNumFrames,EAudioBufferCleanupMode InCleanupMode,float InSampleRate=0.0f,bool InInterleaved=false)
```

AST · строки 96–99

```
98 Вызывает Configure(FAudioBufferConfig(InChannelLayout, InNumFrames, InSampleRate, InInterleaved), InCleanupMode)
```

<a id="sym-655911"></a>

## TAudioBuffer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 101 · function

```
void TAudioBuffer::Configure(FAudioBufferConfig InConfig,EAudioBufferCleanupMode InCleanupMode)
```

AST · строки 101–169

```
103 Вызывает LLM_SCOPE_BYTAG(Harmonix_AudioBuffer)
105 Вызывает Reset()
107 Вызывает check(InConfig.GetNumChannels() > 0)
108 Вызывает check(InConfig.GetNumChannels() <= FAudioBufferConfig::kMaxAudioBufferChannels)
110 Записывает в CleanupMode значение InCleanupMode
111 Записывает в MaxConfig значение InConfig
113 Вызывает check(MaxConfig.GetNumFrames() < MAX_int32)
115 Если (CleanupMode == EAudioBufferCleanupMode::Delete)
122   Объявляет — int32 TotalSamples = (MaxConfig.GetNumFrames() * MaxConfig.GetNumChannels());
124   Объявляет — DataType* DataPtr = (DataType*)FMemory::Malloc(sizeof(DataType) * (TotalSamples + 1) + 20, 16);
128   Объявляет — uint32* AsWords = reinterpret_cast<uint32*>(DataPtr);
129   Объявляет — int32 NumStompWords = 16 / sizeof(uint32);
130   Цикл — for (int32 i = 0; i < NumStompWords; ++i)
132     Записывает в *(AsWords++) значение kAudioBufferStompDetector
134   Записывает в DataPtr значение reinterpret_cast<DataType*>(AsWords)
140   Объявляет — DataType* EndPtr = DataPtr + (MaxConfig.GetNumFrames() * MaxConfig.GetNumChannels());
141   Объявляет — uint32* EndAsWords = reinterpret_cast<uint32*>(EndPtr);
142   Записывает в *EndAsWords значение (uint32)kAudioBufferStompDetector
146   Если (MaxConfig.GetIsInterleaved())
149     Записывает в MyData[0] значение DataPtr
151   Иначе
154     Цикл — for (int32 ch = 0; ch < MaxConfig.GetNumChannels(); ++ch)
156       Записывает в MyData[ch] значение DataPtr
157       Обновляет DataPtr операцией += с MaxConfig.GetNumFrames()
162 Записывает в NumValidFrames значение InConfig.GetNumFrames()
163 Записывает в NumValidChannels значение InConfig.GetNumChannels()
164 Записывает в ChannelLayout значение InConfig.GetChannelLayout()
165 Вызывает SetFirstFrame(0)
166 Вызывает SetLengthInFrames(NumValidFrames)
168 Вызывает SetIsSilent(false)
```

<a id="sym-655912"></a>

## TAudioBuffer::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 171 · function

```
void TAudioBuffer::SetSampleRate(float InSampleRateHz)
```

Передаёт управление MaxConfig.SetSampleRate с аргументами InSampleRateHz. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает MaxConfig.SetSampleRate(InSampleRateHz)
```

<a id="sym-655913"></a>

## TAudioBuffer::CheckIntegrity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 176 · function

```
bool TAudioBuffer::CheckIntegrity()
```

AST · строки 176–187

```
178 Если (CleanupMode == EAudioBufferCleanupMode::Delete)
180   Объявляет — DataType ExpectedValue = DataType(kAudioBufferStompDetector);
181   Объявляет — DataType* DataPtr = MyData[0];
182   Объявляет — int32 Num = MaxConfig.GetNumFrames() * MaxConfig.GetNumChannels();
183   Вызывает check(DataPtr[-1] == ExpectedValue)
184   Вызывает check(DataPtr[Num] == ExpectedValue)
186 Возвращает true
```

<a id="sym-655914"></a>

## TAudioBuffer::TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 189 · function

```
TAudioBuffer::TAudioBuffer(FAudioBufferConfig InConfig,EAudioBufferCleanupMode InCleanupMode)
```

AST · строки 189–193

```
191 Вызывает Initialize()
192 Вызывает Configure(InConfig, InCleanupMode)
```

<a id="sym-655915"></a>

## TAudioBuffer::TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 195 · function

```
TAudioBuffer::TAudioBuffer(int32 InNumChannels,int32 InNumFrames,EAudioBufferCleanupMode InCleanupMode)
```

AST · строки 195–199

```
197 Вызывает Initialize()
198 Вызывает Configure(FAudioBufferConfig(InNumChannels, InNumFrames), InCleanupMode)
```

<a id="sym-655916"></a>

## TAudioBuffer::TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 201 · function

```
TAudioBuffer::TAudioBuffer(EAudioBufferChannelLayout InChannelLayout,int32 InNumFrames,EAudioBufferCleanupMode InCleanupMode)
```

AST · строки 201–205

```
203 Вызывает Initialize()
204 Вызывает Configure(FAudioBufferConfig(InChannelLayout, InNumFrames), InCleanupMode)
```

<a id="sym-655917"></a>

## TAudioBuffer::~TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 207 · function

```
TAudioBuffer::~TAudioBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Reset()
```

<a id="sym-655918"></a>

## TAudioBuffer::GetIsSilent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 212 · function

```
bool TAudioBuffer::GetIsSilent() const
```

AST · строки 212–212

```
212 Возвращает IsSilent
```

<a id="sym-655919"></a>

## TAudioBuffer::SetIsSilent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 213 · function

```
void TAudioBuffer::SetIsSilent(bool InIsSilent)
```

Выполняет присваивание IsSilent из InIsSilent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в IsSilent значение InIsSilent
```

<a id="sym-655920"></a>

## TAudioBuffer::GetIsInterleaved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 215 · function

```
bool TAudioBuffer::GetIsInterleaved() const
```

Возвращает результат MaxConfig.GetIsInterleaved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает MaxConfig.GetIsInterleaved()
```

<a id="sym-655921"></a>

## TAudioBuffer::GetFreeableSize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 217 · function

```
int32 TAudioBuffer::GetFreeableSize() const
```

AST · строки 217–225

```
219 Если (CleanupMode == EAudioBufferCleanupMode::DontDelete)
221   Возвращает 0
224 Возвращает (int32)(sizeof(DataType) * MaxConfig.GetNumChannels() * MaxConfig.GetNumFrames())
```

<a id="sym-655922"></a>

## TAudioBuffer::GetNumValidBytes

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 227 · function

```
int32 TAudioBuffer::GetNumValidBytes() const
```

AST · строки 227–230

```
229 Возвращает (int32)(sizeof(DataType) * GetNumValidChannels() * GetNumValidFrames())
```

<a id="sym-655923"></a>

## TAudioBuffer::GetBytesPerSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 232 · function

```
int32 TAudioBuffer::GetBytesPerSample()
```

AST · строки 232–235

```
234 Возвращает (int32)sizeof(DataType)
```

<a id="sym-655924"></a>

## TAudioBuffer::GetFirstFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 238 · function

```
int32 TAudioBuffer::GetFirstFrame() const
```

AST · строки 238–238

```
238 Возвращает FirstFrame
```

<a id="sym-655925"></a>

## TAudioBuffer::SetFirstFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 239 · function

```
void TAudioBuffer::SetFirstFrame(int32 InFirstFrame)
```

AST · строки 239–243

```
241 Записывает в FirstFrame значение InFirstFrame
242 Записывает в LastFrame значение FirstFrame + NumFrames - 1
```

<a id="sym-655926"></a>

## TAudioBuffer::GetLengthInFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 247 · function

```
int32 TAudioBuffer::GetLengthInFrames() const
```

AST · строки 247–247

```
247 Возвращает NumFrames
```

<a id="sym-655927"></a>

## TAudioBuffer::SetLengthInFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 248 · function

```
void TAudioBuffer::SetLengthInFrames(int32 InLength)
```

AST · строки 248–252

```
250 Записывает в NumFrames значение InLength
251 Записывает в LastFrame значение FirstFrame + NumFrames - 1
```

<a id="sym-655928"></a>

## TAudioBuffer::GetLastFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 254 · function

```
size_t TAudioBuffer::GetLastFrame() const
```

AST · строки 254–254

```
254 Возвращает LastFrame
```

<a id="sym-655929"></a>

## TAudioBuffer::GetCleanupMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 256 · function

```
EAudioBufferCleanupMode TAudioBuffer::GetCleanupMode() const
```

AST · строки 256–256

```
256 Возвращает CleanupMode
```

<a id="sym-655930"></a>

## TAudioBuffer::ContainsFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 258 · function

```
bool TAudioBuffer::ContainsFrame(int32 InFrameNumber)
```

AST · строки 258–261

```
260 Возвращает GetFirstFrame() <= InFrameNumber && InFrameNumber <= (int32)GetLastFrame()
```

<a id="sym-655931"></a>

## TAudioBuffer::ZeroValidFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 263 · function

```
void TAudioBuffer::ZeroValidFrames()
```

AST · строки 263–277

```
265 Если (NumValidFrames == MaxConfig.GetNumFrames())
268   Вызывает FillData(0)
270 Иначе
273   Вызывает FillValidFrames(0)
276 Вызывает SetIsSilent(true)
```

<a id="sym-655932"></a>

## TAudioBuffer::ZeroData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 279 · function

```
void TAudioBuffer::ZeroData()
```

AST · строки 279–283

```
281 Вызывает FillData(0)
282 Вызывает SetIsSilent(true)
```

<a id="sym-655933"></a>

## TAudioBuffer::FillValidFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 285 · function

```
void TAudioBuffer::FillValidFrames(char InChr)
```

AST · строки 285–298

```
287 Если (GetIsInterleaved())
289   Вызывает FMemory::Memset(MyData[0], InChr, sizeof(DataType) * NumValidFrames * GetNumValidChannels())
291 Иначе
293   Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
295     Вызывает FMemory::Memset(MyData[ch], InChr, sizeof(DataType) * NumValidFrames)
```

<a id="sym-655934"></a>

## TAudioBuffer::Fill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 300 · function

```
void TAudioBuffer::Fill(DataType InValue)
```

AST · строки 300–321

```
302 Если (GetIsInterleaved())
304   Объявляет — DataType* DataPtr = GetValidChannelData(0);
305   Цикл — for (int32 idx = 0; idx < GetNumValidFrames() * GetNumValidChannels(); ++idx)
307     Записывает в DataPtr[idx] значение InValue
310 Иначе
312   Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
314     Объявляет — DataType* DataPtr = GetValidChannelData(ch);
315     Цикл — for (int32 idx = 0; idx < GetNumValidFrames(); ++idx)
317       Записывает в DataPtr[idx] значение InValue
```

<a id="sym-655935"></a>

## TAudioBuffer::FillData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 323 · function

```
void TAudioBuffer::FillData(char InChr)
```

AST · строки 323–336

```
325 Если (CleanupMode == EAudioBufferCleanupMode::Delete || MaxConfig.GetIsInterleaved())
327   Вызывает FMemory::Memset(MyData[0], InChr, sizeof(DataType) * MaxConfig.GetNumTotalSamples())
329 Иначе
331   Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
333     Вызывает FMemory::Memset(MyData[ch], InChr, sizeof(DataType) * MaxConfig.GetNumFrames())
```

<a id="sym-655936"></a>

## TAudioBuffer::FillWithWhiteNoise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 344 · function

```
void TAudioBuffer::FillWithWhiteNoise(float InGain=1.0f)
```

AST · строки 344–350

```
346 Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
348   Вызывает HarmonixDsp::GenerateWhiteNoiseEq(MyData[ch], GetNumValidFrames(), InGain)
```

<a id="sym-655937"></a>

## TAudioBuffer::GetPeak

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 353 · function

```
DataType TAudioBuffer::GetPeak(int32 ChannelIndex) const
```

AST · строки 353–386

```
355 Вызывает check(ChannelIndex < GetNumValidChannels())
357 Объявляет — DataType OutPeak = DataType(0);
359 Если (MaxConfig.GetIsInterleaved())
361   Объявляет — DataType* DataPtr = MyData[0 + ChannelIndex];
362   Цикл — for (int32 FrameIdx = 0; FrameIdx < NumValidFrames; ++FrameIdx)
364     Объявляет — DataType Sample = FMath::Abs(*DataPtr);
365     Если (Sample > OutPeak)
367       Записывает в OutPeak значение Sample
369     Обновляет DataPtr операцией += с NumValidChannels
372 Иначе
374   Объявляет — DataType* DataPtr = MyData[ChannelIndex];
375   Цикл — for (int32 FrameIdx = 0; FrameIdx < NumValidFrames; ++FrameIdx)
377     Объявляет — DataType Sample = FMath::Abs(DataPtr[FrameIdx]);
378     Если (Sample > OutPeak)
380       Записывает в OutPeak значение Sample
385 Возвращает OutPeak
```

<a id="sym-655938"></a>

## TAudioBuffer::GetPeak

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 388 · function

```
DataType TAudioBuffer::GetPeak() const
```

AST · строки 388–400

```
390 Объявляет — DataType OutPeak = DataType(0);
391 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumValidChannels; ++ChannelIdx)
393   Объявляет — DataType Sample = GetPeak(ChannelIdx);
394   Если (Sample > OutPeak)
396     Записывает в OutPeak значение Sample
399 Возвращает OutPeak
```

<a id="sym-655939"></a>

## TAudioBuffer::ComputeOverview

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 402 · function

```
void TAudioBuffer::ComputeOverview(uint32 InFramesPerOverviewSample,TAudioBuffer<DataType> & OutOverviewMax,TAudioBuffer<DataType> & OutOverviewMin) const
```

AST · строки 402–441

```
404 Вызывает check(!MaxConfig.GetIsInterleaved())
405 Вызывает check(OutOverviewMax.GetNumValidChannels() == GetNumValidChannels())
406 Вызывает check(OutOverviewMax.GetNumValidFrames() == OutOverviewMin.GetNumValidFrames())
407 Вызывает check(OutOverviewMax.GetNumValidChannels() == OutOverviewMin.GetNumValidChannels())
409 Вызывает OutOverviewMax.ZeroData()
410 Вызывает OutOverviewMin.ZeroData()
412 Объявляет — uint32 NumOverviewFrames = FMath::Min(OutOverviewMax.GetNumValidFrames(), OutOverviewMin.GetNumValidFrames() / InFramesPerOverviewSample);
414 Цикл — for (uint32 ch = 0; ch < (uint32)GetNumValidChannels(); ++ch)
416   Объявляет — const DataType* SourcePtr = GetValidChannelData(ch);
417   Цикл — for (uint32 n = 0; n < NumOverviewFrames; ++n)
419     Объявляет — DataType MaxSample = SourcePtr[0];
420     Объявляет — DataType MinSample = SourcePtr[0];
421     Цикл — for (uint32 idx = 1; idx < InFramesPerOverviewSample; ++idx)
423       Объявляет — DataType Sample = SourcePtr[idx];
425       Если (Sample > MaxSample)
427         Записывает в MaxSample значение Sample
430       Если (Sample < MinSample)
432         Записывает в MinSample значение Sample
436     Записывает в OutOverviewMax.GetValidChannelData(ch)[n] значение MaxSample
437     Записывает в OutOverviewMin.GetValidChannelData(ch)[n] значение MinSample
438     Обновляет SourcePtr операцией += с InFramesPerOverviewSample
```

<a id="sym-655940"></a>

## TAudioBuffer::SwapEndianness

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 443 · function

```
void TAudioBuffer::SwapEndianness()
```

AST · строки 443–465

```
445 Если (CleanupMode == EAudioBufferCleanupMode::Delete || MaxConfig.GetIsInterleaved())
447   Объявляет — int32 TotalSamples = MaxConfig.GetNumTotalSamples();
448   Объявляет — DataType* DataPtr = MyData[0];
449   Цикл — for (int32 SampleIndex = 0; SampleIndex < TotalSamples; ++SampleIndex)
451     Вызывает EndianSwapEq(DataPtr[SampleIndex])
454 Иначе
456   Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
458     Объявляет — DataType* DataPtr = MyData[ch];
459     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumValidFrames; ++SampleIndex)
461       Вызывает EndianSwapEq(DataPtr[SampleIndex])
```

<a id="sym-655941"></a>

## TAudioBuffer::Saturate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 467 · function

```
bool TAudioBuffer::Saturate(DataType MinValue,DataType MaxValue)
```

AST · строки 467–515

```
469 Если (_UseSIMD())
471   Возвращает _SaturateSIMD(MinValue, MaxValue)
473 Иначе
476   Объявляет — bool OutClipped = false;
477   Если (GetIsInterleaved())
479     Цикл — for (int32 n = 0; n < NumValidFrames * NumValidChannels; ++n)
481       Если (MyData[0][n] < MinValue)
483         Записывает в MyData[0][n] значение MinValue
484         Записывает в OutClipped значение true
486       Иначе
486         Если (MyData[0][n] > MaxValue)
488           Записывает в MyData[0][n] значение MaxValue
489           Записывает в OutClipped значение true
493   Иначе
495     Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
497       Объявляет — DataType* OutputChannel = MyData[ch];
498       Цикл — for (int32 n = 0; n < NumValidFrames; ++n)
500         Если (OutputChannel[n] < MinValue)
502           Записывает в OutputChannel[n] значение MinValue
503           Записывает в OutClipped значение true
505         Иначе
505           Если (OutputChannel[0] > MaxValue)
507             Записывает в OutputChannel[n] значение MaxValue
508             Записывает в OutClipped значение true
513   Возвращает OutClipped
```

<a id="sym-655942"></a>

## TAudioBuffer::SaturateWithNANCheck

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 517 · function

```
bool TAudioBuffer::SaturateWithNANCheck(DataType MinValue,DataType MaxValue)
```

AST · строки 517–575

```
520 Если (_UseSIMD())
522   Возвращает _SaturateSIMD(MinValue, MaxValue)
524 Иначе
526   Объявляет — bool OutClipped = false;
527   Если (GetIsInterleaved())
529     Цикл — for (int32 n = 0; n < NumValidFrames * NumValidChannels; ++n)
531       Если (MyData[0][n] < MinValue)
533         Записывает в MyData[0][n] значение MinValue
534         Записывает в OutClipped значение true
536       Иначе
536         Если (MyData[0][n] > MaxValue)
538           Записывает в MyData[0][n] значение MaxValue
539           Записывает в OutClipped значение true
541         Иначе
541           Если (FGenericPlatformMath::IsNaN(MyData[0][n]))
543             Записывает в MyData[0][n] значение 0.0f
544             Записывает в OutClipped значение true
548   Иначе
550     Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
552       Объявляет — DataType* OutputChannel = MyData[ch];
553       Цикл — for (int32 n = 0; n < NumValidChannels; ++n)
555         Если (OutputChannel[n] < MinValue)
557           Записывает в OutputChannel[n] значение MinValue
558           Записывает в OutClipped значение true
560         Иначе
560           Если (OutputChannel[n] > MaxValue)
562             Записывает в OutputChannel[n] значение MaxValue
563             Записывает в OutClipped значение true
565           Иначе
565             Если (FGenericPlatformMath::IsNaN(OutputChannel[n]))
567               Записывает в OutputChannel[n] значение 0.0f
568               Записывает в OutClipped значение true
573   Возвращает OutClipped
```

<a id="sym-655943"></a>

## TAudioBuffer::Scale

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 577 · function

```
void TAudioBuffer::Scale(float InFactor)
```

AST · строки 577–596

```
579 Если (_UseSIMD())
581   Вызывает _ScaleSIMD(InFactor)
582   Завершает вызов без значения
584 Иначе
586   Вызывает check(!GetIsInterleaved())
587   Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
589     Объявляет — DataType* OutputChannel = MyData[ch];
590     Цикл — for (int32 n = 0; n < NumValidFrames; ++n)
592       Записывает в OutputChannel[n] значение (DataType)((float)OutputChannel[n] * InFactor)
```

<a id="sym-655944"></a>

## TAudioBuffer::SetChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 598 · function

```
void TAudioBuffer::SetChannelData(int32 InChannelIndex,const DataType * InData)
```

AST · строки 598–608

```
600 Вызывает check(InChannelIndex < GetMaxNumChannels())
601 Вызывает check(InChannelIndex == 0 || !MaxConfig.GetIsInterleaved())
602 Вызывает check(CleanupMode == EAudioBufferCleanupMode::DontDelete)
607 Записывает в MyData[InChannelIndex] значение (DataType*)InData
```

<a id="sym-655945"></a>

## TAudioBuffer::SetAliasedChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 610 · function

```
void TAudioBuffer::SetAliasedChannelData(DataType ** InData,int32 InNumChannels)
```

AST · строки 610–615

```
612 Вызывает SetNumValidChannels(InNumChannels)
613 Цикл — for (int32 idx = 0; idx < InNumChannels; ++idx)
614   Записывает в MyData[idx] значение InData[idx]
```

<a id="sym-655946"></a>

## TAudioBuffer::AdvanceAliasedDataPointers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 617 · function

```
void TAudioBuffer::AdvanceAliasedDataPointers(int32 InNumFrames)
```

AST · строки 617–632

```
619 Вызывает check(InNumFrames <= NumValidFrames)
620 Если (MaxConfig.GetIsInterleaved())
622   Обновляет MyData[0] операцией += с (InNumFrames * GetNumValidChannels())
624 Иначе
626   Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
628     Обновляет MyData[ch] операцией += с InNumFrames
631 Вызывает SetNumValidFrames(GetNumValidFrames() - InNumFrames)
```

<a id="sym-655947"></a>

## TAudioBuffer::GetValidChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 634 · function

```
DataType * TAudioBuffer::GetValidChannelData(int32 InChannelIndex)
```

AST · строки 634–640

```
636 Вызывает check(InChannelIndex < GetNumValidChannels())
637 Вызывает check(InChannelIndex == 0 || !MaxConfig.GetIsInterleaved())
639 Возвращает MyData[InChannelIndex]
```

<a id="sym-655948"></a>

## TAudioBuffer::GetValidChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 642 · function

```
const DataType * TAudioBuffer::GetValidChannelData(int32 ChanneIdx) const
```

AST · строки 642–647

```
644 Вызывает check(ChanneIdx < GetNumValidChannels())
645 Вызывает check(ChanneIdx == 0 || !MaxConfig.GetIsInterleaved())
646 Возвращает MyData[ChanneIdx]
```

<a id="sym-655949"></a>

## TAudioBuffer::GetRawChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 649 · function

```
DataType * TAudioBuffer::GetRawChannelData(int32 ChanneIdx)
```

AST · строки 649–655

```
651 Вызывает check(ChanneIdx < GetMaxNumChannels())
652 Вызывает check(ChanneIdx == 0 || !MaxConfig.GetIsInterleaved())
654 Возвращает MyData[ChanneIdx]
```

<a id="sym-655950"></a>

## TAudioBuffer::GetRawChannelData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 657 · function

```
const DataType * TAudioBuffer::GetRawChannelData(int32 ChanneIdx) const
```

AST · строки 657–662

```
659 Вызывает check(ChanneIdx < GetMaxNumChannels())
660 Вызывает check(ChanneIdx == 0 || !MaxConfig.GetIsInterleaved())
661 Возвращает MyData[ChanneIdx]
```

<a id="sym-655951"></a>

## TAudioBuffer::GetStridingChannelDataPointer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 664 · function

```
TDynamicStridePtr<DataType> TAudioBuffer::GetStridingChannelDataPointer(int32 InChannelIdx) const
```

AST · строки 664–675

```
666 Если (MaxConfig.GetIsInterleaved())
668   Объявляет — TDynamicStridePtr<DataType> StridingPtr(MaxConfig.GetNumChannels());
669   Записывает в StridingPtr значение MyData[0] + InChannelIdx
670   Возвращает StridingPtr
672 Объявляет — TDynamicStridePtr<DataType> StridingPtr(1);
673 Записывает в StridingPtr значение MyData[InChannelIdx]
674 Возвращает StridingPtr
```

<a id="sym-655952"></a>

## TAudioBuffer::Alias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 677 · function

```
void TAudioBuffer::Alias(const TAudioBuffer<DataType> & Other,int32 InFrameOffset=0)
```

AST · строки 677–685

```
679 Вызывает Configure(Other.GetMaxConfig(), EAudioBufferCleanupMode::DontDelete)
680 Вызывает AliasChannelDataPointers(Other)
681 Если (InFrameOffset)
683   Вызывает AdvanceAliasedDataPointers(InFrameOffset)
```

<a id="sym-655953"></a>

## TAudioBuffer::Alias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 687 · function

```
void TAudioBuffer::Alias(const DataType * RawData,int32 InNumFrames,int32 InNumChannels,float SampleRate=0.0f,bool IsInterleaved=false)
```

AST · строки 687–698

```
690 Если (GetNumValidFrames() != InNumFrames || GetNumValidChannels() != InNumChannels)
692   Вызывает Configure(InNumChannels, InNumFrames, EAudioBufferCleanupMode::DontDelete, SampleRate, IsInterleaved)
697 Записывает в MyData[0] значение const_cast<DataType*>(RawData)
```

<a id="sym-655954"></a>

## TAudioBuffer::AliasChannelDataPointers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 700 · function

```
void TAudioBuffer::AliasChannelDataPointers(const TAudioBuffer<DataType> & Other,int32 InFirstChannel=0,int32 InNumChannels=MAX_int32)
```

AST · строки 700–719

```
705 Если (InNumChannels == MAX_int32)
707   Записывает в InNumChannels значение Other.GetNumValidChannels() - InFirstChannel
710 Вызывает check(InFirstChannel < Other.GetNumValidChannels())
711 Вызывает check(InNumChannels <= Other.GetNumValidChannels())
713 Вызывает SetNumValidChannels(InNumChannels)
714 Вызывает MaxConfig.SetNumChannels(InNumChannels)
715 Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
717   Вызывает SetChannelData(ch, Other.GetValidChannelData(ch + InFirstChannel))
```

<a id="sym-655955"></a>

## TAudioBuffer::AliasChannelDataPointers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 721 · function

```
void TAudioBuffer::AliasChannelDataPointers(const FAudioBufferConfig & NewValidConfig,DataType ** DataPtrs)
```

AST · строки 721–739

```
725 Вызывает check(CleanupMode == EAudioBufferCleanupMode::DontDelete)
728 Если (GetMaxNumFrames() < NewValidConfig.GetNumFrames() || GetMaxNumChannels() < NewValidConfig.GetNumChannels())
730   Вызывает Configure(NewValidConfig, EAudioBufferCleanupMode::DontDelete)
733 Вызывает SetNumValidChannels(NewValidConfig.GetNumChannels())
734 Вызывает SetNumValidFrames(NewValidConfig.GetNumFrames())
735 Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
737   Вызывает SetChannelData(ch, DataPtrs[ch])
```

<a id="sym-655956"></a>

## TAudioBuffer::IncrementChannelDataPointers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 741 · function

```
void TAudioBuffer::IncrementChannelDataPointers(int32 InIncrementSize)
```

AST · строки 741–754

```
744 Вызывает check(CleanupMode == EAudioBufferCleanupMode::DontDelete)
746 Вызывает check(!MaxConfig.GetIsInterleaved())
748 Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
750   Объявляет — DataType* data = MyData[ch];
751   Обновляет data операцией += с InIncrementSize
752   Записывает в MyData[ch] значение data
```

<a id="sym-655957"></a>

## TAudioBuffer::GetData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 756 · function

```
DataType ** TAudioBuffer::GetData()
```

AST · строки 756–756

```
756 Возвращает MyData
```

<a id="sym-655958"></a>

## TAudioBuffer::GetData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 757 · function

```
DataType * const * TAudioBuffer::GetData() const
```

AST · строки 757–757

```
757 Возвращает MyData
```

<a id="sym-655959"></a>

## TAudioBuffer::GetMaxConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 758 · function

```
const FAudioBufferConfig & TAudioBuffer::GetMaxConfig() const
```

Границы Ctags · строки 758–758

```
758 Возвращает MaxConfig
```

<a id="sym-655960"></a>

## TAudioBuffer::GetValidConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 760 · function

```
FAudioBufferConfig TAudioBuffer::GetValidConfig() const
```

AST · строки 760–764

```
762 Возвращает FAudioBufferConfig(GetChannelLayout(), GetNumValidChannels(), GetNumValidFrames(), MaxConfig.GetSampleRate(), MaxConfig.GetIsInterleaved())
```

<a id="sym-655961"></a>

## TAudioBuffer::GetMaxNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 765 · function

```
int32 TAudioBuffer::GetMaxNumChannels() const
```

Возвращает результат MaxConfig.GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–765

```
765 Возвращает MaxConfig.GetNumChannels()
```

<a id="sym-655962"></a>

## TAudioBuffer::GetMaxNumFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 766 · function

```
int32 TAudioBuffer::GetMaxNumFrames() const
```

Возвращает результат MaxConfig.GetNumFrames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–766

```
766 Возвращает MaxConfig.GetNumFrames()
```

<a id="sym-655963"></a>

## TAudioBuffer::GetNumValidChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 768 · function

```
int32 TAudioBuffer::GetNumValidChannels() const
```

AST · строки 768–768

```
768 Возвращает NumValidChannels
```

<a id="sym-655964"></a>

## TAudioBuffer::SetNumValidChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 769 · function

```
void TAudioBuffer::SetNumValidChannels(int32 InNumChannels)
```

AST · строки 769–773

```
771 Вызывает check(InNumChannels <= FAudioBufferConfig::kMaxAudioBufferChannels)
772 Записывает в NumValidChannels значение InNumChannels
```

<a id="sym-655965"></a>

## TAudioBuffer::GetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 775 · function

```
EAudioBufferChannelLayout TAudioBuffer::GetChannelLayout() const
```

AST · строки 775–775

```
775 Возвращает ChannelLayout
```

<a id="sym-655966"></a>

## TAudioBuffer::SetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 776 · function

```
void TAudioBuffer::SetChannelLayout(EAudioBufferChannelLayout InChannelLayout)
```

Выполняет присваивание ChannelLayout из InChannelLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 776–779

```
778 Записывает в ChannelLayout значение InChannelLayout
```

<a id="sym-655967"></a>

## TAudioBuffer::GetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 781 · function

```
uint16 TAudioBuffer::GetChannelMask() const
```

AST · строки 781–781

```
781 Возвращает ChannelMask
```

<a id="sym-655968"></a>

## TAudioBuffer::SetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 782 · function

```
void TAudioBuffer::SetChannelMask(uint16 InMask)
```

Выполняет присваивание ChannelMask из InMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 782–785

```
784 Записывает в ChannelMask значение InMask
```

<a id="sym-655969"></a>

## TAudioBuffer::GetNumValidFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 787 · function

```
int32 TAudioBuffer::GetNumValidFrames() const
```

AST · строки 787–787

```
787 Возвращает NumValidFrames
```

<a id="sym-655970"></a>

## TAudioBuffer::SetNumValidFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 788 · function

```
void TAudioBuffer::SetNumValidFrames(int32 InNumFrames)
```

AST · строки 788–792

```
790 Вызывает check(InNumFrames <= MaxConfig.GetNumFrames())
791 Записывает в NumValidFrames значение InNumFrames
```

<a id="sym-655971"></a>

## TAudioBuffer::GetNumTotalValidSamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 794 · function

```
uint32 TAudioBuffer::GetNumTotalValidSamples() const
```

AST · строки 794–797

```
796 Возвращает GetNumValidChannels() * GetNumValidFrames()
```

<a id="sym-655972"></a>

## TAudioBuffer::Deinterleave

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 801 · function

```
void TAudioBuffer::Deinterleave(const TAudioBuffer<DataType> & Other)
```

AST · строки 801–826

```
803 Вызывает check(Other.GetIsInterleaved())
806 Объявляет — int32 inCh = Other.GetNumValidChannels();
807 Объявляет — int32 outCh = GetNumValidChannels();
808 Объявляет — int32 numChToCopy = inCh < outCh ? inCh : outCh;
809 Объявляет — int32 MaxFrames = FMath::Min(Other.GetNumValidFrames(), GetMaxNumFrames());
810 Объявляет — DataType* inFrame = Other.MyData[0];
811 Цикл — for (int32 frame = 0; frame < MaxFrames; ++frame)
813   Цикл — for (int32 ch = 0; ch < numChToCopy; ++ch)
815     Записывает в MyData[ch][frame] значение inFrame[ch]
817   Обновляет inFrame операцией += с inCh
819 Вызывает SetNumValidFrames(MaxFrames)
820 Цикл — for (int32 ch = numChToCopy; ch < outCh; ++ch)
822   Вызывает FMemory::Memset(MyData[ch], 0, sizeof(DataType) * GetNumValidFrames())
825 Вызывает SetIsSilent(Other.GetIsSilent())
```

<a id="sym-655973"></a>

## TAudioBuffer::Deinterleave

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 828 · function

```
void TAudioBuffer::Deinterleave(const TAudioBuffer<DataType> & Other,float InGain,DataType InMin,DataType InMax)
```

AST · строки 828–848

```
830 Вызывает check(Other.GetIsInterleaved())
831 Вызывает check(Other.GetNumValidChannels() <= GetNumValidChannels())
832 Вызывает check(Other.GetNumValidFrames() <= GetMaxNumFrames())
834 Объявляет — DataType* InterleavedDataPtr = Other.MyData[0];
835 Объявляет — int32 Pos = 0;
836 Объявляет — int32 OtherNumFrames = Other.GetNumValidFrames();
837 Объявляет — int32 OtherNumChannels = Other.GetNumValidChannels();
838 Цикл — for (int32 frame = 0; frame < OtherNumFrames; ++frame)
840   Цикл — for (int32 ch = 0; ch < OtherNumChannels; ++ch, ++Pos)
842     Записывает в MyData[ch][frame] значение (InterleavedDataPtr[Pos] < InMin) ? InMin : ((InterleavedDataPtr[Pos] > InMax) ? InMax : InterleavedDataPtr[Pos])
846 Вызывает SetNumValidFrames(Other.GetNumValidFrames())
847 Вызывает SetIsSilent(Other.GetIsSilent())
```

<a id="sym-655974"></a>

## TAudioBuffer::Interleave

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 852 · function

```
void TAudioBuffer::Interleave(const TAudioBuffer<DataType> & Other)
```

AST · строки 852–876

```
854 Вызывает check(GetIsInterleaved())
856 Объявляет — int32 MaxFrames = FMath::Min(Other.GetNumValidFrames(), GetMaxNumFrames());
857 Объявляет — int32 inCh = Other.GetNumValidChannels();
858 Объявляет — int32 outCh = GetNumValidChannels();
859 Объявляет — int32 chToCopy = inCh < outCh ? inCh : outCh;
860 Объявляет — DataType* outFrame = MyData[0];
861 Цикл — for (int32 frame = 0; frame < MaxFrames; ++frame)
863   Объявляет — int32 ch = 0;
864   Цикл — for (; ch < chToCopy; ++ch)
866     Записывает в outFrame[ch] значение Other.MyData[ch][frame]
868   Цикл — for (; ch < outCh; ++ch)
870     Записывает в outFrame[ch] значение (DataType)0
872   Обновляет outFrame операцией += с outCh
874 Вызывает SetNumValidFrames(MaxFrames)
875 Вызывает SetIsSilent(Other.GetIsSilent())
```

<a id="sym-655975"></a>

## TAudioBuffer::Interleave

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 878 · function

```
void TAudioBuffer::Interleave(const TAudioBuffer<DataType> & Other,float InGain,DataType InMin,DataType InMax)
```

AST · строки 878–899

```
880 Вызывает checkSlow(GetIsInterleaved())
881 Вызывает checkSlow(Other.GetNumValidChannels() == GetNumValidChannels())
882 Вызывает checkSlow(Other.GetNumValidFrames() <= GetMaxNumFrames())
884 Объявляет — DataType* InterleavedDataPtr = MyData[0];
885 Объявляет — int32 Pos = 0;
886 Объявляет — int32 OtherNumFrames = Other.GetNumValidFrames();
887 Объявляет — int32 InNumChannels = GetNumValidChannels();
888 Цикл — for (int32 frame = 0; frame < OtherNumFrames; ++frame)
890   Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
892     Объявляет — DataType sample = (DataType)((float)Other.MyData[ch][frame] * InGain);
893     Записывает в InterleavedDataPtr[Pos++] значение (sample < InMin) ? InMin : ((sample > InMax) ? InMax : sample)
897 Вызывает SetNumValidFrames(Other.GetNumValidFrames())
898 Вызывает SetIsSilent(Other.GetIsSilent())
```

<a id="sym-655976"></a>

## TAudioBuffer::EqualWithTolerance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 901 · function

```
bool TAudioBuffer::EqualWithTolerance(int32 ThisChannelIdx,const TAudioBuffer<DataType> & Other,int32 OtherChannelIdx,DataType Tolerance) const
```

AST · строки 901–928

```
903 Если (ThisChannelIdx >= GetNumValidChannels() || OtherChannelIdx >= Other.GetNumValidChannels())
905   Возвращает false
908 Объявляет — const int32 NumSamples = GetNumValidFrames();
910 Если (NumSamples != Other.GetNumValidFrames())
912   Возвращает false
915 Объявляет — TDynamicStridePtr<DataType> ThisChannelData = GetStridingChannelDataPointer(ThisChannelIdx);
916 Объявляет — TDynamicStridePtr<DataType> OtherChannelData = Other.GetStridingChannelDataPointer(OtherChannelIdx);
918 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx)
920   Объявляет — const DataType AbsDelta = FMath::Abs(ThisChannelData[SampleIdx] - OtherChannelData[SampleIdx]);
921   Если (AbsDelta > Tolerance)
923     Возвращает false
927 Возвращает true
```

<a id="sym-655977"></a>

## TAudioBuffer::FindFirstDiff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 930 · function

```
bool TAudioBuffer::FindFirstDiff(const TAudioBuffer<DataType> & Other,int32 & OutChannelIndex,int32 & OutFrameIndex,DataType InTolerance) const
```

AST · строки 930–958

```
932 Вызывает check(GetNumValidChannels() == Other.GetNumValidChannels())
933 Вызывает check(GetNumValidFrames() == Other.GetNumValidFrames())
934 Вызывает check(OutChannelIndex)
935 Вызывает check(OutFrameIndex)
938 Цикл — for (int32 fr = 0; fr < GetNumValidFrames(); ++fr)
940   Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
943     Объявляет — const DataType* OtherData = Other.GetValidChannelData(ch);
944     Объявляет — const DataType* Data = this->GetValidChannelData(ch);
946     Объявляет — DataType diff = Data[fr] - OtherData[fr];
947     Объявляет — DataType absdiff = FMath::Abs(diff);
948     Если (absdiff > InTolerance)
949       Записывает в OutChannelIndex значение ch
950       Записывает в OutFrameIndex значение fr
951       Возвращает true
957 Возвращает false
```

<a id="sym-655978"></a>

## TAudioBuffer::EqualWithTolerance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 960 · function

```
bool TAudioBuffer::EqualWithTolerance(const TAudioBuffer<DataType> & Other,DataType InTolerance) const
```

AST · строки 960–973

```
962 Если (GetNumValidChannels() != Other.GetNumValidChannels())
963   Возвращает false
965 Если (GetNumValidFrames() != Other.GetNumValidFrames())
966   Возвращает false
968 Объявляет — int32 ch;
969 Объявляет — int32 fr;
970 Объявляет — bool FoundSignificantDifference = FindFirstDiff(Other, ch, fr, InTolerance);
972 Возвращает !FoundSignificantDifference
```

<a id="sym-655979"></a>

## TAudioBuffer::AssertEqualWithTolerance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 975 · function

```
void TAudioBuffer::AssertEqualWithTolerance(const TAudioBuffer<DataType> & Other,DataType InTolerance) const
```

AST · строки 975–999

```
977 Объявляет — using namespace HarmonixDsp;
979 Объявляет — int32 ch;
980 Объявляет — int32 fr;
981 Объявляет — bool FoundSignificantDifference = FindFirstDiff(Other, ch, fr, InTolerance);
983 Если (!FoundSignificantDifference)
984   Завершает вызов без значения
987 Вызывает UE_LOGF(LogAudioBuffer, Error, "AudioBuffer<T>::AssertEqualWithTolerance failed on channel %d at frame %d\n", ch, fr)
989 Объявляет — const static int32 sLength = 5;
990 Объявляет — int32 framesRemaining = GetNumValidFrames() - fr;
991 Объявляет — int32 length = FMath::Min(framesRemaining, sLength);
993 Вызывает UE_LOGF(LogAudioBuffer, Error, "this buffer channel %d, frame %d through %d:\n", ch, fr, fr + length - 1)
994 Вызывает FAudioBuffer::DebugLog(GetValidChannelData(ch) + fr, length)
995 Вызывает UE_LOGF(LogAudioBuffer, Error, "Other buffer channel %d, frame %d through %d:\n", ch, fr, fr + length - 1)
996 Вызывает FAudioBuffer::DebugLog(Other.GetValidChannelData(ch) + fr, length)
998 Вызывает check(!FoundSignificantDifference)
```

<a id="sym-655980"></a>

## TAudioBuffer::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1001 · function

```
bool TAudioBuffer::operator ==(const TAudioBuffer<DataType> & Other) const
```

AST · строки 1001–1004

```
1003 Возвращает EqualWithTolerance(Other, DataType(0))
```

<a id="sym-655981"></a>

## TAudioBuffer::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1006 · function

```
bool TAudioBuffer::operator !=(const TAudioBuffer<DataType> & Other) const
```

AST · строки 1006–1009

```
1008 Возвращает !(*this == Other)
```

<a id="sym-655982"></a>

## TAudioBuffer::operator *=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1011 · function

```
TAudioBuffer<DataType> & TAudioBuffer::operator *=(const TAudioBuffer<DataType> & Other)
```

Границы Ctags · строки 1011–1041

```
1013 Вызывает check(GetNumValidChannels() == Other.GetNumValidChannels())
1014 Вызывает check(GetNumValidFrames() == Other.GetNumValidFrames())
1015 Вызывает check(GetIsInterleaved() == Other.GetIsInterleaved())
1017 Если (GetIsInterleaved())
1019   Объявляет — DataType* RawData = GetRawChannelData(0);
1020   Объявляет — const DataType* OtherRawData = Other.GetRawChannelData(0);
1021   Объявляет — int32 NumSamples = GetNumValidChannels() * GetNumValidFrames();
1022   Цикл — for (int32 fr = 0; fr < NumSamples; ++fr)
1024     Обновляет RawData[fr] операцией *= с OtherRawData[fr]
1027 Иначе
1029   Цикл — for (int32 ch = 0; ch < GetNumValidChannels(); ++ch)
1031     Объявляет — DataType* RawData = GetRawChannelData(ch);
1032     Объявляет — const DataType* OtherRawData = Other.GetRawChannelData(ch);
1033     Цикл — for (int32 fr = 0; fr < GetNumValidFrames(); ++fr)
1035       Обновляет RawData[fr] операцией *= с OtherRawData[fr]
1040 Возвращает *this
```

<a id="sym-655983"></a>

## TAudioBuffer::Copy

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1043 · function

```
void TAudioBuffer::Copy(const TAudioBuffer<DataType> & Other)
```

AST · строки 1043–1114

```
1045 Если (Other.GetIsInterleaved() == GetIsInterleaved())
1047   Объявляет — int32 inCh = Other.GetNumValidChannels();
1048   Объявляет — int32 outCh = GetNumValidChannels();
1049   Объявляет — int32 NumFramesToCopy = FMath::Min(Other.GetNumValidFrames(), GetMaxNumFrames());
1050   Если (inCh != outCh)
1052     Объявляет — int32 chToCopy = inCh < outCh ? inCh : outCh;
1053     Если (GetIsInterleaved())
1055       Объявляет — const DataType* inFrame = Other.MyData[0];
1056       Объявляет — DataType* outFrame = MyData[0];
1057       Цикл — for (int32 i = 0; i < NumFramesToCopy; ++i)
1059         Объявляет — int32 ch = 0;
1060         Цикл — for (; ch < chToCopy; ++ch)
1062           Записывает в outFrame[ch] значение inFrame[ch]
1064         Цикл — for (; ch < outCh; ++ch)
1066           Записывает в outFrame[ch] значение (DataType)0
1068         Обновляет inFrame операцией += с inCh
1069         Обновляет outFrame операцией += с outCh
1072     Иначе
1074       Объявляет — int32 ch = 0;
1075       Цикл — for (; ch < chToCopy; ++ch)
1077         Вызывает FMemory::Memcpy(GetValidChannelData(ch), Other.GetValidChannelData(ch), sizeof(DataType) * NumFramesToCopy)
1079       Цикл — for (; ch < outCh; ++ch)
1081         Вызывает FMemory::Memset(GetValidChannelData(ch), 0, sizeof(DataType) * NumFramesToCopy)
1085   Иначе
1087     Если ((outCh == 1) || GetIsInterleaved() || (GetCleanupMode() == EAudioBufferCleanupMode::Delete && Other.GetCleanupMode() == EAudioBufferCleanupMode::Delete))
1091       Вызывает FMemory::Memcpy(GetValidChannelData(0), Other.GetValidChannelData(0), sizeof(DataType) * (NumFramesToCopy * outCh))
1093     Иначе
1097       Цикл — for (int32 channel = 0; channel < outCh; ++channel)
1099         Вызывает FMemory::Memcpy(GetValidChannelData(channel), Other.GetValidChannelData(channel), sizeof(DataType) * NumFramesToCopy)
1103   Вызывает SetNumValidFrames(NumFramesToCopy)
1104   Вызывает SetIsSilent(Other.GetIsSilent())
1106 Иначе
1106   Если (Other.GetIsInterleaved())
1108     Вызывает Deinterleave(Other)
1110   Иначе
1112     Вызывает Interleave(Other)
```

<a id="sym-655984"></a>

## TAudioBuffer::Copy

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1116 · function

```
void TAudioBuffer::Copy(const TAudioBuffer<DataType> & Other,int32 InNumFrames,int32 InOffset)
```

AST · строки 1116–1168

```
1118 Вызывает check(InNumFrames <= GetMaxNumFrames())
1119 Вызывает check(InNumFrames + InOffset <= Other.GetMaxNumFrames())
1120 Вызывает check(Other.GetIsInterleaved() == GetIsInterleaved())
1122 Объявляет — int32 inCh = Other.GetNumValidChannels();
1123 Объявляет — int32 outCh = GetNumValidChannels();
1124 Если (inCh != outCh)
1126   Объявляет — int32 chToCopy = inCh < outCh ? inCh : outCh;
1127   Если (GetIsInterleaved())
1129     Объявляет — const DataType* inFrame = Other.MyData[0 + InOffset];
1130     Объявляет — DataType* outFrame = MyData[0];
1131     Цикл — for (int32 i = 0; i < InNumFrames; ++i)
1133       Объявляет — int32 ch = 0;
1134       Цикл — for (; ch < chToCopy; ++ch)
1136         Записывает в outFrame[ch] значение inFrame[ch]
1138       Цикл — for (; ch < outCh; ++ch)
1140         Записывает в outFrame[ch] значение (DataType)0
1142       Обновляет inFrame операцией += с inCh
1143       Обновляет outFrame операцией += с outCh
1146   Иначе
1148     Объявляет — int32 ch = 0;
1149     Цикл — for (; ch < chToCopy; ++ch)
1151       Вызывает FMemory::Memcpy(GetValidChannelData(ch), Other.GetValidChannelData(ch) + InOffset, sizeof(DataType) * InNumFrames)
1153     Цикл — for (; ch < outCh; ++ch)
1155       Вызывает FMemory::Memset(GetValidChannelData(ch), 0, sizeof(DataType) * InNumFrames)
1159 Иначе
1161   Цикл — for (int32 channel = 0; channel < outCh; ++channel)
1163     Вызывает FMemory::Memcpy(GetValidChannelData(channel), Other.GetValidChannelData(channel) + InOffset, sizeof(DataType) * InNumFrames)
1166 Вызывает SetNumValidFrames(InNumFrames)
1167 Вызывает SetIsSilent(Other.GetIsSilent())
```

<a id="sym-655985"></a>

## TAudioBuffer::Copy

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1170 · function

```
void TAudioBuffer::Copy(const TAudioBuffer<DataType> & Other,float InGain,DataType InMin,DataType InMax)
```

AST · строки 1170–1225

```
1172 Вызывает check(Other.GetNumValidChannels() == GetNumValidChannels())
1173 Вызывает check(Other.GetNumValidFrames() == GetNumValidFrames())
1174 Объявляет — int32 InNumChannels = GetNumValidChannels();
1175 Объявляет — int32 InNumFrames = GetNumValidFrames();
1178 Если (GetIsInterleaved() == Other.GetIsInterleaved())
1180   Если (_UseSIMD())
1182     Вызывает _CopySIMD(Other, InGain, InMin, InMax)
1183     Завершает вызов без значения
1185   Иначе
1187     Если ((InNumChannels == 1) || GetIsInterleaved() || (GetCleanupMode() == EAudioBufferCleanupMode::Delete && Other.GetCleanupMode() == EAudioBufferCleanupMode::Delete))
1191       Объявляет — const DataType* in = Other.GetValidChannelData(0);
1192       Объявляет — DataType* out = MyData[0];
1193       Объявляет — int32 TotalFrames = InNumFrames * InNumChannels;
1194       Цикл — for (int32 frame = 0; frame < TotalFrames; ++frame)
1196         Объявляет — DataType val = (DataType)((float)in[frame] * InGain);
1197         Записывает в out[frame] значение (val < InMin) ? InMin : ((val > InMax) ? InMax : val)
1200     Иначе
1202       Цикл — for (int32 channel = 0; channel < InNumChannels; ++channel)
1204         Объявляет — const DataType* in = Other.GetValidChannelData(channel);
1205         Объявляет — DataType* out = MyData[channel];
1206         Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame)
1208           Объявляет — DataType val = (DataType)((float)in[frame] * InGain);
1209           Записывает в out[frame] значение (val < InMin) ? InMin : ((val > InMax) ? InMax : val)
1215 Иначе
1215   Если (Other.GetIsInterleaved())
1218     Вызывает Deinterleave(Other, InGain, InMin, InMax)
1220   Иначе
1223     Вызывает Interleave(Other, InGain, InMin, InMax)
```

<a id="sym-655986"></a>

## TAudioBuffer::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1227 · function

```
DataType * TAudioBuffer::operator [](int32 Index)
```

AST · строки 1227–1231

```
1229 Если (Index >= GetNumValidChannels())
1229   Возвращает nullptr
1230 Возвращает MyData[Index]
```

<a id="sym-655987"></a>

## TAudioBuffer::Accumulate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1233 · function

```
void TAudioBuffer::Accumulate(const TAudioBuffer<DataType> & Other)
```

AST · строки 1233–1303

```
1235 Если (Other.GetIsSilent())
1236   Завершает вызов без значения
1238 Вызывает checkSlow(Other.GetNumValidChannels() == GetNumValidChannels())
1239 Вызывает checkSlow(Other.GetNumValidFrames() == GetNumValidFrames())
1240 Объявляет — int32 InNumChannels = GetNumValidChannels();
1241 Объявляет — int32 InNumFrames = GetNumValidFrames();
1243 Объявляет — bool DeleteBuffers = GetCleanupMode() == EAudioBufferCleanupMode::Delete && Other.GetCleanupMode() == EAudioBufferCleanupMode::Delete;
1244 Если ((InNumChannels == 1) || ((GetIsInterleaved() == Other.GetIsInterleaved()) && (GetIsInterleaved() || DeleteBuffers)))
1246   Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1248     Объявляет — const DataType* in = Other.GetValidChannelData(ch);
1249     Объявляет — DataType* out = GetValidChannelData(ch);
1250     Цикл — for (int32 frame = 0; frame < InNumFrames; frame++)
1252       Обновляет out[frame] операцией += с in[frame]
1257 Иначе
1257   Если (GetIsInterleaved() == Other.GetIsInterleaved())
1259     Объявляет — const DataType* in;
1260     Объявляет — DataType* out;
1261     Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1263       Записывает в in значение Other.GetValidChannelData(ch)
1264       Записывает в out значение GetValidChannelData(ch)
1265       Цикл — for (int32 frame = 0; frame < InNumFrames; frame++)
1267         Обновляет out[frame] операцией += с in[frame]
1272   Иначе
1272     Если (GetIsInterleaved())
1274       Объявляет — const DataType* in;
1275       Объявляет — TDynamicStridePtr<DataType> out(InNumChannels);
1276       Цикл — for (int32 ch = 0; ch < InNumChannels; ch++)
1278         Записывает в in значение Other.GetValidChannelData(ch)
1279         Записывает в out значение GetValidChannelData(0) + ch
1280         Цикл — for (int32 frame = 0; frame < InNumFrames; frame++)
1282           Обновляет out[frame] операцией += с in[frame]
1287     Иначе
1289       Объявляет — TDynamicStridePtr<const DataType> in(InNumChannels);
1290       Объявляет — DataType* out;
1291       Цикл — for (int32 ch = 0; ch < InNumChannels; ch++)
1293         Записывает в in значение Other.GetValidChannelData(0) + ch
1294         Записывает в out значение GetValidChannelData(ch)
1295         Цикл — for (int32 frame = 0; frame < InNumFrames; frame++)
1297           Обновляет out[frame] операцией += с in[frame]
1302 Вызывает SetIsSilent(false)
```

<a id="sym-655988"></a>

## TAudioBuffer::Accumulate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1305 · function

```
void TAudioBuffer::Accumulate(DataType ** Input,int32 InNumChannels,int32 InNumFrames)
```

AST · строки 1305–1348

```
1307 Вызывает checkSlow(InNumChannels == GetNumValidChannels())
1308 Вызывает checkSlow(InNumFrames == GetNumValidFrames())
1310 Если (_UseSIMD())
1312   Вызывает _AccumulateSIMD(Input, InNumChannels, InNumFrames)
1313   Вызывает SetIsSilent(false)
1314   Завершает вызов без значения
1316 Иначе
1319   Если (GetIsInterleaved())
1321     Объявляет — TDynamicStridePtr<DataType> out(InNumChannels);
1322     Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1324       Записывает в out значение GetValidChannelData(0) + ch
1325       Объявляет — const DataType* in = Input[ch];
1326       Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame)
1328         Обновляет *out операцией += с in[frame]
1329         Операция — out++
1333   Иначе
1335     Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1337       Объявляет — const DataType* in = Input[ch];
1338       Объявляет — DataType* out = GetValidChannelData(ch);
1339       Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame)
1341         Обновляет out[frame] операцией += с in[frame]
1346   Вызывает SetIsSilent(false)
```

<a id="sym-655989"></a>

## TAudioBuffer::MultiplyAccumulate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1352 · function

```
void TAudioBuffer::MultiplyAccumulate(const TAudioBuffer<DataType> & Other,DataType InGain,DataType InGainDelta)
```

AST · строки 1352–1430

```
1354 Если (Other.GetIsSilent())
1355   Завершает вызов без значения
1357 Объявляет — int32 InNumChannels = GetNumValidChannels();
1358 Объявляет — int32 InNumFrames = GetNumValidFrames();
1360 Вызывает checkSlow(Other.GetNumValidChannels() == InNumChannels)
1361 Вызывает checkSlow(Other.GetNumValidFrames() == InNumFrames)
1362 Если (!GetIsInterleaved() && !Other.GetIsInterleaved())
1364   Если (_UseSIMD())
1366     Вызывает _MultiplyAccumulateSIMD(Other, InGain, InGainDelta)
1367     Завершает вызов без значения
1369   Иначе
1371     Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1373       Объявляет — const DataType* in = Other.GetValidChannelData(ch);
1374       Объявляет — DataType* out = GetValidChannelData(ch);
1375       Объявляет — DataType GainAcc = InGain;
1376       Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame, GainAcc += InGainDelta)
1378         Обновляет out[frame] операцией += с in[frame] * GainAcc
1383 Иначе
1383   Если (GetIsInterleaved() && Other.GetIsInterleaved())
1385     Объявляет — TDynamicStridePtr<const DataType> in(InNumChannels);
1386     Объявляет — TDynamicStridePtr<DataType> out(InNumChannels);
1387     Цикл — for (int32 ch = 0; ch < InNumChannels; ch++)
1389       Записывает в in значение Other.GetValidChannelData(0) + ch
1390       Записывает в out значение GetValidChannelData(0) + ch
1391       Объявляет — DataType GainAcc = InGain;
1392       Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame, ++in, ++out, GainAcc += InGainDelta)
1394         Записывает в *out значение *in * GainAcc
1398   Иначе
1398     Если (GetIsInterleaved())
1400       Объявляет — const DataType* in;
1401       Объявляет — TDynamicStridePtr<DataType> out(InNumChannels);
1402       Цикл — for (int32 ch = 0; ch < InNumChannels; ch++)
1404         Записывает в in значение Other.GetValidChannelData(ch)
1405         Записывает в out значение GetValidChannelData(0) + ch
1406         Объявляет — DataType GainAcc = InGain;
1407         Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame, ++out, GainAcc += InGainDelta)
1409           Записывает в *out значение in[frame] * GainAcc
1413     Иначе
1415       Объявляет — TDynamicStridePtr<const DataType> in(InNumChannels);
1416       Объявляет — DataType* out;
1417       Цикл — for (int32 ch = 0; ch < InNumChannels; ch++)
1419         Записывает в in значение Other.GetValidChannelData(0) + ch
1420         Записывает в out значение GetValidChannelData(ch)
1421         Объявляет — DataType GainAcc = InGain;
1422         Цикл — for (int32 FrameIdx = 0; FrameIdx < InNumFrames; ++FrameIdx, ++in, GainAcc += InGainDelta)
1424           Записывает в out[FrameIdx] значение *in * GainAcc
1429 Вызывает SetIsSilent(false)
```

<a id="sym-655990"></a>

## TAudioBuffer::DebugLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1432 · function

```
void TAudioBuffer::DebugLog(uint32 InChannel) const
```

AST · строки 1432–1436

```
1434 Объявляет — using namespace HarmonixDsp;
1435 Вызывает FAudioBuffer::DebugLog(GetValidChannelData(InChannel), GetNumValidFrames())
```

<a id="sym-655991"></a>

## TAudioBuffer::_UseSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1440 · function

```
bool TAudioBuffer::_UseSIMD()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1440–1440

```
1440 Возвращает false
```

<a id="sym-655992"></a>

## TAudioBuffer::_SaturateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1442 · function

```
bool TAudioBuffer::_SaturateSIMD(DataType InMinValue,DataType InMaxValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1442–1442

```
1442 Возвращает false
```

<a id="sym-655993"></a>

## TAudioBuffer::_ScaleSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1445 · function

```
void TAudioBuffer::_ScaleSIMD(float InFactor)
```

AST · строки 1445–1445

```
1445 Завершает вызов без значения
```

<a id="sym-655994"></a>

## TAudioBuffer::_CopySIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1448 · function

```
void TAudioBuffer::_CopySIMD(const TAudioBuffer<DataType> & Other,float InGain,DataType InMin,DataType InMax)
```

AST · строки 1448–1448

```
1448 Завершает вызов без значения
```

<a id="sym-655995"></a>

## TAudioBuffer::_AccumulateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1451 · function

```
void TAudioBuffer::_AccumulateSIMD(DataType ** InData,int32 InNumChannels,int32 InNumFrames)
```

AST · строки 1451–1451

```
1451 Завершает вызов без значения
```

<a id="sym-655996"></a>

## TAudioBuffer::_MultiplyAccumulateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1454 · function

```
void TAudioBuffer::_MultiplyAccumulateSIMD(const TAudioBuffer<DataType> & Other,DataType InGain,DataType InGainDelta)
```

AST · строки 1454–1454

```
1454 Завершает вызов без значения
```

<a id="sym-655997"></a>

## TAudioBuffer::TAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1476 · prototype

```
TAudioBuffer::TAudioBuffer(const TAudioBuffer & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-655998"></a>

## TAudioBuffer::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1477 · prototype

```
void TAudioBuffer::operator =(const TAudioBuffer & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-655999"></a>

## HarmonixDsp::FAudioBuffer::Convert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1484 · prototype

```
void HarmonixDsp::FAudioBuffer::Convert(const TAudioBuffer<float> & Source,TAudioBuffer<int16> & Destination)
```

[Разбор связанной реализации](symbols-0656.md#sym-655266)

<a id="sym-656000"></a>

## HarmonixDsp::FAudioBuffer::Convert

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1485 · prototype

```
void HarmonixDsp::FAudioBuffer::Convert(const TAudioBuffer<int16> & Source,TAudioBuffer<float> & Destination)
```

[Разбор связанной реализации](symbols-0656.md#sym-655267)

