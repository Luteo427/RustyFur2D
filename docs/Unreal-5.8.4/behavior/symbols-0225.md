# Записи 224001–225000

[По модулям](README.md) · [Предыдущий том](symbols-0224.md) · [Следующий том](symbols-0226.md)

<a id="sym-224001"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::CreatePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3498 · function

```
void FNiagaraDataInterfaceProxyChaosDestruction::CreatePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 3498–3503

```
3500 Вызывает check(IsInRenderingThread())
3501 Вызывает check(!SystemsToGPUInstanceData.Contains(SystemInstance))
3502 Вызывает SystemsToGPUInstanceData.Add(SystemInstance, FNiagaraDIChaosDestruction_GPUData())
```

<a id="sym-224002"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::DestroyInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3505 · function

```
void FNiagaraDataInterfaceProxyChaosDestruction::DestroyInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 3505–3510

```
3507 Вызывает check(IsInRenderingThread())
3508 Вызывает check(SystemsToGPUInstanceData.Contains(SystemInstance))
3509 Вызывает SystemsToGPUInstanceData.Remove(SystemInstance)
```

<a id="sym-224003"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3512 · function

```
void FNiagaraDataInterfaceProxyChaosDestruction::ConsumePerInstanceDataFromGameThread(void * PerInstanceDataFromGameThread,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 3512–3553

```
3514 Объявляет — FNiagaraDIChaosDestruction_InstanceDataToPassToRT* InstanceData = static_cast<FNiagaraDIChaosDestruction_InstanceDataToPassToRT*>(PerInstanceDataFromGameThread);
3515 Объявляет — FNiagaraDIChaosDestruction_GPUData* DataPtr = SystemsToGPUInstanceData.Find(Instance);
3516 Если (ensure(DataPtr))
3518   Объявляет — FNiagaraDIChaosDestruction_GPUData& Data = *DataPtr;
3520   Вызывает Data.ResetAll()
3522   Записывает в Data.SolverTime значение InstanceData->SolverTime
3523   Записывает в Data.LastSpawnedPointID значение InstanceData->LastSpawnedPointID
3525   Записывает в Data.PositionArray значение MoveTemp(InstanceData->PositionArray)
3526   Записывает в Data.VelocityArray значение MoveTemp(InstanceData->VelocityArray)
3527   Записывает в Data.ExtentMinArray значение MoveTemp(InstanceData->ExtentMinArray)
3528   Записывает в Data.ExtentMaxArray значение MoveTemp(InstanceData->ExtentMaxArray)
3529   Записывает в Data.VolumeArray значение MoveTemp(InstanceData->VolumeArray)
3530   Записывает в Data.SolverIDArray значение MoveTemp(InstanceData->SolverIDArray)
3531   Записывает в Data.DensityArray значение MoveTemp(InstanceData->DensityArray)
3532   Записывает в Data.FrictionArray значение MoveTemp(InstanceData->FrictionArray)
3533   Записывает в Data.RestitutionArray значение MoveTemp(InstanceData->RestitutionArray)
3534   Записывает в Data.TransformTranslationArray значение MoveTemp(InstanceData->TransformTranslationArray)
3535   Записывает в Data.TransformRotationArray значение MoveTemp(InstanceData->TransformRotationArray)
3536   Записывает в Data.TransformScaleArray значение MoveTemp(InstanceData->TransformScaleArray)
3537   Записывает в Data.BoundsArray значение MoveTemp(InstanceData->BoundsArray)
3538   Записывает в Data.SurfaceTypeArray значение MoveTemp(InstanceData->SurfaceTypeArray)
3539   Записывает в Data.ColorArray значение MoveTemp(InstanceData->ColorArray)
3540   Записывает в Data.IncomingLocationArray значение MoveTemp(InstanceData->IncomingLocationArray)
3541   Записывает в Data.IncomingAccumulatedImpulseArray значение MoveTemp(InstanceData->IncomingAccumulatedImpulseArray)
3542   Записывает в Data.IncomingNormalArray значение MoveTemp(InstanceData->IncomingNormalArray)
3543   Записывает в Data.IncomingVelocity1Array значение MoveTemp(InstanceData->IncomingVelocity1Array)
3544   Записывает в Data.IncomingVelocity2Array значение MoveTemp(InstanceData->IncomingVelocity2Array)
3545   Записывает в Data.IncomingAngularVelocity1Array значение MoveTemp(InstanceData->IncomingAngularVelocity1Array)
3546   Записывает в Data.IncomingAngularVelocity2Array значение MoveTemp(InstanceData->IncomingAngularVelocity2Array)
3547   Записывает в Data.IncomingMass1Array значение MoveTemp(InstanceData->IncomingMass1Array)
3548   Записывает в Data.IncomingMass2Array значение MoveTemp(InstanceData->IncomingMass2Array)
3549   Записывает в Data.IncomingTimeArray значение MoveTemp(InstanceData->IncomingTimeArray)
3551   Вызывает InstanceData->~FNiagaraDIChaosDestruction_InstanceDataToPassToRT()
```

<a id="sym-224004"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::PostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3555 · function

```
void FNiagaraDataInterfaceProxyChaosDestruction::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 3555–3590

```
3558 Если (Context.IsFinalPostSimulate())
3560   Цикл — for (auto it = SystemsToGPUInstanceData.CreateIterator(); it; ++it)
3562     Объявляет — FNiagaraDIChaosDestruction_GPUData& InstanceData = it.Value();
3563     Записывает в InstanceData.RDGPositionSRV значение nullptr
3564     Записывает в InstanceData.RDGVelocitySRV значение nullptr
3565     Записывает в InstanceData.RDGExtentMinBufferSRV значение nullptr
3566     Записывает в InstanceData.RDGExtentMaxBufferSRV значение nullptr
3567     Записывает в InstanceData.RDGVolumeBufferSRV значение nullptr
3568     Записывает в InstanceData.RDGSolverIDBufferSRV значение nullptr
3569     Записывает в InstanceData.RDGDensityBufferSRV значение nullptr
3570     Записывает в InstanceData.RDGFrictionBufferSRV значение nullptr
3571     Записывает в InstanceData.RDGRestitutionBufferSRV значение nullptr
3572     Записывает в InstanceData.RDGSurfaceTypeBufferSRV значение nullptr
3573     Записывает в InstanceData.RDGColorBufferSRV значение nullptr
3574     Записывает в InstanceData.RDGIncomingLocationBufferSRV значение nullptr
3575     Записывает в InstanceData.RDGIncomingAccumulatedImpulseBufferSRV значение nullptr
3576     Записывает в InstanceData.RDGIncomingNormalBufferSRV значение nullptr
3577     Записывает в InstanceData.RDGIncomingVelocity1BufferSRV значение nullptr
3578     Записывает в InstanceData.RDGIncomingVelocity2BufferSRV значение nullptr
3579     Записывает в InstanceData.RDGIncomingAngularVelocity1BufferSRV значение nullptr
3580     Записывает в InstanceData.RDGIncomingAngularVelocity2BufferSRV значение nullptr
3581     Записывает в InstanceData.RDGIncomingMass1BufferSRV значение nullptr
3582     Записывает в InstanceData.RDGIncomingMass2BufferSRV значение nullptr
3583     Записывает в InstanceData.RDGIncomingTimeBufferSRV значение nullptr
3584     Записывает в InstanceData.RDGTransformTranslationBufferSRV значение nullptr
3585     Записывает в InstanceData.RDGTransformRotationBufferSRV значение nullptr
3586     Записывает в InstanceData.RDGTransformScaleBufferSRV значение nullptr
3587     Записывает в InstanceData.RDGBoundsBufferSRV значение nullptr
```

<a id="sym-224005"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryCollection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-224006"></a>

## NDIGeometryCollectionLocal::CreateInternalBuffer

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 40 · function

```
void NDIGeometryCollectionLocal::CreateInternalBuffer(FRHICommandListBase & RHICmdList,FReadBuffer & OutputBuffer,uint32 ElementCount)
```

AST · строки 40–46

```
42 Если (ElementCount > 0)
44   Вызывает OutputBuffer.Initialize(RHICmdList, TEXT("FNDIGeometryCollectionBuffer"), sizeof(BufferType), ElementCount, PixelFormat, BUF_Static)
```

<a id="sym-224007"></a>

## NDIGeometryCollectionLocal::UpdateInternalBuffer

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 49 · function

```
void NDIGeometryCollectionLocal::UpdateInternalBuffer(FRHICommandListBase & RHICmdList,const TArray<BufferType> & InputData,FReadBuffer & OutputBuffer)
```

AST · строки 49–61

```
51 Объявляет — uint32 ElementCount = InputData.Num();
52 Если (ElementCount > 0 && OutputBuffer.Buffer.IsValid())
54   Объявляет — const uint32 BufferBytes = sizeof(BufferType) * ElementCount;
56   Объявляет — void* OutputData = RHICmdList.LockBuffer(OutputBuffer.Buffer, 0, BufferBytes, RLM_WriteOnly);
58   Вызывает FMemory::Memcpy(OutputData, InputData.GetData(), BufferBytes)
59   Вызывает RHICmdList.UnlockBuffer(OutputBuffer.Buffer)
```

<a id="sym-224008"></a>

## FNDIGeometryCollectionBuffer::InitRHI

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 79 · function

```
void FNDIGeometryCollectionBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 79–88

```
81 Вызывает NDIGeometryCollectionLocal::CreateInternalBuffer<FVector4f, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, WorldTransformBuffer, 3 * NumPieces)
82 Вызывает NDIGeometryCollectionLocal::CreateInternalBuffer<FVector4f, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, PrevWorldTransformBuffer, 3 * NumPieces)
84 Вызывает NDIGeometryCollectionLocal::CreateInternalBuffer<FVector4f, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, WorldInverseTransformBuffer, 3 * NumPieces)
85 Вызывает NDIGeometryCollectionLocal::CreateInternalBuffer<FVector4f, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, PrevWorldInverseTransformBuffer, 3 * NumPieces)
87 Вызывает NDIGeometryCollectionLocal::CreateInternalBuffer<FVector4f, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, BoundsBuffer, NumPieces)
```

<a id="sym-224009"></a>

## FNDIGeometryCollectionBuffer::ReleaseRHI

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 90 · function

```
void FNDIGeometryCollectionBuffer::ReleaseRHI()
```

AST · строки 90–97

```
92 Вызывает WorldTransformBuffer.Release()
93 Вызывает PrevWorldTransformBuffer.Release()
94 Вызывает WorldInverseTransformBuffer.Release()
95 Вызывает PrevWorldInverseTransformBuffer.Release()
96 Вызывает BoundsBuffer.Release()
```

<a id="sym-224010"></a>

## FNDIGeometryCollectionData::Release

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 103 · function

```
void FNDIGeometryCollectionData::Release()
```

AST · строки 103–115

```
105 Если (AssetBuffer)
107   Вызывает ENQUEUE_RENDER_COMMAND(DeleteResource)( [ParamPointerToRelease = AssetBuffer](FRHICommandListImmediate& RHICmdList) { ParamPointerToRelease->ReleaseResource(); delete ParamPointerToRelease; })
113   Записывает в AssetBuffer значение nullptr
```

<a id="sym-224011"></a>

## FNDIGeometryCollectionData::Release::__anonfb6287240102

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 109 · function

```
FNDIGeometryCollectionData::Release::__anonfb6287240102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [ParamPointerToRelease = AssetBuffer]
110 Вызывает ParamPointerToRelease->ReleaseResource()
111 Операция — delete ParamPointerToRelease
```

<a id="sym-224012"></a>

## FNDIGeometryCollectionData::Init

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 117 · function

```
void FNDIGeometryCollectionData::Init(UNiagaraDataInterfaceGeometryCollection * Interface,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 117–184

```
119 Записывает в AssetBuffer значение nullptr
121 Если (Interface && SystemInstance)
123   Если (const UGeometryCollection* GeometryCollection = ResolvedSource.GetGeometryCollection())
125     Объявляет — const TSharedPtr<FGeometryCollection> Collection = GeometryCollection->GetGeometryCollection();
126     Объявляет — const TManagedArray<FBox>& BoundingBoxes = Collection->BoundingBox;
127     Объявляет — const TManagedArray<int32>& TransformIndexArray = Collection->TransformIndex;
129     Объявляет — int NumPieces = 0;
130     Цикл — for (int i = 0; i < BoundingBoxes.Num(); ++i)
132       Объявляет — int32 CurrTransformIndex = TransformIndexArray[i];
134       Если (Interface->bIncludeIntermediateBones || Collection->Children[CurrTransformIndex].Num() == 0)
136         Операция — NumPieces++
140     Записывает в AssetArrays значение new FNDIGeometryCollectionArrays()
141     Вызывает AssetArrays->Resize(NumPieces)
143     Записывает в AssetBuffer значение new FNDIGeometryCollectionBuffer()
144     Вызывает AssetBuffer->SetNumPieces(NumPieces)
145     Вызывает BeginInitResource(AssetBuffer)
147     Объявляет — FVector Origin(ForceInitToZero);
148     Объявляет — FVector Extents(ForceInitToZero);
149     Если (ResolvedSource.Component.IsValid())
151       Вызывает ResolvedSource.Component->Bounds.GetBox().GetCenterAndExtents(Origin, Extents)
154     Объявляет — FNiagaraLWCConverter LwcConverter = SystemInstance->GetLWCConverter();
155     Записывает в BoundsOrigin значение LwcConverter.ConvertWorldToSimulationVector(Origin)
156     Записывает в BoundsExtent значение static_cast<FVector3f>(Extents)
158     Объявляет — int PieceIndex = 0;
159     Цикл — for (int i = 0; i < BoundingBoxes.Num(); ++i)
161       Объявляет — int32 CurrTransformIndex = TransformIndexArray[i];
163       Если (Interface->bIncludeIntermediateBones || Collection->Children[CurrTransformIndex].Num() == 0)
165         Объявляет — FBox CurrBox = BoundingBoxes[i];
166         Объявляет — FVector3f BoxSize = FVector3f(CurrBox.Max - CurrBox.Min);
167         Записывает в AssetArrays->BoundsBuffer[PieceIndex] значение FVector4f(BoxSize.X, BoxSize.Y, BoxSize.Z, 0)
169         Операция — PieceIndex++
173   Иначе
175     Записывает в AssetArrays значение new FNDIGeometryCollectionArrays()
176     Вызывает AssetArrays->Resize(1)
178     Записывает в AssetBuffer значение new FNDIGeometryCollectionBuffer()
179     Вызывает AssetBuffer->SetNumPieces(1)
180     Вызывает BeginInitResource(AssetBuffer)
```

<a id="sym-224013"></a>

## FNDIGeometryCollectionData::Update

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 186 · function

```
void FNDIGeometryCollectionData::Update(UNiagaraDataInterfaceGeometryCollection * Interface,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 186–280

```
188 Если (Interface && SystemInstance)
190   Записывает в TickingGroup значение ComputeTickingGroup()
192   Если (const UGeometryCollection* GeoCollection = ResolvedSource.GetGeometryCollection())
194     Записывает в RootTransform значение ResolvedSource.GetComponentRootTransform(SystemInstance)
196     Объявляет — const TSharedPtr<FGeometryCollection> Collection = GeoCollection->GetGeometryCollection();
197     Объявляет — const TManagedArray<FBox>& BoundingBoxes = Collection->BoundingBox;
198     Объявляет — const TManagedArray<int32>& TransformIndexArray = Collection->TransformIndex;
200     Объявляет — int NumPieces = 0;
201     Цикл — for (int i = 0; i < BoundingBoxes.Num(); ++i)
203       Объявляет — int32 CurrTransformIndex = TransformIndexArray[i];
205       Если (Interface->bIncludeIntermediateBones || Collection->Children[CurrTransformIndex].Num() == 0)
207         Операция — NumPieces++
211     Если (NumPieces != AssetArrays->BoundsBuffer.Num())
213       Вызывает Init(Interface, SystemInstance)
214       Записывает в bNeedsRenderUpdate значение true
215       Записывает в AssetArrays->ComponentRestTransformBuffer значение ResolvedSource.GetLocalRestTransforms()
217     Иначе
219       Объявляет — TArray<FTransform> NewTransforms = ResolvedSource.GetLocalRestTransforms();
220       Объявляет — int32 TransformCount = NewTransforms.Num();
221       Если (TransformCount != AssetArrays->ComponentRestTransformBuffer.Num() || FMemory::Memcmp(NewTransforms.GetData(), AssetArrays->ComponentRestTransformBuffer.GetData(), TransformCount * sizeof(FTransform)) != 0)
224         Записывает в AssetArrays->ComponentRestTransformBuffer значение MoveTemp(NewTransforms)
225         Записывает в bNeedsRenderUpdate значение true
229     Объявляет — FVector Origin(ForceInitToZero);
230     Объявляет — FVector Extents(ForceInitToZero);
231     Если (ResolvedSource.Component.IsValid())
233       Вызывает ResolvedSource.Component->Bounds.GetBox().GetCenterAndExtents(Origin, Extents)
235     Иначе
238       Записывает в Extents значение FVector::OneVector * UE_FLOAT_HUGE_DISTANCE
241     Объявляет — FNiagaraLWCConverter LwcConverter = SystemInstance->GetLWCConverter();
242     Записывает в BoundsOrigin значение LwcConverter.ConvertWorldToSimulationVector(Origin)
243     Записывает в BoundsExtent значение static_cast<FVector3f>(Extents)
245     Объявляет — int PieceIndex = 0;
246     Цикл — for (int i = 0; i < BoundingBoxes.Num(); ++i)
248       Объявляет — int32 CurrTransformIndex = TransformIndexArray[i];
249       Если (Interface->bIncludeIntermediateBones || Collection->Children[CurrTransformIndex].Num() == 0)
251         Вызывает ensureMsgf(AssetArrays->ComponentRestTransformBuffer.IsValidIndex(CurrTransformIndex), TEXT("The local rest transforms and the indices for the transform mapping should always match."))
252         Записывает в AssetArrays->ElementIndexToTransformBufferMapping[PieceIndex] значение CurrTransformIndex
254         Объявляет — int32 TransformIndex = 3 * PieceIndex;
255         Записывает в AssetArrays->PrevWorldInverseTransformBuffer[TransformIndex] значение AssetArrays->WorldInverseTransformBuffer[TransformIndex]
256         Записывает в AssetArrays->PrevWorldInverseTransformBuffer[TransformIndex + 1] значение AssetArrays->WorldInverseTransformBuffer[TransformIndex + 1]
257         Записывает в AssetArrays->PrevWorldInverseTransformBuffer[TransformIndex + 2] значение AssetArrays->WorldInverseTransformBuffer[TransformIndex + 2]
259         Записывает в AssetArrays->PrevWorldTransformBuffer[TransformIndex] значение AssetArrays->WorldTransformBuffer[TransformIndex]
260         Записывает в AssetArrays->PrevWorldTransformBuffer[TransformIndex + 1] значение AssetArrays->WorldTransformBuffer[TransformIndex + 1]
261         Записывает в AssetArrays->PrevWorldTransformBuffer[TransformIndex + 2] значение AssetArrays->WorldTransformBuffer[TransformIndex + 2]
263         Объявляет — FBox CurrBox = BoundingBoxes[i];
266         Объявляет — FVector LocalTranslation = (CurrBox.Max + CurrBox.Min) * .5;
267         Объявляет — FTransform LocalOffset(LocalTranslation);
269         Объявляет — const FTransform3f CurrTransform(LocalOffset * ResolvedSource.GetComponentSpaceTransform(CurrTransformIndex) * RootTransform);
270         Вызывает CurrTransform.ToMatrixWithScale().To3x4MatrixTranspose(&AssetArrays->WorldTransformBuffer[TransformIndex].X)
272         Объявляет — const FTransform3f CurrInverse = CurrTransform.Inverse();
273         Вызывает CurrInverse.ToMatrixWithScale().To3x4MatrixTranspose(&AssetArrays->WorldInverseTransformBuffer[TransformIndex].X)
275         Операция — PieceIndex++
```

<a id="sym-224014"></a>

## FNDIGeometryCollectionData::ComputeTickingGroup

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 282 · function

```
ETickingGroup FNDIGeometryCollectionData::ComputeTickingGroup()
```

AST · строки 282–286

```
284 Записывает в TickingGroup значение NiagaraFirstTickGroup
285 Возвращает TickingGroup
```

<a id="sym-224015"></a>

## FResolvedNiagaraGeometryCollection::GetGeometryCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 288 · function

```
const UGeometryCollection * FResolvedNiagaraGeometryCollection::GetGeometryCollection() const
```

AST · строки 288–299

```
290 Если (Collection.IsValid())
292   Возвращает Collection.Get()
294 Если (Component.IsValid())
296   Возвращает Component->GetRestCollection()
298 Возвращает nullptr
```

<a id="sym-224016"></a>

## FResolvedNiagaraGeometryCollection::GetComponentRootTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 301 · function

```
FTransform FResolvedNiagaraGeometryCollection::GetComponentRootTransform(FNiagaraSystemInstance * SystemInstance) const
```

AST · строки 301–310

```
303 Объявляет — FTransform ComponentTransform = FTransform::Identity;
304 Если (Component.IsValid())
306   Записывает в ComponentTransform значение Component->GetComponentTransform()
308 Вызывает ComponentTransform.AddToTranslation(FVector(SystemInstance->GetLWCTile()) * -FLargeWorldRenderScalar::GetTileSize())
309 Возвращает ComponentTransform
```

<a id="sym-224017"></a>

## FResolvedNiagaraGeometryCollection::GetComponentSpaceTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 312 · function

```
FTransform FResolvedNiagaraGeometryCollection::GetComponentSpaceTransform(int32 TransformIndex) const
```

AST · строки 312–323

```
314 Если (Component.IsValid())
316   Объявляет — const TArray<FTransform3f>& ComponentSpaceTransforms = Component->GetComponentSpaceTransforms3f();
317   Если (ComponentSpaceTransforms.IsValidIndex(TransformIndex))
319     Возвращает FTransform(ComponentSpaceTransforms[TransformIndex])
322 Возвращает FTransform()
```

<a id="sym-224018"></a>

## FResolvedNiagaraGeometryCollection::GetLocalRestTransforms

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 325 · function

```
TArray<FTransform> FResolvedNiagaraGeometryCollection::GetLocalRestTransforms() const
```

AST · строки 325–339

```
327 Если (Component.IsValid())
329   Возвращает Component->GetLocalRestTransforms()
331 Если (Collection.IsValid())
333   Объявляет — TArray<FTransform> InitialLocalTransforms;
334   Объявляет — const FGeometryCollection& RestGeometryCollection = *Collection->GetGeometryCollection();
335   Вызывает GeometryCollectionAlgo::GlobalMatrices(RestGeometryCollection.Transform, RestGeometryCollection.Parent, InitialLocalTransforms)
336   Возвращает InitialLocalTransforms
338 Возвращает TArray<FTransform>()
```

<a id="sym-224019"></a>

## FNDIGeometryCollectionProxy::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 343 · function

```
void FNDIGeometryCollectionProxy::ConsumePerInstanceDataFromGameThread(void * DataFromGameThread,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 343–358

```
345 Вызывает check(IsInRenderingThread())
347 Объявляет — FNDIGeometryCollectionData* SourceData = static_cast<FNDIGeometryCollectionData*>(DataFromGameThread);
348 Объявляет — FNDIGeometryCollectionData& TargetData = SystemInstancesToProxyData.FindOrAdd(Instance);
350 Записывает в TargetData.AssetBuffer значение SourceData->AssetBuffer
351 Записывает в TargetData.AssetArrays значение SourceData->AssetArrays
352 Записывает в TargetData.TickingGroup значение SourceData->TickingGroup
353 Записывает в TargetData.RootTransform значение SourceData->RootTransform
354 Записывает в TargetData.BoundsOrigin значение SourceData->BoundsOrigin
355 Записывает в TargetData.BoundsExtent значение SourceData->BoundsExtent
357 Вызывает SourceData->~FNDIGeometryCollectionData()
```

<a id="sym-224020"></a>

## FNDIGeometryCollectionProxy::InitializePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 360 · function

```
void FNDIGeometryCollectionProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 360–366

```
362 Вызывает check(IsInRenderingThread())
363 Вызывает check(!SystemInstancesToProxyData.Contains(SystemInstance))
365 Вызывает SystemInstancesToProxyData.Add(SystemInstance)
```

<a id="sym-224021"></a>

## FNDIGeometryCollectionProxy::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 368 · function

```
void FNDIGeometryCollectionProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 368–373

```
370 Вызывает check(IsInRenderingThread())
372 Вызывает SystemInstancesToProxyData.Remove(SystemInstance)
```

<a id="sym-224022"></a>

## FNDIGeometryCollectionProxy::PreStage

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 375 · function

```
void FNDIGeometryCollectionProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 375–421

```
377 Вызывает check(SystemInstancesToProxyData.Contains(Context.GetSystemInstanceID()))
379 Объявляет — FNDIGeometryCollectionData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
380 Если (ProxyData != nullptr && ProxyData->AssetBuffer)
382   Если (Context.GetSimStageData().bFirstStage)
384     Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
387     Вызывает NDIGeometryCollectionLocal::UpdateInternalBuffer<FVector4f>(RHICmdList, ProxyData->AssetArrays->WorldTransformBuffer, ProxyData->AssetBuffer->WorldTransformBuffer)
388     Вызывает NDIGeometryCollectionLocal::UpdateInternalBuffer<FVector4f>(RHICmdList, ProxyData->AssetArrays->PrevWorldTransformBuffer, ProxyData->AssetBuffer->PrevWorldTransformBuffer)
389     Вызывает NDIGeometryCollectionLocal::UpdateInternalBuffer<FVector4f>(RHICmdList, ProxyData->AssetArrays->WorldInverseTransformBuffer, ProxyData->AssetBuffer->WorldInverseTransformBuffer)
390     Вызывает NDIGeometryCollectionLocal::UpdateInternalBuffer<FVector4f>(RHICmdList, ProxyData->AssetArrays->PrevWorldInverseTransformBuffer, ProxyData->AssetBuffer->PrevWorldInverseTransformBuffer)
391     Вызывает NDIGeometryCollectionLocal::UpdateInternalBuffer<FVector4f>(RHICmdList, ProxyData->AssetArrays->BoundsBuffer, ProxyData->AssetBuffer->BoundsBuffer)
394     Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
395     Объявляет — TArray<uint8>& DataToUpload = ProxyData->AssetBuffer->DataToUpload;
396     Если (DataToUpload.IsEmpty() && !ProxyData->AssetBuffer->ComponentRestTransformBuffer.IsValid())
399       Вызывает DataToUpload.SetNumZeroed(12)
402     Если (!DataToUpload.IsEmpty())
404       Объявляет — const uint64 InitialDataSize = DataToUpload.Num() * DataToUpload.GetTypeSize();
405       Объявляет — const uint64 BufferSize = Align(InitialDataSize, 16);
407       Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressDesc(BufferSize);
408       Вызывает ResizeBufferIfNeeded(GraphBuilder, ProxyData->AssetBuffer->ComponentRestTransformBuffer, BufferDesc, TEXT("NiagaraGeometryCollection"))
410       Вызывает GraphBuilder.QueueBufferUpload( GraphBuilder.RegisterExternalBuffer(ProxyData->AssetBuffer->ComponentRestTransformBuffer), DataToUpload.GetData(), InitialDataSize, ERDGInitialDataFlags::None )
417       Вызывает DataToUpload.Empty()
```

<a id="sym-224023"></a>

## UNiagaraDataInterfaceGeometryCollection::UNiagaraDataInterfaceGeometryCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 425 · function

```
UNiagaraDataInterfaceGeometryCollection::UNiagaraDataInterfaceGeometryCollection(FObjectInitializer const & ObjectInitializer)
```

AST · строки 425–429

```
426 Инициализирует — : Super(ObjectInitializer)
428 Вызывает Proxy.Reset(new FNDIGeometryCollectionProxy())
```

<a id="sym-224024"></a>

## UNiagaraDataInterfaceGeometryCollection::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 431 · function

```
bool UNiagaraDataInterfaceGeometryCollection::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 431–440

```
433 Объявляет — FNDIGeometryCollectionData* InstanceData = new (PerInstanceData) FNDIGeometryCollectionData();
435 Вызывает check(InstanceData)
436 Вызывает ResolveGeometryCollection(SystemInstance, InstanceData)
437 Вызывает InstanceData->Init(this, SystemInstance)
439 Возвращает true
```

<a id="sym-224025"></a>

## UNiagaraDataInterfaceGeometryCollection::CalculateTickGroup

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 442 · function

```
ETickingGroup UNiagaraDataInterfaceGeometryCollection::CalculateTickGroup(const void * PerInstanceData) const
```

AST · строки 442–449

```
444 Если (const FNDIGeometryCollectionData* InstanceData = static_cast<const FNDIGeometryCollectionData*>(PerInstanceData))
446   Возвращает InstanceData->TickingGroup
448 Возвращает NiagaraFirstTickGroup
```

<a id="sym-224026"></a>

## UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 451 · function

```
void UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 451–471

```
453 Объявляет — FNDIGeometryCollectionData* InstanceData = static_cast<FNDIGeometryCollectionData*>(PerInstanceData);
455 Вызывает InstanceData->Release()
456 Вызывает InstanceData->~FNDIGeometryCollectionData()
458 Объявляет — FNDIGeometryCollectionProxy* ThisProxy = GetProxyAs<FNDIGeometryCollectionProxy>();
459 Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraDIDestroyInstanceData) ( [ThisProxy, InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { FNDIGeometryCollectionData* ProxyData = ThisProxy->SystemInstancesToProxyData.Find(InstanceID); if (ProxyData != nullptr && ProxyData->AssetArrays) { ThisProxy->SystemInstancesToProxyData.Remove(InstanceID); delete ProxyData->AssetArrays; } } )
```

<a id="sym-224027"></a>

## UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData::__anonfb6287240202

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 461 · function

```
UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData::__anonfb6287240202(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 461–469

```
460 Захват лямбды — [ThisProxy, InstanceID = SystemInstance->GetId()]
462 Объявляет — FNDIGeometryCollectionData* ProxyData = ThisProxy->SystemInstancesToProxyData.Find(InstanceID);
464 Если (ProxyData != nullptr && ProxyData->AssetArrays)
466   Вызывает ThisProxy->SystemInstancesToProxyData.Remove(InstanceID)
467   Операция — delete ProxyData->AssetArrays
```

<a id="sym-224028"></a>

## UNiagaraDataInterfaceGeometryCollection::PerInstanceTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 473 · function

```
bool UNiagaraDataInterfaceGeometryCollection::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float InDeltaSeconds)
```

AST · строки 473–482

```
475 Объявляет — FNDIGeometryCollectionData* InstanceData = static_cast<FNDIGeometryCollectionData*>(PerInstanceData);
476 Вызывает ResolveGeometryCollection(SystemInstance, InstanceData)
477 Если (InstanceData && InstanceData->AssetBuffer && SystemInstance)
479   Вызывает InstanceData->Update(this, SystemInstance)
481 Возвращает false
```

<a id="sym-224029"></a>

## UNiagaraDataInterfaceGeometryCollection::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 484 · function

```
bool UNiagaraDataInterfaceGeometryCollection::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 484–504

```
486 Если (!Super::CopyToInternal(Destination))
488   Возвращает false
491 Объявляет — UNiagaraDataInterfaceGeometryCollection* OtherTyped = CastChecked<UNiagaraDataInterfaceGeometryCollection>(Destination);
493 Записывает в OtherTyped->SourceMode значение SourceMode
494 Ветка препроцессора — #if WITH_EDITORONLY_DATA
495   Записывает в OtherTyped->PreviewCollection значение PreviewCollection
497 Записывает в OtherTyped->DefaultGeometryCollection значение DefaultGeometryCollection
498 Записывает в OtherTyped->GeometryCollectionActor значение GeometryCollectionActor
499 Записывает в OtherTyped->SourceComponent значение SourceComponent
500 Записывает в OtherTyped->GeometryCollectionUserParameter значение GeometryCollectionUserParameter
501 Записывает в OtherTyped->bIncludeIntermediateBones значение bIncludeIntermediateBones
503 Возвращает true
```

<a id="sym-224030"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 506 · function

```
void UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollection(FNiagaraSystemInstance * SystemInstance,FNDIGeometryCollectionData * InstanceData)
```

AST · строки 506–550

```
508 Объявляет — FNiagaraParameterDirectBinding<UObject*> CollectionParameterBinding;
509 Вызывает CollectionParameterBinding.Init(SystemInstance->GetInstanceParameters(), GeometryCollectionUserParameter.Parameter)
510 Объявляет — UObject* UserParameter = CollectionParameterBinding.GetValue();
512 Записывает в InstanceData->ResolvedSource значение FResolvedNiagaraGeometryCollection()
514 Выбор ветви — switch (SourceMode)
516   Ветка ENDIGeometryCollection_SourceMode::Source
517     Вызывает ResolveGeometryCollectionFromDirectSource(InstanceData->ResolvedSource)
518     Выходит из ближайшего цикла или switch — break;
519   Ветка ENDIGeometryCollection_SourceMode::AttachParent
520     Вызывает ResolveGeometryCollectionFromAttachParent(SystemInstance, InstanceData->ResolvedSource)
521     Выходит из ближайшего цикла или switch — break;
522   Ветка ENDIGeometryCollection_SourceMode::DefaultCollectionOnly
523     Вызывает ResolveGeometryCollectionFromDefaultCollection(InstanceData->ResolvedSource)
524     Выходит из ближайшего цикла или switch — break;
525   Ветка ENDIGeometryCollection_SourceMode::ParameterBinding
526     Вызывает ResolveGeometryCollectionFromParameterBinding(UserParameter, InstanceData->ResolvedSource)
527     Выходит из ближайшего цикла или switch — break;
528   Ветка ENDIGeometryCollection_SourceMode::Default
529   Ветка default
530     Если (!ResolveGeometryCollectionFromDirectSource(InstanceData->ResolvedSource))
532       Если (!ResolveGeometryCollectionFromParameterBinding(UserParameter, InstanceData->ResolvedSource))
534         Если (!ResolveGeometryCollectionFromAttachParent(SystemInstance, InstanceData->ResolvedSource))
536           Вызывает ResolveGeometryCollectionFromDefaultCollection(InstanceData->ResolvedSource)
540     Выходит из ближайшего цикла или switch — break;
543 Ветка препроцессора — #if WITH_EDITORONLY_DATA
544   Если (!InstanceData->ResolvedSource.Collection.IsValid() && !InstanceData->ResolvedSource.Component.IsValid() && (!SystemInstance || !SystemInstance->GetWorld()->IsGameWorld()))
547     Записывает в InstanceData->ResolvedSource.Collection значение PreviewCollection.LoadSynchronous()
```

<a id="sym-224031"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDirectSource

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 552 · function

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDirectSource(FResolvedNiagaraGeometryCollection & ResolvedSource)
```

AST · строки 552–564

```
554 Если (::IsValid(SourceComponent))
556   Записывает в ResolvedSource.Component значение SourceComponent
557   Возвращает true
559 Если (GeometryCollectionActor.Get())
561   Записывает в ResolvedSource.Component значение GeometryCollectionActor->GetGeometryCollectionComponent()
563 Возвращает false
```

<a id="sym-224032"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromAttachParent

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 566 · function

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromAttachParent(FNiagaraSystemInstance * SystemInstance,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

AST · строки 566–591

```
568 Если (USceneComponent* AttachComponent = SystemInstance->GetAttachComponent())
571   Цикл — for (USceneComponent* Curr = AttachComponent; Curr; Curr = Curr->GetAttachParent())
573     Объявляет — UGeometryCollectionComponent* ParentComp = Cast<UGeometryCollectionComponent>(Curr);
574     Если (::IsValid(ParentComp))
576       Записывает в ResolvedSource.Component значение ParentComp
577       Возвращает true
582   Объявляет — UGeometryCollectionComponent* OuterComp = AttachComponent->GetTypedOuter<UGeometryCollectionComponent>();
583   Если (::IsValid(OuterComp))
585     Записывает в ResolvedSource.Component значение OuterComp
586     Возвращает true
588   Возвращает ResolveGeometryCollectionFromActor(AttachComponent->GetAttachmentRootActor(), ResolvedSource)
590 Возвращает false
```

<a id="sym-224033"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromActor

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 593 · function

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromActor(AActor * Actor,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

AST · строки 593–616

```
595 Если (Actor)
598   Если (AGeometryCollectionActor* GeoActor = Cast<AGeometryCollectionActor>(Actor))
600     Записывает в ResolvedSource.Component значение GeoActor->GetGeometryCollectionComponent()
601     Возвращает true
605   Перебор — for (UActorComponent* ActorComp : Actor->GetComponents())
607     Объявляет — UGeometryCollectionComponent* Comp = Cast<UGeometryCollectionComponent>(ActorComp);
608     Если (::IsValid(Comp))
610       Записывает в ResolvedSource.Component значение Comp
611       Возвращает true
615 Возвращает false
```

<a id="sym-224034"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDefaultCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 618 · function

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDefaultCollection(FResolvedNiagaraGeometryCollection & ResolvedSource)
```

AST · строки 618–622

```
620 Записывает в ResolvedSource.Collection значение DefaultGeometryCollection
621 Возвращает true
```

<a id="sym-224035"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromParameterBinding

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 624 · function

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromParameterBinding(UObject * ParameterBindingValue,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

AST · строки 624–645

```
626 Если (ParameterBindingValue == nullptr)
628   Возвращает false
630 Если (ResolveGeometryCollectionFromActor(Cast<AActor>(ParameterBindingValue), ResolvedSource))
632   Возвращает true
634 Если (UGeometryCollectionComponent* UserComponent = Cast<UGeometryCollectionComponent>(ParameterBindingValue))
636   Записывает в ResolvedSource.Component значение UserComponent
637   Возвращает true
639 Если (UGeometryCollection* UserCollection = Cast<UGeometryCollection>(ParameterBindingValue))
641   Записывает в ResolvedSource.Collection значение UserCollection
642   Возвращает true
644 Возвращает false
```

<a id="sym-224036"></a>

## UNiagaraDataInterfaceGeometryCollection::PerInstanceTickPostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 647 · function

```
bool UNiagaraDataInterfaceGeometryCollection::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

AST · строки 647–655

```
649 Объявляет — FNDIGeometryCollectionData* InstanceData = static_cast<FNDIGeometryCollectionData*>(PerInstanceData);
650 Если (InstanceData && InstanceData->bHasPendingComponentTransformUpdate && InstanceData->ResolvedSource.Component.IsValid())
652   Вызывает InstanceData->ResolvedSource.Component->SetLocalRestTransforms(InstanceData->AssetArrays->ComponentRestTransformBuffer, !bIncludeIntermediateBones)
654 Возвращает false
```

<a id="sym-224037"></a>

## UNiagaraDataInterfaceGeometryCollection::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 657 · function

```
bool UNiagaraDataInterfaceGeometryCollection::Equals(const UNiagaraDataInterface * Other) const
```

AST с фрагментами · строки 657–674

```
659 Если (!Super::Equals(Other))
661   Возвращает false
663 Объявляет — const UNiagaraDataInterfaceGeometryCollection* OtherTyped = CastChecked<const UNiagaraDataInterfaceGeometryCollection>(Other);
665 Фрагмент с неоднозначным синтаксисом — return OtherTyped->SourceMode == SourceMode &&
666 Ветка препроцессора — #if WITH_EDITORONLY_DATA
667   Операция — OtherTyped->PreviewCollection == PreviewCollection && #endif OtherTyped->DefaultGeometryCollection == DefaultGeometryCollection && OtherTyped->GeometryCollectionActor == GeometryCollectionActor && OtherTyped->SourceComponent == SourceComponent && OtherTyped->GeometryCollectionUserParameter == GeometryCollectionUserParameter && OtherTyped->bIncludeIntermediateBones == bIncludeIntermediateBones
```

<a id="sym-224038"></a>

## UNiagaraDataInterfaceGeometryCollection::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 676 · function

```
void UNiagaraDataInterfaceGeometryCollection::PostInitProperties()
```

AST · строки 676–685

```
678 Вызывает Super::PostInitProperties()
680 Если (HasAnyFlags(RF_ClassDefaultObject))
682   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
683   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-224039"></a>

## UNiagaraDataInterfaceGeometryCollection::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 689 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST с фрагментами · строки 689–805

```
692 Объявляет — FNiagaraFunctionSignature Sig;
693 Записывает в Sig.Name значение NDIGeometryCollectionLocal::GetClosestPointNoNormalName
694 Записывает в Sig.bSupportsCPU значение false
695 Записывает в Sig.bMemberFunction значение true
696 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
697 Записывает в Sig.Description значение LOCTEXT("SigNoNormalNameDescription", "Returns the closest point on the surface of the geometry collection.")
698 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
699 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
700 Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Delta Time")), LOCTEXT("ClosestPointNoNormal_DeltaTimeTooltip", "Current delta time to compute the returned velocity"))
701 Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Time Fraction")), LOCTEXT("ClosestPointNoNormal_TimeFractionTooltip", "Lerps the returned closest position between the current frame (1.0) and the previous frame (0.0)."))
702 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Closest Distance")))
703 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Closest Position")))
704 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Closest Velocity")))
705 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Element Index")))
706 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
708 Вызывает OutFunctions.Add(Sig)
712 Объявляет — FNiagaraFunctionSignature Sig;
713 Записывает в Sig.Name значение NDIGeometryCollectionLocal::GetNumElementsName
714 Записывает в Sig.bMemberFunction значение true
715 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
716 Записывает в Sig.Description значение LOCTEXT("SigNumElementsDescription", "Returns the numbers of elements in the geometry collection. Unless 'IncludeIntermediateBones' is set, this only counts leaf geometries.")
717 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
718 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
719 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
721 Вызывает OutFunctions.Add(Sig)
725 Объявляет — FNiagaraFunctionSignature Sig;
726 Записывает в Sig.Name значение NDIGeometryCollectionLocal::GetElementBoundsName
727 Записывает в Sig.bMemberFunction значение true
728 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
729 Записывает в Sig.Description значение LOCTEXT("GetElementBoundsNameDescription", "Returns the current bounding box and size for the given element. The values are relative to the geometry component root.")
730 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
731 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Element Index")))
732 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Bounding Box Center")))
733 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Bounding Box Size")))
734 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
736 Вызывает OutFunctions.Add(Sig)
740 Объявляет — FNiagaraFunctionSignature Sig;
741 Записывает в Sig.Name значение NDIGeometryCollectionLocal::GetTransformComponentName
742 Записывает в Sig.bMemberFunction значение true
743 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
744 Записывает в Sig.Description значение LOCTEXT("SigGetTransformComponentNameDescription", "Returns the transform for the given element index relative to the root of the geometry collection.")
745 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
746 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Element Index")))
747 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Translation")))
748 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
749 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
750 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
752 Вызывает OutFunctions.Add(Sig)
756 Объявляет — FNiagaraFunctionSignature Sig;
757 Записывает в Sig.Name значение NDIGeometryCollectionLocal::SetTransformComponentName
758 Записывает в Sig.bSupportsGPU значение false
759 Записывает в Sig.bMemberFunction значение true
760 Записывает в Sig.bRequiresExecPin значение true
761 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
762 Записывает в Sig.Description значение LOCTEXT("SigSetTransformComponentNameDescription", "Sets the transform for the given element index relative to the root of the geometry collection.")
763 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
764 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Element Index")))
765 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Translation")))
766 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
767 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
768 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
770 Вызывает OutFunctions.Add(Sig)
774 Объявляет — FNiagaraFunctionSignature Sig;
775 Записывает в Sig.Name значение NDIGeometryCollectionLocal::SetTransformWorldName
776 Записывает в Sig.bSupportsGPU значение false
777 Записывает в Sig.bMemberFunction значение true
778 Записывает в Sig.bRequiresExecPin значение true
779 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
780 Записывает в Sig.Description значение LOCTEXT("SigSetTransformWorldNameDescription", "Sets the transform for the given element index in world space.")
781 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
782 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Element Index")))
783 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
784 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
785 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
786 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
788 Вызывает OutFunctions.Add(Sig)
792 Объявляет — FNiagaraFunctionSignature Sig;
793 Записывает в Sig.Name значение NDIGeometryCollectionLocal::GetComponentWSTransformName
794 Записывает в Sig.bMemberFunction значение true
795 Записывает в Sig.FunctionVersion значение NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::LatestVersion
796 Записывает в Sig.Description значение LOCTEXT("SigGetActorTransformNameDescription", "Returns the transform for the geometry collection component (or its owning actor) in world space.")
797 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Geometry Collection DI")))
798 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
799 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
800 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
801 Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
803 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-224040"></a>

## UNiagaraDataInterfaceGeometryCollection::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 808 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 808–836

```
810 Объявляет — using namespace NDIGeometryCollectionLocal;
812 Если ( BindingInfo.Name == GetNumElementsName )
814   Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::GetNumGeometryElements)
816 Иначе
816   Если ( BindingInfo.Name == GetElementBoundsName )
818     Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::GetElementBounds)
820   Иначе
820     Если ( BindingInfo.Name == GetTransformComponentName )
822       Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::GetElementTransformCS)
824     Иначе
824       Если ( BindingInfo.Name == SetTransformComponentName )
826         Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::SetElementTransformCS)
828       Иначе
828         Если ( BindingInfo.Name == SetTransformWorldName )
830           Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::SetElementTransformWS)
832         Иначе
832           Если ( BindingInfo.Name == GetComponentWSTransformName )
834             Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceGeometryCollection::GetActorTransform)
```

<a id="sym-224041"></a>

## UNiagaraDataInterfaceGeometryCollection::GetNumGeometryElements

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 838 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetNumGeometryElements(FVectorVMExternalFunctionContext & Context)
```

AST · строки 838–847

```
840 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
841 Объявляет — FNDIOutputParam<int32> OutCount(Context);
843 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
845   Вызывает OutCount.SetAndAdvance(InstanceData.Get()->AssetArrays->NumPieces)
```

<a id="sym-224042"></a>

## UNiagaraDataInterfaceGeometryCollection::GetElementBounds

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 849 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetElementBounds(FVectorVMExternalFunctionContext & Context)
```

AST · строки 849–879

```
851 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
852 Объявляет — FNDIInputParam<int32> InElement(Context);
853 Объявляет — FNDIOutputParam<FVector3f> OutCenter(Context);
854 Объявляет — FNDIOutputParam<FVector3f> OutBoundingBoxSize(Context);
856 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
858   Объявляет — int32 ElementIndex = InElement.GetAndAdvance();
859   Объявляет — int32 TransformIndex = INDEX_NONE;
860   Если (InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping.IsValidIndex(ElementIndex))
862     Записывает в TransformIndex значение InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping[ElementIndex]
864   Если (InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer.IsValidIndex(TransformIndex))
866     Объявляет — const FTransform& Transform = InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex];
867     Объявляет — FVector3f Center(Transform.GetTranslation());
868     Объявляет — FVector4f BoundsExtent = InstanceData.Get()->AssetArrays->BoundsBuffer[ElementIndex];
870     Вызывает OutCenter.SetAndAdvance(Center)
871     Вызывает OutBoundingBoxSize.SetAndAdvance(FVector3f(BoundsExtent))
873   Иначе
875     Вызывает OutCenter.SetAndAdvance(FVector3f::ZeroVector)
876     Вызывает OutBoundingBoxSize.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-224043"></a>

## UNiagaraDataInterfaceGeometryCollection::GetElementTransformCS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 881 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetElementTransformCS(FVectorVMExternalFunctionContext & Context)
```

AST · строки 881–911

```
883 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
884 Объявляет — FNDIInputParam<int32> InElement(Context);
885 Объявляет — FNDIOutputParam<FVector3f> OutTranslation(Context);
886 Объявляет — FNDIOutputParam<FQuat4f> OutRotation(Context);
887 Объявляет — FNDIOutputParam<FVector3f> OutScale(Context);
889 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
891   Объявляет — int32 ElementIndex = InElement.GetAndAdvance();
892   Объявляет — int32 TransformIndex = INDEX_NONE;
893   Если (InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping.IsValidIndex(ElementIndex))
895     Записывает в TransformIndex значение InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping[ElementIndex]
897   Если (InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer.IsValidIndex(TransformIndex))
899     Объявляет — const FTransform& Transform = InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex];
900     Вызывает OutTranslation.SetAndAdvance(FVector3f(Transform.GetTranslation()))
901     Вызывает OutRotation.SetAndAdvance(FQuat4f(Transform.GetRotation().GetNormalized()))
902     Вызывает OutScale.SetAndAdvance(FVector3f(Transform.GetScale3D()))
904   Иначе
906     Вызывает OutTranslation.SetAndAdvance(FVector3f::ZeroVector)
907     Вызывает OutRotation.SetAndAdvance(FQuat4f::Identity)
908     Вызывает OutScale.SetAndAdvance(FVector3f::OneVector)
```

<a id="sym-224044"></a>

## UNiagaraDataInterfaceGeometryCollection::SetElementTransformWS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 913 · function

```
void UNiagaraDataInterfaceGeometryCollection::SetElementTransformWS(FVectorVMExternalFunctionContext & Context)
```

AST · строки 913–945

```
915 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
916 Объявляет — FNDIInputParam<int32> InElement(Context);
917 Объявляет — FNDIInputParam<FNiagaraPosition> InTranslation(Context);
918 Объявляет — FNDIInputParam<FQuat4f> InRotation(Context);
919 Объявляет — FNDIInputParam<FVector3f> InScale(Context);
921 Объявляет — const FTransform& InverseRootTransform = InstanceData.Get()->RootTransform.Inverse();
922 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
924   Объявляет — int32 ElementIndex = InElement.GetAndAdvance();
925   Объявляет — FVector Translation(InTranslation.GetAndAdvance());
926   Объявляет — FQuat Rotation(InRotation.GetAndAdvance());
927   Объявляет — FVector Scale(InScale.GetAndAdvance());
929   Если (InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping.IsValidIndex(ElementIndex))
931     Объявляет — int32 TransformIndex = InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping[ElementIndex];
932     Если (InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer.IsValidIndex(TransformIndex))
934       Объявляет — FTransform Transform(Rotation, Translation, Scale);
936       Обновляет Transform операцией *= с InverseRootTransform
937       Если (!Transform.Equals(InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex]))
939         Записывает в InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex] значение Transform
940         Записывает в InstanceData.Get()->bHasPendingComponentTransformUpdate значение true
```

<a id="sym-224045"></a>

## UNiagaraDataInterfaceGeometryCollection::SetElementTransformCS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 947 · function

```
void UNiagaraDataInterfaceGeometryCollection::SetElementTransformCS(FVectorVMExternalFunctionContext & Context)
```

AST · строки 947–977

```
949 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
950 Объявляет — FNDIInputParam<int32> InElement(Context);
951 Объявляет — FNDIInputParam<FVector3f> InTranslation(Context);
952 Объявляет — FNDIInputParam<FQuat4f> InRotation(Context);
953 Объявляет — FNDIInputParam<FVector3f> InScale(Context);
955 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
957   Объявляет — int32 ElementIndex = InElement.GetAndAdvance();
958   Объявляет — FVector Translation(InTranslation.GetAndAdvance());
959   Объявляет — FQuat Rotation(InRotation.GetAndAdvance());
960   Объявляет — FVector Scale(InScale.GetAndAdvance());
962   Если (InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping.IsValidIndex(ElementIndex))
964     Объявляет — int32 TransformIndex = InstanceData.Get()->AssetArrays->ElementIndexToTransformBufferMapping[ElementIndex];
965     Если (InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer.IsValidIndex(TransformIndex))
967       Объявляет — FTransform NewTransform(Rotation, Translation, Scale);
968       Объявляет — FTransform& CurrentTransform = InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex];
969       Если (!CurrentTransform.Equals(NewTransform))
971         Записывает в InstanceData.Get()->AssetArrays->ComponentRestTransformBuffer[TransformIndex] значение NewTransform
972         Записывает в InstanceData.Get()->bHasPendingComponentTransformUpdate значение true
```

<a id="sym-224046"></a>

## UNiagaraDataInterfaceGeometryCollection::GetActorTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 979 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetActorTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 979–997

```
981 Объявляет — VectorVM::FUserPtrHandler<FNDIGeometryCollectionData> InstanceData(Context);
982 Объявляет — FNDIOutputParam<FNiagaraPosition> OutPosition(Context);
983 Объявляет — FNDIOutputParam<FQuat4f> OutRotation(Context);
984 Объявляет — FNDIOutputParam<FVector3f> OutScale(Context);
986 Объявляет — const FTransform& Transform = InstanceData.Get()->RootTransform;
987 Объявляет — FNiagaraPosition Location(Transform.GetTranslation());
988 Объявляет — FQuat4f Rotation(Transform.GetRotation().GetNormalized());
989 Объявляет — FVector3f Scale(Transform.GetScale3D());
991 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
993   Вызывает OutPosition.SetAndAdvance(Location)
994   Вызывает OutRotation.SetAndAdvance(Rotation)
995   Вызывает OutScale.SetAndAdvance(Scale)
```

<a id="sym-224047"></a>

## UNiagaraDataInterfaceGeometryCollection::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1000 · function

```
bool UNiagaraDataInterfaceGeometryCollection::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 1000–1012

```
1002 Если (FunctionInfo.DefinitionName == NDIGeometryCollectionLocal::GetClosestPointNoNormalName || FunctionInfo.DefinitionName == NDIGeometryCollectionLocal::GetNumElementsName || FunctionInfo.DefinitionName == NDIGeometryCollectionLocal::GetComponentWSTransformName || FunctionInfo.DefinitionName == NDIGeometryCollectionLocal::GetElementBoundsName || FunctionInfo.DefinitionName == NDIGeometryCollectionLocal::GetTransformComponentName)
1008   Возвращает true
1011 Возвращает false
```

<a id="sym-224048"></a>

## UNiagaraDataInterfaceGeometryCollection::UpgradeFunctionCall

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1016 · function

```
bool UNiagaraDataInterfaceGeometryCollection::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 1016–1034

```
1019 Если (FunctionSignature.FunctionVersion < NDIGeometryCollectionLocal::FGeometryCollectionDIFunctionVersion::AddedElementIndexOutput)
1021   Объявляет — TArray<FNiagaraFunctionSignature> AllFunctions;
1022   Вызывает GetFunctionsInternal(AllFunctions)
1023   Перебор — for (const FNiagaraFunctionSignature& Sig : AllFunctions)
1025     Если (FunctionSignature.Name == Sig.Name && Sig.Name == NDIGeometryCollectionLocal::GetClosestPointNoNormalName)
1027       Записывает в FunctionSignature значение Sig
1028       Возвращает true
1033 Возвращает false
```

<a id="sym-224049"></a>

## UNiagaraDataInterfaceGeometryCollection::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1036 · function

```
bool UNiagaraDataInterfaceGeometryCollection::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 1036–1042

```
1038 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
1039 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIGeometryCollectionLocal::TemplateShaderFilePath)
1040 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<FShaderParameters>()
1041 Возвращает bSuccess
```

<a id="sym-224050"></a>

## UNiagaraDataInterfaceGeometryCollection::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1044 · function

```
void UNiagaraDataInterfaceGeometryCollection::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 1044–1048

```
1046 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
1047 Вызывает AppendTemplateHLSL(OutHLSL, NDIGeometryCollectionLocal::TemplateShaderFilePath, TemplateArgs)
```

<a id="sym-224051"></a>

## UNiagaraDataInterfaceGeometryCollection::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1051 · function

```
void UNiagaraDataInterfaceGeometryCollection::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 1051–1054

```
1053 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-224052"></a>

## UNiagaraDataInterfaceGeometryCollection::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1056 · function

```
void UNiagaraDataInterfaceGeometryCollection::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 1056–1080

```
1058 Объявляет — FNDIGeometryCollectionProxy& InterfaceProxy = Context.GetProxy<FNDIGeometryCollectionProxy>();
1059 Объявляет — FNDIGeometryCollectionData& ProxyData = InterfaceProxy.SystemInstancesToProxyData.FindChecked(Context.GetSystemInstanceID());
1061 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
1062 Записывает в ShaderParameters->BoundsMin значение ProxyData.BoundsOrigin - ProxyData.BoundsExtent
1063 Записывает в ShaderParameters->BoundsMax значение ProxyData.BoundsOrigin + ProxyData.BoundsExtent
1064 Записывает в ShaderParameters->NumPieces значение ProxyData.AssetBuffer->NumPieces
1065 Записывает в ShaderParameters->RootTransform_Translation значение FVector3f(ProxyData.RootTransform.GetTranslation())
1066 Записывает в ShaderParameters->RootTransform_Rotation значение FQuat4f(ProxyData.RootTransform.GetRotation())
1067 Записывает в ShaderParameters->RootTransform_Scale значение FVector3f(ProxyData.RootTransform.GetScale3D())
1068 Записывает в ShaderParameters->WorldTransformBuffer значение FNiagaraRenderer::GetSrvOrDefaultFloat4(ProxyData.AssetBuffer->WorldTransformBuffer.SRV)
1069 Записывает в ShaderParameters->PrevWorldTransformBuffer значение FNiagaraRenderer::GetSrvOrDefaultFloat4(ProxyData.AssetBuffer->PrevWorldTransformBuffer.SRV)
1070 Записывает в ShaderParameters->WorldInverseTransformBuffer значение FNiagaraRenderer::GetSrvOrDefaultFloat4(ProxyData.AssetBuffer->WorldInverseTransformBuffer.SRV)
1071 Записывает в ShaderParameters->PrevWorldInverseTransformBuffer значение FNiagaraRenderer::GetSrvOrDefaultFloat4(ProxyData.AssetBuffer->PrevWorldInverseTransformBuffer.SRV)
1072 Записывает в ShaderParameters->BoundsBuffer значение FNiagaraRenderer::GetSrvOrDefaultFloat4(ProxyData.AssetBuffer->BoundsBuffer.SRV)
1074 Если (ensure(ProxyData.AssetBuffer->ComponentRestTransformBuffer))
1076   Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
1077   Объявляет — FRDGBufferRef RDGBuffer = GraphBuilder.RegisterExternalBuffer(ProxyData.AssetBuffer->ComponentRestTransformBuffer);
1078   Записывает в ShaderParameters->ElementTransforms значение GraphBuilder.CreateSRV(RDGBuffer)
```

<a id="sym-224053"></a>

## UNiagaraDataInterfaceGeometryCollection::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceGeometryCollection.cpp, строка 1082 · function

```
void UNiagaraDataInterfaceGeometryCollection::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 1082–1122

```
1084 Объявляет — FNDIGeometryCollectionData* GameThreadData = static_cast<FNDIGeometryCollectionData*>(PerInstanceData);
1085 Объявляет — FNDIGeometryCollectionData* RenderThreadData = static_cast<FNDIGeometryCollectionData*>(DataForRenderThread);
1087 Если (GameThreadData && RenderThreadData)
1089   Записывает в RenderThreadData->AssetBuffer значение GameThreadData->AssetBuffer
1091   Записывает в RenderThreadData->AssetArrays значение new FNDIGeometryCollectionArrays()
1092   Вызывает RenderThreadData->AssetArrays->CopyFrom(GameThreadData->AssetArrays)
1093   Записывает в RenderThreadData->TickingGroup значение GameThreadData->TickingGroup
1094   Записывает в RenderThreadData->BoundsOrigin значение GameThreadData->BoundsOrigin
1095   Записывает в RenderThreadData->BoundsExtent значение GameThreadData->BoundsExtent
1096   Записывает в RenderThreadData->RootTransform значение GameThreadData->RootTransform
1098   Если (GameThreadData->bNeedsRenderUpdate)
1100     Записывает в GameThreadData->bNeedsRenderUpdate значение false
1102     Объявляет — constexpr int32 TransformGpuSize = 10 * 4;
1103     Объявляет — const int32 BufferSize = RenderThreadData->AssetArrays->ElementIndexToTransformBufferMapping.Num() * TransformGpuSize;
1104     Вызывает RenderThreadData->AssetBuffer->DataToUpload.SetNumUninitialized(BufferSize)
1105     Объявляет — float* OutFloats = reinterpret_cast<float*>(RenderThreadData->AssetBuffer->DataToUpload.GetData());
1106     Перебор — for (int32 Index : RenderThreadData->AssetArrays->ElementIndexToTransformBufferMapping)
1108       Объявляет — const FTransform& Transform = RenderThreadData->AssetArrays->ComponentRestTransformBuffer[Index];
1110       Объявляет — const FVector3f Translation(Transform.GetTranslation());
1111       Объявляет — const FQuat4f Rotation(Transform.GetRotation());
1112       Объявляет — const FVector3f Scale(Transform.GetScale3D());
1114       Вызывает FMemory::Memcpy(&OutFloats[0], &Translation, sizeof(FVector3f))
1115       Вызывает FMemory::Memcpy(&OutFloats[3], &Rotation, sizeof(FQuat4f))
1116       Вызывает FMemory::Memcpy(&OutFloats[7], &Scale, sizeof(FVector3f))
1117       Обновляет OutFloats операцией += с 10
1121 Вызывает check(Proxy)
```

<a id="sym-224054"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPhysicsField,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-224055"></a>

## NDIPhysicsFieldLocal::SHADER_PARAMETER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 34 · prototype

```
FShaderInstanceParameters, NDIPhysicsFieldLocal::SHADER_PARAMETER(int,bClipmapAvailable)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-224056"></a>

## FNDIPhysicsFieldData::Release

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 66 · function

```
void FNDIPhysicsFieldData::Release()
```

AST · строки 66–70

```
68 Записывает в FieldResource значение nullptr
69 Вызывает FieldCommands.Empty()
```

<a id="sym-224057"></a>

## FNDIPhysicsFieldData::Init

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 72 · function

```
void FNDIPhysicsFieldData::Init(FNiagaraSystemInstance * SystemInstance)
```

AST · строки 72–90

```
74 Вызывает Release()
75 Если (SystemInstance != nullptr)
77   Объявляет — UWorld* World = SystemInstance->GetWorld();
78   Если (World)
80     Записывает в TimeSeconds значение World->GetTimeSeconds()
82     Объявляет — UPhysicsFieldComponent* FieldComponent = World->PhysicsField;
83     Если (FieldComponent && FieldComponent->FieldInstance && FieldComponent->FieldInstance->FieldResource)
85       Записывает в FieldResource значение FieldComponent->FieldInstance->FieldResource
88   Записывает в LWCConverter значение SystemInstance->GetLWCConverter()
```

<a id="sym-224058"></a>

## FNDIPhysicsFieldData::Update

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 92 · function

```
void FNDIPhysicsFieldData::Update(FNiagaraSystemInstance * SystemInstance)
```

AST · строки 92–108

```
94 Если (SystemInstance != nullptr)
96   Объявляет — UWorld* World = SystemInstance->GetWorld();
97   Если (World)
99     Записывает в TimeSeconds значение World->GetTimeSeconds()
101     Объявляет — UPhysicsFieldComponent* FieldComponent = World->PhysicsField;
102     Если (FieldComponent && FieldComponent->FieldInstance)
104       Записывает в FieldCommands значение FieldComponent->FieldInstance->FieldCommands
```

<a id="sym-224059"></a>

## FNDIPhysicsFieldProxy::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 112 · function

```
void FNDIPhysicsFieldProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 112–124

```
114 Объявляет — FNDIFieldRenderData* SourceData = static_cast<FNDIFieldRenderData*>(PerInstanceData);
115 Объявляет — FNDIFieldRenderData* TargetData = &(SystemInstancesToProxyData.FindOrAdd(Instance));
117 Вызывает ensure(TargetData)
118 Если (TargetData && SourceData && SourceData->FieldResource)
120   Записывает в TargetData->FieldResource значение SourceData->FieldResource
121   Записывает в TargetData->TimeSeconds значение SourceData->TimeSeconds
123 Вызывает SourceData->~FNDIFieldRenderData()
```

<a id="sym-224060"></a>

## FNDIPhysicsFieldProxy::InitializePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 126 · function

```
void FNDIPhysicsFieldProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 126–130

```
128 Вызывает check(IsInRenderingThread())
129 Вызывает SystemInstancesToProxyData.Add(SystemInstance)
```

<a id="sym-224061"></a>

## FNDIPhysicsFieldProxy::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 132 · function

```
void FNDIPhysicsFieldProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 132–136

```
134 Вызывает check(IsInRenderingThread())
135 Вызывает SystemInstancesToProxyData.Remove(SystemInstance)
```

<a id="sym-224062"></a>

## UNiagaraDataInterfacePhysicsField::UNiagaraDataInterfacePhysicsField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 140 · function

```
UNiagaraDataInterfacePhysicsField::UNiagaraDataInterfacePhysicsField()
```

AST · строки 140–143

```
142 Вызывает Proxy.Reset(new FNDIPhysicsFieldProxy())
```

<a id="sym-224063"></a>

## UNiagaraDataInterfacePhysicsField::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 145 · function

```
bool UNiagaraDataInterfacePhysicsField::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 145–156

```
147 Объявляет — FNDIPhysicsFieldData* InstanceData = new (PerInstanceData) FNDIPhysicsFieldData();
149 Вызывает check(InstanceData)
150 Если (SystemInstance)
152   Вызывает InstanceData->Init(SystemInstance)
155 Возвращает true
```

<a id="sym-224064"></a>

## UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 158 · function

```
void UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 158–172

```
160 Объявляет — FNDIPhysicsFieldData* InstanceData = static_cast<FNDIPhysicsFieldData*>(PerInstanceData);
162 Вызывает InstanceData->Release()
163 Вызывает InstanceData->~FNDIPhysicsFieldData()
165 Объявляет — FNDIPhysicsFieldProxy* ThisProxy = GetProxyAs<FNDIPhysicsFieldProxy>();
166 Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraDIDestroyInstanceData) ( [ThisProxy, InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { ThisProxy->SystemInstancesToProxyData.Remove(InstanceID); } )
```

<a id="sym-224065"></a>

## UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData::__anon9772b2130102

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 168 · function

```
UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData::__anon9772b2130102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [ThisProxy, InstanceID = SystemInstance->GetId()]
169 Вызывает ThisProxy->SystemInstancesToProxyData.Remove(InstanceID)
```

<a id="sym-224066"></a>

## UNiagaraDataInterfacePhysicsField::PerInstanceTickPostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 174 · function

```
bool UNiagaraDataInterfacePhysicsField::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float InDeltaSeconds)
```

AST · строки 174–182

```
176 Объявляет — FNDIPhysicsFieldData* InstanceData = static_cast<FNDIPhysicsFieldData*>(PerInstanceData);
177 Если (InstanceData && SystemInstance)
179   Вызывает InstanceData->Update(SystemInstance)
181 Возвращает false
```

<a id="sym-224067"></a>

## UNiagaraDataInterfacePhysicsField::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 184 · function

```
bool UNiagaraDataInterfacePhysicsField::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 184–192

```
186 Если (!Super::CopyToInternal(Destination))
188   Возвращает false
191 Возвращает true
```

<a id="sym-224068"></a>

## UNiagaraDataInterfacePhysicsField::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 194 · function

```
bool UNiagaraDataInterfacePhysicsField::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 194–201

```
196 Если (!Super::Equals(Other))
198   Возвращает false
200 Возвращает true
```

<a id="sym-224069"></a>

## UNiagaraDataInterfacePhysicsField::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 203 · function

```
void UNiagaraDataInterfacePhysicsField::PostInitProperties()
```

AST · строки 203–222

```
205 Вызывает Super::PostInitProperties()
207 Если (HasAnyFlags(RF_ClassDefaultObject))
209   Объявляет — ENiagaraTypeRegistryFlags DIFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
212   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), DIFlags)
214   Объявляет — ENiagaraTypeRegistryFlags FieldFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
218   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<EFieldVectorType>()), FieldFlags)
219   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<EFieldScalarType>()), FieldFlags)
220   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<EFieldIntegerType>()), FieldFlags)
```

<a id="sym-224070"></a>

## UNiagaraDataInterfacePhysicsField::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 225 · function

```
void UNiagaraDataInterfacePhysicsField::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 225–322

```
227 Объявляет — using namespace NDIPhysicsFieldLocal;
230 Объявляет — FNiagaraFunctionSignature Sig;
231 Записывает в Sig.Name значение SamplePhysicsVectorFieldName
232 Записывает в Sig.bMemberFunction значение true
233 Записывает в Sig.bRequiresContext значение false
234 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
235 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
236 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldVectorType>(), TEXT("Target Type")))
237 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Vector Value")))
239 Вызывает OutFunctions.Add(Sig)
242 Объявляет — FNiagaraFunctionSignature Sig;
243 Записывает в Sig.Name значение SamplePhysicsScalarFieldName
244 Записывает в Sig.bMemberFunction значение true
245 Записывает в Sig.bRequiresContext значение false
246 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
247 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
248 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldScalarType>(), TEXT("Target Type")))
249 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Scalar Value")))
251 Вызывает OutFunctions.Add(Sig)
254 Объявляет — FNiagaraFunctionSignature Sig;
255 Записывает в Sig.Name значение SamplePhysicsIntegerFieldName
256 Записывает в Sig.bMemberFunction значение true
257 Записывает в Sig.bRequiresContext значение false
258 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
259 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
260 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldIntegerType>(), TEXT("Target Type")))
261 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Integer Value")))
263 Вызывает OutFunctions.Add(Sig)
266 Объявляет — FNiagaraFunctionSignature Sig;
267 Записывает в Sig.Name значение EvalPhysicsVectorFieldName
268 Записывает в Sig.bMemberFunction значение true
269 Записывает в Sig.bRequiresContext значение false
270 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
271 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
272 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldVectorType>(), TEXT("Target Type")))
273 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Vector Value")))
275 Вызывает OutFunctions.Add(Sig)
278 Объявляет — FNiagaraFunctionSignature Sig;
279 Записывает в Sig.Name значение EvalPhysicsScalarFieldName
280 Записывает в Sig.bMemberFunction значение true
281 Записывает в Sig.bRequiresContext значение false
282 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
283 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
284 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldScalarType>(), TEXT("Target Type")))
285 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Scalar Value")))
287 Вызывает OutFunctions.Add(Sig)
290 Объявляет — FNiagaraFunctionSignature Sig;
291 Записывает в Sig.Name значение EvalPhysicsIntegerFieldName
292 Записывает в Sig.bMemberFunction значение true
293 Записывает в Sig.bRequiresContext значение false
294 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
295 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("World Position")))
296 Вызывает Sig.Inputs.Add(FNiagaraVariable(StaticEnum<EFieldIntegerType>(), TEXT("Target Type")))
297 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Integer Value")))
299 Вызывает OutFunctions.Add(Sig)
302 Объявляет — FNiagaraFunctionSignature Sig;
303 Записывает в Sig.Name значение GetPhysicsFieldResolutionName
304 Записывает в Sig.bMemberFunction значение true
305 Записывает в Sig.bRequiresContext значение false
306 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
307 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Field Resolution")))
309 Вызывает OutFunctions.Add(Sig)
312 Объявляет — FNiagaraFunctionSignature Sig;
313 Записывает в Sig.Name значение GetPhysicsFieldBoundsName
314 Записывает в Sig.bMemberFunction значение true
315 Записывает в Sig.bRequiresContext значение false
316 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Physics Field")))
317 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Min Bounds")))
318 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Max Bounds")))
320 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-224071"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 325 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePhysicsField,SamplePhysicsVectorField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-224072"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 326 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePhysicsField,SamplePhysicsScalarField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-224073"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 327 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePhysicsField,SamplePhysicsIntegerField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-224074"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 328 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePhysicsField,GetPhysicsFieldResolution)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-224075"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 329 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePhysicsField,GetPhysicsFieldBounds)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-224076"></a>

## UNiagaraDataInterfacePhysicsField::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 331 · function

```
void UNiagaraDataInterfacePhysicsField::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 331–374

```
333 Объявляет — using namespace NDIPhysicsFieldLocal;
334 Если (BindingInfo.Name == SamplePhysicsVectorFieldName)
336   Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 3)
337   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsVectorField)::Bind(this, OutFunc)
337   Операция — ;
339 Иначе
339   Если (BindingInfo.Name == SamplePhysicsScalarFieldName)
341     Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
342     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsScalarField)::Bind(this, OutFunc)
342     Операция — ;
344   Иначе
344     Если (BindingInfo.Name == SamplePhysicsIntegerFieldName)
346       Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
347       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsIntegerField)::Bind(this, OutFunc)
347       Операция — ;
349 Если (BindingInfo.Name == EvalPhysicsVectorFieldName)
351   Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 3)
352   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsVectorField)::Bind(this, OutFunc)
352   Операция — ;
354 Иначе
354   Если (BindingInfo.Name == EvalPhysicsScalarFieldName)
356     Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
357     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsScalarField)::Bind(this, OutFunc)
357     Операция — ;
359   Иначе
359     Если (BindingInfo.Name == EvalPhysicsIntegerFieldName)
361       Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
362       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, SamplePhysicsIntegerField)::Bind(this, OutFunc)
362       Операция — ;
364     Иначе
364       Если (BindingInfo.Name == GetPhysicsFieldResolutionName)
366         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 3)
367         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, GetPhysicsFieldResolution)::Bind(this, OutFunc)
367         Операция — ;
369       Иначе
369         Если (BindingInfo.Name == GetPhysicsFieldBoundsName)
371           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 6)
372           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePhysicsField, GetPhysicsFieldBounds)::Bind(this, OutFunc)
372           Операция — ;
```

<a id="sym-224077"></a>

## UNiagaraDataInterfacePhysicsField::GetPhysicsFieldResolution

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 376 · function

```
void UNiagaraDataInterfacePhysicsField::GetPhysicsFieldResolution(FVectorVMExternalFunctionContext & Context)
```

AST · строки 376–397

```
378 Объявляет — VectorVM::FUserPtrHandler<FNDIPhysicsFieldData> InstData(Context);
380 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutDimensionX(Context);
381 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutDimensionY(Context);
382 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutDimensionZ(Context);
384 Объявляет — const FIntVector FieldDimension = (InstData && InstData->FieldResource) ? FIntVector(InstData->FieldResource->FieldInfos.ClipmapResolution, InstData->FieldResource->FieldInfos.ClipmapResolution, InstData->FieldResource->FieldInfos.ClipmapResolution) : FIntVector(1, 1, 1);
387 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
389   Записывает в *OutDimensionX.GetDest() значение FieldDimension.X
390   Записывает в *OutDimensionY.GetDest() значение FieldDimension.Y
391   Записывает в *OutDimensionZ.GetDest() значение FieldDimension.Z
393   Вызывает OutDimensionX.Advance()
394   Вызывает OutDimensionY.Advance()
395   Вызывает OutDimensionZ.Advance()
```

<a id="sym-224078"></a>

## UNiagaraDataInterfacePhysicsField::GetPhysicsFieldBounds

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 399 · function

```
void UNiagaraDataInterfacePhysicsField::GetPhysicsFieldBounds(FVectorVMExternalFunctionContext & Context)
```

AST · строки 399–431

```
401 Объявляет — VectorVM::FUserPtrHandler<FNDIPhysicsFieldData> InstData(Context);
403 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMinX(Context);
404 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMinY(Context);
405 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMinZ(Context);
406 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMaxX(Context);
407 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMaxY(Context);
408 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutMaxZ(Context);
410 Объявляет — const FVector MinBound = (InstData && InstData->FieldResource) ? InstData->FieldResource->FieldInfos.ClipmapCenter - FVector(InstData->FieldResource->FieldInfos.ClipmapDistance) : FVector(0, 0, 0);
412 Объявляет — const FVector MaxBound = (InstData && InstData->FieldResource) ? InstData->FieldResource->FieldInfos.ClipmapCenter + FVector(InstData->FieldResource->FieldInfos.ClipmapDistance) : FVector(0, 0, 0);
415 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
417   Записывает в *OutMinX.GetDest() значение MinBound.X
418   Записывает в *OutMinY.GetDest() значение MinBound.Y
419   Записывает в *OutMinZ.GetDest() значение MinBound.Z
420   Записывает в *OutMaxX.GetDest() значение MaxBound.X
421   Записывает в *OutMaxY.GetDest() значение MaxBound.Y
422   Записывает в *OutMaxZ.GetDest() значение MaxBound.Z
424   Вызывает OutMinX.Advance()
425   Вызывает OutMinY.Advance()
426   Вызывает OutMinZ.Advance()
427   Вызывает OutMaxX.Advance()
428   Вызывает OutMaxY.Advance()
429   Вызывает OutMaxZ.Advance()
```

<a id="sym-224079"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsVectorField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 433 · function

```
void UNiagaraDataInterfacePhysicsField::SamplePhysicsVectorField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 433–485

```
435 Объявляет — VectorVM::FUserPtrHandler<FNDIPhysicsFieldData> InstData(Context);
438 Объявляет — FNDIInputParam<FNiagaraPosition> SamplePositionParam(Context);
439 Объявляет — FNDIInputParam<EFieldVectorType> VectorTargetParam(Context);
442 Объявляет — FNDIOutputParam<FVector3f> OutVectorFieldParam(Context);
444 Если (InstData)
446   Объявляет — FFieldExecutionDatas ExecutionDatas;
447   Вызывает ExecutionDatas.SamplePositions.Init(FVector(0, 0, 0), Context.GetNumInstances())
449   Объявляет — EFieldVectorType VectorTarget = Vector_TargetMax;
451   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
453     Записывает в ExecutionDatas.SamplePositions[InstanceIdx] значение InstData->LWCConverter.ConvertSimulationPositionToWorld(SamplePositionParam.GetAndAdvance())
454     Записывает в VectorTarget значение VectorTargetParam.GetAndAdvance()
456   Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, Context.GetNumInstances())
458   Объявляет — TArray<FVector>& SampleResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
459   Вызывает SampleResults.Init(FVector::ZeroVector, Context.GetNumInstances())
461   Объявляет — TArray<FVector> SampleMax;
462   Вызывает SampleMax.Init(FVector::ZeroVector, Context.GetNumInstances())
464   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), InstData->TimeSeconds };
470   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Vector)[VectorTarget];
471   Вызывает EvaluateFieldVectorNodes(InstData->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
473   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
475     Вызывает OutVectorFieldParam.SetAndAdvance(FVector3f(SampleMax[InstanceIdx]))
478 Иначе
480   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
482     Вызывает OutVectorFieldParam.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-224080"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsIntegerField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 487 · function

```
void UNiagaraDataInterfacePhysicsField::SamplePhysicsIntegerField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 487–539

```
489 Объявляет — VectorVM::FUserPtrHandler<FNDIPhysicsFieldData> InstData(Context);
492 Объявляет — FNDIInputParam<FNiagaraPosition> SamplePositionParam(Context);
493 Объявляет — FNDIInputParam<EFieldIntegerType> IntegerTargetParam(Context);
496 Объявляет — FNDIOutputParam<int32> OutIntegerFieldParam(Context);
498 Если (InstData)
500   Объявляет — FFieldExecutionDatas ExecutionDatas;
501   Вызывает ExecutionDatas.SamplePositions.Init(FVector(0, 0, 0), Context.GetNumInstances())
503   Объявляет — EFieldIntegerType IntegerTarget = Integer_TargetMax;
505   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
507     Записывает в ExecutionDatas.SamplePositions[InstanceIdx] значение InstData->LWCConverter.ConvertSimulationPositionToWorld(SamplePositionParam.GetAndAdvance())
508     Записывает в IntegerTarget значение IntegerTargetParam.GetAndAdvance()
510   Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, Context.GetNumInstances())
512   Объявляет — TArray<int32>& SampleResults = ExecutionDatas.IntegerResults[(uint8)EFieldCommandResultType::FinalResult];
513   Вызывает SampleResults.Init(0, Context.GetNumInstances())
515   Объявляет — TArray<int32> SampleMax;
516   Вызывает SampleMax.Init(0, Context.GetNumInstances())
518   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), InstData->TimeSeconds };
524   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Integer)[IntegerTarget];
525   Вызывает EvaluateFieldIntegerNodes(InstData->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
527   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
529     Вызывает OutIntegerFieldParam.SetAndAdvance(SampleMax[InstanceIdx])
532 Иначе
534   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
536     Вызывает OutIntegerFieldParam.SetAndAdvance(0.0)
```

<a id="sym-224081"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsScalarField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 541 · function

```
void UNiagaraDataInterfacePhysicsField::SamplePhysicsScalarField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 541–593

```
543 Объявляет — VectorVM::FUserPtrHandler<FNDIPhysicsFieldData> InstData(Context);
546 Объявляет — FNDIInputParam<FNiagaraPosition> SamplePositionParam(Context);
547 Объявляет — FNDIInputParam<EFieldScalarType> ScalarTargetParam(Context);
550 Объявляет — FNDIOutputParam<float> OutScalarFieldParam(Context);
552 Если (InstData)
554   Объявляет — FFieldExecutionDatas ExecutionDatas;
555   Вызывает ExecutionDatas.SamplePositions.Init(FVector(0, 0, 0), Context.GetNumInstances())
557   Объявляет — EFieldScalarType ScalarTarget = Scalar_TargetMax;
559   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
561     Записывает в ExecutionDatas.SamplePositions[InstanceIdx] значение InstData->LWCConverter.ConvertSimulationPositionToWorld(SamplePositionParam.GetAndAdvance())
562     Записывает в ScalarTarget значение ScalarTargetParam.GetAndAdvance()
564   Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, Context.GetNumInstances())
566   Объявляет — TArray<float>& SampleResults = ExecutionDatas.ScalarResults[(uint8)EFieldCommandResultType::FinalResult];
567   Вызывает SampleResults.Init(0.0, Context.GetNumInstances())
569   Объявляет — TArray<float> SampleMax;
570   Вызывает SampleMax.Init(0, Context.GetNumInstances())
572   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), InstData->TimeSeconds };
578   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Scalar)[ScalarTarget];
579   Вызывает EvaluateFieldScalarNodes(InstData->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
581   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
583     Вызывает OutScalarFieldParam.SetAndAdvance(SampleMax[InstanceIdx])
586 Иначе
588   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
590     Вызывает OutScalarFieldParam.SetAndAdvance(0.0)
```

<a id="sym-224082"></a>

## UNiagaraDataInterfacePhysicsField::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 596 · function

```
bool UNiagaraDataInterfacePhysicsField::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 596–613

```
598 Объявляет — using namespace NDIPhysicsFieldLocal;
600 Объявляет — static const TSet<FName> ValidGpuFunctions = { SamplePhysicsVectorFieldName, SamplePhysicsScalarFieldName, SamplePhysicsIntegerFieldName, EvalPhysicsVectorFieldName, EvalPhysicsScalarFieldName, EvalPhysicsIntegerFieldName, GetPhysicsFieldResolutionName, GetPhysicsFieldBoundsName, };
612 Возвращает ValidGpuFunctions.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-224083"></a>

## UNiagaraDataInterfacePhysicsField::UpgradeFunctionCall

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 615 · function

```
bool UNiagaraDataInterfacePhysicsField::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 615–643

```
617 Объявляет — using namespace NDIPhysicsFieldLocal;
619 Объявляет — bool bChanged = false;
622 Если (FunctionSignature.FunctionVersion < FNiagaraPhysicsFieldDIFunctionVersion::LargeWorldCoordinates)
624   Если (FunctionSignature.Name == SamplePhysicsVectorFieldName && ensure(FunctionSignature.Inputs.Num() == 3))
626     Вызывает FunctionSignature.Inputs[1].SetType(FNiagaraTypeDefinition::GetPositionDef())
627     Записывает в bChanged значение true
629   Если (FunctionSignature.Name == SamplePhysicsScalarFieldName && ensure(FunctionSignature.Inputs.Num() == 3))
631     Вызывает FunctionSignature.Inputs[1].SetType(FNiagaraTypeDefinition::GetPositionDef())
632     Записывает в bChanged значение true
634   Если (FunctionSignature.Name == SamplePhysicsIntegerFieldName && ensure(FunctionSignature.Inputs.Num() == 3))
636     Вызывает FunctionSignature.Inputs[1].SetType(FNiagaraTypeDefinition::GetPositionDef())
637     Записывает в bChanged значение true
640 Записывает в FunctionSignature.FunctionVersion значение FNiagaraPhysicsFieldDIFunctionVersion::LatestVersion
642 Возвращает bChanged
```

<a id="sym-224084"></a>

## UNiagaraDataInterfacePhysicsField::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 645 · function

```
bool UNiagaraDataInterfacePhysicsField::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 645–651

```
647 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
648 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIPhysicsFieldLocal::TemplateShaderFilePath)
649 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<NDIPhysicsFieldLocal::FShaderInstanceParameters>()
650 Возвращает bSuccess
```

<a id="sym-224085"></a>

## UNiagaraDataInterfacePhysicsField::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 653 · function

```
void UNiagaraDataInterfacePhysicsField::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 653–660

```
655 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
659 Вызывает AppendTemplateHLSL(OutHLSL, NDIPhysicsFieldLocal::TemplateShaderFilePath, TemplateArgs)
```

<a id="sym-224086"></a>

## UNiagaraDataInterfacePhysicsField::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 663 · function

```
void UNiagaraDataInterfacePhysicsField::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 663–666

```
665 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIPhysicsFieldLocal::FShaderInstanceParameters>()
```

<a id="sym-224087"></a>

## UNiagaraDataInterfacePhysicsField::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 668 · function

```
void UNiagaraDataInterfacePhysicsField::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 668–732

```
670 Объявляет — FNDIPhysicsFieldProxy& InterfaceProxy = Context.GetProxy<FNDIPhysicsFieldProxy>();
671 Объявляет — FNDIFieldRenderData* ProxyData = InterfaceProxy.SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
673 Объявляет — NDIPhysicsFieldLocal::FShaderInstanceParameters* ShaderInstanceParameters = Context.GetParameterNestedStruct<NDIPhysicsFieldLocal::FShaderInstanceParameters>();
675 Если (ProxyData != nullptr && ProxyData->FieldResource)
677   Объявляет — FPhysicsFieldResource* FieldResource = ProxyData->FieldResource;
680   Объявляет — const TArray<EFieldPhysicsType> VectorTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Vector);
681   Объявляет — const TArray<EFieldPhysicsType> ScalarTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Scalar);
682   Объявляет — const TArray<EFieldPhysicsType> IntegerTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Integer);
684   Записывает в ShaderInstanceParameters->NodesParams значение FieldResource->NodesParams.SRV
685   Записывает в ShaderInstanceParameters->NodesOffsets значение FieldResource->NodesOffsets.SRV
686   Записывает в ShaderInstanceParameters->TargetsOffsets значение FieldResource->TargetsOffsets.SRV
687   Записывает в ShaderInstanceParameters->TimeSeconds значение ProxyData->TimeSeconds
689   Цикл — for (int32 i=0; i < MAX_PHYSICS_FIELD_TARGETS; ++i)
691     Записывает в ShaderInstanceParameters->TargetMappings[i].X значение i < VectorTypes.Num() ? VectorTypes[i] : 0
692     Записывает в ShaderInstanceParameters->TargetMappings[i].Y значение i < ScalarTypes.Num() ? ScalarTypes[i] : 0
693     Записывает в ShaderInstanceParameters->TargetMappings[i].Z значение i < IntegerTypes.Num() ? IntegerTypes[i] : 0
694     Записывает в ShaderInstanceParameters->TargetMappings[i].W значение 0
696     Записывает в ShaderInstanceParameters->FieldTargets[i].X значение FieldResource->FieldInfos.VectorTargets[i]
697     Записывает в ShaderInstanceParameters->FieldTargets[i].Y значение FieldResource->FieldInfos.ScalarTargets[i]
698     Записывает в ShaderInstanceParameters->FieldTargets[i].Z значение FieldResource->FieldInfos.IntegerTargets[i]
699     Записывает в ShaderInstanceParameters->FieldTargets[i].W значение 0
702   Записывает в ShaderInstanceParameters->bClipmapAvailable значение static_cast<int32>(FieldResource->FieldInfos.bBuildClipmap)
703   Записывает в ShaderInstanceParameters->ClipmapBuffer значение FieldResource->FieldInfos.bBuildClipmap ? FieldResource->ClipmapBuffer.SRV.GetReference() : FNiagaraRenderer::GetDummyFloatBuffer()
704   Записывает в ShaderInstanceParameters->ClipmapCenter значение FVector3f(FieldResource->FieldInfos.ClipmapCenter)
705   Записывает в ShaderInstanceParameters->ClipmapDistance значение FieldResource->FieldInfos.ClipmapDistance
706   Записывает в ShaderInstanceParameters->ClipmapResolution значение FieldResource->FieldInfos.ClipmapResolution
707   Записывает в ShaderInstanceParameters->ClipmapExponent значение FieldResource->FieldInfos.ClipmapExponent
708   Записывает в ShaderInstanceParameters->ClipmapCount значение FieldResource->FieldInfos.ClipmapCount
709   Записывает в ShaderInstanceParameters->TargetCount значение FieldResource->FieldInfos.TargetCount
711 Иначе
714   Записывает в ShaderInstanceParameters->NodesParams значение FNiagaraRenderer::GetDummyFloatBuffer()
715   Записывает в ShaderInstanceParameters->NodesOffsets значение FNiagaraRenderer::GetDummyIntBuffer()
716   Записывает в ShaderInstanceParameters->TargetsOffsets значение FNiagaraRenderer::GetDummyIntBuffer()
717   Записывает в ShaderInstanceParameters->TimeSeconds значение 0.0f
718   Записывает в ShaderInstanceParameters->bClipmapAvailable значение 0
719   Записывает в ShaderInstanceParameters->ClipmapBuffer значение FNiagaraRenderer::GetDummyFloatBuffer()
720   Записывает в ShaderInstanceParameters->ClipmapCenter значение FVector3f::ZeroVector
721   Записывает в ShaderInstanceParameters->ClipmapDistance значение 1
722   Записывает в ShaderInstanceParameters->ClipmapResolution значение 2
723   Записывает в ShaderInstanceParameters->ClipmapExponent значение 1
724   Записывает в ShaderInstanceParameters->ClipmapCount значение 1
725   Записывает в ShaderInstanceParameters->TargetCount значение 0
726   Цикл — for (int i = 0; i < MAX_PHYSICS_FIELD_TARGETS; ++i)
728     Записывает в ShaderInstanceParameters->TargetMappings[i] значение FIntVector4(0, 0, 0, 0)
729     Записывает в ShaderInstanceParameters->FieldTargets[i] значение FIntVector4(0, 0, 0, 0)
```

<a id="sym-224088"></a>

## UNiagaraDataInterfacePhysicsField::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfacePhysicsField.cpp, строка 734 · function

```
void UNiagaraDataInterfacePhysicsField::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 734–745

```
736 Объявляет — FNDIPhysicsFieldData* GameThreadData = static_cast<FNDIPhysicsFieldData*>(PerInstanceData);
737 Объявляет — FNDIFieldRenderData* RenderThreadData = static_cast<FNDIFieldRenderData*>(DataForRenderThread);
739 Если (GameThreadData != nullptr && RenderThreadData != nullptr)
741   Записывает в RenderThreadData->FieldResource значение GameThreadData->FieldResource
742   Записывает в RenderThreadData->TimeSeconds значение GameThreadData->TimeSeconds
744 Вызывает check(Proxy)
```

<a id="sym-224089"></a>

## FChaosNiagaraModule::StartupModule

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/ChaosNiagara.h, строка 12 · prototype

```
void FChaosNiagaraModule::StartupModule()
```

[Разбор связанной реализации](symbols-0224.md#sym-223902)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-224090"></a>

## FChaosNiagaraModule::ShutdownModule

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/ChaosNiagara.h, строка 13 · prototype

```
void FChaosNiagaraModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0224.md#sym-223903)

<a id="sym-224091"></a>

## FNDIGeometryCollectionArrays::FNDIGeometryCollectionArrays

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 26 · function

```
FNDIGeometryCollectionArrays::FNDIGeometryCollectionArrays()
```

Передаёт управление Resize с аргументами 100. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Resize(100)
```

<a id="sym-224092"></a>

## FNDIGeometryCollectionArrays::FNDIGeometryCollectionArrays

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 31 · function

```
FNDIGeometryCollectionArrays::FNDIGeometryCollectionArrays(uint32 Num)
```

Передаёт управление Resize с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Resize(Num)
```

<a id="sym-224093"></a>

## FNDIGeometryCollectionArrays::CopyFrom

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 36 · function

```
void FNDIGeometryCollectionArrays::CopyFrom(const FNDIGeometryCollectionArrays * Other)
```

AST · строки 36–47

```
38 Вызывает Resize(Other->NumPieces)
40 Записывает в WorldTransformBuffer значение Other->WorldTransformBuffer
41 Записывает в PrevWorldTransformBuffer значение Other->PrevWorldTransformBuffer
42 Записывает в WorldInverseTransformBuffer значение Other->WorldInverseTransformBuffer
43 Записывает в PrevWorldInverseTransformBuffer значение Other->PrevWorldInverseTransformBuffer
44 Записывает в BoundsBuffer значение Other->BoundsBuffer
45 Записывает в ComponentRestTransformBuffer значение Other->ComponentRestTransformBuffer
46 Записывает в ElementIndexToTransformBufferMapping значение Other->ElementIndexToTransformBufferMapping
```

<a id="sym-224094"></a>

## FNDIGeometryCollectionArrays::Resize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 49 · function

```
void FNDIGeometryCollectionArrays::Resize(uint32 Num)
```

AST · строки 49–60

```
51 Записывает в NumPieces значение Num
53 Вызывает WorldTransformBuffer.Init(FVector4f(0, 0, 0, 0), 3 * NumPieces)
54 Вызывает PrevWorldTransformBuffer.Init(FVector4f(0, 0, 0, 0), 3 * NumPieces)
55 Вызывает WorldInverseTransformBuffer.Init(FVector4f(0, 0, 0, 0), 3 * NumPieces)
56 Вызывает PrevWorldInverseTransformBuffer.Init(FVector4f(0, 0, 0, 0), 3 * NumPieces)
57 Вызывает BoundsBuffer.Init(FVector4f(0, 0, 0, 0), NumPieces)
58 Вызывает ComponentRestTransformBuffer.Init(FTransform(), 1)
59 Вызывает ElementIndexToTransformBufferMapping.Init(0, NumPieces)
```

<a id="sym-224095"></a>

## FNDIGeometryCollectionBuffer::InitRHI

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 69 · prototype

```
void FNDIGeometryCollectionBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0225.md#sym-224008)

Комментарий исходника

```
Init the buffer
```

<a id="sym-224096"></a>

## FNDIGeometryCollectionBuffer::ReleaseRHI

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 72 · prototype

```
void FNDIGeometryCollectionBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0225.md#sym-224009)

Комментарий исходника

```
Release the buffer
```

<a id="sym-224097"></a>

## FNDIGeometryCollectionBuffer::GetFriendlyName

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 75 · function

```
FString FNDIGeometryCollectionBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FNDIGeometryCollectionBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает TEXT("FNDIGeometryCollectionBuffer")
```

<a id="sym-224098"></a>

## FNDIGeometryCollectionBuffer::SetNumPieces

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 101 · function

```
void FNDIGeometryCollectionBuffer::SetNumPieces(int32 Num)
```

Выполняет присваивание NumPieces из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в NumPieces значение Num
```

<a id="sym-224099"></a>

## FResolvedNiagaraGeometryCollection::GetGeometryCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 109 · prototype

```
const UGeometryCollection * FResolvedNiagaraGeometryCollection::GetGeometryCollection() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224015)

<a id="sym-224100"></a>

## FResolvedNiagaraGeometryCollection::GetComponentRootTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 110 · prototype

```
FTransform FResolvedNiagaraGeometryCollection::GetComponentRootTransform(FNiagaraSystemInstance * SystemInstance) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224016)

<a id="sym-224101"></a>

## FResolvedNiagaraGeometryCollection::GetComponentSpaceTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 111 · prototype

```
FTransform FResolvedNiagaraGeometryCollection::GetComponentSpaceTransform(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224017)

<a id="sym-224102"></a>

## FResolvedNiagaraGeometryCollection::GetLocalRestTransforms

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 112 · prototype

```
TArray<FTransform> FResolvedNiagaraGeometryCollection::GetLocalRestTransforms() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224018)

<a id="sym-224103"></a>

## FNDIGeometryCollectionData::Init

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 122 · prototype

```
void FNDIGeometryCollectionData::Init(class UNiagaraDataInterfaceGeometryCollection * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224012)

Комментарий исходника

```
Initialize the cpu datas
```

<a id="sym-224104"></a>

## FNDIGeometryCollectionData::Update

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 125 · prototype

```
void FNDIGeometryCollectionData::Update(class UNiagaraDataInterfaceGeometryCollection * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224013)

Комментарий исходника

```
Update the gpu datas
```

<a id="sym-224105"></a>

## FNDIGeometryCollectionData::Release

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 128 · prototype

```
void FNDIGeometryCollectionData::Release()
```

[Разбор связанной реализации](symbols-0225.md#sym-224010)

Комментарий исходника

```
Release the buffers
```

<a id="sym-224106"></a>

## FNDIGeometryCollectionData::ComputeTickingGroup

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 130 · prototype

```
ETickingGroup FNDIGeometryCollectionData::ComputeTickingGroup()
```

[Разбор связанной реализации](symbols-0225.md#sym-224014)

<a id="sym-224107"></a>

## UNiagaraDataInterfaceGeometryCollection::SHADER_PARAMETER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 190 · prototype

```
FShaderParameters, UNiagaraDataInterfaceGeometryCollection::SHADER_PARAMETER(FVector3f,BoundsMin)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-224108"></a>

## UNiagaraDataInterfaceGeometryCollection::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 235 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0225.md#sym-224038)

Комментарий исходника

```
UObject Interface
```

<a id="sym-224109"></a>

## UNiagaraDataInterfaceGeometryCollection::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 238 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0225.md#sym-224040)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-224110"></a>

## UNiagaraDataInterfaceGeometryCollection::CanExecuteOnTarget

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 239 · function

```
bool UNiagaraDataInterfaceGeometryCollection::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–239

```
239 Возвращает true
```

<a id="sym-224111"></a>

## UNiagaraDataInterfaceGeometryCollection::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 240 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224024)

<a id="sym-224112"></a>

## UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 241 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224026)

<a id="sym-224113"></a>

## UNiagaraDataInterfaceGeometryCollection::PerInstanceTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 242 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0225.md#sym-224028)

<a id="sym-224114"></a>

## UNiagaraDataInterfaceGeometryCollection::PerInstanceDataSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 243 · function

```
int32 UNiagaraDataInterfaceGeometryCollection::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIGeometryCollectionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает sizeof(FNDIGeometryCollectionData)
```

<a id="sym-224115"></a>

## UNiagaraDataInterfaceGeometryCollection::PerInstanceTickPostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 244 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0225.md#sym-224036)

<a id="sym-224116"></a>

## UNiagaraDataInterfaceGeometryCollection::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 245 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224037)

<a id="sym-224117"></a>

## UNiagaraDataInterfaceGeometryCollection::HasPreSimulateTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 246 · function

```
bool UNiagaraDataInterfaceGeometryCollection::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–246

```
246 Возвращает true
```

<a id="sym-224118"></a>

## UNiagaraDataInterfaceGeometryCollection::HasPostSimulateTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 247 · function

```
bool UNiagaraDataInterfaceGeometryCollection::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 247–247

```
247 Возвращает true
```

<a id="sym-224119"></a>

## UNiagaraDataInterfaceGeometryCollection::PostSimulateCanOverlapFrames

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 248 · function

```
bool UNiagaraDataInterfaceGeometryCollection::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-224120"></a>

## UNiagaraDataInterfaceGeometryCollection::HasTickGroupPrereqs

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 249 · function

```
bool UNiagaraDataInterfaceGeometryCollection::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-224121"></a>

## UNiagaraDataInterfaceGeometryCollection::CalculateTickGroup

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 250 · prototype

```
ETickingGroup UNiagaraDataInterfaceGeometryCollection::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224025)

<a id="sym-224122"></a>

## UNiagaraDataInterfaceGeometryCollection::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 255 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224049)

<a id="sym-224123"></a>

## UNiagaraDataInterfaceGeometryCollection::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 256 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0225.md#sym-224050)

<a id="sym-224124"></a>

## UNiagaraDataInterfaceGeometryCollection::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 257 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0225.md#sym-224047)

<a id="sym-224125"></a>

## UNiagaraDataInterfaceGeometryCollection::UpgradeFunctionCall

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 258 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0225.md#sym-224048)

<a id="sym-224126"></a>

## UNiagaraDataInterfaceGeometryCollection::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 260 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224051)

<a id="sym-224127"></a>

## UNiagaraDataInterfaceGeometryCollection::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 261 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224052)

<a id="sym-224128"></a>

## UNiagaraDataInterfaceGeometryCollection::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 263 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224053)

<a id="sym-224129"></a>

## UNiagaraDataInterfaceGeometryCollection::GetNumGeometryElements

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 267 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetNumGeometryElements(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224041)

Комментарий исходника

```
VM functions
```

<a id="sym-224130"></a>

## UNiagaraDataInterfaceGeometryCollection::GetElementBounds

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 268 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetElementBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224042)

<a id="sym-224131"></a>

## UNiagaraDataInterfaceGeometryCollection::GetElementTransformCS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 269 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetElementTransformCS(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224043)

<a id="sym-224132"></a>

## UNiagaraDataInterfaceGeometryCollection::SetElementTransformCS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 270 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::SetElementTransformCS(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224045)

<a id="sym-224133"></a>

## UNiagaraDataInterfaceGeometryCollection::SetElementTransformWS

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 271 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::SetElementTransformWS(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224044)

<a id="sym-224134"></a>

## UNiagaraDataInterfaceGeometryCollection::GetActorTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 272 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetActorTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224046)

<a id="sym-224135"></a>

## UNiagaraDataInterfaceGeometryCollection::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 276 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224039)

<a id="sym-224136"></a>

## UNiagaraDataInterfaceGeometryCollection::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 280 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224029)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-224137"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 283 · prototype

```
void UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollection(FNiagaraSystemInstance * SystemInstance,FNDIGeometryCollectionData * InstanceData)
```

[Разбор связанной реализации](symbols-0225.md#sym-224030)

<a id="sym-224138"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDirectSource

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 284 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDirectSource(FResolvedNiagaraGeometryCollection & ResolvedSource)
```

[Разбор связанной реализации](symbols-0225.md#sym-224031)

<a id="sym-224139"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromAttachParent

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 285 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromAttachParent(FNiagaraSystemInstance * SystemInstance,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

[Разбор связанной реализации](symbols-0225.md#sym-224032)

<a id="sym-224140"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromActor

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 286 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromActor(AActor * Actor,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

[Разбор связанной реализации](symbols-0225.md#sym-224033)

<a id="sym-224141"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDefaultCollection

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 287 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromDefaultCollection(FResolvedNiagaraGeometryCollection & ResolvedSource)
```

[Разбор связанной реализации](symbols-0225.md#sym-224034)

<a id="sym-224142"></a>

## UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromParameterBinding

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 288 · prototype

```
bool UNiagaraDataInterfaceGeometryCollection::ResolveGeometryCollectionFromParameterBinding(UObject * UserParameter,FResolvedNiagaraGeometryCollection & ResolvedSource)
```

[Разбор связанной реализации](symbols-0225.md#sym-224035)

<a id="sym-224143"></a>

## FNDIGeometryCollectionProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 295 · function

```
int32 FNDIGeometryCollectionProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIGeometryCollectionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает sizeof(FNDIGeometryCollectionData)
```

<a id="sym-224144"></a>

## FNDIGeometryCollectionProxy::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 298 · prototype

```
void FNDIGeometryCollectionProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224019)

Комментарий исходника

```
Get the data that will be passed to render
```

<a id="sym-224145"></a>

## FNDIGeometryCollectionProxy::InitializePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 301 · prototype

```
void FNDIGeometryCollectionProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224020)

Комментарий исходника

```
Initialize the Proxy data buffer
```

<a id="sym-224146"></a>

## FNDIGeometryCollectionProxy::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 304 · prototype

```
void FNDIGeometryCollectionProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224021)

Комментарий исходника

```
Destroy the proxy data if necessary
```

<a id="sym-224147"></a>

## FNDIGeometryCollectionProxy::PreStage

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Public/NiagaraDataInterfaceGeometryCollection.h, строка 307 · prototype

```
void FNDIGeometryCollectionProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224022)

Комментарий исходника

```
Launch all pre stage functions
```

<a id="sym-224148"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FChaosRigidAssetEditorModule,ChaosRigidAssetEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-224149"></a>

## FDataflowPhysicsAssetEditorOverride::~FDataflowPhysicsAssetEditorOverride

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 33 · prototype

```
FDataflowPhysicsAssetEditorOverride::~FDataflowPhysicsAssetEditorOverride()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224150"></a>

## FDataflowPhysicsAssetEditorOverride::OpenAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 35 · prototype

```
bool FDataflowPhysicsAssetEditorOverride::OpenAsset(UPhysicsAsset * InAsset)
```

[Разбор связанной реализации](symbols-0225.md#sym-224156)

<a id="sym-224151"></a>

## GetDataflowAttachment

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 38 · function

```
UPhysicsAssetDataflowAttachment * GetDataflowAttachment(IInterface_AssetUserData * UserDataHolder)
```

AST · строки 38–46

```
40 Если (!UserDataHolder)
42   Возвращает nullptr
45 Возвращает UserDataHolder->GetAssetUserData<UPhysicsAssetDataflowAttachment>()
```

<a id="sym-224152"></a>

## SpawnEditorFor

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 48 · function

```
void SpawnEditorFor(UPhysicsAsset * InAsset)
```

AST · строки 48–76

```
50 Объявляет — UDataflowAttachment* Attachment = GetDataflowAttachment(InAsset);
51 Если (Attachment)
53   Если (!Attachment->GetDataflowInstance().GetDataflowAsset())
55     Вызывает Attachment->GetDataflowInstance().SetDataflowAsset(Cast<UDataflow>(UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset(InAsset)))
58   Если (!Attachment->GetDataflowInstance().GetDataflowAsset())
61     Объявляет — FNotificationInfo NotifyInfo(NSLOCTEXT("RigidAssetEditorModule", "NoDataflow", "No Dataflow asset available to edit."));
62     Записывает в NotifyInfo.ExpireDuration значение 5.0f
63     Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
65   Иначе
67     Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
69     Объявляет — UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
70     Вызывает AssetEditor->RegisterToolCategories({ "General" })
71     Объявляет — const TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, TEXT("/ChaosRigidAsset/BP_PhysicsAssetPreview.BP_PhysicsAssetPreview_C"), nullptr, LOAD_None, nullptr);
73     Вызывает AssetEditor->Initialize({ GetDataflowAttachment(InAsset) }, ActorClass)
```

<a id="sym-224153"></a>

## FChaosRigidAssetEditorModule::StartupModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 78 · function

```
void FChaosRigidAssetEditorModule::StartupModule()
```

AST · строки 78–90

```
80 Записывает в EditorFeature значение MakeUnique<FDataflowPhysicsAssetEditorOverride>()
82 Вызывает IModularFeatures::Get().RegisterModularFeature(IPhysicsAssetEditorOverride::ModularFeatureName, EditorFeature.Get())
84 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks>())
85 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks>())
86 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks>())
88 Вызывает FDataflowAttachmentFactory::Get().Register(UPhysicsAsset::StaticClass()->GetFName(), [](UObject* Owner) { return NewObject<UPhysicsAssetDataflowAttachment>(Owner); })
89 Записывает в DataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UPhysicsAsset::StaticClass())
```

<a id="sym-224154"></a>

## FChaosRigidAssetEditorModule::StartupModule::__anon2aaba0f70102

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 88 · function

```
FChaosRigidAssetEditorModule::StartupModule::__anon2aaba0f70102(UObject* Owner)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает NewObject<UPhysicsAssetDataflowAttachment>(Owner)
```

<a id="sym-224155"></a>

## FChaosRigidAssetEditorModule::ShutdownModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 92 · function

```
void FChaosRigidAssetEditorModule::ShutdownModule()
```

AST · строки 92–102

```
94 Вызывает IModularFeatures::Get().UnregisterModularFeature(IPhysicsAssetEditorOverride::ModularFeatureName, EditorFeature.Get())
95 Записывает в EditorFeature значение nullptr
97 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->DeregisterCallbacks(UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::StaticGetRenderKey())
98 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->DeregisterCallbacks(UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::StaticGetRenderKey())
99 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->DeregisterCallbacks(UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::StaticGetRenderKey())
101 Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(DataflowMenusHandle)
```

<a id="sym-224156"></a>

## FDataflowPhysicsAssetEditorOverride::OpenAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/ChaosRigidAssetEditorModule.cpp, строка 104 · function

```
bool FDataflowPhysicsAssetEditorOverride::OpenAsset(UPhysicsAsset * InAsset)
```

AST · строки 104–120

```
106 Если (!GRigidAssetModuleOverridePhysicsAssetEditor)
108   Возвращает false
111 Объявляет — UDataflowAttachment* Attachment = GetDataflowAttachment(InAsset);
112 Если (Attachment)
114   Вызывает SpawnEditorFor(InAsset)
116   Возвращает true
119 Возвращает false
```

<a id="sym-224157"></a>

## UE::Chaos::RigidAsset::RenderAggGeom

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 17 · function

```
void UE::Chaos::RigidAsset::RenderAggGeom(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State,const FKAggregateGeom & AggGeom,const FTransform & BaseTm,FName BoneName,const FLinearColor & InColor)
```

AST · строки 17–124

```
19 Объявляет — const int32 NumElems = AggGeom.GetElementCount();
21 Если (NumElems == 0)
24   Завершает вызов без значения
27 Цикл — for(int32 Index = 0; Index < NumElems; ++Index)
29   Объявляет — FString GeometryName = FString::Printf(TEXT("%s_%s_%d"), *State.GetGuid().ToString(), *BoneName.ToString(), Index);
30   Объявляет — const int32 GeometryGroup = RenderingFacade.StartGeometryGroup(GeometryName);
32   Объявляет — const FKShapeElem* Elem = AggGeom.GetElement(Index);
34   Если (!Elem)
36     Выходит из ближайшего цикла или switch — break;
39   Выбор ветви — switch(Elem->GetShapeType())
41     Ветка EAggCollisionShape::Box
43       Объявляет — const FKBoxElem* AsBox = static_cast<const FKBoxElem*>(Elem);
44       Объявляет — const FVector3f Extent = FVector3f{ AsBox->X, AsBox->Y, AsBox->Z } *0.5f;
46       Вызывает RenderingFacade.SetGroupTransform(GeometryGroup, Elem->GetTransform() * BaseTm)
47       Вызывает RenderingFacade.AddBox({ -Extent, Extent })
49       Выходит из ближайшего цикла или switch — break;
51     Ветка EAggCollisionShape::Sphere
53       Объявляет — const FKSphereElem* AsSphere = static_cast<const FKSphereElem*>(Elem);
56       Вызывает RenderingFacade.SetGroupTransform(GeometryGroup, Elem->GetTransform() * BaseTm)
57       Вызывает RenderingFacade.AddSphere({0.0f, 0.0f, 0.0f}, AsSphere->Radius, InColor)
59       Выходит из ближайшего цикла или switch — break;
61     Ветка EAggCollisionShape::Sphyl
63       Объявляет — const FKSphylElem* AsSphyl = static_cast<const FKSphylElem*>(Elem);
67       Объявляет — const FTransform CapsuleCollisionAdjust(FQuat::Identity, FVector(0.0f, 0.0f, -AsSphyl->Length / 2));
69       Вызывает RenderingFacade.SetGroupTransform(GeometryGroup, CapsuleCollisionAdjust * Elem->GetTransform() * BaseTm)
70       Вызывает RenderingFacade.AddCapsule(AsSphyl->Length, AsSphyl->Radius)
72       Выходит из ближайшего цикла или switch — break;
74     Ветка EAggCollisionShape::Convex
76       Объявляет — const FKConvexElem* AsConvex = static_cast<const FKConvexElem*>(Elem);
78       Объявляет — const int32 NumIndices = AsConvex->IndexData.Num();
79       Если (NumIndices == 0 || NumIndices % 3 != 0)
82         Выходит из ближайшего цикла или switch — break;
85       Вызывает RenderingFacade.SetGroupTransform(GeometryGroup, Elem->GetTransform() * BaseTm)
87       Объявляет — const int32 NumFaces = NumIndices / 3;
88       Объявляет — TArray<FVector3f> Positions;
89       Вызывает Positions.Reserve(AsConvex->VertexData.Num())
90       Перебор — for(const FVector& Position : AsConvex->VertexData)
92         Вызывает Positions.Add(static_cast<FVector3f>(Position))
95       Объявляет — TArray<FIntVector> Indices;
96       Вызывает Indices.Reserve(NumFaces)
98       Цикл — for(int32 FaceIndex = 0; FaceIndex < AsConvex->IndexData.Num(); FaceIndex += 3)
100         Вызывает Indices.Add({ AsConvex->IndexData[FaceIndex + 0], AsConvex->IndexData[FaceIndex + 2], AsConvex->IndexData[FaceIndex + 1] })
107       Объявляет — TArray<FLinearColor> Colors;
108       Вызывает Colors.SetNum(AsConvex->VertexData.Num())
109       Перебор — for(FLinearColor& Color : Colors)
111         Записывает в Color значение FLinearColor::White
114       Вызывает RenderingFacade.AddFaces(Positions, Indices, Colors)
116       Выходит из ближайшего цикла или switch — break;
118     Ветка default
119       Выходит из ближайшего цикла или switch — break;
122   Вызывает RenderingFacade.EndGeometryGroup(GeometryGroup)
```

<a id="sym-224158"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 126 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::StaticGetRenderKey()
```

AST · строки 126–129

```
128 Возвращает { "GeomRender", FName("FKAggregateGeom") }
```

<a id="sym-224159"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 131 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::GetRenderKey() const
```

Возвращает результат StaticGetRenderKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает StaticGetRenderKey()
```

<a id="sym-224160"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 136 · function

```
bool UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-224161"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 141 · function

```
void UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

AST · строки 141–151

```
143 Если (State.GetRenderOutputs().Num() > 0)
146   Объявляет — FKAggregateGeom Default;
147   Объявляет — const FKAggregateGeom& AggGeom = State.GetValue<FKAggregateGeom>(State.GetRenderOutputs()[0], Default);
149   Вызывает RenderAggGeom(RenderingFacade, State, AggGeom, FTransform::Identity, NAME_None, FLinearColor::White)
```

<a id="sym-224162"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 153 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::StaticGetRenderKey()
```

AST · строки 153–156

```
155 Возвращает { "GeomRender", FName("FBoneSelection") }
```

<a id="sym-224163"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 158 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::GetRenderKey() const
```

Возвращает результат StaticGetRenderKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает StaticGetRenderKey()
```

<a id="sym-224164"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 163 · function

```
bool UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-224165"></a>

## UE::Chaos::RigidAsset::MakePerpVectors

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 170 · function

```
void UE::Chaos::RigidAsset::MakePerpVectors(const UE::Math::TVector<RealType> & Normal,UE::Math::TVector<RealType> & OutPerp1,UE::Math::TVector<RealType> & OutPerp2)
```

AST · строки 170–195

```
173 Если (Normal.Z < (RealType)0)
175   Объявляет — RealType A = (RealType)1 / ((RealType)1 - Normal.Z);
176   Объявляет — RealType B = Normal.X * Normal.Y * A;
177   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
178   Записывает в OutPerp1.Y значение -B
179   Записывает в OutPerp1.Z значение Normal.X
180   Записывает в OutPerp2.X значение B
181   Записывает в OutPerp2.Y значение Normal.Y * Normal.Y * A - (RealType)1
182   Записывает в OutPerp2.Z значение -Normal.Y
184 Иначе
186   Объявляет — RealType A = (RealType)1 / ((RealType)1 + Normal.Z);
187   Объявляет — RealType B = -Normal.X * Normal.Y * A;
188   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
189   Записывает в OutPerp1.Y значение B
190   Записывает в OutPerp1.Z значение -Normal.X
191   Записывает в OutPerp2.X значение B
192   Записывает в OutPerp2.Y значение (RealType)1 - Normal.Y * Normal.Y * A
193   Записывает в OutPerp2.Z значение -Normal.Y
```

<a id="sym-224166"></a>

## UE::Chaos::RigidAsset::DrawBone

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 197 · function

```
void UE::Chaos::RigidAsset::DrawBone(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const FVector3f & From,const FVector3f & To,const FLinearColor & InColor)
```

AST · строки 197–242

```
199 Объявляет — float Length;
200 Объявляет — FVector3f Axes[3];
201 Объявляет — const FVector3f Segment = To - From;
202 Вызывает Segment.ToDirectionAndLength(Axes[2], Length)
203 Вызывает MakePerpVectors(Axes[2], Axes[0], Axes[1])
205 Объявляет — constexpr float WidePoint = 0.3f;
206 Объявляет — constexpr float Thickness = 2.5f;
208 Объявляет — TArray<FVector3f> Verts;
209 Объявляет — TArray<FLinearColor> Colors;
210 Вызывает Verts.SetNumUninitialized(6)
211 Вызывает Colors.SetNumUninitialized(6)
213 Записывает в Verts[0] значение From
214 Записывает в Verts[5] значение To
216 Записывает в Verts[1] значение From + (Axes[0] + Axes[1]) * Thickness + Axes[2] * (WidePoint * Length)
217 Записывает в Verts[2] значение From + (Axes[0] + -Axes[1]) * Thickness + Axes[2] * (WidePoint * Length)
218 Записывает в Verts[3] значение From + (-Axes[0] + -Axes[1]) * Thickness + Axes[2] * (WidePoint * Length)
219 Записывает в Verts[4] значение From + (-Axes[0] + Axes[1]) * Thickness + Axes[2] * (WidePoint * Length)
221 Объявляет — TArray<FIntVector> Indices;
222 Вызывает Indices.SetNumUninitialized(8)
225 Записывает в Indices[0] значение FIntVector{ 0, 2, 1 }
226 Записывает в Indices[1] значение FIntVector{ 0, 3, 2 }
227 Записывает в Indices[2] значение FIntVector{ 0, 4, 3 }
228 Записывает в Indices[3] значение FIntVector{ 0, 1, 4 }
231 Записывает в Indices[4] значение FIntVector{ 5, 1, 2 }
232 Записывает в Indices[5] значение FIntVector{ 5, 2, 3 }
233 Записывает в Indices[6] значение FIntVector{ 5, 3, 4 }
234 Записывает в Indices[7] значение FIntVector{ 5, 4, 1 }
236 Перебор — for(FLinearColor& Color : Colors)
238   Записывает в Color значение InColor
241 Вызывает RenderingFacade.AddFaces(Verts, Indices, Colors)
```

<a id="sym-224167"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 244 · function

```
void UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

AST · строки 244–321

```
246 Если (State.GetRenderOutputs().Num() > 0)
248   Объявляет — FRigidAssetBoneSelection Default;
249   Объявляет — const FRigidAssetBoneSelection& Selection = State.GetValue<FRigidAssetBoneSelection>(State.GetRenderOutputs()[0], Default);
251   Если (!Selection.Mesh || !Selection.Skeleton)
253     Завершает вызов без значения
256   Объявляет — const FReferenceSkeleton& RefSkel = Selection.Mesh->GetRefSkeleton();
258   Объявляет — TArray<FTransform> BoneTransforms;
259   Объявляет — TArray<int32> ParentIndices;
262   Операция — enum class ELocalSelectionType { None = 0, Selected, Merged }
269   Объявляет — TArray<ELocalSelectionType> SelectedIndices;
271   Вызывает RefSkel.GetBoneAbsoluteTransforms(BoneTransforms)
273   Объявляет — const int32 NumBones = BoneTransforms.Num();
275   Вызывает SelectedIndices.SetNumZeroed(NumBones)
276   Перебор — for(const FRigidAssetBoneInfo& Selected : Selection.SelectedBones)
278     Записывает в SelectedIndices[Selected.Index] значение ELocalSelectionType::Selected
280     Перебор — for(int32 MergeIndex : Selected.MergedChildren)
282       Записывает в SelectedIndices[MergeIndex] значение ELocalSelectionType::Merged
286   Вызывает ParentIndices.SetNum(NumBones)
287   Цикл — for(int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
289     Записывает в ParentIndices[BoneIndex] значение RefSkel.GetParentIndex(BoneIndex)
292   Объявляет — int32 Group = RenderingFacade.StartGeometryGroup(TEXT("BoneSelection"));
293   Цикл — for(int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
295     Объявляет — const FTransform& BoneTransform = BoneTransforms[BoneIndex];
297     Вызывает RenderingFacade.AddPoint((FVector3f)BoneTransform.GetTranslation())
299     Объявляет — const int32 ParentIndex = ParentIndices[BoneIndex];
300     Если (ParentIndex != INDEX_NONE)
302       Объявляет — FLinearColor BoneColor = FLinearColor::Gray;
304       Выбор ветви — switch(SelectedIndices[ParentIndex])
306         Ветка ELocalSelectionType::Selected
307           Записывает в BoneColor значение FLinearColor(1.0f, 0.6f, 0.0f)
308           Выходит из ближайшего цикла или switch — break;
309         Ветка ELocalSelectionType::Merged
310           Записывает в BoneColor значение FLinearColor(0.0f, 0.8f, 0.0f)
311           Выходит из ближайшего цикла или switch — break;
312         Ветка default
313           Выходит из ближайшего цикла или switch — break;
316       Вызывает DrawBone(RenderingFacade, (FVector3f)BoneTransforms[ParentIndex].GetTranslation(), (FVector3f)BoneTransforms[BoneIndex].GetTranslation(), BoneColor)
319   Вызывает RenderingFacade.EndGeometryGroup(Group)
```

<a id="sym-224168"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 323 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::StaticGetRenderKey()
```

AST · строки 323–326

```
325 Возвращает { "GeomRender", FName("FPhysicsAssetDataflowState") }
```

<a id="sym-224169"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 328 · function

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::GetRenderKey() const
```

Возвращает результат StaticGetRenderKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает StaticGetRenderKey()
```

<a id="sym-224170"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 333 · function

```
bool UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-224171"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Private/DataflowRendering.cpp, строка 338 · function

```
void UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

AST · строки 338–361

```
340 Если (State.GetRenderOutputs().Num() > 0)
342   Объявляет — FPhysicsAssetDataflowState Default;
343   Объявляет — const FPhysicsAssetDataflowState& AssetState = State.GetValue<FPhysicsAssetDataflowState>(State.GetRenderOutputs()[0], Default);
345   Если (AssetState.HasData())
347     Объявляет — const FReferenceSkeleton& RefSkeleton = AssetState.GetMesh()->GetRefSkeleton();
349     Перебор — for(TObjectPtr<const USkeletalBodySetup> Body : AssetState.GetBodies())
351       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Body->BoneName);
353       Если (BoneIndex != INDEX_NONE)
355         Объявляет — FTransform BoneTransform = RefSkeleton.GetBoneAbsoluteTransform(BoneIndex);
356         Вызывает RenderAggGeom(RenderingFacade, State, Body->AggGeom, BoneTransform, Body->BoneName, FLinearColor(1.0f, 1.0f, 1.0f, 0.5f))
```

<a id="sym-224172"></a>

## FChaosRigidAssetEditorModule::StartupModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/ChaosRigidAssetEditorModule.h, строка 15 · prototype

```
void FChaosRigidAssetEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0225.md#sym-224153)

<a id="sym-224173"></a>

## FChaosRigidAssetEditorModule::ShutdownModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/ChaosRigidAssetEditorModule.h, строка 16 · prototype

```
void FChaosRigidAssetEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0225.md#sym-224155)

<a id="sym-224174"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 13 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::StaticGetRenderKey()
```

[Разбор связанной реализации](symbols-0225.md#sym-224158)

<a id="sym-224175"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 15 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::GetRenderKey() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224159)

<a id="sym-224176"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 16 · prototype

```
bool UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224160)

<a id="sym-224177"></a>

## UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 17 · prototype

```
void UE::Chaos::RigidAsset::FAggregateGeometryGeomRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

[Разбор связанной реализации](symbols-0225.md#sym-224161)

<a id="sym-224178"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 25 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::StaticGetRenderKey()
```

[Разбор связанной реализации](symbols-0225.md#sym-224162)

<a id="sym-224179"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 27 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::GetRenderKey() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224163)

<a id="sym-224180"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 28 · prototype

```
bool UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224164)

<a id="sym-224181"></a>

## UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 29 · prototype

```
void UE::Chaos::RigidAsset::FBoneSelectionRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

[Разбор связанной реализации](symbols-0225.md#sym-224167)

<a id="sym-224182"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::StaticGetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 36 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::StaticGetRenderKey()
```

[Разбор связанной реализации](symbols-0225.md#sym-224168)

<a id="sym-224183"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::GetRenderKey

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 38 · prototype

```
UE::Dataflow::FRenderKey UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::GetRenderKey() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224169)

<a id="sym-224184"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::CanRender

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 39 · prototype

```
bool UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224170)

<a id="sym-224185"></a>

## UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::Render

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/Public/DataflowRendering.h, строка 40 · prototype

```
void UE::Chaos::RigidAsset::FPhysAssetStateRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UE::Dataflow::FGraphRenderingState & State)
```

[Разбор связанной реализации](symbols-0225.md#sym-224171)

<a id="sym-224186"></a>

## FChaosRigidAssetEngineModule::StartupModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/ChaosRigidAssetEngineModule.cpp, строка 9 · function

```
void FChaosRigidAssetEngineModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-224187"></a>

## FChaosRigidAssetEngineModule::ShutdownModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/ChaosRigidAssetEngineModule.cpp, строка 13 · function

```
void FChaosRigidAssetEngineModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-224188"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/ChaosRigidAssetEngineModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FChaosRigidAssetEngineModule,ChaosRigidAssetEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-224189"></a>

## UPhysicsAssetDataflowAttachment::WriteDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowAttachment.cpp, строка 8 · function

```
void UPhysicsAssetDataflowAttachment::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

AST · строки 8–21

```
10 Если (const TObjectPtr<UPhysicsAssetDataflowContent> Content = Cast<UPhysicsAssetDataflowContent>(DataflowContent))
12   Вызывает Content->SetDataflowAsset(GetDataflowInstance().GetDataflowAsset())
13   Вызывает Content->SetDataflowTerminal(GetDataflowInstance().GetDataflowTerminal().ToString())
15   Если (UPhysicsAsset* PhysAsset = GetTypedOuter<UPhysicsAsset>())
17     Вызывает Content->SetSkeletalMesh(PhysAsset->GetPreviewMesh())
18     Вызывает Content->SetPhysicsAsset(PhysAsset)
```

<a id="sym-224190"></a>

## UPhysicsAssetDataflowAttachment::ReadDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowAttachment.cpp, строка 23 · function

```
void UPhysicsAssetDataflowAttachment::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-224191"></a>

## UPhysicsAssetDataflowAttachment::CreateDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowAttachment.cpp, строка 28 · function

```
TObjectPtr<UDataflowBaseContent> UPhysicsAssetDataflowAttachment::CreateDataflowContent()
```

AST · строки 28–38

```
30 Объявляет — TObjectPtr<UDataflowBaseContent> BaseContent = NewObject<UPhysicsAssetDataflowContent>();
32 Вызывает BaseContent->SetDataflowOwner(this)
33 Вызывает BaseContent->SetTerminalAsset(this)
35 Вызывает WriteDataflowContent(BaseContent)
37 Возвращает BaseContent
```

<a id="sym-224192"></a>

## UPhysicsAssetDataflowAttachment::GetPreviewActorPath

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowAttachment.cpp, строка 40 · function

```
FString UPhysicsAssetDataflowAttachment::GetPreviewActorPath() const
```

Возвращает результат TEXT с аргументами "/ChaosRigidAsset/BP_PhysicsAssetPreview.BP_PhysicsAssetPreview_C". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("/ChaosRigidAsset/BP_PhysicsAssetPreview.BP_PhysicsAssetPreview_C")
```

<a id="sym-224193"></a>

## UPhysicsAssetDataflowContent::SetActorProperties

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.cpp, строка 7 · function

```
void UPhysicsAssetDataflowContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

AST · строки 7–12

```
9 Вызывает Super::SetActorProperties(PreviewActor)
10 Вызывает OverrideActorProperty(PreviewActor, SkelMesh, TEXT("PreviewMesh"))
11 Вызывает OverrideActorProperty(PreviewActor, PhysAsset, TEXT("PhysicsAsset"))
```

<a id="sym-224194"></a>

## UPhysicsAssetDataflowContent::SetSkeletalMesh

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.cpp, строка 14 · function

```
void UPhysicsAssetDataflowContent::SetSkeletalMesh(USkeletalMesh * InMesh)
```

Выполняет присваивание SkelMesh из InMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в SkelMesh значение InMesh
```

<a id="sym-224195"></a>

## UPhysicsAssetDataflowContent::SetPhysicsAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.cpp, строка 19 · function

```
void UPhysicsAssetDataflowContent::SetPhysicsAsset(UPhysicsAsset * InAsset)
```

Выполняет присваивание PhysAsset из InAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в PhysAsset значение InAsset
```

<a id="sym-224196"></a>

## UPhysicsAssetDataflowContent::SetActorProperties

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.h, строка 24 · prototype

```
void UPhysicsAssetDataflowContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224193)

<a id="sym-224197"></a>

## UPhysicsAssetDataflowContent::SetSkeletalMesh

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.h, строка 26 · prototype

```
void UPhysicsAssetDataflowContent::SetSkeletalMesh(USkeletalMesh * InMesh)
```

[Разбор связанной реализации](symbols-0225.md#sym-224194)

<a id="sym-224198"></a>

## UPhysicsAssetDataflowContent::SetPhysicsAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PhysicsAssetDataflowContent.h, строка 27 · prototype

```
void UPhysicsAssetDataflowContent::SetPhysicsAsset(UPhysicsAsset * InAsset)
```

[Разбор связанной реализации](symbols-0225.md#sym-224195)

<a id="sym-224199"></a>

## UPreviewSceneControllerComponent::ApplySolverConfig

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PreviewSceneControllerComponent.cpp, строка 11 · function

```
void UPreviewSceneControllerComponent::ApplySolverConfig(const FChaosSolverConfiguration & Config)
```

AST · строки 11–20

```
13 Если (UWorld* World = GetWorld())
15   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
17     Вызывает PhysScene->GetSolver()->ApplyConfig(Config)
```

<a id="sym-224200"></a>

## UPreviewSceneControllerComponent::EnableAsyncTick

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PreviewSceneControllerComponent.cpp, строка 22 · function

```
void UPreviewSceneControllerComponent::EnableAsyncTick(float InAsyncDt)
```

AST · строки 22–31

```
24 Если (UWorld* World = GetWorld())
26   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
28     Вызывает PhysScene->GetSolver()->EnableAsyncMode(InAsyncDt)
```

<a id="sym-224201"></a>

## UPreviewSceneControllerComponent::DisableAsyncTick

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Private/PreviewSceneControllerComponent.cpp, строка 33 · function

```
void UPreviewSceneControllerComponent::DisableAsyncTick()
```

AST · строки 33–42

```
35 Если (UWorld* World = GetWorld())
37   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
39     Вызывает PhysScene->GetSolver()->DisableAsyncMode()
```

<a id="sym-224202"></a>

## UPhysicsAssetDataflowAttachment::WriteDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PhysicsAssetDataflowAttachment.h, строка 16 · prototype

```
void UPhysicsAssetDataflowAttachment::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224189)

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-224203"></a>

## UPhysicsAssetDataflowAttachment::ReadDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PhysicsAssetDataflowAttachment.h, строка 17 · prototype

```
void UPhysicsAssetDataflowAttachment::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-0225.md#sym-224190)

<a id="sym-224204"></a>

## UPhysicsAssetDataflowAttachment::CreateDataflowContent

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PhysicsAssetDataflowAttachment.h, строка 23 · prototype

```
TObjectPtr<UDataflowBaseContent> UPhysicsAssetDataflowAttachment::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-0225.md#sym-224191)

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-224205"></a>

## UPhysicsAssetDataflowAttachment::GetPreviewActorPath

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PhysicsAssetDataflowAttachment.h, строка 27 · prototype

```
FString UPhysicsAssetDataflowAttachment::GetPreviewActorPath() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224192)

Комментарий исходника

```
UDataflowAttachment
```

<a id="sym-224206"></a>

## UPreviewSceneControllerComponent::ApplySolverConfig

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PreviewSceneControllerComponent.h, строка 24 · prototype

```
UE_API void UPreviewSceneControllerComponent::ApplySolverConfig(const FChaosSolverConfiguration & Config)
```

[Разбор связанной реализации](symbols-0225.md#sym-224199)

<a id="sym-224207"></a>

## UPreviewSceneControllerComponent::EnableAsyncTick

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PreviewSceneControllerComponent.h, строка 27 · prototype

```
UE_API void UPreviewSceneControllerComponent::EnableAsyncTick(float InAsyncDt)
```

[Разбор связанной реализации](symbols-0225.md#sym-224200)

<a id="sym-224208"></a>

## UPreviewSceneControllerComponent::DisableAsyncTick

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/Public/PreviewSceneControllerComponent.h, строка 30 · prototype

```
UE_API void UPreviewSceneControllerComponent::DisableAsyncTick()
```

[Разбор связанной реализации](symbols-0225.md#sym-224201)

<a id="sym-224209"></a>

## FPhysicsAssetDataflowState::FPhysicsAssetDataflowState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 31 · prototype

```
FPhysicsAssetDataflowState::FPhysicsAssetDataflowState()
```

[Разбор связанной реализации](symbols-0225.md#sym-224504)

<a id="sym-224210"></a>

## FPhysicsAssetDataflowState::FPhysicsAssetDataflowState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 32 · prototype

```
FPhysicsAssetDataflowState::FPhysicsAssetDataflowState(TObjectPtr<USkeleton> TargetSkeleton,TObjectPtr<USkeletalMesh> TargetMesh)
```

[Разбор связанной реализации](symbols-0225.md#sym-224505)

<a id="sym-224211"></a>

## FPhysicsAssetDataflowState::GetSkeleton

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 34 · prototype

```
USkeleton * FPhysicsAssetDataflowState::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224506)

<a id="sym-224212"></a>

## FPhysicsAssetDataflowState::GetMesh

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 35 · prototype

```
USkeletalMesh * FPhysicsAssetDataflowState::GetMesh() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224507)

<a id="sym-224213"></a>

## FPhysicsAssetDataflowState::GetBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 36 · prototype

```
USkeletalBodySetup * FPhysicsAssetDataflowState::GetBody(FName BoneName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224508)

<a id="sym-224214"></a>

## FPhysicsAssetDataflowState::SetBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 37 · prototype

```
void FPhysicsAssetDataflowState::SetBody(FName BoneName,USkeletalBodySetup * InSetup)
```

[Разбор связанной реализации](symbols-0225.md#sym-224509)

<a id="sym-224215"></a>

## FPhysicsAssetDataflowState::FindOrCreateBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 38 · prototype

```
USkeletalBodySetup * FPhysicsAssetDataflowState::FindOrCreateBody(FName BoneName,USkeletalBodySetup * TemplateBody=nullptr)
```

[Разбор связанной реализации](symbols-0225.md#sym-224510)

<a id="sym-224216"></a>

## FPhysicsAssetDataflowState::FindOrCreateBodyChecked

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 39 · prototype

```
USkeletalBodySetup * FPhysicsAssetDataflowState::FindOrCreateBodyChecked(FName BoneName,USkeletalBodySetup * TemplateBody=nullptr)
```

[Разбор связанной реализации](symbols-0225.md#sym-224511)

<a id="sym-224217"></a>

## FPhysicsAssetDataflowState::GetBodies

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 40 · prototype

```
const TCopyOnWriteArray<TObjectPtr<USkeletalBodySetup>> & FPhysicsAssetDataflowState::GetBodies() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224512)

<a id="sym-224218"></a>

## FPhysicsAssetDataflowState::AddStructReferencedObjects

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 42 · prototype

```
void FPhysicsAssetDataflowState::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0225.md#sym-224513)

<a id="sym-224219"></a>

## FPhysicsAssetDataflowState::DebugLog

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 47 · prototype

```
void FPhysicsAssetDataflowState::DebugLog() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224514)

<a id="sym-224220"></a>

## FPhysicsAssetDataflowState::HasData

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Internal/PhysicsAssetDataflowState.h, строка 48 · prototype

```
bool FPhysicsAssetDataflowState::HasData() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224515)

<a id="sym-224221"></a>

## UE::Dataflow::RegisterAnimationTerminalNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 12 · function

```
void UE::Dataflow::RegisterAnimationTerminalNodes()
```

Границы Ctags · строки 12–16

```
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAnimBankAssetTerminalNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAnimSequenceAssetTerminalNode)
```

<a id="sym-224222"></a>

## FDataflowAnimSequenceAssetTerminalNode::FDataflowAnimSequenceAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 21 · function

```
FDataflowAnimSequenceAssetTerminalNode::FDataflowAnimSequenceAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 21–26

```
22 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
24 Вызывает RegisterInputConnection(&Animation)
25 Вызывает RegisterInputConnection(&AnimationAsset)
```

<a id="sym-224223"></a>

## FDataflowAnimSequenceAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 28 · function

```
void FDataflowAnimSequenceAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 28–50

```
30 Объявляет — UAnimSequence* AnimTarget = Asset ? Cast<UAnimSequence>(Asset.Get()) : nullptr;
31 Если (!AnimTarget)
33   Записывает в AnimTarget значение GetValue(Context, &AnimationAsset)
36 Если (AnimTarget)
38   Ветка препроцессора — #if WITH_EDITOR
40     Если (UAnimSequence* InAnimation = GetValue(Context, &Animation))
43       Вызывает AnimTarget->CreateAnimation(InAnimation)
46     Вызывает AnimTarget->Modify()
47     Вызывает AnimTarget->PostEditChange()
```

<a id="sym-224224"></a>

## FDataflowAnimSequenceAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 52 · function

```
void FDataflowAnimSequenceAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-224225"></a>

## FDataflowAnimBankAssetTerminalNode::FDataflowAnimBankAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 59 · function

```
FDataflowAnimBankAssetTerminalNode::FDataflowAnimBankAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 59–68

```
60 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
62 Вызывает RegisterInputConnection(&AnimationBankAsset)
64 Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
66   Вызывает AddPins()
```

<a id="sym-224226"></a>

## FDataflowAnimBankAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 70 · function

```
void FDataflowAnimBankAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 70–100

```
72 Объявляет — UAnimBank* AnimBankTarget = Asset ? Cast<UAnimBank>(Asset.Get()) : nullptr;
73 Если (!AnimBankTarget)
75   Записывает в AnimBankTarget значение GetValue(Context, &AnimationBankAsset)
78 Если (AnimBankTarget)
80   Ветка препроцессора — #if WITH_EDITORONLY_DATA
81     Вызывает AnimBankTarget->Sequences.Reset()
82     Цикл — for (int32 Index = 0; Index < AnimSequences.Num(); ++Index)
84       Объявляет — TObjectPtr<UAnimSequence> AnimSequence = GetValue(Context, GetConnectionReference(Index), TObjectPtr<UAnimSequence>(nullptr));
85       Если (AnimSequence)
87         Объявляет — FAnimBankSequence& AnimBankSequence = AnimBankTarget->Sequences.AddDefaulted_GetRef();
88         Записывает в AnimBankSequence.Sequence значение AnimSequence
89         Записывает в AnimBankSequence.bAutoStart значение bAutoStart
90         Записывает в AnimBankSequence.bLooping значение bLooping
91         Записывает в AnimBankSequence.Position значение Position
92         Записывает в AnimBankSequence.PlayRate значение PlayRate
93         Записывает в AnimBankSequence.BoundsScale значение BoundsScale
96     Вызывает AnimBankTarget->Modify()
97     Вызывает AnimBankTarget->PostEditChange()
```

<a id="sym-224227"></a>

## FDataflowAnimBankAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 102 · function

```
void FDataflowAnimBankAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-224228"></a>

## FDataflowAnimBankAssetTerminalNode::CanAddPin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 106 · function

```
bool FDataflowAnimBankAssetTerminalNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-224229"></a>

## FDataflowAnimBankAssetTerminalNode::AddPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 111 · function

```
TArray<UE::Dataflow::FPin> FDataflowAnimBankAssetTerminalNode::AddPins()
```

AST · строки 111–116

```
113 Объявляет — const int32 Index = AnimSequences.AddDefaulted();
114 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
115 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-224230"></a>

## FDataflowAnimBankAssetTerminalNode::CanRemovePin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 118 · function

```
bool FDataflowAnimBankAssetTerminalNode::CanRemovePin() const
```

AST · строки 118–121

```
120 Возвращает AnimSequences.Num() > NumInitialInputs
```

<a id="sym-224231"></a>

## FDataflowAnimBankAssetTerminalNode::GetPinsToRemove

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 123 · function

```
TArray<UE::Dataflow::FPin> FDataflowAnimBankAssetTerminalNode::GetPinsToRemove() const
```

AST · строки 123–134

```
125 Если (AnimSequences.Num() > 0)
127   Объявляет — const int32 Index = AnimSequences.Num() - 1;
128   Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
130     Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
133 Возвращает Super::GetPinsToRemove()
```

<a id="sym-224232"></a>

## FDataflowAnimBankAssetTerminalNode::OnPinRemoved

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 136 · function

```
void FDataflowAnimBankAssetTerminalNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 136–151

```
138 Если (AnimSequences.Num() > 0)
140   Объявляет — const int32 Index = AnimSequences.Num() - 1;
141   Вызывает check(AnimSequences.IsValidIndex(Index))
142   Ветка препроцессора — #if DO_CHECK
143     Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
144     Вызывает check(Input)
145     Вызывает check(Input->GetName() == Pin.Name)
146     Вызывает check(Input->GetType() == Pin.Type)
148   Вызывает AnimSequences.SetNum(Index)
150 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-224233"></a>

## FDataflowAnimBankAssetTerminalNode::PostSerialize

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 153 · function

```
void FDataflowAnimBankAssetTerminalNode::PostSerialize(const FArchive & Ar)
```

AST · строки 153–194

```
155 Если (Ar.IsLoading())
158   Цикл — for (int32 Index = AnimSequences.Num(); Index < NumInitialInputs; ++Index)
160     Вызывает AddPins()
162   Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
164     Вызывает check(FindInput(GetConnectionReference(Index)))
167   Цикл — for (int32 Index = NumInitialInputs; Index < AnimSequences.Num(); ++Index)
169     Объявляет — FDataflowInput& Input = FindOrRegisterInputArrayConnection(GetConnectionReference(Index));
172   Если (Ar.IsTransacting())
174     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs() - NumRequiredDataflowInputs;
175     Объявляет — const int32 OrigNumInputs = AnimSequences.Num();
176     Если (OrigNumRegisteredInputs > OrigNumInputs)
180       Вызывает AnimSequences.SetNum(OrigNumRegisteredInputs)
181       Цикл — for (int32 Index = OrigNumInputs; Index < AnimSequences.Num(); ++Index)
183         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
185       Вызывает AnimSequences.SetNum(OrigNumInputs)
188   Иначе
191     Вызывает ensureAlways(AnimSequences.Num() + NumRequiredDataflowInputs == GetNumInputs())
```

<a id="sym-224234"></a>

## FDataflowAnimBankAssetTerminalNode::GetConnectionReference

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.cpp, строка 196 · function

```
UE::Dataflow::TConnectionReference<TObjectPtr<UAnimSequence>> FDataflowAnimBankAssetTerminalNode::GetConnectionReference(int32 Index) const
```

AST · строки 196–199

```
198 Возвращает { &AnimSequences[Index], Index, &AnimSequences }
```

<a id="sym-224235"></a>

## FDataflowAnimSequenceAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 35 · prototype

```
void FDataflowAnimSequenceAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224223)

<a id="sym-224236"></a>

## FDataflowAnimSequenceAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 36 · prototype

```
void FDataflowAnimSequenceAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224224)

<a id="sym-224237"></a>

## FDataflowAnimBankAssetTerminalNode::FDataflowAnimBankAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 51 · prototype

```
FDataflowAnimBankAssetTerminalNode::FDataflowAnimBankAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0225.md#sym-224225)

<a id="sym-224238"></a>

## FDataflowAnimBankAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 80 · prototype

```
void FDataflowAnimBankAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224226)

<a id="sym-224239"></a>

## FDataflowAnimBankAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 81 · prototype

```
void FDataflowAnimBankAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224227)

<a id="sym-224240"></a>

## FDataflowAnimBankAssetTerminalNode::AddPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 84 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowAnimBankAssetTerminalNode::AddPins()
```

[Разбор связанной реализации](symbols-0225.md#sym-224229)

Комментарий исходника

```
Begin FDataflowNode interface
```

<a id="sym-224241"></a>

## FDataflowAnimBankAssetTerminalNode::CanAddPin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 85 · prototype

```
bool FDataflowAnimBankAssetTerminalNode::CanAddPin() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224228)

<a id="sym-224242"></a>

## FDataflowAnimBankAssetTerminalNode::CanRemovePin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 86 · prototype

```
bool FDataflowAnimBankAssetTerminalNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224230)

<a id="sym-224243"></a>

## FDataflowAnimBankAssetTerminalNode::GetPinsToRemove

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 87 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowAnimBankAssetTerminalNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224231)

<a id="sym-224244"></a>

## FDataflowAnimBankAssetTerminalNode::OnPinRemoved

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 88 · prototype

```
void FDataflowAnimBankAssetTerminalNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0225.md#sym-224232)

<a id="sym-224245"></a>

## FDataflowAnimBankAssetTerminalNode::PostSerialize

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 89 · prototype

```
void FDataflowAnimBankAssetTerminalNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0225.md#sym-224233)

<a id="sym-224246"></a>

## FDataflowAnimBankAssetTerminalNode::GetConnectionReference

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 92 · prototype

```
UE::Dataflow::TConnectionReference<TObjectPtr<UAnimSequence>> FDataflowAnimBankAssetTerminalNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224234)

<a id="sym-224247"></a>

## UE::Dataflow::RegisterAnimationTerminalNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/AnimationTerminalNodes.h, строка 103 · prototype

```
void UE::Dataflow::RegisterAnimationTerminalNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224221)

<a id="sym-224248"></a>

## FRigidAssetBoneInfo::FRigidAssetBoneInfo

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 5 · function

```
FRigidAssetBoneInfo::FRigidAssetBoneInfo(FName InName,int32 InIndex,int32 InDepth)
```

AST · строки 5–10

```
5 Инициализирует — : Name(InName) , Index(InIndex) , Depth(InDepth)
8 Пустое тело функции.
```

<a id="sym-224249"></a>

## FRigidAssetBoneInfo::operator <

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 12 · function

```
bool FRigidAssetBoneInfo::operator <(const FRigidAssetBoneInfo & Other) const
```

Результат определяет оператор < для левого операнда Depth и правого операнда Other.Depth.

AST · строки 12–15

```
14 Возвращает Depth < Other.Depth
```

<a id="sym-224250"></a>

## FRigidAssetBoneSelection::ContainsIndex

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 17 · function

```
bool FRigidAssetBoneSelection::ContainsIndex(int32 InBoneIndex) const
```

AST · строки 17–25

```
19 Объявляет — const auto FindByIndex = [&InBoneIndex](const FRigidAssetBoneInfo& Item) { return Item.Index == InBoneIndex; };
24 Возвращает SelectedBones.FindByPredicate(FindByIndex) != nullptr
```

<a id="sym-224251"></a>

## FRigidAssetBoneSelection::ContainsIndex::__anona2d151890102

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 20 · function

```
FRigidAssetBoneSelection::ContainsIndex::__anona2d151890102(const FRigidAssetBoneInfo& Item)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [&InBoneIndex]
21 Возвращает Item.Index == InBoneIndex
```

<a id="sym-224252"></a>

## FRigidAssetBoneSelection::Contains

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 27 · function

```
bool FRigidAssetBoneSelection::Contains(FName InBoneName) const
```

AST · строки 27–35

```
29 Объявляет — const auto FindByName = [&InBoneName](const FRigidAssetBoneInfo& Item) { return Item.Name == InBoneName; };
34 Возвращает SelectedBones.FindByPredicate(FindByName) != nullptr
```

<a id="sym-224253"></a>

## FRigidAssetBoneSelection::Contains::__anona2d151890202

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 30 · function

```
FRigidAssetBoneSelection::Contains::__anona2d151890202(const FRigidAssetBoneInfo& Item)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [&InBoneName]
31 Возвращает Item.Name == InBoneName
```

<a id="sym-224254"></a>

## FRigidAssetBoneSelection::SortBones

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/BoneSelection.cpp, строка 37 · function

```
void FRigidAssetBoneSelection::SortBones()
```

Передаёт управление SelectedBones.Sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SelectedBones.Sort()
```

<a id="sym-224255"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ChaosRigidAssetNodesModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FChaosRigidAssetNodesModule,ChaosRigidAssetNodes)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-224256"></a>

## FChaosRigidAssetNodesModule::StartupModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ChaosRigidAssetNodesModule.cpp, строка 11 · function

```
void FChaosRigidAssetNodesModule::StartupModule()
```

AST · строки 11–18

```
13 Вызывает UE::Dataflow::RegisterSimulationAffectorNodes()
14 Вызывает UE::Dataflow::RegisterPhysicsAssetTerminalNode()
15 Вызывает UE::Dataflow::RegisterPhysicsAssetNodes()
16 Вызывает UE::Dataflow::RegisterShapeNodes()
17 Вызывает UE::Dataflow::RegisterAnimationTerminalNodes()
```

<a id="sym-224257"></a>

## FChaosRigidAssetNodesModule::ShutdownModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ChaosRigidAssetNodesModule.cpp, строка 20 · function

```
void FChaosRigidAssetNodesModule::ShutdownModule()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-224258"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogBoneGeometryGenerators)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-224259"></a>

## DispatchTasks

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 32 · function

```
TArray<UE::Tasks::FTask> DispatchTasks(const TCHAR * InDebugName,int32 NumTasks,Callable && InCallable)
```

AST · строки 32–58

```
34 Объявляет — const bool bRunParallel = NumTasks > SerialThreshold && GBoneGeometryGeneratorsRunParallel && FApp::ShouldUseThreadingForPerformance();
36 Если (!bRunParallel)
38   Цикл — for(int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
40     Вызывает InCallable(TaskIndex)
44   Возвращает {}
46 Иначе
48   Объявляет — TArray<UE::Tasks::FTask> Tasks;
49   Вызывает Tasks.AddDefaulted(NumTasks)
51   Цикл — for(int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
53     Записывает в Tasks[TaskIndex] значение UE::Tasks::Launch(InDebugName, [TaskIndex, &InCallable]() { InCallable(TaskIndex); }, LowLevelTasks::ETaskPriority::High)
56   Возвращает Tasks
```

<a id="sym-224260"></a>

## DispatchTasks::__anonf15c3f120102

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 53 · function

```
DispatchTasks::__anonf15c3f120102()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [TaskIndex, &InCallable]
53 Вызывает InCallable(TaskIndex)
```

<a id="sym-224261"></a>

## UE::Dataflow::RegisterBoneGeometryGeneratorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 64 · function

```
void UE::Dataflow::RegisterBoneGeometryGeneratorNodes()
```

AST · строки 64–72

```
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeBoxBoneGeometryGenerator)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSphereBoneGeometryGenerator)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCapsuleBoneGeometryGenerator)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeConvexBoneGeometryGenerator)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeConvexDecompBoneGeometryGenerator)
```

<a id="sym-224262"></a>

## FMakeBoxBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 77 · function

```
void FMakeBoxBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 77–84

```
79 Если (Out->IsA(&Generator))
81   Объявляет — TObjectPtr<UBoneGeometryGenerator> OutGenerator = CastChecked<UBoneGeometryGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
82   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224263"></a>

## FMakeBoxBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 86 · function

```
void FMakeBoxBoneGeometryGenerator::Register()
```

AST · строки 86–91

```
88 Вызывает AddOutputs(Generator)
90 Записывает в Generator значение NewObject<UBoneGeometryGenerator_Box>(GetOwner())
```

<a id="sym-224264"></a>

## FMakeSphereBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 95 · function

```
void FMakeSphereBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 95–102

```
97 Если (Out->IsA(&Generator))
99   Объявляет — TObjectPtr<UBoneGeometryGenerator> OutGenerator = CastChecked<UBoneGeometryGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
100   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224265"></a>

## FMakeSphereBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 104 · function

```
void FMakeSphereBoneGeometryGenerator::Register()
```

AST · строки 104–109

```
106 Вызывает AddOutputs(Generator)
108 Записывает в Generator значение NewObject<UBoneGeometryGenerator_Sphere>(GetOwner())
```

<a id="sym-224266"></a>

## FMakeCapsuleBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 113 · function

```
void FMakeCapsuleBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 113–120

```
115 Если (Out->IsA(&Generator))
117   Объявляет — TObjectPtr<UBoneGeometryGenerator> OutGenerator = CastChecked<UBoneGeometryGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
118   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224267"></a>

## FMakeCapsuleBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 122 · function

```
void FMakeCapsuleBoneGeometryGenerator::Register()
```

AST · строки 122–127

```
124 Вызывает AddOutputs(Generator)
126 Записывает в Generator значение NewObject<UBoneGeometryGenerator_Capsule>(GetOwner())
```

<a id="sym-224268"></a>

## FMakeConvexBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 131 · function

```
void FMakeConvexBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 131–138

```
133 Если (Out->IsA(&Generator))
135   Объявляет — TObjectPtr<UBoneGeometryGenerator> OutGenerator = CastChecked<UBoneGeometryGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
136   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224269"></a>

## FMakeConvexBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 140 · function

```
void FMakeConvexBoneGeometryGenerator::Register()
```

AST · строки 140–145

```
142 Вызывает AddOutputs(Generator)
144 Записывает в Generator значение NewObject<UBoneGeometryGenerator_Convex>(GetOwner())
```

<a id="sym-224270"></a>

## FMakeConvexDecompBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 149 · function

```
void FMakeConvexDecompBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 149–156

```
151 Если (Out->IsA(&Generator))
153   Объявляет — TObjectPtr<UBoneGeometryGenerator> OutGenerator = CastChecked<UBoneGeometryGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
154   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224271"></a>

## FMakeConvexDecompBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 158 · function

```
void FMakeConvexDecompBoneGeometryGenerator::Register()
```

AST · строки 158–163

```
160 Вызывает AddOutputs(Generator)
162 Записывает в Generator значение NewObject<UBoneGeometryGenerator_ConvexDecomposition>(GetOwner())
```

<a id="sym-224272"></a>

## UBoneGeometryGenerator::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 168 · function

```
bool UBoneGeometryGenerator::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-224273"></a>

## UBoneGeometryGenerator::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 173 · function

```
bool UBoneGeometryGenerator::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-224274"></a>

## UBoneGeometryGenerator::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 178 · function

```
void UBoneGeometryGenerator::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-224275"></a>

## GetBoneVertexData

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 185 · function

```
FBoneVertData GetBoneVertexData(FName BoneName,USkeletalMesh * Mesh,int32 Lod,EVertexSelectMode SelectMode)
```

AST · строки 185–357

```
187 Если (!Mesh)
189   Возвращает {}
192 Объявляет — const FSkeletalMeshRenderData* MeshRenderData = Mesh->GetResourceForRendering();
193 Если (!MeshRenderData || !MeshRenderData->LODRenderData.IsValidIndex(Lod))
195   Возвращает {}
198 Объявляет — FBoneVertData Result;
200 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
201 Объявляет — const FSkeletalMeshLODRenderData& LodData = MeshRenderData->LODRenderData[Lod];
203 Объявляет — constexpr float WeightsToFloatMult = (1.0f / 65535.0f);
204 Объявляет — const FSkinWeightVertexBuffer* Weights = LodData.GetSkinWeightVertexBuffer();
205 Вызывает check(Weights)
208 Объявляет — const FStaticMeshVertexBuffer& MeshVertexBuffer = LodData.StaticVertexBuffers.StaticMeshVertexBuffer;
209 Объявляет — const FPositionVertexBuffer& Positions = LodData.StaticVertexBuffers.PositionVertexBuffer;
211 Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexInterface = LodData.MultiSizeIndexContainer.GetIndexBuffer();
213 Вызывает check(IndexInterface->Num() % 3 == 0)
214 Объявляет — const int32 NumTris = IndexInterface->Num() / 3;
216 Объявляет — const uint32 NumLodVerts = Weights->GetNumVertices();
217 Объявляет — const uint32 MaxInfluences = LodData.GetVertexBufferMaxBoneInfluences();
219 Если (MaxInfluences == 0)
221   Возвращает {}
224 Объявляет — FBoxSphereBounds3f::Builder BoundsBuilder;
225 Объявляет — const int32 NumSections = LodData.RenderSections.Num();
227 Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
229   Объявляет — const FSkelMeshRenderSection& Section = LodData.RenderSections[SectionIndex];
230   Объявляет — const uint32 SectionMaxInfluences = Section.MaxBoneInfluences;
232   Цикл — for(uint32 TriIndex = 0; TriIndex < Section.NumTriangles; ++TriIndex)
234     Объявляет — const uint32 TriBaseIndex = Section.BaseIndex + TriIndex * 3;
236     Объявляет — bool bAcceptTriangle = false;
237     Объявляет — uint32 ReferenceBoneIndex = 0;
238     Объявляет — uint32 ReferenceInfluenceIndex = 0;
240     Цикл — for(int32 TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
242       Объявляет — const uint32 VertIndex = IndexInterface->Get(TriBaseIndex + TriVertIndex);
244       Если (SelectMode == EVertexSelectMode::Any)
246         Цикл — for(uint32 InfluenceIndex = 0; InfluenceIndex < SectionMaxInfluences; InfluenceIndex++)
248           Объявляет — const uint32 RenderBoneIndex = Weights->GetBoneIndex(VertIndex, InfluenceIndex);
249           Объявляет — const uint32 MeshBoneIndex = Section.BoneMap[RenderBoneIndex];
251           Объявляет — uint16 BoneWeight = Weights->GetBoneWeight(VertIndex, InfluenceIndex);
253           Если (BoneWeight > 0 && RefSkeleton.GetBoneName(MeshBoneIndex) == BoneName)
255             Записывает в bAcceptTriangle значение true
256             Записывает в ReferenceBoneIndex значение MeshBoneIndex
257             Записывает в ReferenceInfluenceIndex значение InfluenceIndex
260             Выходит из ближайшего цикла или switch — break;
264       Иначе
266         Объявляет — int32 MaxInfluenceIndex = 0;
267         Объявляет — uint16 MaxInfluence = Weights->GetBoneWeight(VertIndex, 0);
268         Цикл — for(uint32 InfluenceIndex = 1; InfluenceIndex < SectionMaxInfluences; InfluenceIndex++)
270           Объявляет — uint16 BoneWeight = Weights->GetBoneWeight(VertIndex, InfluenceIndex);
272           Если (BoneWeight > MaxInfluence)
274             Записывает в MaxInfluenceIndex значение InfluenceIndex
275             Записывает в MaxInfluence значение BoneWeight
279         Объявляет — const uint32 RenderBoneIndex = Weights->GetBoneIndex(VertIndex, MaxInfluenceIndex);
280         Объявляет — const uint32 MeshBoneIndex = Section.BoneMap[RenderBoneIndex];
282         Если (RefSkeleton.GetBoneName(MeshBoneIndex) == BoneName)
284           Записывает в bAcceptTriangle значение true
285           Записывает в ReferenceBoneIndex значение MeshBoneIndex
286           Записывает в ReferenceInfluenceIndex значение MaxInfluenceIndex
290       Если (bAcceptTriangle)
293         Выходит из ближайшего цикла или switch — break;
297     Если (bAcceptTriangle)
299       Объявляет — const FMatrix44f& RefMatrix = Mesh->GetRefBasesInvMatrix()[ReferenceBoneIndex];
301       Объявляет — const int32 ResultBaseIndex = Result.Positions.Num();
302       Вызывает Result.Triangles.Add({ ResultBaseIndex, ResultBaseIndex + 1, ResultBaseIndex + 2 })
304       Цикл — for(int32 TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
306         Объявляет — const uint32 VertIndex = IndexInterface->Get(TriBaseIndex + TriVertIndex);
308         Вызывает Result.Positions.Add(RefMatrix.TransformPosition(Positions.VertexPosition(VertIndex)))
309         Вызывает Result.Normals.Add(RefMatrix.TransformVector(MeshVertexBuffer.VertexTangentZ(VertIndex)))
312         Обновляет BoundsBuilder операцией += с Result.Positions.Last()
314         Объявляет — const int32 RefBoneIndex = Section.BoneMap[Weights->GetBoneIndex(VertIndex, ReferenceInfluenceIndex)];
315         Объявляет — const FName RefBoneName = RefSkeleton.GetBoneName(RefBoneIndex);
321         Вызывает Result.Weights.Add(0)
322         Если (RefBoneName == BoneName)
325           Записывает в Result.Weights.Last() значение Weights->GetBoneWeight(VertIndex, ReferenceInfluenceIndex) * WeightsToFloatMult
327         Иначе
330           Объявляет — const int32 NumInfluences = Weights->GetMaxBoneInfluences();
331           Цикл — for(int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
333             Объявляет — const int32 SectionBoneIndex = Weights->GetBoneIndex(VertIndex, InfluenceIndex);
335             Если (!Section.BoneMap.IsValidIndex(SectionBoneIndex))
338               Переходит к следующей итерации — continue;
341             Объявляет — const int32 TestBoneIndex = Section.BoneMap[Weights->GetBoneIndex(VertIndex, InfluenceIndex)];
342             Объявляет — const FName TestBoneName = RefSkeleton.GetBoneName(TestBoneIndex);
344             Если (TestBoneName == BoneName)
346               Записывает в Result.Weights.Last() значение Weights->GetBoneWeight(VertIndex, InfluenceIndex) * WeightsToFloatMult
355 Записывает в Result.Bounds значение BoundsBuilder
356 Возвращает Result
```

<a id="sym-224276"></a>

## GetMergedBoneVertexData

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 359 · function

```
FBoneVertData GetMergedBoneVertexData(const FRigidAssetBoneInfo & Bone,USkeletalMesh * Mesh,int32 Lod,EVertexSelectMode SelectMode)
```

AST · строки 359–419

```
361 Если (!Mesh)
363   Возвращает {}
366 Объявляет — FBoneVertData RootData = GetBoneVertexData(Bone.Name, Mesh, Lod, SelectMode);
368 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
369 Объявляет — const TArray<FTransform>& RefTransforms = RefSkeleton.GetRawRefBonePose();
371 Перебор — for(int32 BoneIndex : Bone.MergedChildren)
373   Объявляет — FBoneVertData ChildData = GetBoneVertexData(RefSkeleton.GetBoneName(BoneIndex), Mesh, Lod, SelectMode);
374   Объявляет — FTransform ToParent = RefTransforms[BoneIndex];
377   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
378   Цикл с условием — while(ParentIndex != Bone.Index && ParentIndex != INDEX_NONE)
380     Обновляет ToParent операцией *= с RefTransforms[ParentIndex]
381     Записывает в ParentIndex значение RefSkeleton.GetParentIndex(ParentIndex)
384   Если (ParentIndex == INDEX_NONE)
387     Возвращает {}
391   Объявляет — const int32 VertBase = RootData.Positions.Num();
392   Объявляет — const int32 TriangleBase = RootData.Triangles.Num();
394   Вызывает RootData.Positions.Reserve(RootData.Positions.Num() + ChildData.Positions.Num())
395   Вызывает RootData.Normals.Reserve(RootData.Normals.Num() + ChildData.Normals.Num())
396   Цикл — for(int32 VertIndex = 0; VertIndex < ChildData.Positions.Num(); ++VertIndex)
398     Объявляет — const FVector PositionInParentFrame = ToParent.TransformPosition(FVector(ChildData.Positions[VertIndex]));
399     Объявляет — const FVector NormalInParentFrame = ToParent.TransformVector(FVector(ChildData.Normals[VertIndex]));
401     Вызывает RootData.Positions.Add(FVector3f(PositionInParentFrame))
402     Вызывает RootData.Normals.Add(FVector3f(NormalInParentFrame))
405   Вызывает RootData.Triangles.Append(ChildData.Triangles)
407   Цикл — for(int32 TriIndex = TriangleBase; TriIndex < RootData.Triangles.Num(); ++TriIndex)
409     Обновляет RootData.Triangles[TriIndex][0] операцией += с VertBase
410     Обновляет RootData.Triangles[TriIndex][1] операцией += с VertBase
411     Обновляет RootData.Triangles[TriIndex][2] операцией += с VertBase
414   Вызывает RootData.Weights.Append(ChildData.Weights)
415   Записывает в RootData.Bounds значение RootData.Bounds + ChildData.Bounds.TransformBy(FTransform3f(ToParent))
418 Возвращает RootData
```

<a id="sym-224277"></a>

## MergeSelection

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 421 · function

```
FRigidAssetBoneSelection MergeSelection(const FBaseGenerationSettings & Settings,const FRigidAssetBoneSelection & InSelectionSorted)
```

AST · строки 421–545

```
423 Если (!InSelectionSorted.Mesh)
425   Возвращает {}
428 Объявляет — FRigidAssetBoneSelection Result;
430 Операция — struct FLocalBoneData { FRigidAssetBoneInfo Bone; FRigidAssetBoneInfo RootBone; FBoneVertData VertData; bool bRootBone = false; TArray<FRigidAssetBoneInfo> ChildBones; }
442 Объявляет — TObjectPtr<USkeletalMesh> Mesh = InSelectionSorted.Mesh;
443 Объявляет — const FReferenceSkeleton& RefSkel = Mesh->GetRefSkeleton();
444 Объявляет — const TArray<FTransform>& RefTransforms = RefSkel.GetRawRefBonePose();
446 Объявляет — const int32 NumSelectionBones = InSelectionSorted.SelectedBones.Num();
447 Объявляет — TArray<FLocalBoneData> BoneData;
448 Вызывает BoneData.AddDefaulted(NumSelectionBones)
450 Объявляет — constexpr static int32 SerialThreshold_GetBoneVertexData = 4;
451 Объявляет — TArray<UE::Tasks::FTask> WorkerTasks = DispatchTasks<SerialThreshold_GetBoneVertexData>(UE_SOURCE_LOCATION, NumSelectionBones, [Mesh, &BoneData, &InSelectionSorted, &Settings](int32 Index) { FLocalBoneData& Local = BoneData[Index]; const FRigidAssetBoneInfo& Bone = InSelectionSorted.SelectedBones[Index]; Local.Bone = Bone; Local.RootBone = Bone; Local.VertData = GetBoneVertexData(Bone.Name, Mesh, Settings.SourceLod, Settings.VertexMode); });
461 Вызывает UE::Tasks::Wait(WorkerTasks)
463 Объявляет — const float MinSizeSq = Settings.Operation == EMergeOperation::MergeSmall ? Settings.MinimumBoneSize * Settings.MinimumBoneSize : std::numeric_limits<float>::max();
464 Объявляет — const float MergeThresholdSizeSq = Settings.Operation == EMergeOperation::MergeSmall ? Settings.SmallBoneMergeThresholdOverride * Settings.SmallBoneMergeThresholdOverride : 0;
466 Объявляет — TMap<int32, int32> BoneIndexToMergedIndex;
469 Объявляет — const int32 NumBones = InSelectionSorted.SelectedBones.Num();
470 Цикл — for(int32 BoneIndex = NumBones - 1; BoneIndex >= 0; --BoneIndex)
472   Объявляет — FLocalBoneData& LocalData = BoneData[BoneIndex];
473   Объявляет — const FRigidAssetBoneInfo& Bone = LocalData.Bone;
475   Объявляет — const float BoneSizeSq = LocalData.VertData.Bounds.BoxExtent.SizeSquared() * 2;
477   Если (BoneSizeSq < MinSizeSq)
479     Если (BoneSizeSq < MergeThresholdSizeSq || (Settings.SmallBoneOp == ESmallBoneOperation::Skip && Settings.Operation == EMergeOperation::MergeSmall) || LocalData.VertData.Positions.Num() == 0)
482       Записывает в LocalData.RootBone значение {}
483       Переходит к следующей итерации — continue;
486     Объявляет — const int32 ParentSkelIndex = RefSkel.GetParentIndex(Bone.Index);
487     Объявляет — const int32 ParentBoneIndex = InSelectionSorted.SelectedBones.IndexOfByPredicate([ParentSkelIndex](const FRigidAssetBoneInfo& SearchBone) { return SearchBone.Index == ParentSkelIndex; });
492     Если (ParentBoneIndex != INDEX_NONE)
494       Объявляет — FLocalBoneData& ParentLocalData = BoneData[ParentBoneIndex];
495       Объявляет — FBoneVertData& ParentVertData = ParentLocalData.VertData;
498       Объявляет — FTransform ToParent = RefTransforms[Bone.Index];
500       Цикл — for(int32 ChildVertIndex = 0; ChildVertIndex < LocalData.VertData.Positions.Num(); ++ChildVertIndex)
502         Объявляет — FVector PositionInParentFrame = ToParent.TransformPosition(FVector(LocalData.VertData.Positions[ChildVertIndex]));
503         Объявляет — FVector NormalInParentFrame = ToParent.TransformVector(FVector(LocalData.VertData.Normals[ChildVertIndex]));
505         Вызывает ParentVertData.Positions.Add(FVector3f(PositionInParentFrame))
506         Вызывает ParentVertData.Normals.Add(FVector3f(NormalInParentFrame))
510       Вызывает ParentVertData.Weights.Append(LocalData.VertData.Weights)
511       Записывает в ParentVertData.Bounds значение ParentVertData.Bounds + LocalData.VertData.Bounds.TransformBy(FTransform3f(ToParent))
513       Вызывает ParentLocalData.ChildBones.Add(LocalData.RootBone)
514       Вызывает ParentLocalData.ChildBones.Append(LocalData.ChildBones)
517       Записывает в LocalData.RootBone значение {}
522 Объявляет — auto IsMergedBone = [](const FLocalBoneData& Bone) { return Bone.RootBone.Index == INDEX_NONE; };
527 Вызывает BoneData.RemoveAllSwap(IsMergedBone, EAllowShrinking::No)
530 Записывает в Result.Mesh значение InSelectionSorted.Mesh
531 Записывает в Result.Skeleton значение InSelectionSorted.Skeleton
533 Перебор — for(const FLocalBoneData& LocalBone : BoneData)
535   Вызывает Result.SelectedBones.Emplace(LocalBone.Bone)
536   Объявляет — FRigidAssetBoneInfo& NewSelectionBone = Result.SelectedBones.Last();
538   Перебор — for(const FRigidAssetBoneInfo& ChildBone : LocalBone.ChildBones)
540     Вызывает NewSelectionBone.MergedChildren.Add(ChildBone.Index)
544 Возвращает Result
```

<a id="sym-224278"></a>

## MergeSelection::__anonf15c3f120202

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 452 · function

```
MergeSelection::__anonf15c3f120202(int32 Index)
```

Лямбда AST · строки 452–459

```
451 Захват лямбды — [Mesh, &BoneData, &InSelectionSorted, &Settings]
453 Объявляет — FLocalBoneData& Local = BoneData[Index];
454 Объявляет — const FRigidAssetBoneInfo& Bone = InSelectionSorted.SelectedBones[Index];
456 Записывает в Local.Bone значение Bone
457 Записывает в Local.RootBone значение Bone
458 Записывает в Local.VertData значение GetBoneVertexData(Bone.Name, Mesh, Settings.SourceLod, Settings.VertexMode)
```

<a id="sym-224279"></a>

## MergeSelection::__anonf15c3f120302

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 488 · function

```
MergeSelection::__anonf15c3f120302(const FRigidAssetBoneInfo& SearchBone)
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [ParentSkelIndex]
489 Возвращает SearchBone.Index == ParentSkelIndex
```

<a id="sym-224280"></a>

## MergeSelection::__anonf15c3f120402

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 523 · function

```
MergeSelection::__anonf15c3f120402(const FLocalBoneData& Bone)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — []
524 Возвращает Bone.RootBone.Index == INDEX_NONE
```

<a id="sym-224281"></a>

## UBoneGeometryGenerator_Box::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 549 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Box::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 549–585

```
551 Объявляет — using namespace UE::Chaos::RigidAsset;
553 Если (!Bones.Mesh || !Bones.Skeleton)
555   Возвращает {}
558 Объявляет — TArray<FRigidAssetBoneGeometry> Result;
560 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
562   Объявляет — FBoneVertData BoneVerts = GetBoneVertexData(Bone.Name, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
564   Если (BoneVerts.Positions.Num() == 0)
568     Вызывает Result.Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f)))
570     Переходит к следующей итерации — continue;
573   Объявляет — FBox3f VertBox(BoneVerts.Positions);
575   Объявляет — TSharedPtr<FKBoxElem> NewBox = MakeShared<FKBoxElem>();
576   Записывает в NewBox->X значение VertBox.GetExtent().X * 2.0f
577   Записывает в NewBox->Y значение VertBox.GetExtent().Y * 2.0f
578   Записывает в NewBox->Z значение VertBox.GetExtent().Z * 2.0f
579   Записывает в NewBox->Center значение static_cast<FVector>(VertBox.GetCenter())
581   Вызывает Result.Emplace(Bone, FSimpleGeometry(NewBox))
584 Возвращает Result
```

<a id="sym-224282"></a>

## UBoneGeometryGenerator_Sphere::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 589 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Sphere::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 589–622

```
591 Объявляет — using namespace UE::Chaos::RigidAsset;
593 Если (!Bones.Mesh || !Bones.Skeleton)
595   Возвращает {}
598 Объявляет — TArray<FRigidAssetBoneGeometry> Result;
600 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
602   Объявляет — FBoneVertData Verts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
604   Если (Verts.Positions.Num() == 0)
608     Вызывает Result.Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f)))
609     Переходит к следующей итерации — continue;
612   Объявляет — FBox3f VertBox(Verts.Positions);
614   Объявляет — TSharedPtr<FKSphereElem> NewSphere = MakeShared<FKSphereElem>();
615   Записывает в NewSphere->Radius значение VertBox.GetExtent().Length()
616   Записывает в NewSphere->Center значение static_cast<FVector>(VertBox.GetCenter())
618   Вызывает Result.Emplace(Bone, FSimpleGeometry(NewSphere))
621 Возвращает Result
```

<a id="sym-224283"></a>

## UBoneGeometryGenerator_Sphere::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 625 · function

```
bool UBoneGeometryGenerator_Sphere::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 625–628

```
627 Возвращает true
```

<a id="sym-224284"></a>

## UBoneGeometryGenerator_Sphere::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 630 · function

```
bool UBoneGeometryGenerator_Sphere::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 630–633

```
632 Возвращает true
```

<a id="sym-224285"></a>

## UBoneGeometryGenerator_Sphere::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 635 · function

```
void UBoneGeometryGenerator_Sphere::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

AST · строки 635–663

```
637 Если (!Bones.Mesh || !Bones.Skeleton || !bDrawVerts)
639   Завершает вызов без значения
642 Объявляет — TArray<FTransform> BoneTransforms;
643 Объявляет — const FReferenceSkeleton& RefSkel = Bones.Mesh->GetRefSkeleton();
644 Вызывает RefSkel.GetBoneAbsoluteTransforms(BoneTransforms)
646 Объявляет — int32 BoneColorSeed = 0;
648 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
650   Если (DrawVertsForBoneName != NAME_None && Bone.Name != DrawVertsForBoneName)
652     Переходит к следующей итерации — continue;
655   Объявляет — FBoneVertData BoneVerts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
657   Вызывает DataflowRenderingInterface.SetColor(FLinearColor::MakeRandomSeededColor(BoneColorSeed++))
658   Перебор — for(const FVector3f& Pos : BoneVerts.Positions)
660     Вызывает DataflowRenderingInterface.DrawPoint(BoneTransforms[Bone.Index].TransformPosition(static_cast<FVector>(Pos)))
```

<a id="sym-224286"></a>

## Private::ComputeViewCovarianceMatrix

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 673 · function

```
FMatrix Private::ComputeViewCovarianceMatrix(TArrayView<const UE::Math::TVector<RealType>,int> PointView)
```

AST · строки 673–722

```
675 Операция — using FVectorType = UE::Math::TVector<RealType>;
677 Если (PointView.Num() == 0)
679   Возвращает FMatrix::Identity
683 Объявляет — const RealType N = PointView.Num();
684 Объявляет — FVectorType U = FVectorType::ZeroVector;
686 Перебор — for(const FVectorType& Point : PointView)
688   Обновляет U операцией += с Point
691 Записывает в U значение U / N
694 Объявляет — TArray<FVectorType> Errors;
695 Вызывает Errors.AddUninitialized(N)
697 Цикл — for(int32 i = 0; i < N; ++i)
699   Записывает в Errors[i] значение PointView[i] - U
702 Объявляет — FMatrix Covariance = FMatrix::Identity;
703 Цикл — for(int32 j = 0; j < 3; ++j)
705   Объявляет — FVectorType Axis = FVectorType::ZeroVector;
706   Объявляет — RealType* Cj = &Axis.X;
707   Цикл — for(int32 k = 0; k < 3; ++k)
709     Объявляет — RealType Cjk = 0.f;
710     Цикл — for(int32 i = 0; i < N; ++i)
712       Объявляет — const RealType* Error = &Errors[i].X;
713       Обновляет Cj[k] операцией += с Error[j] * Error[k]
715     Обновляет Cj[k] операцией /= с N
718   Вызывает Covariance.SetAxis(j, UE::Math::TVector<double>(Axis))
721 Возвращает Covariance
```

<a id="sym-224287"></a>

## Private::ComputeEigenVector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 724 · function

```
FVector Private::ComputeEigenVector(const FMatrix & A)
```

AST · строки 724–738

```
727 Объявляет — FVector Bk = FVector(0, 0, 1);
728 Цикл — for(int32 i = 0; i < 32; ++i)
730   Объявляет — float Length = Bk.Size();
731   Если (Length > 0.f)
733     Записывает в Bk значение A.TransformVector(Bk) / Length
737 Возвращает Bk.GetSafeNormal()
```

<a id="sym-224288"></a>

## UBoneGeometryGenerator_Capsule::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 741 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Capsule::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 741–855

```
743 Объявляет — using namespace UE::Chaos::RigidAsset;
745 Если (!Bones.Mesh || !Bones.Skeleton)
747   Возвращает {}
750 Объявляет — TArray<FRigidAssetBoneGeometry> Result;
752 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
754   Объявляет — FBoneVertData BoneVerts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
756   Если (BoneVerts.Positions.Num() == 0)
760     Вызывает Result.Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f)))
761     Переходит к следующей итерации — continue;
766   Объявляет — FVector3f XAxis(1, 0, 0);
767   Объявляет — FVector3f YAxis(0, 0, 1);
768   Объявляет — FVector3f ZAxis(0, 1, 0);
770   Если (Alignment == EBodyAlignment::Verts)
772     Объявляет — FMatrix CovarianceMat = Private::ComputeViewCovarianceMatrix(MakeConstArrayView(BoneVerts.Positions));
773     Записывает в ZAxis значение static_cast<FVector3f>(Private::ComputeEigenVector(CovarianceMat))
774     Вызывает ZAxis.FindBestAxisVectors(XAxis, YAxis)
777   Объявляет — auto AveragePosition = [](TArrayView<const FVector3f> Verts) { FVector3f Avg(0); if(Verts.Num() == 0) { return Avg; } for(const FVector3f Vert : Verts) { Avg += Vert; } return Avg / static_cast<float>(Verts.Num()); };
794   Объявляет — auto AxisInterval = [](TArrayView<const FVector3f> Verts, FVector3f Axis) { float Min = std::numeric_limits<float>::max(); float Max = std::numeric_limits<float>::lowest(); for(const FVector3f Vert : Verts) { const float Projected = FVector3f::DotProduct(Vert, Axis); if(Projected < Min) { Min = Projected; } if(Projected > Max) { Max = Projected; } } return Max - Min; };
816   Объявляет — TArrayView<const FVector3f> PositionView = MakeConstArrayView(BoneVerts.Positions);
817   Объявляет — FVector3f Extent;
818   Записывает в Extent.X значение AxisInterval(PositionView, XAxis)
819   Записывает в Extent.Y значение AxisInterval(PositionView, YAxis)
820   Записывает в Extent.Z значение AxisInterval(PositionView, ZAxis)
823   Объявляет — float Length, Radius;
824   Если (Extent.X > Extent.Y && Extent.X > Extent.Z)
826     Записывает в Length значение Extent.X
827     Записывает в Radius значение FMath::Sqrt(Extent.Y * Extent.Y + Extent.Z * Extent.Z)
829   Иначе
829     Если (Extent.Y > Extent.Z)
831       Записывает в Length значение Extent.Y
832       Записывает в Radius значение FMath::Sqrt(Extent.X * Extent.X + Extent.Z * Extent.Z)
834     Иначе
836       Записывает в Length значение Extent.Z
837       Записывает в Radius значение FMath::Sqrt(Extent.X * Extent.X + Extent.Y * Extent.Y)
840   Объявляет — FMatrix ElemMatrix(static_cast<FVector>(XAxis), static_cast<FVector>(YAxis), static_cast<FVector>(ZAxis), FVector::ZeroVector);
845   Объявляет — TSharedPtr<FKSphylElem> NewCapsule = MakeShared<FKSphylElem>();
846   Записывает в NewCapsule->Center значение static_cast<FVector>(AveragePosition(BoneVerts.Positions))
847   Записывает в NewCapsule->Length значение Length
848   Записывает в NewCapsule->Radius значение Radius * 0.5f
849   Записывает в NewCapsule->Rotation значение ElemMatrix.Rotator()
851   Вызывает Result.Emplace(Bone, FSimpleGeometry(NewCapsule))
854 Возвращает Result
```

<a id="sym-224289"></a>

## UBoneGeometryGenerator_Capsule::Build::__anonf15c3f120502

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 778 · function

```
UBoneGeometryGenerator_Capsule::Build::__anonf15c3f120502(TArrayView<const FVector3f> Verts)
```

Лямбда AST · строки 778–792

```
777 Захват лямбды — []
779 Объявляет — FVector3f Avg(0);
781 Если (Verts.Num() == 0)
783   Возвращает Avg
786 Перебор — for(const FVector3f Vert : Verts)
788   Обновляет Avg операцией += с Vert
791 Возвращает Avg / static_cast<float>(Verts.Num())
```

<a id="sym-224290"></a>

## UBoneGeometryGenerator_Capsule::Build::__anonf15c3f120602

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 795 · function

```
UBoneGeometryGenerator_Capsule::Build::__anonf15c3f120602(TArrayView<const FVector3f> Verts, FVector3f Axis)
```

Лямбда AST · строки 795–814

```
794 Захват лямбды — []
796 Объявляет — float Min = std::numeric_limits<float>::max();
797 Объявляет — float Max = std::numeric_limits<float>::lowest();
799 Перебор — for(const FVector3f Vert : Verts)
801   Объявляет — const float Projected = FVector3f::DotProduct(Vert, Axis);
802   Если (Projected < Min)
804     Записывает в Min значение Projected
807   Если (Projected > Max)
809     Записывает в Max значение Projected
813 Возвращает Max - Min
```

<a id="sym-224291"></a>

## UBoneGeometryGenerator_Capsule::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 858 · function

```
bool UBoneGeometryGenerator_Capsule::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 858–861

```
860 Возвращает true
```

<a id="sym-224292"></a>

## UBoneGeometryGenerator_Capsule::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 863 · function

```
bool UBoneGeometryGenerator_Capsule::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 863–866

```
865 Возвращает true
```

<a id="sym-224293"></a>

## UBoneGeometryGenerator_Capsule::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 868 · function

```
void UBoneGeometryGenerator_Capsule::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

AST · строки 868–895

```
870 Если (!Bones.Mesh || !Bones.Skeleton || !bDrawVerts)
872   Завершает вызов без значения
875 Объявляет — TArray<FTransform> BoneTransforms;
876 Объявляет — const FReferenceSkeleton& RefSkel = Bones.Mesh->GetRefSkeleton();
877 Вызывает RefSkel.GetBoneAbsoluteTransforms(BoneTransforms)
879 Объявляет — int32 BoneColorSeed = 0;
880 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
882   Если (DrawVertsForBoneName != NAME_None && Bone.Name == DrawVertsForBoneName)
884     Переходит к следующей итерации — continue;
887   Объявляет — FBoneVertData BoneVerts = GetBoneVertexData(Bone.Name, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
889   Вызывает DataflowRenderingInterface.SetColor(FLinearColor::MakeRandomSeededColor(BoneColorSeed++))
890   Перебор — for(const FVector3f& Pos : BoneVerts.Positions)
892     Вызывает DataflowRenderingInterface.DrawPoint(BoneTransforms[Bone.Index].TransformPosition(static_cast<FVector>(Pos)))
```

<a id="sym-224294"></a>

## UBoneGeometryGenerator_Convex::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 900 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Convex::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 900–953

```
902 Объявляет — using namespace UE::Chaos::RigidAsset;
904 Если (!Bones.Mesh || !Bones.Skeleton)
906   Возвращает {}
909 Объявляет — TArray<FRigidAssetBoneGeometry> Result;
911 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
913   Объявляет — FBoneVertData BoneVerts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
915   Если (BoneVerts.Positions.Num() == 0)
919     Вызывает Result.Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f)))
920     Переходит к следующей итерации — continue;
923   Объявляет — FBox3f VertBox(BoneVerts.Positions);
925   Объявляет — TSharedPtr<FKConvexElem> NewConvex = MakeShared<FKConvexElem>();
926   Объявляет — TArray<Chaos::FConvexBuilder::FVec3Type> InPositions;
927   Объявляет — TArray<Chaos::FConvexBuilder::FPlaneType> Planes;
928   Объявляет — TArray<TArray<int32>> Indices;
929   Объявляет — TArray<Chaos::FConvexBuilder::FVec3Type> ConvexVerts;
930   Объявляет — Chaos::FConvexBuilder::FAABB3Type Aabb;
932   Вызывает InPositions.Reserve(BoneVerts.Positions.Num())
933   Перебор — for(const FVector3f& Vert : BoneVerts.Positions)
935     Вызывает InPositions.Add(Vert)
938   Вызывает Chaos::FConvexBuilder::Build(InPositions, Planes, Indices, ConvexVerts, Aabb)
940   Вызывает NewConvex->VertexData.Reset(ConvexVerts.Num())
942   Перебор — for(const Chaos::FConvexBuilder::FVec3Type& ConvexVert : ConvexVerts)
944     Вызывает NewConvex->VertexData.Add(static_cast<FVector>(ConvexVert))
947   Вызывает NewConvex->UpdateElemBox()
949   Вызывает Result.Emplace(Bone, FSimpleGeometry(NewConvex))
952 Возвращает Result
```

<a id="sym-224295"></a>

## UBoneGeometryGenerator_ConvexDecomposition::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 962 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_ConvexDecomposition::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 962–1109

```
964 Объявляет — using namespace UE::Chaos::RigidAsset;
966 Если (!Bones.Mesh || !Bones.Skeleton)
968   Возвращает {}
971 Объявляет — const int32 NumBones = Bones.SelectedBones.Num();
973 Объявляет — TArray<TPadded<TArray<FRigidAssetBoneGeometry>>> WorkerResults;
974 Вызывает WorkerResults.AddDefaulted(NumBones)
976 Объявляет — constexpr static int32 SerialThreshold_BoneDecompose = 4;
977 Объявляет — TArray<UE::Tasks::FTask> DecompTasks = DispatchTasks<SerialThreshold_BoneDecompose>(UE_SOURCE_LOCATION, NumBones, [this, &Bones, &WorkerResults](int32 BoneIndex) { const FRigidAssetBoneInfo& Bone = Bones.SelectedBones[BoneIndex]; { FBoneVertData BoneVerts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode); if(BoneVerts.Positions.Num() == 0) { // No influences, make a small sphere and warn // #TODO pass context through for dataflow warnings WorkerResults[BoneIndex].Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f))); return; } UE::Geometry::FConvexDecomposition3 Decomp; UE::Geometry::FConvexDecomposition3::FPreprocessMeshOptions PreprocessOptions; // Merge edges by default and thicken up to 1cm if any axis is coplanar (flat mesh) PreprocessOptions.bMergeEdges = true; PreprocessOptions.ThickenInputAfterHullFailure = 1.0f; TArrayView<const FVector3f> PositionView(BoneVerts.Positions); TArrayView<const FIntVector3> IndexView(BoneVerts.Triangles); Decomp.InitializeFromIndexMesh(PositionView, IndexView, PreprocessOptions); Decomp.bTreatAsSolid = Decomp.IsInputSolid(); if(Method == EDecompositionMethod::Simple) { Decomp.Compute(FMath::Max(1, NumHulls)); } else { UE::Geometry::FNegativeSpaceSampleSettings NegativeSpaceSettings; NegativeSpaceSettings.ApplyDefaults(); NegativeSpaceSettings.bOnlyConnectedToHull = bOnlyConnectedToHull; NegativeSpaceSettings.MinRadius = NegativeSpaceMinRadius; NegativeSpaceSettings.ReduceRadiusMargin = NegativeSpaceTolerance; NegativeSpaceSettings.bRequireSearchSampleCoverage = true; NegativeSpaceSettings.bAllowSamplesInsideMesh = Decomp.bTreatAsSolid; Decomp.MaxConvexEdgePlanes = 4; Decomp.bSplitDisconnectedComponents = false; Decomp.ConvexEdgeAngleMoreSamplesThreshold = 180; Decomp.InitializeNegativeSpace(NegativeSpaceSettings); constexpr int32 MaxUnconstrainedSplits = 10000; const int32 NumSplits = NegativeSpaceMaxSplits > 0 ? NegativeSpaceMaxSplits : MaxUnconstrainedSplits; for(int32 SplitIndex = 0; SplitIndex < NumSplits; ++SplitIndex) { int32 NumPerformedSplits = Decomp.SplitWorst(false, 0, true, NegativeSpaceTolerance * 0.5); if(NumPerformedSplits == 0) { // No more splits possible - decomp is complete break; } if(SplitIndex == MaxUnconstrainedSplits - 1) { UE_LOGF(LogBoneGeometryGenerators, Warning, "Decomposition ran maximum number of splits (%d), potentially stuck in a splitting loop", MaxUnconstrainedSplits); } } Decomp.FixHullOverlapsInNegativeSpace(); UE::Geometry::FConvexDecomposition3::FMergeSettings MergeSettings; MergeSettings.TargetNumParts = NegativeSpaceMaxSplits > 0 ? NegativeSpaceMaxSplits : -1; MergeSettings.MinThicknessTolerance = MinThicknessTolerance; MergeSettings.bAllowCompact = true; Decomp.MergeBest(MergeSettings); } const int32 NumComputedHulls = Decomp.NumHulls(); WorkerResults[BoneIndex].Reserve(NumComputedHulls); for(int32 HullIndex = 0; HullIndex < NumComputedHulls; ++HullIndex) { TSharedPtr<FKConvexElem> NewConvex = MakeShared<FKConvexElem>(); if(bSimplifyHulls) { UE::Geometry::FDynamicMesh3 HullMesh = Decomp.GetHullMesh(HullIndex); UE::Geometry::FMeshConvexHull::FSimplifyOptions Options{ SimplifyTargetMaxFaces, SimplifyGeometricToleranceAfterTarget }; if(!ensure(UE::Geometry::FMeshConvexHull::SimplifyHull(HullMesh, Options))) { UE_LOGF(LogBoneGeometryGenerators, Error, "Simplification failed for convex hull %d of %d, skipping", HullIndex, NumComputedHulls); continue; } for(int32 MeshVertIndex : HullMesh.VertexIndicesItr()) { NewConvex->VertexData.Add(static_cast<FVector>(HullMesh.GetVertex(MeshVertIndex))); } } else { TArray<FVector3f> DecompVerts = Decomp.GetVertices<float>(HullIndex); for(const FVector3f& Vert : DecompVerts) { NewConvex->VertexData.Add(static_cast<FVector>(Vert)); } } NewConvex->UpdateElemBox(); WorkerResults[BoneIndex].Emplace(Bone, FSimpleGeometry(NewConvex)); } } });
1096 Вызывает UE::Tasks::Wait(DecompTasks)
1098 Объявляет — TArray<FRigidAssetBoneGeometry> Result;
1100 Объявляет — const int32 TotalNumGeometry = Algo::TransformAccumulate(WorkerResults, [](const TArray<FRigidAssetBoneGeometry>& Item) { return Item.Num(); }, 0);
1101 Вызывает Result.Reserve(TotalNumGeometry)
1103 Перебор — for(const TArray<FRigidAssetBoneGeometry>& BoneGeometry : WorkerResults)
1105   Вызывает Result.Append(BoneGeometry)
1108 Возвращает Result
```

<a id="sym-224296"></a>

## UBoneGeometryGenerator_ConvexDecomposition::Build::__anonf15c3f120702

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 978 · function

```
UBoneGeometryGenerator_ConvexDecomposition::Build::__anonf15c3f120702(int32 BoneIndex)
```

Лямбда AST · строки 978–1095

```
977 Захват лямбды — [this, &Bones, &WorkerResults]
979 Объявляет — const FRigidAssetBoneInfo& Bone = Bones.SelectedBones[BoneIndex];
982 Объявляет — FBoneVertData BoneVerts = GetMergedBoneVertexData(Bone, Bones.Mesh, BaseSettings.SourceLod, BaseSettings.VertexMode);
984 Если (BoneVerts.Positions.Num() == 0)
988   Вызывает WorkerResults[BoneIndex].Emplace(Bone, FSimpleGeometry(MakeShared<FKSphereElem>(5.0f)))
989   Завершает вызов без значения
992 Объявляет — UE::Geometry::FConvexDecomposition3 Decomp;
993 Объявляет — UE::Geometry::FConvexDecomposition3::FPreprocessMeshOptions PreprocessOptions;
996 Записывает в PreprocessOptions.bMergeEdges значение true
997 Записывает в PreprocessOptions.ThickenInputAfterHullFailure значение 1.0f
999 Объявляет — TArrayView<const FVector3f> PositionView(BoneVerts.Positions);
1000 Объявляет — TArrayView<const FIntVector3> IndexView(BoneVerts.Triangles);
1001 Вызывает Decomp.InitializeFromIndexMesh(PositionView, IndexView, PreprocessOptions)
1003 Записывает в Decomp.bTreatAsSolid значение Decomp.IsInputSolid()
1005 Если (Method == EDecompositionMethod::Simple)
1007   Вызывает Decomp.Compute(FMath::Max(1, NumHulls))
1009 Иначе
1011   Объявляет — UE::Geometry::FNegativeSpaceSampleSettings NegativeSpaceSettings;
1013   Вызывает NegativeSpaceSettings.ApplyDefaults()
1014   Записывает в NegativeSpaceSettings.bOnlyConnectedToHull значение bOnlyConnectedToHull
1015   Записывает в NegativeSpaceSettings.MinRadius значение NegativeSpaceMinRadius
1016   Записывает в NegativeSpaceSettings.ReduceRadiusMargin значение NegativeSpaceTolerance
1017   Записывает в NegativeSpaceSettings.bRequireSearchSampleCoverage значение true
1018   Записывает в NegativeSpaceSettings.bAllowSamplesInsideMesh значение Decomp.bTreatAsSolid
1020   Записывает в Decomp.MaxConvexEdgePlanes значение 4
1021   Записывает в Decomp.bSplitDisconnectedComponents значение false
1022   Записывает в Decomp.ConvexEdgeAngleMoreSamplesThreshold значение 180
1023   Вызывает Decomp.InitializeNegativeSpace(NegativeSpaceSettings)
1025   Объявляет — constexpr int32 MaxUnconstrainedSplits = 10000;
1026   Объявляет — const int32 NumSplits = NegativeSpaceMaxSplits > 0 ? NegativeSpaceMaxSplits : MaxUnconstrainedSplits;
1028   Цикл — for(int32 SplitIndex = 0; SplitIndex < NumSplits; ++SplitIndex)
1030     Объявляет — int32 NumPerformedSplits = Decomp.SplitWorst(false, 0, true, NegativeSpaceTolerance * 0.5);
1032     Если (NumPerformedSplits == 0)
1035       Выходит из ближайшего цикла или switch — break;
1038     Если (SplitIndex == MaxUnconstrainedSplits - 1)
1040       Вызывает UE_LOGF(LogBoneGeometryGenerators, Warning, "Decomposition ran maximum number of splits (%d), potentially stuck in a splitting loop", MaxUnconstrainedSplits)
1044   Вызывает Decomp.FixHullOverlapsInNegativeSpace()
1046   Объявляет — UE::Geometry::FConvexDecomposition3::FMergeSettings MergeSettings;
1047   Записывает в MergeSettings.TargetNumParts значение NegativeSpaceMaxSplits > 0 ? NegativeSpaceMaxSplits : -1
1048   Записывает в MergeSettings.MinThicknessTolerance значение MinThicknessTolerance
1049   Записывает в MergeSettings.bAllowCompact значение true
1051   Вызывает Decomp.MergeBest(MergeSettings)
1054 Объявляет — const int32 NumComputedHulls = Decomp.NumHulls();
1055 Вызывает WorkerResults[BoneIndex].Reserve(NumComputedHulls)
1057 Цикл — for(int32 HullIndex = 0; HullIndex < NumComputedHulls; ++HullIndex)
1059   Объявляет — TSharedPtr<FKConvexElem> NewConvex = MakeShared<FKConvexElem>();
1061   Если (bSimplifyHulls)
1063     Объявляет — UE::Geometry::FDynamicMesh3 HullMesh = Decomp.GetHullMesh(HullIndex);
1065     Объявляет — UE::Geometry::FMeshConvexHull::FSimplifyOptions Options{ SimplifyTargetMaxFaces, SimplifyGeometricToleranceAfterTarget };
1070     Если (!ensure(UE::Geometry::FMeshConvexHull::SimplifyHull(HullMesh, Options)))
1072       Вызывает UE_LOGF(LogBoneGeometryGenerators, Error, "Simplification failed for convex hull %d of %d, skipping", HullIndex, NumComputedHulls)
1073       Переходит к следующей итерации — continue;
1076     Перебор — for(int32 MeshVertIndex : HullMesh.VertexIndicesItr())
1078       Вызывает NewConvex->VertexData.Add(static_cast<FVector>(HullMesh.GetVertex(MeshVertIndex)))
1081   Иначе
1083     Объявляет — TArray<FVector3f> DecompVerts = Decomp.GetVertices<float>(HullIndex);
1084     Перебор — for(const FVector3f& Vert : DecompVerts)
1086       Вызывает NewConvex->VertexData.Add(static_cast<FVector>(Vert))
1090   Вызывает NewConvex->UpdateElemBox()
1092   Вызывает WorkerResults[BoneIndex].Emplace(Bone, FSimpleGeometry(NewConvex))
```

<a id="sym-224297"></a>

## UBoneGeometryGenerator_ConvexDecomposition::Build::__anonf15c3f120802

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.cpp, строка 1100 · function

```
UBoneGeometryGenerator_ConvexDecomposition::Build::__anonf15c3f120802(const TArray<FRigidAssetBoneGeometry>& Item)
```

Лямбда AST · строки 1100–1100

```
1100 Захват лямбды — []
1100 Возвращает Item.Num()
```

<a id="sym-224298"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBoneGeometryGenerators,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-224299"></a>

## UE::Dataflow::RegisterBoneGeometryGeneratorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 18 · prototype

```
void UE::Dataflow::RegisterBoneGeometryGeneratorNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224261)

<a id="sym-224300"></a>

## MergeSelection

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 149 · prototype

```
FRigidAssetBoneSelection MergeSelection(const FBaseGenerationSettings & Settings,const FRigidAssetBoneSelection & InSelectionSorted)
```

[Разбор связанной реализации](symbols-0225.md#sym-224277)

Комментарий исходника

```
Given a bone selection, produce a set of merged bones according the the specified generation settings
@param Settings Generation setting to apply for the merge algorithm
@param InSelectionSorted A pre-sorted selection of bones
```

<a id="sym-224301"></a>

## UBoneGeometryGenerator::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 161 · function

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator::Build(FRigidAssetBoneSelection Bones)
```

AST · строки 161–164

```
163 Возвращает {}
```

<a id="sym-224302"></a>

## UBoneGeometryGenerator::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 167 · prototype

```
bool UBoneGeometryGenerator::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224272)

<a id="sym-224303"></a>

## UBoneGeometryGenerator::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 168 · prototype

```
bool UBoneGeometryGenerator::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224273)

<a id="sym-224304"></a>

## UBoneGeometryGenerator::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 169 · prototype

```
void UBoneGeometryGenerator::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224274)

<a id="sym-224305"></a>

## UBoneGeometryGenerator_Box::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 192 · prototype

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Box::Build(FRigidAssetBoneSelection Bones)
```

[Разбор связанной реализации](symbols-0225.md#sym-224281)

<a id="sym-224306"></a>

## UBoneGeometryGenerator_Sphere::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 210 · prototype

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Sphere::Build(FRigidAssetBoneSelection Bones)
```

[Разбор связанной реализации](symbols-0225.md#sym-224282)

<a id="sym-224307"></a>

## UBoneGeometryGenerator_Sphere::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 213 · prototype

```
bool UBoneGeometryGenerator_Sphere::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224283)

<a id="sym-224308"></a>

## UBoneGeometryGenerator_Sphere::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 214 · prototype

```
bool UBoneGeometryGenerator_Sphere::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224284)

<a id="sym-224309"></a>

## UBoneGeometryGenerator_Sphere::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 215 · prototype

```
void UBoneGeometryGenerator_Sphere::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224285)

<a id="sym-224310"></a>

## UBoneGeometryGenerator_Capsule::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 245 · prototype

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Capsule::Build(FRigidAssetBoneSelection Bones)
```

[Разбор связанной реализации](symbols-0225.md#sym-224288)

<a id="sym-224311"></a>

## UBoneGeometryGenerator_Capsule::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 248 · prototype

```
bool UBoneGeometryGenerator_Capsule::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224291)

<a id="sym-224312"></a>

## UBoneGeometryGenerator_Capsule::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 249 · prototype

```
bool UBoneGeometryGenerator_Capsule::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224292)

<a id="sym-224313"></a>

## UBoneGeometryGenerator_Capsule::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 250 · prototype

```
void UBoneGeometryGenerator_Capsule::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDataflowNode::FDebugDrawParameters & DebugDrawParameters,FRigidAssetBoneSelection Bones) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224293)

<a id="sym-224314"></a>

## UBoneGeometryGenerator_Convex::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 280 · prototype

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_Convex::Build(FRigidAssetBoneSelection Bones)
```

[Разбор связанной реализации](symbols-0225.md#sym-224294)

<a id="sym-224315"></a>

## UBoneGeometryGenerator_ConvexDecomposition::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 348 · prototype

```
TArray<FRigidAssetBoneGeometry> UBoneGeometryGenerator_ConvexDecomposition::Build(FRigidAssetBoneSelection Bones)
```

[Разбор связанной реализации](symbols-0225.md#sym-224295)

<a id="sym-224316"></a>

## FMakeBoxBoneGeometryGenerator::FMakeBoxBoneGeometryGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 366 · function

```
FMakeBoxBoneGeometryGenerator::FMakeBoxBoneGeometryGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 366–370

```
367 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
369 Вызывает Register()
```

<a id="sym-224317"></a>

## FMakeBoxBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 377 · prototype

```
void FMakeBoxBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224262)

<a id="sym-224318"></a>

## FMakeBoxBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 378 · prototype

```
void FMakeBoxBoneGeometryGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224263)

<a id="sym-224319"></a>

## FMakeSphereBoneGeometryGenerator::FMakeSphereBoneGeometryGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 391 · function

```
FMakeSphereBoneGeometryGenerator::FMakeSphereBoneGeometryGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 391–395

```
392 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
394 Вызывает Register()
```

<a id="sym-224320"></a>

## FMakeSphereBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 402 · prototype

```
void FMakeSphereBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224264)

<a id="sym-224321"></a>

## FMakeSphereBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 403 · prototype

```
void FMakeSphereBoneGeometryGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224265)

<a id="sym-224322"></a>

## FMakeCapsuleBoneGeometryGenerator::FMakeCapsuleBoneGeometryGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 416 · function

```
FMakeCapsuleBoneGeometryGenerator::FMakeCapsuleBoneGeometryGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 416–420

```
417 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
419 Вызывает Register()
```

<a id="sym-224323"></a>

## FMakeCapsuleBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 427 · prototype

```
void FMakeCapsuleBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224266)

<a id="sym-224324"></a>

## FMakeCapsuleBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 428 · prototype

```
void FMakeCapsuleBoneGeometryGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224267)

<a id="sym-224325"></a>

## FMakeConvexBoneGeometryGenerator::FMakeConvexBoneGeometryGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 441 · function

```
FMakeConvexBoneGeometryGenerator::FMakeConvexBoneGeometryGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 441–445

```
442 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
444 Вызывает Register()
```

<a id="sym-224326"></a>

## FMakeConvexBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 452 · prototype

```
void FMakeConvexBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224268)

<a id="sym-224327"></a>

## FMakeConvexBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 453 · prototype

```
void FMakeConvexBoneGeometryGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224269)

<a id="sym-224328"></a>

## FMakeConvexDecompBoneGeometryGenerator::FMakeConvexDecompBoneGeometryGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 466 · function

```
FMakeConvexDecompBoneGeometryGenerator::FMakeConvexDecompBoneGeometryGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 466–470

```
467 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
469 Вызывает Register()
```

<a id="sym-224329"></a>

## FMakeConvexDecompBoneGeometryGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 477 · prototype

```
void FMakeConvexDecompBoneGeometryGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224270)

<a id="sym-224330"></a>

## FMakeConvexDecompBoneGeometryGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/BoneGeometryGenerators.h, строка 478 · prototype

```
void FMakeConvexDecompBoneGeometryGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224271)

<a id="sym-224331"></a>

## UE::Dataflow::RegisterConstraintGeneratorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 12 · function

```
void UE::Dataflow::RegisterConstraintGeneratorNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FMakeSwingTwistConstraintGenerator. Сам вызов записан как отдельная инструкция.

AST · строки 12–16

```
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSwingTwistConstraintGenerator)
```

<a id="sym-224332"></a>

## GetMotionType

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 21 · function

```
EAngularConstraintMotion GetMotionType(float InLimit)
```

AST · строки 21–34

```
23 Если (InLimit == 0)
25   Возвращает ACM_Locked
28 Если (InLimit >= 180.0f)
30   Возвращает ACM_Free
33 Возвращает ACM_Limited
```

<a id="sym-224333"></a>

## UConstraintGenerator_SwingTwist::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 36 · function

```
TArray<TObjectPtr<UPhysicsConstraintTemplate>> UConstraintGenerator_SwingTwist::Build(TObjectPtr<UPhysicsConstraintTemplate> ConstraintTemplate,FRigidAssetBoneSelection Bones) const
```

AST · строки 36–96

```
38 Объявляет — TArray<TObjectPtr<UPhysicsConstraintTemplate>> Result;
41 Объявляет — const FReferenceSkeleton& RefSkel = Bones.Mesh->GetRefSkeleton();
42 Перебор — for(const FRigidAssetBoneInfo& Bone : Bones.SelectedBones)
44   Объявляет — int32 CurrParent = RefSkel.GetParentIndex(Bone.Index);
46   Цикл с условием — while(CurrParent != INDEX_NONE)
48     Объявляет — const FRigidAssetBoneInfo* ParentBone = Bones.SelectedBones.FindByPredicate([&CurrParent](const FRigidAssetBoneInfo& Item) { return Item.Index == CurrParent; });
53     Если (!ParentBone)
55       Записывает в CurrParent значение RefSkel.GetParentIndex(CurrParent)
56       Переходит к следующей итерации — continue;
60     Объявляет — TObjectPtr<UPhysicsConstraintTemplate> NewConstraint = NewObject<UPhysicsConstraintTemplate>();
61     Объявляет — FConstraintInstance& Defaults = NewConstraint->DefaultInstance;
63     Если (ConstraintTemplate)
65       Вызывает Defaults.CopyConstraintParamsFrom(&ConstraintTemplate->DefaultInstance)
68     Вызывает Defaults.SetAngularSwing1Limit(GetMotionType(Swing1Limit), Swing1Limit)
69     Вызывает Defaults.SetAngularSwing2Limit(GetMotionType(Swing2Limit), Swing2Limit)
70     Вызывает Defaults.SetAngularTwistLimit(GetMotionType(TwistLimit), TwistLimit)
72     Записывает в Defaults.JointName значение Bone.Name
73     Записывает в Defaults.ConstraintBone1 значение Bone.Name
74     Записывает в Defaults.ConstraintBone2 значение ParentBone->Name
76     Объявляет — FTransform ParentTm = CalculateRelativeBoneTransform(Bone.Name, ParentBone->Name, RefSkel);
77     Объявляет — FTransform ChildTm = FTransform::Identity;
79     Вызывает Defaults.SetRefPosition(EConstraintFrame::Frame1, ChildTm.GetTranslation())
80     Вызывает Defaults.SetRefOrientation(EConstraintFrame::Frame1, ChildTm.GetUnitAxis(EAxis::X), ChildTm.GetUnitAxis(EAxis::Y))
81     Вызывает Defaults.SetRefPosition(EConstraintFrame::Frame2, ParentTm.GetTranslation())
82     Вызывает Defaults.SetRefOrientation(EConstraintFrame::Frame2, ParentTm.GetUnitAxis(EAxis::X), ParentTm.GetUnitAxis(EAxis::Y))
84     Ветка препроцессора — #if WITH_EDITOR
86       Вызывает NewConstraint->SetDefaultProfile(Defaults)
89     Вызывает Result.Add(NewConstraint)
91     Выходит из ближайшего цикла или switch — break;
95 Возвращает Result
```

<a id="sym-224334"></a>

## UConstraintGenerator_SwingTwist::Build::__anon9269c3070102

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 49 · function

```
UConstraintGenerator_SwingTwist::Build::__anon9269c3070102(const FRigidAssetBoneInfo& Item)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&CurrParent]
50 Возвращает Item.Index == CurrParent
```

<a id="sym-224335"></a>

## FMakeSwingTwistConstraintGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 100 · function

```
void FMakeSwingTwistConstraintGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 100–107

```
102 Если (Out->IsA(&Generator))
104   Объявляет — TObjectPtr<UConstraintGenerator> OutGenerator = CastChecked<UConstraintGenerator>(StaticDuplicateObject(Generator, GetTransientPackage()));
105   Вызывает SetValue(Context, OutGenerator, &Generator)
```

<a id="sym-224336"></a>

## FMakeSwingTwistConstraintGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.cpp, строка 109 · function

```
void FMakeSwingTwistConstraintGenerator::Register()
```

AST · строки 109–114

```
111 Вызывает AddOutputs(Generator)
113 Записывает в Generator значение NewObject<UConstraintGenerator_SwingTwist>(GetOwner())
```

<a id="sym-224337"></a>

## UE::Dataflow::RegisterConstraintGeneratorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 13 · prototype

```
void UE::Dataflow::RegisterConstraintGeneratorNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224331)

<a id="sym-224338"></a>

## UConstraintGenerator::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 39 · function

```
TArray<TObjectPtr<UPhysicsConstraintTemplate>> UConstraintGenerator::Build(TObjectPtr<UPhysicsConstraintTemplate> ConstraintTemplate,FRigidAssetBoneSelection Bones) const
```

AST · строки 39–42

```
41 Возвращает {}
```

<a id="sym-224339"></a>

## UConstraintGenerator_SwingTwist::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 63 · prototype

```
TArray<TObjectPtr<UPhysicsConstraintTemplate>> UConstraintGenerator_SwingTwist::Build(TObjectPtr<UPhysicsConstraintTemplate> ConstraintTemplate,FRigidAssetBoneSelection Bones) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224333)

<a id="sym-224340"></a>

## FMakeSwingTwistConstraintGenerator::FMakeSwingTwistConstraintGenerator

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 90 · function

```
FMakeSwingTwistConstraintGenerator::FMakeSwingTwistConstraintGenerator(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 90–94

```
91 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
93 Вызывает Register()
```

<a id="sym-224341"></a>

## FMakeSwingTwistConstraintGenerator::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 101 · prototype

```
void FMakeSwingTwistConstraintGenerator::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224335)

<a id="sym-224342"></a>

## FMakeSwingTwistConstraintGenerator::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/ConstraintGenerators.h, строка 102 · prototype

```
void FMakeSwingTwistConstraintGenerator::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224336)

<a id="sym-224343"></a>

## UE::Dataflow::RegisterSimulationAffectorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 14 · function

```
void UE::Dataflow::RegisterSimulationAffectorNodes()
```

AST · строки 14–20

```
16 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowSimulationAffectorTypes)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSimulationAccelerationAffectorNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSimulationWindAffectorNode)
```

<a id="sym-224344"></a>

## FDataflowSimulationAccelerationAffector::Process

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 25 · function

```
void FDataflowSimulationAccelerationAffector::Process(const TArray<ImmediatePhysics::FActorHandle * > & Actors) const
```

AST · строки 25–34

```
27 Перебор — for (ImmediatePhysics::FActorHandle* Actor : Actors)
29   Если (Actor && Actor->IsSimulated())
31     Вызывает Actor->AddForce(Acceleration, ImmediatePhysics::EForceType::AddAcceleration)
```

<a id="sym-224345"></a>

## FDataflowSimulationAccelerationAffectorNode::FDataflowSimulationAccelerationAffectorNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 36 · function

```
FDataflowSimulationAccelerationAffectorNode::FDataflowSimulationAccelerationAffectorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 36–40

```
37 Инициализирует — : FDataflowNode(InParam, InGuid)
39 Вызывает RegisterOutputConnection(&Affector)
```

<a id="sym-224346"></a>

## FDataflowSimulationAccelerationAffectorNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 42 · function

```
void FDataflowSimulationAccelerationAffectorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 42–46

```
44 Вызывает check(Out->IsA(&Affector))
45 Вызывает SetValue(Context, Affector, &Affector)
```

<a id="sym-224347"></a>

## FDataflowSimulationWindAffector::Process

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 50 · function

```
void FDataflowSimulationWindAffector::Process(const TArray<ImmediatePhysics::FActorHandle * > & Actors) const
```

AST · строки 50–79

```
52 Объявляет — const FVector NormalizedWindDirection = WindDirection.GetSafeNormal(0, FVector::XAxisVector);
53 Объявляет — const float WindSpeedInCmPerSecond = FUnitConversion::Convert(WindSpeed, EUnit::KilometersPerHour, EUnit::CentimetersPerSecond);
54 Объявляет — const float AirDensityInKgPerCm3 = FUnitConversion::Convert(AirDensity, EUnit::KilogramsPerCubicMeter, EUnit::KilogramsPerCubicCentimeter);
55 Объявляет — const FVector WindVelocitySquared = NormalizedWindDirection * ( WindSpeedInCmPerSecond * WindSpeedInCmPerSecond);
56 Объявляет — const FVector WindPressure = (WindVelocitySquared * AirDensityInKgPerCm3 * 0.5f);
58 Перебор — for (ImmediatePhysics::FActorHandle* Actor : Actors)
60   Если (Actor && Actor->IsSimulated())
62     Если (const Chaos::FGeometryParticleHandle* Particle = Actor->GetParticle())
64       Объявляет — const FTransform ActorTransform = Actor->GetWorldTransform();
66       Объявляет — const float TotalVolumeInCm3 = Particle->LocalBounds().GetVolume();
67       Объявляет — const float CubeSizeInCm = FMath::Pow(TotalVolumeInCm3, 1.0 / 3.0);
68       Объявляет — const float EstimatedAreaInCm2 = CubeSizeInCm * CubeSizeInCm;
71       Объявляет — const float DotProductWithZAxis = ActorTransform.GetUnitAxis(EAxis::Z).Dot(NormalizedWindDirection);
72       Объявляет — const float FacingFactor = FMath::Clamp(1.0 - FMath::Abs(DotProductWithZAxis), 0.0, 1.0);
74       Объявляет — const FVector WindForce = (EstimatedAreaInCm2 * FacingFactor) * WindPressure;
75       Вызывает Actor->AddForce(WindForce)
```

<a id="sym-224348"></a>

## FDataflowSimulationWindAffectorNode::FDataflowSimulationWindAffectorNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 81 · function

```
FDataflowSimulationWindAffectorNode::FDataflowSimulationWindAffectorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 81–85

```
82 Инициализирует — : FDataflowNode(InParam, InGuid)
84 Вызывает RegisterOutputConnection(&Affector)
```

<a id="sym-224349"></a>

## FDataflowSimulationWindAffectorNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.cpp, строка 87 · function

```
void FDataflowSimulationWindAffectorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 87–91

```
89 Вызывает check(Out->IsA(&Affector))
90 Вызывает SetValue(Context, Affector, &Affector)
```

<a id="sym-224350"></a>

## FDataflowSimulationAffector::~FDataflowSimulationAffector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 16 · prototype

```
FDataflowSimulationAffector::~FDataflowSimulationAffector()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224351"></a>

## FDataflowSimulationAffector::Process

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 17 · function

```
void FDataflowSimulationAffector::Process(const TArray<ImmediatePhysics::FActorHandle * > & Actors) const
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-224352"></a>

## UE::Dataflow::RegisterSimulationAffectorNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 31 · prototype

```
void UE::Dataflow::RegisterSimulationAffectorNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224343)

<a id="sym-224353"></a>

## FDataflowSimulationAccelerationAffector::~FDataflowSimulationAccelerationAffector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 41 · prototype

```
FDataflowSimulationAccelerationAffector::~FDataflowSimulationAccelerationAffector()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224354"></a>

## FDataflowSimulationAccelerationAffector::Process

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 42 · prototype

```
void FDataflowSimulationAccelerationAffector::Process(const TArray<ImmediatePhysics::FActorHandle * > & Actors) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224344)

<a id="sym-224355"></a>

## FDataflowSimulationAccelerationAffectorNode::FDataflowSimulationAccelerationAffectorNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 59 · prototype

```
FDataflowSimulationAccelerationAffectorNode::FDataflowSimulationAccelerationAffectorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0225.md#sym-224345)

<a id="sym-224356"></a>

## FDataflowSimulationAccelerationAffectorNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 65 · prototype

```
void FDataflowSimulationAccelerationAffectorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224346)

<a id="sym-224357"></a>

## FDataflowSimulationWindAffector::~FDataflowSimulationWindAffector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 75 · prototype

```
FDataflowSimulationWindAffector::~FDataflowSimulationWindAffector()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224358"></a>

## FDataflowSimulationWindAffector::Process

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 76 · prototype

```
void FDataflowSimulationWindAffector::Process(const TArray<ImmediatePhysics::FActorHandle * > & Actors) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224347)

<a id="sym-224359"></a>

## FDataflowSimulationWindAffectorNode::FDataflowSimulationWindAffectorNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 99 · prototype

```
FDataflowSimulationWindAffectorNode::FDataflowSimulationWindAffectorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0225.md#sym-224348)

<a id="sym-224360"></a>

## FDataflowSimulationWindAffectorNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/Generators/SimulationAffector.h, строка 105 · prototype

```
void FDataflowSimulationWindAffectorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224349)

<a id="sym-224361"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 19 · function

```
FPhysicsAssetBuilder UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make(TObjectPtr<USkeleton> InTargetSkeleton)
```

AST · строки 19–25

```
21 Объявляет — FPhysicsAssetBuilder Builder;
22 Записывает в Builder.TargetSkeleton значение InTargetSkeleton
24 Возвращает Builder
```

<a id="sym-224362"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 27 · function

```
FPhysicsAssetBuilder UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make(TObjectPtr<USkeleton> InTargetSkeleton,const TArray<TObjectPtr<USkeletalBodySetup>> & InBodies,const TArray<TObjectPtr<UPhysicsConstraintTemplate>> & InConstraints)
```

AST · строки 27–36

```
29 Объявляет — FPhysicsAssetBuilder Builder;
31 Записывает в Builder.TargetSkeleton значение InTargetSkeleton
32 Записывает в Builder.Bodies значение InBodies
33 Записывает в Builder.Constraints значение InConstraints
35 Возвращает Builder
```

<a id="sym-224363"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Body

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 38 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Body(TObjectPtr<USkeletalBodySetup> NewBody)
```

Границы Ctags · строки 38–43

```
40 Вызывает Bodies.Add(NewBody)
42 Возвращает *this
```

<a id="sym-224364"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Joint

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 45 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Joint(TObjectPtr<UPhysicsConstraintTemplate> NewJoint)
```

Границы Ctags · строки 45–50

```
47 Вызывает Constraints.Add(NewJoint)
49 Возвращает *this
```

<a id="sym-224365"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::JoinLast

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 52 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::JoinLast(TObjectPtr<UPhysicsConstraintTemplate> NewJoint)
```

Границы Ctags · строки 52–71

```
55 Объявляет — const int32 NumBodies = Bodies.Num();
56 Если (NumBodies > 1)
58   Объявляет — TObjectPtr<USkeletalBodySetup> BodiesToJoin[] = { Bodies[NumBodies - 2], Bodies[NumBodies - 1] };
60   Записывает в NewJoint->DefaultInstance.ConstraintBone1 значение BodiesToJoin[0]->BoneName
61   Записывает в NewJoint->DefaultInstance.ConstraintBone2 значение BodiesToJoin[1]->BoneName
63   Вызывает Constraints.Add(NewJoint)
65 Иначе
67   Вызывает UE_LOGF(LogTemp, Error, "JoinLast called with less than two available bodies in the builder - cannot join these bodies")
70 Возвращает *this
```

<a id="sym-224366"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 73 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path(FString InDesiredPath)
```

Границы Ctags · строки 73–78

```
75 Записывает в DesiredPath значение InDesiredPath
77 Возвращает *this
```

<a id="sym-224367"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 80 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path(TObjectPtr<UObject> InObjectReferenceForPath)
```

Границы Ctags · строки 80–85

```
82 Записывает в DesiredPath значение InObjectReferenceForPath->GetPathName()
84 Возвращает *this
```

<a id="sym-224368"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::SetTargetAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 87 · function

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::SetTargetAsset(TObjectPtr<UPhysicsAsset> InAsset)
```

Границы Ctags · строки 87–92

```
89 Записывает в TargetAsset значение InAsset
91 Возвращает *this
```

<a id="sym-224369"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 94 · function

```
TObjectPtr<UPhysicsAsset> UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Build()
```

AST · строки 94–173

```
96 Если (!TargetAsset)
98   Вызывает CreateNewAsset()
101   Если (!TargetAsset)
103     Возвращает nullptr
108 Перебор — for(TObjectPtr<USkeletalBodySetup> BodyToRename : TargetAsset->SkeletalBodySetups)
110   Вызывает verify(BodyToRename->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors))
113 Перебор — for(TObjectPtr<UPhysicsConstraintTemplate> ConstraintToRename : TargetAsset->ConstraintSetup)
115   Вызывает verify(ConstraintToRename->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors))
119 Записывает в TargetAsset->SkeletalBodySetups значение Bodies
120 Записывает в TargetAsset->ConstraintSetup значение Constraints
122 Перебор — for(TObjectPtr<USkeletalBodySetup> BodyToRename : TargetAsset->SkeletalBodySetups)
124   Вызывает verify(BodyToRename->Rename(nullptr, TargetAsset, REN_DontCreateRedirectors))
127 Перебор — for(TObjectPtr<UPhysicsConstraintTemplate> ConstraintToRename : TargetAsset->ConstraintSetup)
129   Вызывает verify(ConstraintToRename->Rename(nullptr, TargetAsset, REN_DontCreateRedirectors))
132 Вызывает TargetAsset->UpdateBodySetupIndexMap()
133 Вызывает TargetAsset->UpdateBoundsBodiesArray()
136 Перебор — for(TObjectPtr<UPhysicsConstraintTemplate> Constraint : TargetAsset->ConstraintSetup)
138   Объявляет — const int32 Indices[] = { TargetAsset->FindBodyIndex(Constraint->DefaultInstance.ConstraintBone1), TargetAsset->FindBodyIndex(Constraint->DefaultInstance.ConstraintBone2) };
143   Если (Indices[0] == INDEX_NONE || Indices[1] == INDEX_NONE)
145     Переходит к следующей итерации — continue;
148   Вызывает TargetAsset->DisableCollision(Indices[0], Indices[1])
152 Цикл — for(FThreadSafeObjectIterator Iter(USkeletalMeshComponent::StaticClass()); Iter; ++Iter)
154   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(*Iter);
156   Если (!SkeletalMeshComponent || !SkeletalMeshComponent->IsRegistered())
159     Переходит к следующей итерации — continue;
162   Если (SkeletalMeshComponent->GetPhysicsAsset() == TargetAsset)
164     Если (SkeletalMeshComponent->IsPhysicsStateCreated())
166       Вызывает SkeletalMeshComponent->RecreatePhysicsState()
167       Вызывает SkeletalMeshComponent->UpdateHasValidBodies()
172 Возвращает TargetAsset
```

<a id="sym-224370"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::FPhysicsAssetBuilder

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 175 · function

```
UE::Chaos::RigidAsset::FPhysicsAssetBuilder::FPhysicsAssetBuilder()
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-224371"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::CreateNewAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.cpp, строка 179 · function

```
void UE::Chaos::RigidAsset::FPhysicsAssetBuilder::CreateNewAsset()
```

AST · строки 179–197

```
181 Ветка препроцессора — #if WITH_EDITOR
182   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
183   Объявляет — FString UniquePackageName;
184   Объявляет — FString UniqueAssetName;
186   Если (DesiredPath.IsEmpty())
188     Записывает в DesiredPath значение "/"
191   Вызывает AssetTools.CreateUniqueAssetName(DesiredPath, TEXT(""), UniquePackageName, UniqueAssetName)
193   Записывает в TargetAsset значение CastChecked<UPhysicsAsset>(AssetTools.CreateAsset(*UniqueAssetName, *UniquePackageName, UPhysicsAsset::StaticClass(), nullptr))
194   Ветка препроцессора — #else
195     Вызывает ensureMsgf(false, TEXT("Attempted to create a new asset package outside of the editor. At runtime use SetTargetAsset in order to use FPhysicsAssetBuilder"))
```

<a id="sym-224372"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 25 · prototype

```
FPhysicsAssetBuilder UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make(TObjectPtr<USkeleton> InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0225.md#sym-224361)

Комментарий исходника

```
Overloads for creating a builder from required data.
```

<a id="sym-224373"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 26 · prototype

```
FPhysicsAssetBuilder UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make(TObjectPtr<USkeleton> InTargetSkeleton,const TArray<TObjectPtr<USkeletalBodySetup>> & InBodies,const TArray<TObjectPtr<UPhysicsConstraintTemplate>> & InConstraints)
```

[Разбор связанной реализации](symbols-0225.md#sym-224362)

<a id="sym-224374"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Body

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 29 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Body(TObjectPtr<USkeletalBodySetup> NewBody)
```

[Разбор связанной реализации](symbols-0225.md#sym-224363)

Комментарий исходника

```
Append a new body to the asset
```

<a id="sym-224375"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Joint

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 32 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Joint(TObjectPtr<UPhysicsConstraintTemplate> NewJoint)
```

[Разбор связанной реализации](symbols-0225.md#sym-224364)

Комментарий исходника

```
Append a new constraint to the asset
```

<a id="sym-224376"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::JoinLast

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 35 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::JoinLast(TObjectPtr<UPhysicsConstraintTemplate> NewJoint)
```

[Разбор связанной реализации](symbols-0225.md#sym-224365)

Комментарий исходника

```
Apply the provided constraint template to the last pair of bodies in the builder
```

<a id="sym-224377"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 38 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path(FString InDesiredPath)
```

[Разбор связанной реализации](symbols-0225.md#sym-224366)

Комментарий исходника

```
If not targetting a specific asset, set the path to where the resulting asset will be stored
```

<a id="sym-224378"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 39 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Path(TObjectPtr<UObject> InObjectReferenceForPath)
```

[Разбор связанной реализации](symbols-0225.md#sym-224367)

<a id="sym-224379"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::SetTargetAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 42 · prototype

```
FPhysicsAssetBuilder & UE::Chaos::RigidAsset::FPhysicsAssetBuilder::SetTargetAsset(TObjectPtr<UPhysicsAsset> InAsset)
```

[Разбор связанной реализации](symbols-0225.md#sym-224368)

Комментарий исходника

```
Set a target asset instead of a path - this asset will be overwritten with new state when Build() is called
```

<a id="sym-224380"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Build

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 45 · prototype

```
TObjectPtr<UPhysicsAsset> UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Build()
```

[Разбор связанной реализации](symbols-0225.md#sym-224369)

Комментарий исходника

```
Finalize the physics asset and apply the builder to it
```

<a id="sym-224381"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::FPhysicsAssetBuilder

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 49 · prototype

```
UE::Chaos::RigidAsset::FPhysicsAssetBuilder::FPhysicsAssetBuilder()
```

[Разбор связанной реализации](symbols-0225.md#sym-224370)

<a id="sym-224382"></a>

## UE::Chaos::RigidAsset::FPhysicsAssetBuilder::CreateNewAsset

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetBuilder.h, строка 51 · prototype

```
void UE::Chaos::RigidAsset::FPhysicsAssetBuilder::CreateNewAsset()
```

[Разбор связанной реализации](symbols-0225.md#sym-224371)

<a id="sym-224383"></a>

## FDataflowPhysicsAssetTerminalNode::FDataflowPhysicsAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 28 · function

```
FDataflowPhysicsAssetTerminalNode::FDataflowPhysicsAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 28–33

```
29 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
31 Вызывает RegisterInputConnection(&State)
32 Вызывает RegisterInputConnection(&PhysicsAsset)
```

<a id="sym-224384"></a>

## FDataflowPhysicsAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 35 · function

```
void FDataflowPhysicsAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 35–53

```
37 Объявляет — UPhysicsAsset* Target = Asset ? Cast<UPhysicsAsset>(Asset->GetOuter()) : nullptr;
39 Если (!Target)
41   Записывает в Target значение GetValue(Context, &PhysicsAsset)
44 Если (Target)
46   Объявляет — const FPhysicsAssetDataflowState InState = GetValue(Context, &State);
47   Вызывает InState.DebugLog()
49   Вызывает UE::Chaos::RigidAsset::FPhysicsAssetBuilder::Make(InState.GetSkeleton(), InState.GetBodies().ToArray(), InState.Constraints.ToArray()) .SetTargetAsset(Target) .Build()
```

<a id="sym-224385"></a>

## FDataflowPhysicsAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 55 · function

```
void FDataflowPhysicsAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-224386"></a>

## UE::Dataflow::RegisterPhysicsAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 59 · function

```
void UE::Dataflow::RegisterPhysicsAssetTerminalNode()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowPhysicsAssetTerminalNode. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 59–62

```
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPhysicsAssetTerminalNode)
```

<a id="sym-224387"></a>

## UE::Dataflow::RegisterPhysicsAssetNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 64 · function

```
void UE::Dataflow::RegisterPhysicsAssetNodes()
```

Границы Ctags · строки 64–94

```
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPhysicsAssetMakeState)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPhysicsAssetAddBody)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMakeBody)
72 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSetBodyGeometry)
75 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMakeJoint)
76 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAutoConstrainBodies)
79 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAggGeomAddShape)
80 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCreateGeometryForBones)
83 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowNewBoneSelection)
84 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAppendBoneSelection)
85 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSelectBonesByName)
86 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSelectConnectedBones)
87 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMergeBoneSelection)
89 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRigidSimulationCachingNode)
92 Вызывает RegisterBoneGeometryGeneratorNodes()
93 Вызывает RegisterConstraintGeneratorNodes()
```

<a id="sym-224388"></a>

## FDataflowPhysicsAssetAddBody::FDataflowPhysicsAssetAddBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 96 · function

```
FDataflowPhysicsAssetAddBody::FDataflowPhysicsAssetAddBody(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 96–101

```
97 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
99 Вызывает AddInputs(Body, State)
100 Вызывает AddPassthroughs(State)
```

<a id="sym-224389"></a>

## FDataflowPhysicsAssetAddBody::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 103 · function

```
void FDataflowPhysicsAssetAddBody::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 103–118

```
105 Если (Out->IsA(&State))
107   Объявляет — USkeletalBodySetup* InBody = GetValue(Context, &Body);
109   Объявляет — FPhysicsAssetDataflowState InState = GetValue(Context, &State);
111   Если (InBody && InBody->BoneName != NAME_None)
113     Вызывает InState.SetBody(InBody->BoneName, InBody)
116   Вызывает SetValue(Context, InState, &State)
```

<a id="sym-224390"></a>

## FDataflowDebugDrawBodySetupObject::FDataflowDebugDrawBodySetupObject

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 122 · function

```
FDataflowDebugDrawBodySetupObject::FDataflowDebugDrawBodySetupObject(IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements,TObjectPtr<USkeletalBodySetup> InBody)
```

AST · строки 122–126

```
123 Инициализирует — : FDataflowDebugDrawBaseObject(InDataflowElements) , Body(InBody)
125 Пустое тело функции.
```

<a id="sym-224391"></a>

## FDataflowDebugDrawBodySetupObject::PopulateDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 128 · function

```
void FDataflowDebugDrawBodySetupObject::PopulateDataflowElements()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-224392"></a>

## FDataflowDebugDrawBodySetupObject::DrawDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 132 · function

```
void FDataflowDebugDrawBodySetupObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

AST · строки 132–147

```
134 Если (!Body)
136   Завершает вызов без значения
139 Объявляет — const FKAggregateGeom& Geom = Body->AggGeom;
140 Объявляет — const int32 NumGeoms = Geom.GetElementCount();
142 Цикл — for(int32 Index = 0; Index < NumGeoms; ++Index)
144   Объявляет — const FKShapeElem* Elem = Geom.GetElement(Index);
145   Вызывает Elem->DrawElemWire(PDI, Elem->GetTransform(), 1.0f, FColor::White)
```

<a id="sym-224393"></a>

## FDataflowDebugDrawBodySetupObject::ComputeBoundingBox

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 149 · function

```
FBox FDataflowDebugDrawBodySetupObject::ComputeBoundingBox() const
```

AST · строки 149–157

```
151 Если (!Body)
153   Возвращает FBox(EForceInit::ForceInitToZero)
156 Возвращает Body->AggGeom.CalcAABB(FTransform::Identity)
```

<a id="sym-224394"></a>

## FDataflowDebugDrawBoneSelectionObject::FDataflowDebugDrawBoneSelectionObject

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 165 · function

```
FDataflowDebugDrawBoneSelectionObject::FDataflowDebugDrawBoneSelectionObject(IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements,FRigidAssetBoneSelection InSelection)
```

AST · строки 165–169

```
166 Инициализирует — : FDataflowDebugDrawBaseObject(InDataflowElements) , Selection(InSelection)
168 Пустое тело функции.
```

<a id="sym-224395"></a>

## FDataflowDebugDrawBoneSelectionObject::PopulateDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 171 · function

```
void FDataflowDebugDrawBoneSelectionObject::PopulateDataflowElements()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-224396"></a>

## FDataflowDebugDrawBoneSelectionObject::DrawDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 175 · function

```
void FDataflowDebugDrawBoneSelectionObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

AST · строки 175–224

```
177 Если (!Selection.Mesh)
179   Завершает вызов без значения
182 Объявляет — FReferenceSkeleton& RefSkel = Selection.Mesh->GetRefSkeleton();
184 Объявляет — const int32 NumBones = RefSkel.GetNum();
185 Объявляет — TArray<FTransform> BoneTransforms;
186 Объявляет — TArray<FBoneIndexType> RequiredBones;
187 Объявляет — TArray<FLinearColor> BoneColors;
188 Объявляет — TArray<int32> SelectedBones;
189 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
191 Вызывает RefSkel.GetBoneAbsoluteTransforms(BoneTransforms)
193 Цикл — for(int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
195   Вызывает RequiredBones.Add(BoneIndex)
198 Перебор — for(const FRigidAssetBoneInfo& Bone : Selection.SelectedBones)
200   Вызывает SelectedBones.Add(Bone.Index)
203 Объявляет — FSkelDebugDrawConfig DrawConfig;
204 Записывает в DrawConfig.bUseMultiColorAsDefaultColor значение false
205 Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::All
206 Записывает в DrawConfig.BoneDrawSize значение 1.f
207 Записывает в DrawConfig.bAddHitProxy значение false
208 Записывает в DrawConfig.bForceDraw значение true
209 Записывает в DrawConfig.DefaultBoneColor значение FLinearColor::Gray
210 Записывает в DrawConfig.AffectedBoneColor значение FLinearColor::Gray
211 Записывает в DrawConfig.SelectedBoneColor значение FLinearColor{ 1.0f, 0.75f, 0.1f }
212 Записывает в DrawConfig.ParentOfSelectedBoneColor значение FLinearColor::Gray
214 Вызывает SkeletalDebugRendering::DrawBones( PDI, FVector::Zero(), RequiredBones, RefSkel, BoneTransforms, SelectedBones, BoneColors, HitProxies, DrawConfig )
```

<a id="sym-224397"></a>

## FDataflowDebugDrawBoneSelectionObject::ComputeBoundingBox

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 226 · function

```
FBox FDataflowDebugDrawBoneSelectionObject::ComputeBoundingBox() const
```

AST · строки 226–246

```
228 Если (!Selection.Mesh)
230   Возвращает FBox(EForceInit::ForceInitToZero)
233 Объявляет — FReferenceSkeleton& RefSkel = Selection.Mesh->GetRefSkeleton();
234 Объявляет — TArray<FTransform> BoneTransforms;
236 Вызывает RefSkel.GetBoneAbsoluteTransforms(BoneTransforms)
238 Объявляет — FBox Result;
240 Перебор — for(const FTransform& Transform : BoneTransforms)
242   Обновляет Result операцией += с Transform.GetTranslation()
245 Возвращает Result
```

<a id="sym-224398"></a>

## FDataflowDebugDrawAggGeomObject::FDataflowDebugDrawAggGeomObject

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 254 · function

```
FDataflowDebugDrawAggGeomObject::FDataflowDebugDrawAggGeomObject(IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements,const FKAggregateGeom * InGeom)
```

AST · строки 254–258

```
255 Инициализирует — : FDataflowDebugDrawBaseObject(InDataflowElements) , Geom(InGeom)
257 Пустое тело функции.
```

<a id="sym-224399"></a>

## FDataflowDebugDrawAggGeomObject::PopulateDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 260 · function

```
void FDataflowDebugDrawAggGeomObject::PopulateDataflowElements()
```

AST · строки 260–262

```
261 Пустое тело функции.
```

<a id="sym-224400"></a>

## FDataflowDebugDrawAggGeomObject::DrawDataflowElements

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 264 · function

```
void FDataflowDebugDrawAggGeomObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

AST · строки 264–281

```
266 Если (!Geom)
268   Завершает вызов без значения
271 Объявляет — const int32 NumElems = Geom->GetElementCount();
273 Объявляет — int32 ElementOffset = DataflowElements.Num();
274 Объявляет — int32 ElementNum = NumElems;
276 Цикл — for(int32 Index = 0; Index < NumElems; ++Index)
278   Объявляет — const FKShapeElem* Elem = Geom->GetElement(Index);
279   Вызывает Elem->DrawElemWire(PDI, Elem->GetTransform(), 1.0f, FColor::Cyan)
```

<a id="sym-224401"></a>

## FDataflowDebugDrawAggGeomObject::ComputeBoundingBox

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 283 · function

```
FBox FDataflowDebugDrawAggGeomObject::ComputeBoundingBox() const
```

AST · строки 283–291

```
285 Если (!Geom)
287   Возвращает {}
290 Возвращает Geom->CalcAABB(FTransform::Identity)
```

<a id="sym-224402"></a>

## FDataflowMakeBody::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 299 · function

```
bool FDataflowMakeBody::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 299–302

```
301 Возвращает true
```

<a id="sym-224403"></a>

## FDataflowMakeBody::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 304 · function

```
bool FDataflowMakeBody::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 304–307

```
306 Возвращает true
```

<a id="sym-224404"></a>

## FDataflowMakeBody::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 309 · function

```
void FDataflowMakeBody::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 309–316

```
311 Если (Body)
313   Объявляет — TRefCountPtr<IDataflowDebugDrawObject> BodyDrawObject(MakeDebugDrawObject<FDataflowDebugDrawBodySetupObject>(DataflowRenderingInterface.ModifyDataflowElements(), Body));
314   Вызывает DataflowRenderingInterface.DrawObject(BodyDrawObject)
```

<a id="sym-224405"></a>

## FDataflowMakeBody::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 319 · function

```
void FDataflowMakeBody::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 319–329

```
321 Если (Out->IsA(&Body))
323   Объявляет — TObjectPtr<USkeletalBodySetup> NewSetup = CastChecked<USkeletalBodySetup>(StaticDuplicateObject(Body, GetTransientPackage()));
325   Записывает в NewSetup->BoneName значение GetValue(Context, &BoneName)
327   Вызывает SetValue(Context, NewSetup, &Body)
```

<a id="sym-224406"></a>

## FDataflowMakeBody::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 331 · function

```
void FDataflowMakeBody::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 331–338

```
334 Записывает в Body значение NewObject<USkeletalBodySetup>(GetOwner(), MakeUniqueObjectName(GetOwner(), USkeletalBodySetup::StaticClass(), "TemplateBody"))
336 Вызывает AddInputs(BoneName)
337 Вызывает AddOutputs(Body)
```

<a id="sym-224407"></a>

## FDataflowMakeJoint::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 340 · function

```
void FDataflowMakeJoint::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 340–348

```
342 Если (Out->IsA(&Joint))
344   Объявляет — TObjectPtr<UPhysicsConstraintTemplate> NewJoint = CastChecked<UPhysicsConstraintTemplate>(StaticDuplicateObject(Joint, GetTransientPackage()));
346   Вызывает SetValue(Context, NewJoint, &Joint)
```

<a id="sym-224408"></a>

## FDataflowMakeJoint::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 350 · function

```
void FDataflowMakeJoint::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 350–356

```
353 Записывает в Joint значение NewObject<UPhysicsConstraintTemplate>(GetOwner())
355 Вызывает AddOutputs(Joint)
```

<a id="sym-224409"></a>

## FDataflowSelectBonesByName::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 358 · function

```
void FDataflowSelectBonesByName::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 358–401

```
360 Если (Out->IsA(&Selection))
362   Объявляет — FPhysicsAssetDataflowState InState = GetValue(Context, &State);
364   Объявляет — TObjectPtr<USkeleton> Skeleton = InState.GetSkeleton();
365   Объявляет — TObjectPtr<USkeletalMesh> Mesh = InState.GetMesh();
367   Если (!Skeleton)
369     Вызывает Context.Error(TEXT("Attempted to make a selection without a Skeleton"), this)
370     Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
371     Завершает вызов без значения
374   Если (!Mesh)
376     Вызывает Context.Error(TEXT("Attempted to make a selection without a SkeletalMesh"), this)
377     Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
378     Завершает вызов без значения
381   Объявляет — const FWildcardString Pattern = SearchString;
382   Объявляет — const FReferenceSkeleton RefSkel = Skeleton->GetReferenceSkeleton();
384   Объявляет — FRigidAssetBoneSelection NewSelection;
385   Записывает в NewSelection.Skeleton значение Skeleton
386   Записывает в NewSelection.Mesh значение Mesh
388   Цикл — for(int32 BoneIndex = 0; BoneIndex < RefSkel.GetNum(); ++BoneIndex)
390     Объявляет — FName BoneName = RefSkel.GetBoneName(BoneIndex);
392     Если (Pattern.IsMatch(BoneName.ToString()))
394       Вызывает NewSelection.SelectedBones.Emplace(BoneName, BoneIndex, RefSkel.GetDepthBetweenBones(BoneIndex, 0))
398   Вызывает NewSelection.SortBones()
399   Вызывает SetValue(Context, MoveTemp(NewSelection), &Selection)
```

<a id="sym-224410"></a>

## FDataflowSelectBonesByName::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 403 · function

```
void FDataflowSelectBonesByName::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 403–407

```
405 Вызывает AddInputs(State)
406 Вызывает AddOutputs(Selection)
```

<a id="sym-224411"></a>

## FDataflowAppendBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 409 · function

```
void FDataflowAppendBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 409–433

```
411 Если (Out->IsA(&Selection))
413   Объявляет — const FRigidAssetBoneSelection& InA = GetValue(Context, &A);
414   Объявляет — const FRigidAssetBoneSelection& InB = GetValue(Context, &B);
416   Если ((InA.Skeleton != InB.Skeleton) || (InA.Mesh != InB.Mesh))
418     Вызывает Context.Error(TEXT("Attmepted to append selections from multiple skeletons or meshes"), this)
419     Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
420     Завершает вызов без значения
423   Объявляет — FRigidAssetBoneSelection NewSelection = InA;
425   Перебор — for(const FRigidAssetBoneInfo& Bone : InB.SelectedBones)
427     Вызывает NewSelection.SelectedBones.AddUnique(Bone)
430   Вызывает NewSelection.SortBones()
431   Вызывает SetValue(Context, MoveTemp(NewSelection), &Selection)
```

<a id="sym-224412"></a>

## FDataflowAppendBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 435 · function

```
void FDataflowAppendBoneSelection::Register()
```

AST · строки 435–439

```
437 Вызывает AddInputs(A, B)
438 Вызывает AddOutputs(Selection)
```

<a id="sym-224413"></a>

## FDataflowSelectConnectedBones::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 441 · function

```
void FDataflowSelectConnectedBones::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 441–512

```
443 Если (Out->IsA(&Selection))
445   Объявляет — const FRigidAssetBoneSelection& InSelection = GetValue(Context, &Selection);
447   Если (!InSelection.Skeleton)
449     Вызывает Context.Error(TEXT("Attempted to make a selection without a Skeleton"), this)
450     Вызывает SafeForwardInput(Context, &Selection, &Selection)
451     Завершает вызов без значения
454   Объявляет — const FReferenceSkeleton& RefSkel = InSelection.Skeleton->GetReferenceSkeleton();
456   Объявляет — FRigidAssetBoneSelection NewSelection = InSelection;
458   Перебор — for(const FRigidAssetBoneInfo& Bone : InSelection.SelectedBones)
460     Объявляет — int32 CurrentIndex = Bone.Index;
461     Цикл — for(int32 UpCount = 0; UpCount < DistanceUp; ++UpCount)
463       Объявляет — int32 NewIndex = RefSkel.GetParentIndex(CurrentIndex);
465       Если (NewIndex == INDEX_NONE)
468         Выходит из ближайшего цикла или switch — break;
471       Если (!NewSelection.ContainsIndex(NewIndex))
473         Вызывает NewSelection.SelectedBones.Emplace(RefSkel.GetBoneName(NewIndex), NewIndex, RefSkel.GetDepthBetweenBones(NewIndex, 0))
476       Записывает в CurrentIndex значение NewIndex
479     Объявляет — int32 Level = 0;
480     Объявляет — TArray<int32> BoneStack;
481     Вызывает BoneStack.Add(Bone.Index)
483     Цикл с условием — while(Level < DistanceDown)
485       Объявляет — TArray<int32> NextBoneStack;
486       Цикл с условием — while(BoneStack.Num() > 0)
488         Объявляет — const int32 Current = BoneStack.Pop(EAllowShrinking::No);
490         Объявляет — TArray<int32> ChildBoneIndices;
491         Вызывает RefSkel.GetDirectChildBones(Current, ChildBoneIndices)
493         Перебор — for(const int32 ChildIndex : ChildBoneIndices)
495           Если (!NewSelection.ContainsIndex(ChildIndex))
497             Вызывает NewSelection.SelectedBones.Emplace(RefSkel.GetBoneName(ChildIndex), ChildIndex, RefSkel.GetDepthBetweenBones(ChildIndex, 0))
500           Вызывает NextBoneStack.Push(ChildIndex)
503       Записывает в BoneStack значение MoveTemp(NextBoneStack)
505       Операция — ++Level
509   Вызывает NewSelection.SortBones()
510   Вызывает SetValue(Context, MoveTemp(NewSelection), &Selection)
```

<a id="sym-224414"></a>

## FDataflowSelectConnectedBones::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 514 · function

```
void FDataflowSelectConnectedBones::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 514–518

```
516 Вызывает AddInputs(Selection)
517 Вызывает AddPassthroughs(Selection)
```

<a id="sym-224415"></a>

## FDataflowMergeBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 520 · function

```
void FDataflowMergeBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 520–536

```
522 Если (Out->IsA(&Selection))
524   Объявляет — const FRigidAssetBoneSelection& InSelection = GetValue(Context, &Selection);
526   Если (!InSelection.Skeleton)
528     Вызывает Context.Error(LOCTEXT("InvalidSelection_NoSkeleton", "Attempted to make a selection without a Skeleton"), this)
529     Вызывает SafeForwardInput(Context, &Selection, &Selection)
530     Завершает вызов без значения
533   Объявляет — FRigidAssetBoneSelection NewSelection = MergeSelection(MergeProfile, InSelection);
534   Вызывает SetValue(Context, NewSelection, &Selection)
```

<a id="sym-224416"></a>

## FDataflowMergeBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 538 · function

```
void FDataflowMergeBoneSelection::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 538–542

```
540 Вызывает AddInputs(Selection)
541 Вызывает AddPassthroughs(Selection)
```

<a id="sym-224417"></a>

## FDataflowCreateGeometryForBones::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 545 · function

```
bool FDataflowCreateGeometryForBones::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 545–548

```
547 Возвращает true
```

<a id="sym-224418"></a>

## FDataflowCreateGeometryForBones::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 550 · function

```
bool FDataflowCreateGeometryForBones::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 550–553

```
552 Возвращает true
```

<a id="sym-224419"></a>

## FDataflowCreateGeometryForBones::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 555 · function

```
void FDataflowCreateGeometryForBones::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 555–567

```
557 Объявляет — const FRigidAssetBoneSelection& InSelection = GetValue(Context, &Selection);
558 Объявляет — TRefCountPtr<IDataflowDebugDrawObject> DrawObject(MakeDebugDrawObject<FDataflowDebugDrawBoneSelectionObject>(DataflowRenderingInterface.ModifyDataflowElements(), InSelection));
559 Вызывает DataflowRenderingInterface.DrawObject(DrawObject)
561 Объявляет — TObjectPtr<UBoneGeometryGenerator> InGenerator = GetValue(Context, &Generator);
563 Если (InGenerator)
565   Вызывает InGenerator->DebugDraw(Context, DataflowRenderingInterface, DebugDrawParameters, InSelection)
```

<a id="sym-224420"></a>

## FDataflowCreateGeometryForBones::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 570 · function

```
void FDataflowCreateGeometryForBones::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 570–641

```
572 Если (Out->IsA(&State))
574   Объявляет — TObjectPtr<UBoneGeometryGenerator> InGenerator = GetValue(Context, &Generator);
576   Если (!InGenerator)
578     Вызывает Context.Warning(TEXT("FDataflowCreateGeometryForBones: No method selected for body generation"), this)
579     Вызывает SafeForwardInput(Context, &State, &State)
580     Завершает вызов без значения
583   Объявляет — const FRigidAssetBoneSelection& InSelection = GetValue(Context, &Selection);
585   Если (!InSelection.Skeleton || !InSelection.Mesh)
587     Вызывает Context.Error(TEXT("Attempted to make geometry without a skeleton or mesh"), this)
588     Вызывает SafeForwardInput(Context, &State, &State)
589     Завершает вызов без значения
592   Объявляет — TObjectPtr<USkeletalBodySetup> InTemplate = GetValue(Context, &TemplateBody);
593   Если (!InTemplate)
595     Вызывает Context.Error(TEXT("Attempted to make a body without a template body setup"), this)
596     Вызывает SafeForwardInput(Context, &State, &State)
597     Завершает вызов без значения
600   Объявляет — FPhysicsAssetDataflowState InState = GetValue(Context, &State);
602   Если (!InState.HasData())
604     Вызывает Context.Error(TEXT("Attempted to make a body without a valid asset state"), this)
605     Вызывает SafeForwardInput(Context, &State, &State)
606     Завершает вызов без значения
610   Объявляет — TArray<FRigidAssetBoneGeometry> Geoms = InGenerator->Build(InSelection);
613   Цикл — for(int32 Index = 0; Index < Geoms.Num(); ++Index)
615     Объявляет — const UE::Chaos::RigidAsset::FSimpleGeometry& Geom = Geoms[Index].Geometry;
616     Объявляет — const FRigidAssetBoneInfo& Bone = Geoms[Index].Bone;
618     Объявляет — TObjectPtr<USkeletalBodySetup> TemplateToUse = InTemplate;
619     Если (!TemplateToUse)
621       Записывает в TemplateToUse значение USkeletalBodySetup::StaticClass()->GetDefaultObject<USkeletalBodySetup>()
624     Объявляет — USkeletalBodySetup* BoneSetup = InState.FindOrCreateBodyChecked(Bone.Name, TemplateToUse);
626     Если (!Geom.GeometryElement)
628       Вызывает Context.Error(TEXT("Generator failed to create usable geometry"), this)
629       Вызывает SafeForwardInput(Context, &State, &State)
630       Завершает вызов без значения
633     Вызывает BoneSetup->AggGeom.VisitShapeAndContainer(*Geom.GeometryElement.Get(), [] <typename ElemType> (const ElemType & ElemTyped, TArray<ElemType>&Container) { Container.Add(ElemTyped); })
639   Вызывает SetValue(Context, MoveTemp(InState), &State)
```

<a id="sym-224421"></a>

## FDataflowCreateGeometryForBones::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 643 · function

```
void FDataflowCreateGeometryForBones::Register()
```

AST · строки 643–647

```
645 Вызывает AddInputs(Generator, TemplateBody, State, Selection)
646 Вызывает AddPassthroughs(State)
```

<a id="sym-224422"></a>

## FDataflowAutoConstrainBodies::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 649 · function

```
void FDataflowAutoConstrainBodies::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 649–684

```
651 Объявляет — TObjectPtr<UConstraintGenerator> InGenerator = GetValue(Context, &Generator);
653 Если (!InGenerator)
655   Вызывает Context.Warning(TEXT("FDataflowAutoConstrainBodies: No method selected for constraint generation"), this)
656   Вызывает SafeForwardInput(Context, &State, &State)
657   Завершает вызов без значения
660 Объявляет — const FRigidAssetBoneSelection& InSelection = GetValue(Context, &Selection);
662 Если (!InSelection.Skeleton || !InSelection.Mesh)
664   Вызывает Context.Error(TEXT("Attempted to make constraints without a skeleton or mesh"), this)
665   Вызывает SafeForwardInput(Context, &State, &State)
666   Завершает вызов без значения
669 Объявляет — TObjectPtr<UPhysicsConstraintTemplate> InTemplate = GetValue(Context, &TemplateConstraint);
671 Если (!InTemplate)
673   Вызывает Context.Error(TEXT("Attempted to make a constraint without a template"), this)
674   Вызывает SafeForwardInput(Context, &State, &State)
675   Завершает вызов без значения
678 Объявляет — FPhysicsAssetDataflowState InState = GetValue(Context, &State);
679 Объявляет — TArray<TObjectPtr<UPhysicsConstraintTemplate>> GeneratedConstraints = InGenerator->Build(InTemplate, InSelection);
681 Вызывает InState.Constraints.Append(GeneratedConstraints)
683 Вызывает SetValue(Context, MoveTemp(InState), &State)
```

<a id="sym-224423"></a>

## FDataflowAutoConstrainBodies::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 686 · function

```
void FDataflowAutoConstrainBodies::Register()
```

AST · строки 686–690

```
688 Вызывает AddInputs(Generator, TemplateConstraint, State, Selection)
689 Вызывает AddPassthroughs(State)
```

<a id="sym-224424"></a>

## FDataflowSetBodyGeometry::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 693 · function

```
bool FDataflowSetBodyGeometry::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 693–696

```
695 Возвращает true
```

<a id="sym-224425"></a>

## FDataflowSetBodyGeometry::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 698 · function

```
bool FDataflowSetBodyGeometry::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 698–701

```
700 Возвращает true
```

<a id="sym-224426"></a>

## FDataflowSetBodyGeometry::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 703 · function

```
void FDataflowSetBodyGeometry::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 703–713

```
705 Если (DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned)
707   Если (Body)
709     Объявляет — TRefCountPtr<IDataflowDebugDrawObject> BodyDrawObject(MakeDebugDrawObject<FDataflowDebugDrawBodySetupObject>(DataflowRenderingInterface.ModifyDataflowElements(), Body));
710     Вызывает DataflowRenderingInterface.DrawObject(BodyDrawObject)
```

<a id="sym-224427"></a>

## FDataflowSetBodyGeometry::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 716 · function

```
void FDataflowSetBodyGeometry::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 716–730

```
718 Если (Out->IsA(&Body))
720   Объявляет — TObjectPtr<USkeletalBodySetup> InSetup = GetValue(Context, &Body);
722   Вызывает check(InSetup)
724   Объявляет — TObjectPtr<USkeletalBodySetup> NewSetup = CastChecked<USkeletalBodySetup>(StaticDuplicateObject(InSetup, GetTransientPackage()));
726   Записывает в NewSetup->AggGeom значение GetValue(Context, &Geometry)
728   Вызывает SetValue(Context, NewSetup, &Body)
```

<a id="sym-224428"></a>

## FDataflowSetBodyGeometry::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 732 · function

```
void FDataflowSetBodyGeometry::Register()
```

AST · строки 732–736

```
734 Вызывает AddInputs(Body, Geometry)
735 Вызывает AddPassthroughs(Body)
```

<a id="sym-224429"></a>

## FDataflowNewBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 738 · function

```
void FDataflowNewBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 738–795

```
740 Если (Out->IsA(&Selection))
742   Объявляет — TObjectPtr<USkeleton> InSkeleton = GetValue(Context, &Skeleton);
743   Объявляет — TObjectPtr<USkeletalMesh> InMesh = GetValue(Context, &Mesh);
746   Если (!InSkeleton)
748     Если (TObjectPtr<UPhysicsAsset> PhysAsset = GetAttachmentOwnerAs<UPhysicsAsset>(Context))
750       Записывает в InSkeleton значение PhysAsset->GetPreviewMesh() ? PhysAsset->GetPreviewMesh()->GetSkeleton() : nullptr
752     Иначе
754       Вызывает Context.Error(TEXT("Attempted to make a selection without a Skeleton"), this)
755       Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
756       Завершает вызов без значения
761   Если (!InMesh)
763     Если (InSkeleton)
765       Записывает в InMesh значение InSkeleton->GetPreviewMesh()
767     Иначе
769       Вызывает Context.Error(TEXT("Attempted to make a selection without a Skeletal Mesh"), this)
770       Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
771       Завершает вызов без значения
775   Если (!InMesh || !InSkeleton)
777     Вызывает Context.Error(TEXT("Unable to identify a mesh or skeleton"), this)
778     Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
779     Завершает вызов без значения
782   Если (InSkeleton != InMesh->GetSkeleton())
784     Вызывает Context.Error(TEXT("Specified mesh is not compatible with the specified skeleton"), this)
785     Вызывает SetValue(Context, FRigidAssetBoneSelection{}, &Selection)
786     Завершает вызов без значения
789   Объявляет — FRigidAssetBoneSelection NewSelection;
790   Записывает в NewSelection.Skeleton значение InSkeleton
791   Записывает в NewSelection.Mesh значение InMesh
793   Вызывает SetValue(Context, MoveTemp(NewSelection), &Selection)
```

<a id="sym-224430"></a>

## FDataflowNewBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 797 · function

```
void FDataflowNewBoneSelection::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 797–801

```
799 Вызывает AddInputs(Skeleton, Mesh)
800 Вызывает AddOutputs(Selection)
```

<a id="sym-224431"></a>

## FDataflowPhysicsAssetMakeState::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 803 · function

```
void FDataflowPhysicsAssetMakeState::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 803–836

```
805 Если (Out->IsA(&State))
807   Объявляет — TObjectPtr<USkeletalMesh> InTarget = GetValue(Context, &TargetMesh);
810   Если (!InTarget)
812     Если (TObjectPtr<UPhysicsAsset> PhysAsset = GetAttachmentOwnerAs<UPhysicsAsset>(Context))
814       Записывает в InTarget значение PhysAsset->GetPreviewMesh()
816       Если (!InTarget)
818         Вызывает Context.Error(TEXT("Attempted to make a state without a valid mesh"), this)
819         Вызывает SetValue(Context, FPhysicsAssetDataflowState{}, &State)
820         Завершает вызов без значения
823     Иначе
825       Вызывает Context.Error(TEXT("Attempted to make a state without a valid skeleton"), this)
826       Вызывает SetValue(Context, FPhysicsAssetDataflowState{}, &State)
827       Завершает вызов без значения
832   Вызывает InTarget->CalculateInvRefMatrices()
834   Вызывает SetValue(Context, FPhysicsAssetDataflowState{ InTarget->GetSkeleton(), InTarget }, &State)
```

<a id="sym-224432"></a>

## FDataflowPhysicsAssetMakeState::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 838 · function

```
void FDataflowPhysicsAssetMakeState::Register()
```

AST · строки 838–842

```
840 Вызывает AddInputs(TargetMesh)
841 Вызывает AddOutputs(State)
```

<a id="sym-224433"></a>

## FDataflowAggGeomAddShape::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 845 · function

```
bool FDataflowAggGeomAddShape::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 845–848

```
847 Возвращает true
```

<a id="sym-224434"></a>

## FDataflowAggGeomAddShape::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 850 · function

```
bool FDataflowAggGeomAddShape::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 850–853

```
852 Возвращает true
```

<a id="sym-224435"></a>

## FDataflowAggGeomAddShape::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 855 · function

```
void FDataflowAggGeomAddShape::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 855–859

```
857 Объявляет — TRefCountPtr<IDataflowDebugDrawObject> Obj(MakeDebugDrawObject<FDataflowDebugDrawAggGeomObject>(DataflowRenderingInterface.ModifyDataflowElements(), &AggGeom));
858 Вызывает DataflowRenderingInterface.DrawObject(Obj)
```

<a id="sym-224436"></a>

## FDataflowAggGeomAddShape::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 862 · function

```
void FDataflowAggGeomAddShape::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 862–886

```
864 Объявляет — using namespace UE::Chaos::RigidAsset;
866 Если (Out->IsA(&AggGeom))
868   Объявляет — const int32 NumShapeInputs = Shapes.Num();
870   Объявляет — const FKAggregateGeom& InGeom = GetValue(Context, &AggGeom);
872   Объявляет — FKAggregateGeom NewAggGeom = InGeom;
874   Цикл — for(int32 Index = 0; Index < NumShapeInputs; ++Index)
876     Объявляет — const FSimpleGeometry& InShape = GetValue(Context, &Shapes[Index]);
878     Если (InShape.GeometryElement)
880       Вызывает NewAggGeom.AddElement(*InShape.GeometryElement.Get())
884   Вызывает SetValue(Context, MoveTemp(NewAggGeom), &AggGeom)
```

<a id="sym-224437"></a>

## FDataflowRigidSimulationCachingNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 890 · function

```
void FDataflowRigidSimulationCachingNode::Register(const UE::Dataflow::FNodeParameters & InParam)
```

AST · строки 890–894

```
892 Вызывает AddInputs(State, Duration, FrameRate, Gravity, Velocity, Affector)
893 Вызывает AddOutputs(Animation)
```

<a id="sym-224438"></a>

## FDataflowRigidSimulationCachingNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 896 · function

```
void FDataflowRigidSimulationCachingNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 896–1026

```
898 Объявляет — using namespace ImmediatePhysics;
900 Если (Out->IsA(&Animation))
902   Объявляет — const FPhysicsAssetDataflowState& InState = GetValue(Context, &State);
903   Объявляет — const float InDuration= GetValue(Context, &Duration);
904   Объявляет — int32 InFrameRate = GetValue(Context, &FrameRate);
905   Если (InFrameRate <= 0)
907     Записывает в InFrameRate значение 30
909   Объявляет — const FVector InGravity= GetValue(Context, &Gravity);
910   Объявляет — const FVector InVelocity = GetValue(Context, &Velocity);
912   Объявляет — const FConstStructView AffectorStructView = GetValue(Context, &Affector).GetConstStructView();
913   Объявляет — const FDataflowSimulationAffector* InAffector = AffectorStructView.GetPtr<FDataflowSimulationAffector>();
915   Объявляет — const float FixedTimeStep = 1.0f / static_cast<float>(InFrameRate);
916   Объявляет — const int32 NumFrames = FMath::Max(1, (int32)(InDuration * InFrameRate));
918   Объявляет — TObjectPtr<UAnimSequence> OutAnim = NewObject<UAnimSequence>();
919   Ветка препроцессора — #if WITH_EDITOR
920     Если (InState.HasData())
922       Вызывает OutAnim->SetSkeleton(InState.GetSkeleton())
923       Записывает в OutAnim->BoneCompressionSettings значение FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
925       Объявляет — IAnimationDataController& Controller = OutAnim->GetController();
926       Вызывает Controller.SetModel(OutAnim->GetDataModelInterface())
927       Вызывает Controller.InitializeModel()
928       Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float)
929       Вызывает Controller.RemoveAllBoneTracks(/*bTransactRecording*/false)
930       Вызывает OutAnim->ResetAnimation()
933       Записывает в OutAnim->Interpolation значение EAnimInterpolationType::Linear
934       Объявляет — const FFrameRate RecordingRate = FFrameRate(InFrameRate, 1);
936       Вызывает Controller.SetFrameRate(RecordingRate, /*bTransactRecording*/false)
937       Вызывает Controller.SetNumberOfFrames(NumFrames, /*bTransactRecording*/false)
939       Записывает в OutAnim->RetargetSource значение InState.GetSkeleton()->GetRetargetSourceForMesh(InState.GetMesh())
941       Объявляет — FSimulationState SimState;
942       Записывает в SimState.FixedTimeStep значение FixedTimeStep
943       Вызывает BuildSimulationFromState(InState, SimState)
944       Если (SimState.Simulation.IsValid())
946         Объявляет — TMap<FName, FRawAnimSequenceTrack> RawTracksByName;
947         Объявляет — TMap<FName, FActorHandle*> ParentActorByChildName;
949         Объявляет — const FReferenceSkeleton& RefSkeleton = InState.GetMesh()->GetRefSkeleton();
952         Перебор — for (const TPair<FName, FActorHandle*>& ActorByName : SimState.ActorsByName)
954           Если (ActorByName.Value)
956             Объявляет — const FName ActorName = ActorByName.Key;
957             Вызывает Controller.AddBoneCurve(ActorName, /*bTransactRecording*/false)
958             Вызывает RawTracksByName.Add(ActorName, FRawAnimSequenceTrack())
960             Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(ActorName);
961             Объявляет — const int32 ParentBoneIndex = (BoneIndex == INDEX_NONE) ? INDEX_NONE : RefSkeleton.GetParentIndex(BoneIndex);
962             Если (ParentBoneIndex != INDEX_NONE)
964               Объявляет — const FName ParentName = RefSkeleton.GetBoneName(ParentBoneIndex);
965               Если (FActorHandle* ParentHandle = SimState.ActorsByName.FindRef(ParentName))
967                 Вызывает ParentActorByChildName.Add(ActorName, ParentHandle)
973         Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
976           Перебор — for (const TPair<FName, FActorHandle*>& ActorByName : SimState.ActorsByName)
978             Если (FActorHandle* Handle = ActorByName.Value)
980               Объявляет — const FName ActorName = ActorByName.Key;
982               Объявляет — FTransform ActorLocalTransform = Handle->GetWorldTransform();
983               Если (const FActorHandle* ParentHandle = ParentActorByChildName.FindRef(ActorName))
985                 Объявляет — const FTransform ParentActorTransform = ParentHandle->GetWorldTransform();
986                 Вызывает ActorLocalTransform.SetToRelativeTransform(ParentActorTransform)
989               Если (FRawAnimSequenceTrack* RawTrack = RawTracksByName.Find(ActorName))
991                 Вызывает RawTrack->PosKeys.Add(FVector3f(ActorLocalTransform.GetTranslation()))
992                 Вызывает RawTrack->RotKeys.Add(FQuat4f(ActorLocalTransform.GetRotation()))
993                 Вызывает RawTrack->ScaleKeys.Add(FVector3f(ActorLocalTransform.GetScale3D()))
999           Если (InAffector)
1001             Вызывает InAffector->Process(SimState.Actors)
1004           Вызывает SimState.Simulation->UpdateSimulationSpace(FTransform::Identity, InVelocity, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector)
1005           Вызывает RunSimulation(SimState, InGravity)
1009         Перебор — for (const TPair<FName, FRawAnimSequenceTrack>& TrackByName : RawTracksByName)
1011           Объявляет — const FRawAnimSequenceTrack& RawTrack = TrackByName.Value;
1012           Объявляет — const FName TrackName = TrackByName.Key;
1013           Вызывает Controller.SetBoneTrackKeys(TrackName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys, /*bTransactRecording*/false)
1016         Вызывает OutAnim->PostEditChange()
1019     Иначе
1021       Вызывает Context.Warning("Input State TargetSkeleton or TargetMesh is null, outputing an empty animation sequence", this, Out)
1024   Вызывает SetValue(Context, OutAnim, &Animation)
```

<a id="sym-224439"></a>

## FDataflowRigidSimulationCachingNode::RunSimulation

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 1027 · function

```
void FDataflowRigidSimulationCachingNode::RunSimulation(FSimulationState & SimulationState,const FVector & InGravity) const
```

AST · строки 1027–1033

```
1029 Если (SimulationState.Simulation)
1031   Вызывает SimulationState.Simulation->Simulate_AssumesLocked(SimulationState.FixedTimeStep, SimulationState.FixedTimeStep, 1, InGravity)
```

<a id="sym-224440"></a>

## FDataflowRigidSimulationCachingNode::BuildSimulationFromState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 1035 · function

```
void FDataflowRigidSimulationCachingNode::BuildSimulationFromState(const FPhysicsAssetDataflowState & InState,FSimulationState & OutSimState) const
```

AST · строки 1035–1118

```
1037 Объявляет — using namespace ImmediatePhysics;
1039 Если (InState.GetMesh() == nullptr)
1041   Завершает вызов без значения
1044 Записывает в OutSimState.Simulation значение MakeUnique<FSimulation>()
1045 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1046   Записывает в OutSimState.Simulation->GetChaosVDContextData().Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
1047   Записывает в OutSimState.Simulation->GetChaosVDContextData().Type значение static_cast<int32>(EChaosVDContextType::Solver)
1051 Объявляет — TArray<FTransform> CachedTransforms;
1052 Объявляет — TArray<bool> CachedTransformReady;
1053 Объявляет — const FReferenceSkeleton& RefSkeleton = InState.GetMesh()->GetRefSkeleton();
1054 Вызывает CachedTransforms.SetNumUninitialized(RefSkeleton.GetRefBonePose().Num())
1055 Вызывает CachedTransformReady.SetNumZeroed(RefSkeleton.GetRefBonePose().Num())
1057 Перебор — for (TObjectPtr<USkeletalBodySetup> BodySetup : InState.GetBodies())
1059   Объявляет — TUniquePtr<FBodyInstance> BodyInstance = CreateBodyInstance(BodySetup.Get());
1060   Если (BodyInstance)
1062     Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BodySetup->BoneName);
1063     Объявляет — FTransform BoneComponentSpaceTransform{ FTransform::Identity };
1064     Если (BoneIndex != INDEX_NONE)
1066       Записывает в BoneComponentSpaceTransform значение FAnimationRuntime::GetComponentSpaceTransformWithCache(RefSkeleton, RefSkeleton.GetRefBonePose(), BoneIndex, CachedTransforms, CachedTransformReady)
1069     Объявляет — const bool bSimulated = (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated || BodySetup->PhysicsType == EPhysicsType::PhysType_Default);
1070     Объявляет — EActorType ActorType = bSimulated ? EActorType::DynamicActor : EActorType::KinematicActor;
1071     Объявляет — FActorHandle* NewBodyHandle = OutSimState.Simulation->CreateActor(MakeActorSetup(ActorType, BodyInstance.Get(), BodyInstance->GetUnrealWorldTransform()));
1072     Если (NewBodyHandle)
1075       Вызывает NewBodyHandle->InitWorldTransform(BoneComponentSpaceTransform)
1076       Вызывает NewBodyHandle->SetName(BodySetup->BoneName)
1077       Вызывает NewBodyHandle->SetEnabled(true)
1078       Вызывает NewBodyHandle->SetHasCollision(false)
1080       Вызывает OutSimState.ActorsByName.Add(BodySetup->BoneName, NewBodyHandle)
1081       Вызывает OutSimState.Actors.Add(NewBodyHandle)
1082       Вызывает UE_LOGF(LogTemp, Warning, "@@ Create Sim Actor : [%ls] - bSimulated[%d] - Transform[%ls]", *BodySetup->BoneName.ToString(), (int)bSimulated, *BoneComponentSpaceTransform.ToString())
1088 Объявляет — TArray<FSimulation::FIgnorePair> IgnoreCollisionPairs;
1089 Перебор — for (TObjectPtr<UPhysicsConstraintTemplate> ConstraintTemplate: InState.Constraints)
1091   Если (ConstraintTemplate)
1093     Объявляет — FActorHandle* Actor1 = OutSimState.ActorsByName.FindRef(ConstraintTemplate->DefaultInstance.ConstraintBone1, nullptr);
1094     Объявляет — FActorHandle* Actor2 = OutSimState.ActorsByName.FindRef(ConstraintTemplate->DefaultInstance.ConstraintBone2, nullptr);
1095     Если (Actor1 && Actor2)
1097       Вызывает OutSimState.Simulation->CreateJoint(MakeJointSetup(&ConstraintTemplate->DefaultInstance, Actor1, Actor2))
1098       Объявляет — FSimulation::FIgnorePair Pair;
1099       Записывает в Pair.A значение Actor1
1100       Записывает в Pair.B значение Actor2
1101       Вызывает IgnoreCollisionPairs.Add(Pair)
1107 Вызывает OutSimState.Simulation->SetIgnoreCollisionPairTable(IgnoreCollisionPairs)
1109 Вызывает OutSimState.Simulation->SetSolverSettings( OutSimState.FixedTimeStep, /*CullDistance*/ 10000000, /*MaxDepenetrationVelocity*/ 100000000, /*bUseLinearJointSolver*/ true, /*PositionIterations*/ 8, /*VelocityIterations*/ 2, /*SolverSettings.*/ 1, /*bUseManifolds*/ true)
```

<a id="sym-224441"></a>

## FDataflowRigidSimulationCachingNode::CreateBodyInstance

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 1120 · function

```
TUniquePtr<FBodyInstance> FDataflowRigidSimulationCachingNode::CreateBodyInstance(USkeletalBodySetup * BodySetup) const
```

AST · строки 1120–1137

```
1122 Объявляет — TUniquePtr<FBodyInstance> BodyInstance;
1123 Если (BodySetup && BodySetup->AggGeom.GetElementCount() > 0)
1125   Записывает в BodyInstance значение MakeUnique<FBodyInstance>()
1126   Записывает в BodyInstance->bAutoWeld значение false
1127   Записывает в BodyInstance->bSimulatePhysics значение false
1128   Вызывает BodyInstance->InitBody(BodySetup, FTransform::Identity, nullptr, nullptr)
1130   Если (!BodyInstance->IsValidBodyInstance() || !ensure(BodyInstance->GetBodySetup()))
1133     Вызывает BodyInstance.Reset()
1136 Возвращает BodyInstance
```

<a id="sym-224442"></a>

## FDataflowAggGeomAddShape::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.cpp, строка 1141 · function

```
void FDataflowAggGeomAddShape::Register()
```

AST · строки 1141–1145

```
1143 Вызывает AddInputs(AggGeom)
1144 Вызывает AddPassthroughs(AggGeom)
```

<a id="sym-224443"></a>

## FDataflowPhysicsAssetMakeState::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 51 · prototype

```
FDataflowPhysicsAssetMakeState::Register()
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается Register(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-224444"></a>

## FDataflowPhysicsAssetMakeState::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 64 · prototype

```
void FDataflowPhysicsAssetMakeState::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224431)

<a id="sym-224445"></a>

## FDataflowPhysicsAssetMakeState::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 65 · prototype

```
void FDataflowPhysicsAssetMakeState::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224432)

<a id="sym-224446"></a>

## FDataflowAggGeomAddShape::FDataflowAggGeomAddShape

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 82 · function

```
FDataflowAggGeomAddShape::FDataflowAggGeomAddShape(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 82–87

```
83 Инициализирует — : FRigidDataflowMultiInputNode(Shapes, InParam, InGuid)
85 Вызывает InitPins()
86 Вызывает Register()
```

<a id="sym-224447"></a>

## FDataflowAggGeomAddShape::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 100 · prototype

```
bool FDataflowAggGeomAddShape::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224433)

<a id="sym-224448"></a>

## FDataflowAggGeomAddShape::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 101 · prototype

```
bool FDataflowAggGeomAddShape::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224434)

<a id="sym-224449"></a>

## FDataflowAggGeomAddShape::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 102 · prototype

```
void FDataflowAggGeomAddShape::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224435)

<a id="sym-224450"></a>

## FDataflowAggGeomAddShape::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 106 · prototype

```
void FDataflowAggGeomAddShape::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224436)

<a id="sym-224451"></a>

## FDataflowAggGeomAddShape::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 107 · prototype

```
void FDataflowAggGeomAddShape::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224442)

<a id="sym-224452"></a>

## FDataflowPhysicsAssetTerminalNode::FDataflowPhysicsAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 132 · prototype

```
FDataflowPhysicsAssetTerminalNode::FDataflowPhysicsAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0225.md#sym-224383)

<a id="sym-224453"></a>

## FDataflowPhysicsAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 145 · prototype

```
void FDataflowPhysicsAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224384)

Комментарий исходника

```
FDataflowTerminalNode
```

<a id="sym-224454"></a>

## FDataflowPhysicsAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 146 · prototype

```
void FDataflowPhysicsAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224385)

<a id="sym-224455"></a>

## FDataflowPhysicsAssetAddBody::FDataflowPhysicsAssetAddBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 163 · prototype

```
FDataflowPhysicsAssetAddBody::FDataflowPhysicsAssetAddBody(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0225.md#sym-224388)

<a id="sym-224456"></a>

## FDataflowPhysicsAssetAddBody::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 175 · prototype

```
void FDataflowPhysicsAssetAddBody::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224389)

<a id="sym-224457"></a>

## FDataflowMakeBody::FDataflowMakeBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 191 · function

```
FDataflowMakeBody::FDataflowMakeBody(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 191–195

```
192 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
194 Вызывает Register(InParam)
```

<a id="sym-224458"></a>

## FDataflowMakeBody::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 200 · prototype

```
bool FDataflowMakeBody::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224402)

<a id="sym-224459"></a>

## FDataflowMakeBody::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 201 · prototype

```
bool FDataflowMakeBody::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224403)

<a id="sym-224460"></a>

## FDataflowMakeBody::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 202 · prototype

```
void FDataflowMakeBody::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224404)

<a id="sym-224461"></a>

## FDataflowMakeBody::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 214 · prototype

```
void FDataflowMakeBody::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224405)

<a id="sym-224462"></a>

## FDataflowMakeBody::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 215 · prototype

```
void FDataflowMakeBody::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224406)

<a id="sym-224463"></a>

## FDataflowMakeJoint::FDataflowMakeJoint

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 231 · function

```
FDataflowMakeJoint::FDataflowMakeJoint(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 231–235

```
232 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
234 Вызывает Register(InParam)
```

<a id="sym-224464"></a>

## FDataflowMakeJoint::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 242 · prototype

```
void FDataflowMakeJoint::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224407)

<a id="sym-224465"></a>

## FDataflowMakeJoint::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 243 · prototype

```
void FDataflowMakeJoint::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224408)

<a id="sym-224466"></a>

## FDataflowSelectBonesByName::FDataflowSelectBonesByName

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 260 · function

```
FDataflowSelectBonesByName::FDataflowSelectBonesByName(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 260–264

```
261 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
263 Вызывает Register(InParam)
```

<a id="sym-224467"></a>

## FDataflowSelectBonesByName::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 280 · prototype

```
void FDataflowSelectBonesByName::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224409)

<a id="sym-224468"></a>

## FDataflowSelectBonesByName::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 281 · prototype

```
void FDataflowSelectBonesByName::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224410)

<a id="sym-224469"></a>

## FDataflowAppendBoneSelection::FDataflowAppendBoneSelection

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 298 · function

```
FDataflowAppendBoneSelection::FDataflowAppendBoneSelection(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 298–302

```
299 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
301 Вызывает Register()
```

<a id="sym-224470"></a>

## FDataflowAppendBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 318 · prototype

```
void FDataflowAppendBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224411)

<a id="sym-224471"></a>

## FDataflowAppendBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 319 · prototype

```
void FDataflowAppendBoneSelection::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224412)

<a id="sym-224472"></a>

## FDataflowSelectConnectedBones::FDataflowSelectConnectedBones

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 336 · function

```
FDataflowSelectConnectedBones::FDataflowSelectConnectedBones(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 336–340

```
337 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
339 Вызывает Register(InParam)
```

<a id="sym-224473"></a>

## FDataflowSelectConnectedBones::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 356 · prototype

```
void FDataflowSelectConnectedBones::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224413)

<a id="sym-224474"></a>

## FDataflowSelectConnectedBones::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 357 · prototype

```
void FDataflowSelectConnectedBones::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224414)

<a id="sym-224475"></a>

## FDataflowMergeBoneSelection::FDataflowMergeBoneSelection

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 374 · function

```
FDataflowMergeBoneSelection::FDataflowMergeBoneSelection(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 374–378

```
375 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
377 Вызывает Register(InParam)
```

<a id="sym-224476"></a>

## FDataflowMergeBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 390 · prototype

```
void FDataflowMergeBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224415)

<a id="sym-224477"></a>

## FDataflowMergeBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 391 · prototype

```
void FDataflowMergeBoneSelection::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224416)

<a id="sym-224478"></a>

## FDataflowCreateGeometryForBones::FDataflowCreateGeometryForBones

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 410 · function

```
FDataflowCreateGeometryForBones::FDataflowCreateGeometryForBones(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 410–414

```
411 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
413 Вызывает Register()
```

<a id="sym-224479"></a>

## FDataflowCreateGeometryForBones::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 435 · prototype

```
bool FDataflowCreateGeometryForBones::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224417)

<a id="sym-224480"></a>

## FDataflowCreateGeometryForBones::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 436 · prototype

```
bool FDataflowCreateGeometryForBones::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224418)

<a id="sym-224481"></a>

## FDataflowCreateGeometryForBones::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 437 · prototype

```
void FDataflowCreateGeometryForBones::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224419)

<a id="sym-224482"></a>

## FDataflowCreateGeometryForBones::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 440 · prototype

```
void FDataflowCreateGeometryForBones::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224420)

<a id="sym-224483"></a>

## FDataflowCreateGeometryForBones::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 441 · prototype

```
void FDataflowCreateGeometryForBones::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224421)

<a id="sym-224484"></a>

## FDataflowAutoConstrainBodies::FDataflowAutoConstrainBodies

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 459 · function

```
FDataflowAutoConstrainBodies::FDataflowAutoConstrainBodies(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 459–463

```
460 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
462 Вызывает Register()
```

<a id="sym-224485"></a>

## FDataflowAutoConstrainBodies::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 483 · prototype

```
void FDataflowAutoConstrainBodies::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224422)

<a id="sym-224486"></a>

## FDataflowAutoConstrainBodies::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 484 · prototype

```
void FDataflowAutoConstrainBodies::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224423)

<a id="sym-224487"></a>

## FDataflowSetBodyGeometry::FDataflowSetBodyGeometry

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 500 · function

```
FDataflowSetBodyGeometry::FDataflowSetBodyGeometry(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 500–504

```
501 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
503 Вызывает Register()
```

<a id="sym-224488"></a>

## FDataflowSetBodyGeometry::CanDebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 517 · prototype

```
bool FDataflowSetBodyGeometry::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0225.md#sym-224424)

<a id="sym-224489"></a>

## FDataflowSetBodyGeometry::CanDebugDrawViewMode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 518 · prototype

```
bool FDataflowSetBodyGeometry::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224425)

<a id="sym-224490"></a>

## FDataflowSetBodyGeometry::DebugDraw

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 519 · prototype

```
void FDataflowSetBodyGeometry::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224426)

<a id="sym-224491"></a>

## FDataflowSetBodyGeometry::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 522 · prototype

```
void FDataflowSetBodyGeometry::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224427)

<a id="sym-224492"></a>

## FDataflowSetBodyGeometry::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 523 · prototype

```
void FDataflowSetBodyGeometry::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224428)

<a id="sym-224493"></a>

## FDataflowNewBoneSelection::FDataflowNewBoneSelection

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 539 · function

```
FDataflowNewBoneSelection::FDataflowNewBoneSelection(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 539–543

```
540 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
542 Вызывает Register(InParam)
```

<a id="sym-224494"></a>

## FDataflowNewBoneSelection::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 559 · prototype

```
void FDataflowNewBoneSelection::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224429)

<a id="sym-224495"></a>

## FDataflowNewBoneSelection::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 560 · prototype

```
void FDataflowNewBoneSelection::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224430)

<a id="sym-224496"></a>

## FDataflowRigidSimulationCachingNode::FDataflowRigidSimulationCachingNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 576 · function

```
FDataflowRigidSimulationCachingNode::FDataflowRigidSimulationCachingNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 576–580

```
577 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
579 Вызывает Register(InParam)
```

<a id="sym-224497"></a>

## FDataflowRigidSimulationCachingNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 612 · prototype

```
void FDataflowRigidSimulationCachingNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224438)

<a id="sym-224498"></a>

## FDataflowRigidSimulationCachingNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 613 · prototype

```
void FDataflowRigidSimulationCachingNode::Register(const UE::Dataflow::FNodeParameters & InParam)
```

[Разбор связанной реализации](symbols-0225.md#sym-224437)

<a id="sym-224499"></a>

## FDataflowRigidSimulationCachingNode::CreateBodyInstance

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 615 · prototype

```
TUniquePtr<FBodyInstance> FDataflowRigidSimulationCachingNode::CreateBodyInstance(USkeletalBodySetup * BodySetup) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224441)

<a id="sym-224500"></a>

## FDataflowRigidSimulationCachingNode::BuildSimulationFromState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 625 · prototype

```
void FDataflowRigidSimulationCachingNode::BuildSimulationFromState(const FPhysicsAssetDataflowState & InState,FSimulationState & OutSimState) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224440)

<a id="sym-224501"></a>

## FDataflowRigidSimulationCachingNode::RunSimulation

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 626 · prototype

```
void FDataflowRigidSimulationCachingNode::RunSimulation(FSimulationState & Simulation,const FVector & InGravity) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224439)

<a id="sym-224502"></a>

## UE::Dataflow::RegisterPhysicsAssetTerminalNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 633 · prototype

```
void UE::Dataflow::RegisterPhysicsAssetTerminalNode()
```

[Разбор связанной реализации](symbols-0225.md#sym-224386)

<a id="sym-224503"></a>

## UE::Dataflow::RegisterPhysicsAssetNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowNodes.h, строка 634 · prototype

```
void UE::Dataflow::RegisterPhysicsAssetNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224387)

<a id="sym-224504"></a>

## FPhysicsAssetDataflowState::FPhysicsAssetDataflowState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 9 · prototype

```
FPhysicsAssetDataflowState::FPhysicsAssetDataflowState()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224505"></a>

## FPhysicsAssetDataflowState::FPhysicsAssetDataflowState

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 11 · function

```
FPhysicsAssetDataflowState::FPhysicsAssetDataflowState(TObjectPtr<USkeleton> InTargetSkeleton,TObjectPtr<USkeletalMesh> InTargetMesh)
```

AST · строки 11–25

```
12 Инициализирует — : TargetSkeleton(InTargetSkeleton) , TargetMesh(InTargetMesh)
15 Если (HasData())
17   Объявляет — const int32 NumBones = TargetSkeleton->GetReferenceSkeleton().GetNum();
18   Вызывает BoneIndexToBody.SetNum(NumBones)
20   Цикл — for(int32 Index = 0; Index < NumBones; ++Index)
22     Вызывает BoneIndexToBody.Modify(Index, INDEX_NONE)
```

<a id="sym-224506"></a>

## FPhysicsAssetDataflowState::GetSkeleton

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 27 · function

```
USkeleton * FPhysicsAssetDataflowState::GetSkeleton() const
```

Возвращает результат TargetSkeleton.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TargetSkeleton.Get()
```

<a id="sym-224507"></a>

## FPhysicsAssetDataflowState::GetMesh

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 32 · function

```
USkeletalMesh * FPhysicsAssetDataflowState::GetMesh() const
```

Возвращает результат TargetMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TargetMesh.Get()
```

<a id="sym-224508"></a>

## FPhysicsAssetDataflowState::GetBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 37 · function

```
USkeletalBodySetup * FPhysicsAssetDataflowState::GetBody(FName BoneName) const
```

AST · строки 37–61

```
39 Если (!HasData())
41   Возвращает nullptr
44 Объявляет — const FReferenceSkeleton& RefSkel = TargetSkeleton->GetReferenceSkeleton();
46 Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
48 Если (BoneIndex == INDEX_NONE)
50   Возвращает nullptr
53 Объявляет — int32 BodyIndex = BoneIndexToBody[BoneIndex];
55 Если (BodyIndex == INDEX_NONE)
57   Возвращает nullptr
60 Возвращает Bodies[BodyIndex]
```

<a id="sym-224509"></a>

## FPhysicsAssetDataflowState::SetBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 63 · function

```
void FPhysicsAssetDataflowState::SetBody(FName BoneName,USkeletalBodySetup * InSetup)
```

AST · строки 63–90

```
65 Если (!HasData())
67   Завершает вызов без значения
70 Объявляет — const FReferenceSkeleton& RefSkel = TargetSkeleton->GetReferenceSkeleton();
72 Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
74 Если (BoneIndex == INDEX_NONE)
76   Завершает вызов без значения
79 Объявляет — int32 BodyIndex = BoneIndexToBody[BoneIndex];
81 Если (BodyIndex == INDEX_NONE)
83   Вызывает Bodies.Add(InSetup)
84   Вызывает BoneIndexToBody.Modify(BoneIndex, Bodies.Num() - 1)
86 Иначе
88   Вызывает Bodies.Modify(BodyIndex, InSetup)
```

<a id="sym-224510"></a>

## FPhysicsAssetDataflowState::FindOrCreateBody

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 92 · function

```
USkeletalBodySetup * FPhysicsAssetDataflowState::FindOrCreateBody(FName BoneName,USkeletalBodySetup * TemplateBody)
```

AST · строки 92–127

```
94 Если (!HasData())
96   Возвращает nullptr
99 Объявляет — const FReferenceSkeleton& RefSkel = TargetSkeleton->GetReferenceSkeleton();
101 Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
103 Если (BoneIndex == INDEX_NONE)
105   Возвращает nullptr
108 Объявляет — int32 BodyIndex = BoneIndexToBody[BoneIndex];
110 Если (BodyIndex == INDEX_NONE)
112   Если (!TemplateBody)
114     Возвращает nullptr
117   Объявляет — USkeletalBodySetup* NewSetup = CastChecked<USkeletalBodySetup>(StaticDuplicateObject(TemplateBody, GetTransientPackage()));
118   Записывает в NewSetup->BoneName значение BoneName
120   Вызывает Bodies.Add(NewSetup)
121   Вызывает BoneIndexToBody.Modify(BoneIndex, Bodies.Num() - 1)
123   Возвращает Bodies.Last()
126 Возвращает Bodies[BodyIndex]
```

<a id="sym-224511"></a>

## FPhysicsAssetDataflowState::FindOrCreateBodyChecked

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 129 · function

```
USkeletalBodySetup * FPhysicsAssetDataflowState::FindOrCreateBodyChecked(FName BoneName,USkeletalBodySetup * TemplateBody)
```

AST · строки 129–135

```
131 Объявляет — USkeletalBodySetup* Body = FindOrCreateBody(BoneName, TemplateBody);
132 Вызывает check(Body)
134 Возвращает Body
```

<a id="sym-224512"></a>

## FPhysicsAssetDataflowState::GetBodies

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 137 · function

```
const TCopyOnWriteArray<TObjectPtr<USkeletalBodySetup>> & FPhysicsAssetDataflowState::GetBodies() const
```

Границы Ctags · строки 137–140

```
139 Возвращает Bodies
```

<a id="sym-224513"></a>

## FPhysicsAssetDataflowState::AddStructReferencedObjects

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 142 · function

```
void FPhysicsAssetDataflowState::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 142–147

```
144 Вызывает Collector.AddReferencedObject(TargetSkeleton)
145 Вызывает Collector.AddReferencedObject(TargetMesh)
146 Вызывает AddArrayReferences(Collector, Bodies, Constraints)
```

<a id="sym-224514"></a>

## FPhysicsAssetDataflowState::DebugLog

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 149 · function

```
void FPhysicsAssetDataflowState::DebugLog() const
```

AST · строки 149–170

```
151 Перебор — for(const USkeletalBodySetup* Setup : Bodies)
153   Если (!Setup)
155     Переходит к следующей итерации — continue;
158   Вызывает UE_LOGF(LogTemp, Warning, "Body: %ls", *Setup->GetName())
161 Перебор — for(const UPhysicsConstraintTemplate* Constraint : Constraints)
163   Если (!Constraint)
165     Переходит к следующей итерации — continue;
168   Вызывает UE_LOGF(LogTemp, Warning, "Constraint: %ls", *Constraint->GetName())
```

<a id="sym-224515"></a>

## FPhysicsAssetDataflowState::HasData

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/PhysicsAssetDataflowState.cpp, строка 172 · function

```
bool FPhysicsAssetDataflowState::HasData() const
```

AST · строки 172–175

```
174 Возвращает TargetSkeleton && TargetMesh
```

<a id="sym-224516"></a>

## FRigidDataflowNode::FRigidDataflowNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 22 · prototype

```
FRigidDataflowNode::FRigidDataflowNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224517"></a>

## FRigidDataflowNode::FRigidDataflowNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 24 · function

```
FRigidDataflowNode::FRigidDataflowNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 24–29

```
25 Инициализирует — : FDataflowNode(Param, InGuid) , Owner(Param.OwningObject)
27 Пустое тело функции.
```

<a id="sym-224518"></a>

## FRigidDataflowNode::GetOwner

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 32 · function

```
TObjectPtr<UObject> FRigidDataflowNode::GetOwner() const
```

AST · строки 32–35

```
34 Возвращает Owner
```

<a id="sym-224519"></a>

## FRigidDataflowNode::AddInputs

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 39 · function

```
void FRigidDataflowNode::AddInputs(T &&...Args)
```

AST · строки 39–42

```
41 Операция — (RegisterInputConnection(&Args), ...)
```

<a id="sym-224520"></a>

## FRigidDataflowNode::AddOutputs

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 45 · function

```
void FRigidDataflowNode::AddOutputs(T &&...Args)
```

AST · строки 45–48

```
47 Операция — (RegisterOutputConnection(&Args), ...)
```

<a id="sym-224521"></a>

## FRigidDataflowNode::AddPassthroughs

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 51 · function

```
void FRigidDataflowNode::AddPassthroughs(T &&...Args)
```

AST · строки 51–54

```
53 Операция — (RegisterOutputConnection(&Args, &Args), ...)
```

<a id="sym-224522"></a>

## FRigidDataflowNode::GetContextOwnerAs

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 60 · function

```
TObjectPtr<T> FRigidDataflowNode::GetContextOwnerAs(UE::Dataflow::FContext & InContext) const
```

AST · строки 60–68

```
62 Если (UE::Dataflow::FEngineContext* EngineContext = InContext.AsType<UE::Dataflow::FEngineContext>())
64   Возвращает Cast<T>(EngineContext->Owner)
67 Возвращает nullptr
```

<a id="sym-224523"></a>

## FRigidDataflowNode::GetContextOwner

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 70 · function

```
TObjectPtr<UObject> FRigidDataflowNode::GetContextOwner(UE::Dataflow::FContext & InContext) const
```

AST · строки 70–78

```
72 Если (UE::Dataflow::FEngineContext* EngineContext = InContext.AsType<UE::Dataflow::FEngineContext>())
74   Возвращает EngineContext->Owner
77 Возвращает nullptr
```

<a id="sym-224524"></a>

## FRigidDataflowNode::GetAttachment

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 81 · function

```
TObjectPtr<UDataflowAttachment> FRigidDataflowNode::GetAttachment(UE::Dataflow::FContext & InContext) const
```

AST · строки 81–84

```
83 Возвращает GetContextOwnerAs<UDataflowAttachment>(InContext)
```

<a id="sym-224525"></a>

## FRigidDataflowNode::GetAttachmentOwner

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 86 · function

```
TObjectPtr<UObject> FRigidDataflowNode::GetAttachmentOwner(UE::Dataflow::FContext & InContext) const
```

AST · строки 86–94

```
88 Если (TObjectPtr<UDataflowAttachment> Attachment = GetAttachment(InContext))
90   Возвращает Attachment->GetOuter()
93 Возвращает nullptr
```

<a id="sym-224526"></a>

## FRigidDataflowNode::GetAttachmentOwnerAs

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 97 · function

```
TObjectPtr<T> FRigidDataflowNode::GetAttachmentOwnerAs(UE::Dataflow::FContext & InContext) const
```

AST · строки 97–105

```
99 Если (TObjectPtr<UDataflowAttachment> Attachment = GetAttachment(InContext))
101   Возвращает Cast<T>(Attachment->GetOuter())
104 Возвращает nullptr
```

<a id="sym-224527"></a>

## IMultiPinArrayConnector::~IMultiPinArrayConnector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 116 · function

```
IMultiPinArrayConnector::~IMultiPinArrayConnector()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-224528"></a>

## IMultiPinArrayConnector::InitPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 120 · prototype

```
void IMultiPinArrayConnector::InitPins()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224529"></a>

## IMultiPinArrayConnector::AddPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 121 · prototype

```
TArray<UE::Dataflow::FPin> IMultiPinArrayConnector::AddPins()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224530"></a>

## IMultiPinArrayConnector::CanAddPin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 122 · prototype

```
bool IMultiPinArrayConnector::CanAddPin() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224531"></a>

## IMultiPinArrayConnector::GetPinsToRemove

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 123 · prototype

```
TArray<UE::Dataflow::FPin> IMultiPinArrayConnector::GetPinsToRemove() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224532"></a>

## IMultiPinArrayConnector::OnPinRemoved

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 124 · prototype

```
void IMultiPinArrayConnector::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224533"></a>

## IMultiPinArrayConnector::CanRemovePin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 125 · prototype

```
bool IMultiPinArrayConnector::CanRemovePin() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224534"></a>

## IMultiPinArrayConnector::PostSerialize

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 126 · prototype

```
void IMultiPinArrayConnector::PostSerialize(const FArchive & Ar)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-224535"></a>

## TMultiPinArrayConnector::TMultiPinArrayConnector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 132 · prototype

```
TMultiPinArrayConnector::TMultiPinArrayConnector()
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-224536"></a>

## TMultiPinArrayConnector::TMultiPinArrayConnector

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 133 · function

```
TMultiPinArrayConnector::TMultiPinArrayConnector(FRigidDataflowNode & InNode,TArray<T> & InPinContainer,int32 InMinimumNumPins)
```

AST · строки 133–139

```
134 Инициализирует — : Node(InNode) , PinContainer(InPinContainer) , MinimumNumPins(InMinimumNumPins)
137 Пустое тело функции.
```

<a id="sym-224537"></a>

## TMultiPinArrayConnector::InitPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 141 · function

```
void TMultiPinArrayConnector::InitPins()
```

AST · строки 141–149

```
143 Вызывает check(PinContainer.Num() == 0)
145 Цикл — for(int32 Index = 0; Index < MinimumNumPins; ++Index)
147   Вызывает AddPins()
```

<a id="sym-224538"></a>

## TMultiPinArrayConnector::AddPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 151 · function

```
TArray<UE::Dataflow::FPin> TMultiPinArrayConnector::AddPins()
```

AST · строки 151–165

```
153 Объявляет — const int32 Index = PinContainer.AddDefaulted();
154 Объявляет — UE::Dataflow::TConnectionReference<UE::Chaos::RigidAsset::FSimpleGeometry> Ref{ &PinContainer[Index], Index, &PinContainer };
155 Объявляет — const FDataflowInput& Input = Node.RegisterInputArrayConnection(Ref);
157 Возвращает { { .Direction = UE::Dataflow::FPin::EDirection::INPUT, .Type = Input.GetType(), .Name = Input.GetName() } }
```

<a id="sym-224539"></a>

## TMultiPinArrayConnector::CanAddPin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 168 · function

```
bool TMultiPinArrayConnector::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-224540"></a>

## TMultiPinArrayConnector::GetPinsToRemove

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 174 · function

```
TArray<UE::Dataflow::FPin> TMultiPinArrayConnector::GetPinsToRemove() const
```

AST · строки 174–197

```
176 Если (PinContainer.Num() == 0)
178   Возвращает {}
181 Объявляет — const int32 Index = PinContainer.Num() - 1;
182 Объявляет — UE::Dataflow::TConnectionReference<UE::Chaos::RigidAsset::FSimpleGeometry> Ref{ &PinContainer[Index], Index, &PinContainer };
184 Если (const FDataflowInput* Input = Node.FindInput(Ref))
186   Возвращает { { .Direction = UE::Dataflow::FPin::EDirection::INPUT, .Type = Input->GetType(), .Name = Input->GetName() } }
196 Возвращает {}
```

<a id="sym-224541"></a>

## TMultiPinArrayConnector::OnPinRemoved

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 200 · function

```
void TMultiPinArrayConnector::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление PinContainer.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает PinContainer.Pop()
```

<a id="sym-224542"></a>

## TMultiPinArrayConnector::CanRemovePin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 205 · function

```
bool TMultiPinArrayConnector::CanRemovePin() const
```

AST · строки 205–208

```
207 Возвращает PinContainer.Num() > MinimumNumPins
```

<a id="sym-224543"></a>

## TMultiPinArrayConnector::PostSerialize

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 210 · function

```
void TMultiPinArrayConnector::PostSerialize(const FArchive & Ar)
```

AST · строки 210–243

```
213 Если (Ar.IsLoading())
215   Цикл — for(int32 Index = 0; Index < PinContainer.Num(); ++Index)
217     Объявляет — UE::Dataflow::TConnectionReference<UE::Chaos::RigidAsset::FSimpleGeometry> Ref{ &PinContainer[Index], Index, &PinContainer };
218     Вызывает Node.FindOrRegisterInputArrayConnection(Ref)
221   Если (Ar.IsTransacting())
223     Объявляет — int32 OriginalNum = Node.GetNumInputs();
224     Объявляет — const int32 ExpectedNum = PinContainer.Num();
226     Если (OriginalNum > ExpectedNum)
228       Вызывает PinContainer.SetNum(OriginalNum)
230       Цикл с условием — while(OriginalNum-- > ExpectedNum)
232         Объявляет — const int32 Index = PinContainer.Num() - 1;
233         Объявляет — UE::Dataflow::TConnectionReference<UE::Chaos::RigidAsset::FSimpleGeometry> Ref{ &PinContainer[Index], Index, &PinContainer };
234         Вызывает Node.UnregisterInputConnection(Ref)
236         Вызывает PinContainer.Pop(EAllowShrinking::No)
239       Вызывает check(PinContainer.Num() == ExpectedNum)
```

<a id="sym-224544"></a>

## FRigidDataflowMultiInputNode::FRigidDataflowMultiInputNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 257 · prototype

```
FRigidDataflowMultiInputNode::FRigidDataflowMultiInputNode()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224545"></a>

## FRigidDataflowMultiInputNode::FRigidDataflowMultiInputNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 260 · function

```
FRigidDataflowMultiInputNode::FRigidDataflowMultiInputNode(TArray<T> & InPinContainer,const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 260–264

```
261 Инициализирует — : FRigidDataflowNode(InParam, InGuid)
263 Записывает в Connector значение MakeUnique<TMultiPinArrayConnector<T>>(*this, InPinContainer, 0)
```

<a id="sym-224546"></a>

## FRigidDataflowMultiInputNode::InitPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 266 · function

```
void FRigidDataflowMultiInputNode::InitPins()
```

AST · строки 266–272

```
268 Если (Connector)
270   Вызывает Connector->InitPins()
```

<a id="sym-224547"></a>

## FRigidDataflowMultiInputNode::AddPins

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 274 · function

```
TArray<UE::Dataflow::FPin> FRigidDataflowMultiInputNode::AddPins()
```

AST · строки 274–282

```
276 Если (Connector)
278   Возвращает Connector->AddPins()
281 Возвращает Super::AddPins()
```

<a id="sym-224548"></a>

## FRigidDataflowMultiInputNode::CanAddPin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 284 · function

```
bool FRigidDataflowMultiInputNode::CanAddPin() const
```

AST · строки 284–292

```
286 Если (Connector)
288   Возвращает Connector->CanAddPin()
291 Возвращает Super::CanAddPin()
```

<a id="sym-224549"></a>

## FRigidDataflowMultiInputNode::GetPinsToRemove

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 295 · function

```
TArray<UE::Dataflow::FPin> FRigidDataflowMultiInputNode::GetPinsToRemove() const
```

AST · строки 295–303

```
297 Если (Connector)
299   Возвращает Connector->GetPinsToRemove()
302 Возвращает Super::GetPinsToRemove()
```

<a id="sym-224550"></a>

## FRigidDataflowMultiInputNode::OnPinRemoved

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 306 · function

```
void FRigidDataflowMultiInputNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 306–315

```
308 Если (Connector)
310   Вызывает Connector->OnPinRemoved(Pin)
311   Завершает вызов без значения
314 Вызывает Super::OnPinRemoved(Pin)
```

<a id="sym-224551"></a>

## FRigidDataflowMultiInputNode::CanRemovePin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 317 · function

```
bool FRigidDataflowMultiInputNode::CanRemovePin() const
```

AST · строки 317–325

```
319 Если (Connector)
321   Возвращает Connector->CanRemovePin()
324 Возвращает Super::CanRemovePin()
```

<a id="sym-224552"></a>

## FRigidDataflowMultiInputNode::PostSerialize

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/RigidDataflowNode.h, строка 327 · function

```
void FRigidDataflowMultiInputNode::PostSerialize(const FArchive & Ar)
```

AST · строки 327–335

```
329 Если (Connector)
331   Вызывает Connector->PostSerialize(Ar)
334 Вызывает Super::PostSerialize(Ar)
```

<a id="sym-224553"></a>

## UE::Dataflow::RegisterShapeNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterShapeNodes()
```

AST · строки 11–18

```
13 Объявляет — using namespace UE::Chaos::RigidAsset;
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeBoxElemDataflowNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSphereElemDataflowNode)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCapsuleElemDataflowNode)
```

<a id="sym-224554"></a>

## UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 23 · function

```
void UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–29

```
25 Объявляет — FSimpleGeometry NewGeom;
26 Записывает в NewGeom.GeometryElement значение MakeShared<FKBoxElem>(Box)
28 Вызывает SetValue(Context, MoveTemp(NewGeom), &Geometry)
```

<a id="sym-224555"></a>

## UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 31 · function

```
void UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Register()
```

Передаёт управление RegisterOutputConnection с аргументами &Geometry. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает RegisterOutputConnection(&Geometry)
```

<a id="sym-224556"></a>

## UE::Chaos::RigidAsset::VisitAsConcreteElement

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 39 · function

```
auto UE::Chaos::RigidAsset::VisitAsConcreteElement(FKShapeElem * InElem,Callable && InCallable)
```

AST · строки 39–56

```
41 Выбор ветви — switch(InElem->GetShapeType())
43   Ветка EAggCollisionShape::Sphere
44     Возвращает InCallable(InElem->GetShapeCheck<FKSphereElem>())
45   Ветка EAggCollisionShape::Box
46     Возвращает InCallable(InElem->GetShapeCheck<FKBoxElem>())
47   Ветка EAggCollisionShape::Sphyl
48     Возвращает InCallable(InElem->GetShapeCheck<FKSphylElem>())
49   Ветка EAggCollisionShape::Convex
50     Возвращает InCallable(InElem->GetShapeCheck<FKConvexElem>())
51   Ветка default
52     Вызывает UE_LOGF(LogTemp, Warning, "Unsupported rigid shape type")
55 Возвращает InCallable(static_cast<FKShapeElem*>(nullptr))
```

<a id="sym-224557"></a>

## UE::Chaos::RigidAsset::FSimpleGeometry::Duplicate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 58 · function

```
FSimpleGeometry UE::Chaos::RigidAsset::FSimpleGeometry::Duplicate()
```

AST · строки 58–70

```
60 Объявляет — TSharedPtr<FKShapeElem> NewElem;
62 Вызывает VisitAsConcreteElement(GeometryElement.Get(), [&NewElem] <typename ElemType> (ElemType* Elem) { check(Elem); NewElem = MakeShared<ElemType>(*Elem); })
69 Возвращает { LocalTransform, NewElem }
```

<a id="sym-224558"></a>

## UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 72 · function

```
void UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 72–78

```
74 Объявляет — FSimpleGeometry NewGeom;
75 Записывает в NewGeom.GeometryElement значение MakeShared<FKSphereElem>(Sphere)
77 Вызывает SetValue(Context, MoveTemp(NewGeom), &Geometry)
```

<a id="sym-224559"></a>

## UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 80 · function

```
void UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Register()
```

Передаёт управление RegisterOutputConnection с аргументами &Geometry. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает RegisterOutputConnection(&Geometry)
```

<a id="sym-224560"></a>

## UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 85 · function

```
void UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 85–91

```
87 Объявляет — FSimpleGeometry NewGeom;
88 Записывает в NewGeom.GeometryElement значение MakeShared<FKSphylElem>(Capsule)
90 Вызывает SetValue(Context, MoveTemp(NewGeom), &Geometry)
```

<a id="sym-224561"></a>

## UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.cpp, строка 93 · function

```
void UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Register()
```

Передаёт управление RegisterOutputConnection с аргументами &Geometry. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает RegisterOutputConnection(&Geometry)
```

<a id="sym-224562"></a>

## UE::Dataflow::RegisterShapeNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 14 · prototype

```
void UE::Dataflow::RegisterShapeNodes()
```

[Разбор связанной реализации](symbols-0225.md#sym-224553)

<a id="sym-224563"></a>

## UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 29 · prototype

```
UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224564"></a>

## UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 31 · function

```
UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry(TSharedPtr<FKShapeElem> InElem)
```

AST · строки 31–34

```
32 Инициализирует — : GeometryElement(InElem)
33 Пустое тело функции.
```

<a id="sym-224565"></a>

## UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 36 · function

```
UE::Chaos::RigidAsset::FSimpleGeometry::FSimpleGeometry(const FTransform InLocalTransform,TSharedPtr<FKShapeElem> InElem)
```

AST · строки 36–40

```
37 Инициализирует — : LocalTransform(InLocalTransform) , GeometryElement(InElem)
39 Пустое тело функции.
```

<a id="sym-224566"></a>

## UE::Chaos::RigidAsset::FSimpleGeometry::Duplicate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 43 · prototype

```
FSimpleGeometry UE::Chaos::RigidAsset::FSimpleGeometry::Duplicate()
```

[Разбор связанной реализации](symbols-0225.md#sym-224557)

Комментарий исходника

```
Duplicate this geometry handling the geometry type correctly
```

<a id="sym-224567"></a>

## UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::FMakeBoxElemDataflowNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 62 · function

```
UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::FMakeBoxElemDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 62–66

```
63 Инициализирует — : FDataflowNode(InParam, InGuid)
65 Вызывает Register()
```

<a id="sym-224568"></a>

## UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 78 · prototype

```
void UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224554)

<a id="sym-224569"></a>

## UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 79 · prototype

```
void UE::Chaos::RigidAsset::FMakeBoxElemDataflowNode::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224555)

<a id="sym-224570"></a>

## UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::FMakeSphereElemDataflowNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 92 · function

```
UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::FMakeSphereElemDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 92–96

```
93 Инициализирует — : FDataflowNode(InParam, InGuid)
95 Вызывает Register()
```

<a id="sym-224571"></a>

## UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 108 · prototype

```
void UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224558)

<a id="sym-224572"></a>

## UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 109 · prototype

```
void UE::Chaos::RigidAsset::FMakeSphereElemDataflowNode::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224559)

<a id="sym-224573"></a>

## UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::FMakeCapsuleElemDataflowNode

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 122 · function

```
UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::FMakeCapsuleElemDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 122–126

```
123 Инициализирует — : FDataflowNode(InParam, InGuid)
125 Вызывает Register()
```

<a id="sym-224574"></a>

## UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Evaluate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 138 · prototype

```
void UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224560)

<a id="sym-224575"></a>

## UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Register

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Private/ShapeElemNodes.h, строка 139 · prototype

```
void UE::Chaos::RigidAsset::FMakeCapsuleElemDataflowNode::Register()
```

[Разбор связанной реализации](symbols-0225.md#sym-224561)

<a id="sym-224576"></a>

## FRigidAssetBoneInfo::FRigidAssetBoneInfo

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 21 · prototype

```
FRigidAssetBoneInfo::FRigidAssetBoneInfo()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224577"></a>

## FRigidAssetBoneInfo::FRigidAssetBoneInfo

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 22 · prototype

```
FRigidAssetBoneInfo::FRigidAssetBoneInfo(FName InName,int32 InIndex,int32 InDepth)
```

[Разбор связанной реализации](symbols-0225.md#sym-224248)

<a id="sym-224578"></a>

## FRigidAssetBoneInfo::operator ==

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 40 · prototype

```
bool FRigidAssetBoneInfo::operator ==(const FRigidAssetBoneInfo & Other) const
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224579"></a>

## FRigidAssetBoneInfo::operator <

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 41 · prototype

```
bool FRigidAssetBoneInfo::operator <(const FRigidAssetBoneInfo & Other) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224249)

<a id="sym-224580"></a>

## FRigidAssetBoneSelection::ContainsIndex

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 66 · prototype

```
bool FRigidAssetBoneSelection::ContainsIndex(int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224250)

Комментарий исходника

```
Contains for index and name, cannot check the skeleton matches, so care should be taken
that the search items here are representative of the mesh and skeleton bound to the selection
```

<a id="sym-224581"></a>

## FRigidAssetBoneSelection::Contains

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 67 · prototype

```
bool FRigidAssetBoneSelection::Contains(FName InBoneName) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224252)

<a id="sym-224582"></a>

## FRigidAssetBoneSelection::SortBones

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/BoneSelection.h, строка 70 · prototype

```
void FRigidAssetBoneSelection::SortBones()
```

[Разбор связанной реализации](symbols-0225.md#sym-224254)

Комментарий исходника

```
Sorts bones so parents are before children
```

<a id="sym-224583"></a>

## FChaosRigidAssetNodesModule::StartupModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/ChaosRigidAssetNodesModule.h, строка 11 · prototype

```
void FChaosRigidAssetNodesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0225.md#sym-224256)

<a id="sym-224584"></a>

## FChaosRigidAssetNodesModule::ShutdownModule

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/ChaosRigidAssetNodesModule.h, строка 12 · prototype

```
void FChaosRigidAssetNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0225.md#sym-224257)

<a id="sym-224585"></a>

## TCopyOnWriteArray::TCopyOnWriteArray

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 54 · function

```
TCopyOnWriteArray::TCopyOnWriteArray()
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-224586"></a>

## TCopyOnWriteArray::TCopyOnWriteArray

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 59 · function

```
TCopyOnWriteArray::TCopyOnWriteArray(const TCopyOnWriteArray & Other)
```

Выполняет присваивание State из Other.State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в State значение Other.State
```

<a id="sym-224587"></a>

## TCopyOnWriteArray::TCopyOnWriteArray

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 64 · function

```
TCopyOnWriteArray::TCopyOnWriteArray(TCopyOnWriteArray && Other)
```

AST · строки 64–67

```
66 Записывает в State значение MoveTemp(Other.State)
```

<a id="sym-224588"></a>

## TCopyOnWriteArray::operator =

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 69 · function

```
TCopyOnWriteArray & TCopyOnWriteArray::operator =(const TCopyOnWriteArray & Other)
```

Границы Ctags · строки 69–73

```
71 Записывает в State значение Other.State
72 Возвращает *this
```

<a id="sym-224589"></a>

## TCopyOnWriteArray::operator =

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 75 · function

```
TCopyOnWriteArray & TCopyOnWriteArray::operator =(TCopyOnWriteArray && Other)
```

Границы Ctags · строки 75–79

```
77 Записывает в State значение MoveTemp(Other.State)
78 Возвращает *this
```

<a id="sym-224590"></a>

## TCopyOnWriteArray::operator []

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 81 · function

```
const T & TCopyOnWriteArray::operator [](int32 Index) const
```

Границы Ctags · строки 81–85

```
83 Вызывает checkf(State, TEXT("Array index out of bounds: %d into an array of size 0"), Index)
84 Возвращает State->Arr[Index]
```

<a id="sym-224591"></a>

## TCopyOnWriteArray::begin

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 87 · function

```
TArray<T>::RangedForConstIteratorType TCopyOnWriteArray::begin() const
```

AST · строки 87–97

```
89 Если (!State)
91   Объявляет — static const TArray<T> EmptyArray;
92   Возвращает EmptyArray.begin()
95 Объявляет — const TArray<T>& Arr = State->Arr;
96 Возвращает Arr.begin()
```

<a id="sym-224592"></a>

## TCopyOnWriteArray::end

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 99 · function

```
TArray<T>::RangedForConstIteratorType TCopyOnWriteArray::end() const
```

AST · строки 99–109

```
101 Если (!State)
103   Объявляет — static const TArray<T> EmptyArray;
104   Возвращает EmptyArray.end()
107 Объявляет — const TArray<T>& Arr = State->Arr;
108 Возвращает Arr.end()
```

<a id="sym-224593"></a>

## TCopyOnWriteArray::Emplace

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 112 · function

```
int32 TCopyOnWriteArray::Emplace(Args &&...InArgs)
```

AST · строки 112–120

```
114 Объявляет — FWriteScopeLock ScopeLock(Lock);
116 Вызывает CheckCopyOnWrite()
117 Вызывает State->Arr.Emplace(Forward<Args>(InArgs)...)
119 Возвращает State->Arr.Num()
```

<a id="sym-224594"></a>

## TCopyOnWriteArray::Add

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 122 · function

```
int32 TCopyOnWriteArray::Add(const T & Value)
```

AST · строки 122–130

```
124 Объявляет — FWriteScopeLock ScopeLock(Lock);
126 Вызывает CheckCopyOnWrite()
127 Вызывает State->Arr.Add(Value)
129 Возвращает State->Arr.Num()
```

<a id="sym-224595"></a>

## TCopyOnWriteArray::Add

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 132 · function

```
int32 TCopyOnWriteArray::Add(T && Value)
```

AST · строки 132–140

```
134 Объявляет — FWriteScopeLock ScopeLock(Lock);
136 Вызывает CheckCopyOnWrite()
137 Вызывает State->Arr.Add(Forward<T>(Value))
139 Возвращает State->Arr.Num()
```

<a id="sym-224596"></a>

## TCopyOnWriteArray::Modify

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 142 · function

```
void TCopyOnWriteArray::Modify(int32 AtIndex,const T & Value)
```

AST · строки 142–148

```
144 Объявляет — FWriteScopeLock ScopeLock(Lock);
146 Вызывает CheckCopyOnWrite()
147 Записывает в State->Arr[AtIndex] значение Value
```

<a id="sym-224597"></a>

## TCopyOnWriteArray::Modify

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 150 · function

```
void TCopyOnWriteArray::Modify(int32 AtIndex,T && Value)
```

AST · строки 150–156

```
152 Объявляет — FWriteScopeLock ScopeLock(Lock);
154 Вызывает CheckCopyOnWrite()
155 Записывает в State->Arr[AtIndex] значение MoveTemp(Value)
```

<a id="sym-224598"></a>

## TCopyOnWriteArray::Append

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 158 · function

```
void TCopyOnWriteArray::Append(const TArray<T> & Other)
```

AST · строки 158–164

```
160 Объявляет — FWriteScopeLock ScopeLock(Lock);
162 Вызывает CheckCopyOnWrite()
163 Вызывает State->Arr.Append(Other)
```

<a id="sym-224599"></a>

## TCopyOnWriteArray::SetNum

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 166 · function

```
void TCopyOnWriteArray::SetNum(SizeType NewNum,EAllowShrinking AllowShrink=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 166–172

```
168 Объявляет — FWriteScopeLock ScopeLock(Lock);
170 Вызывает CheckCopyOnWrite()
171 Вызывает State->Arr.SetNum(NewNum, AllowShrink)
```

<a id="sym-224600"></a>

## TCopyOnWriteArray::SetNumZeroed

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 174 · function

```
void TCopyOnWriteArray::SetNumZeroed(SizeType NewNum,EAllowShrinking AllowShrink=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 174–180

```
176 Объявляет — FWriteScopeLock ScopeLock(Lock);
178 Вызывает CheckCopyOnWrite()
179 Вызывает State->Arr.SetNumZeroed(NewNum, AllowShrink)
```

<a id="sym-224601"></a>

## TCopyOnWriteArray::Num

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 182 · function

```
SizeType TCopyOnWriteArray::Num() const
```

AST · строки 182–185

```
184 Возвращает State ? State->Arr.Num() : 0
```

<a id="sym-224602"></a>

## TCopyOnWriteArray::Last

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 187 · function

```
const T & TCopyOnWriteArray::Last(SizeType IndexFromEnd=0) const
```

Границы Ctags · строки 187–191

```
189 Вызывает checkf(State, TEXT("Array index out of bounds: Last() accessing empty array"))
190 Возвращает State->Arr.Last(IndexFromEnd)
```

<a id="sym-224603"></a>

## TCopyOnWriteArray::AddReferencedObjects

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 194 · function

```
void TCopyOnWriteArray::AddReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 194–208

```
197 Если (!State)
199   Завершает вызов без значения
202 Перебор — for(const T& Item : State->Arr)
204   Объявляет — TObjectPtr<UObject> AsObject = Item;
205   Вызывает Collector.AddReferencedObject(AsObject)
206   Вызывает AsObject->AddReferencedObjects(AsObject, Collector)
```

<a id="sym-224604"></a>

## TCopyOnWriteArray::AddReferencedObjects

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 212 · function

```
void TCopyOnWriteArray::AddReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 212–226

```
215 Если (!State)
217   Завершает вызов без значения
220 Объявляет — UScriptStruct* Struct = T::StaticStruct();
222 Перебор — for(const T& Item : State->Arr)
224   Вызывает Struct->GetCppStructOps()->AddStructReferencedObjects()((void*)&Item, Collector)
```

<a id="sym-224605"></a>

## TCopyOnWriteArray::AddReferencedObjects

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 229 · function

```
void TCopyOnWriteArray::AddReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 229–232

```
230 Пустое тело функции.
```

<a id="sym-224606"></a>

## TCopyOnWriteArray::ToArray

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 235 · function

```
TArray<T> TCopyOnWriteArray::ToArray() const
```

AST · строки 235–247

```
237 Если (!State)
239   Возвращает {}
242 Объявляет — TArray<T> NewArray;
243 Вызывает NewArray.Reserve(State->Arr.Num())
244 Вызывает NewArray.Append(State->Arr)
246 Возвращает MoveTemp(NewArray)
```

<a id="sym-224607"></a>

## TCopyOnWriteArray::CheckCopyOnWrite

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 251 · function

```
void TCopyOnWriteArray::CheckCopyOnWrite()
```

AST · строки 251–258

```
254 Если (!State || State->GetRefCount() > 1)
256   Вызывает Duplicate()
```

<a id="sym-224608"></a>

## TCopyOnWriteArray::Duplicate

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 260 · function

```
void TCopyOnWriteArray::Duplicate()
```

AST · строки 260–287

```
262 Объявляет — TRefCountPtr<FState> Curr = State;
263 Объявляет — TRefCountPtr<FState> New = new FState;
266 Если (Curr)
270   Если (UE::Dataflow::template TIsUObjectPtrElement<T>::Value)
273     Вызывает New->Arr.Reserve(Curr->Arr.Num())
275     Перебор — for(const T& From : Curr->Arr)
277       Вызывает New->Arr.Add(Cast<typename TRemoveObjectPointer<T>::Type>(StaticDuplicateObject(From, GetTransientPackage())))
280   Иначе
282     Вызывает New->Arr.Append(Curr->Arr)
286 Записывает в State значение New
```

<a id="sym-224609"></a>

## AddArrayReferences

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/Public/CopyOnWriteArray.h, строка 300 · function

```
void AddArrayReferences(FReferenceCollector & Collector,const T &...Args)
```

AST · строки 300–303

```
302 Операция — (Args.AddReferencedObjects(Collector), ...)
```

<a id="sym-224610"></a>

## FChaosRigidPhysicsAsyncModule::StartupModule

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/ChaosRigidPhysicsAsyncModule.cpp, строка 12 · function

```
void FChaosRigidPhysicsAsyncModule::StartupModule()
```

AST · строки 12–20

```
14 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
15   Объявляет — TUniquePtr<Chaos::Rigids::Async::FRigidFactoryAsync> Factory = MakeUnique<Chaos::Rigids::Async::FRigidFactoryAsync>();
16   Объявляет — TUniquePtr<Chaos::Rigids::Async::FRigidSceneSettingsAsync> SceneSettings = MakeUnique<Chaos::Rigids::Async::FRigidSceneSettingsAsync>();
17   Объявляет — UE::Physics::FRigidPhysicsService& Service = UE::Physics::FRigidPhysicsService::GetInstance();
18   Вызывает Service.RegisterFactory(MoveTemp(Factory), MoveTemp(SceneSettings))
```

<a id="sym-224611"></a>

## FChaosRigidPhysicsAsyncModule::ShutdownModule

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/ChaosRigidPhysicsAsyncModule.cpp, строка 22 · function

```
void FChaosRigidPhysicsAsyncModule::ShutdownModule()
```

AST · строки 22–28

```
24 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
25   Объявляет — UE::Physics::FRigidPhysicsService& Service = UE::Physics::FRigidPhysicsService::GetInstance();
26   Вызывает Service.Reset()
```

<a id="sym-224612"></a>

## Chaos::Rigids::Async::ConvertCollisionTraceFlag

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/Conversions.h, строка 13 · function

```
ECollisionTraceFlag Chaos::Rigids::Async::ConvertCollisionTraceFlag(const Chaos::EChaosCollisionTraceFlag InFlag)
```

AST · строки 13–33

```
15 Выбор ветви — switch (InFlag)
17   Ветка Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseDefault
18     Возвращает ECollisionTraceFlag::CTF_UseDefault
19   Ветка Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAndComplex
20     Возвращает ECollisionTraceFlag::CTF_UseSimpleAndComplex
21   Ветка Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAsComplex
22     Возвращает ECollisionTraceFlag::CTF_UseSimpleAsComplex
23   Ветка Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple
24     Возвращает ECollisionTraceFlag::CTF_UseComplexAsSimple
25   Ветка Chaos::EChaosCollisionTraceFlag::Chaos_CTF_MAX
26     Возвращает ECollisionTraceFlag::CTF_MAX
27   Ветка default
29     Вызывает ensure(false)
30     Возвращает ECollisionTraceFlag::CTF_UseDefault
```

<a id="sym-224613"></a>

## Chaos::Rigids::Async::ConvertCollisionTraceFlag

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/Conversions.h, строка 35 · function

```
Chaos::EChaosCollisionTraceFlag Chaos::Rigids::Async::ConvertCollisionTraceFlag(const ECollisionTraceFlag InFlag)
```

AST · строки 35–55

```
37 Выбор ветви — switch (InFlag)
39   Ветка ECollisionTraceFlag::CTF_UseDefault
40     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseDefault
41   Ветка ECollisionTraceFlag::CTF_UseSimpleAndComplex
42     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAndComplex
43   Ветка ECollisionTraceFlag::CTF_UseSimpleAsComplex
44     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAsComplex
45   Ветка ECollisionTraceFlag::CTF_UseComplexAsSimple
46     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple
47   Ветка ECollisionTraceFlag::CTF_MAX
48     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_MAX
49   Ветка default
51     Вызывает ensure(false)
52     Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseDefault
```

<a id="sym-224614"></a>

## Chaos::Rigids::Async::Convert

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 12 · function

```
Chaos::EJointMotionType Chaos::Rigids::Async::Convert(UE::Physics::EJointMotionType InMotionType)
```

AST · строки 12–21

```
14 Выбор ветви — switch (InMotionType)
16   Ветка UE::Physics::EJointMotionType::Free
16     Возвращает Chaos::EJointMotionType::Free
17   Ветка UE::Physics::EJointMotionType::Limited
17     Возвращает Chaos::EJointMotionType::Limited
18   Ветка UE::Physics::EJointMotionType::Locked
18     Возвращает Chaos::EJointMotionType::Locked
19   Ветка default
19     Возвращает Chaos::EJointMotionType::Free
```

<a id="sym-224615"></a>

## Chaos::Rigids::Async::Convert

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 23 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::Convert(Chaos::EJointMotionType InMotionType)
```

AST · строки 23–32

```
25 Выбор ветви — switch (InMotionType)
27   Ветка Chaos::EJointMotionType::Free
27     Возвращает UE::Physics::EJointMotionType::Free
28   Ветка Chaos::EJointMotionType::Limited
28     Возвращает UE::Physics::EJointMotionType::Limited
29   Ветка Chaos::EJointMotionType::Locked
29     Возвращает UE::Physics::EJointMotionType::Locked
30   Ветка default
30     Возвращает UE::Physics::EJointMotionType::Free
```

<a id="sym-224616"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 34 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FJointConstraint6DOFAsyncGT,UE::Physics::IJointConstraint6DOF)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224617"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::FJointConstraint6DOFAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 36 · function

```
Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::FJointConstraint6DOFAsyncGT(FRigidSceneAsyncGT * InScene)
```

AST · строки 36–42

```
37 Инициализирует — : ConstraintId() , Scene(InScene) , Constraint(nullptr)
41 Записывает в Constraint значение new Chaos::FJointConstraint()
```

<a id="sym-224618"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::~FJointConstraint6DOFAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 44 · function

```
Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::~FJointConstraint6DOFAsyncGT()
```

AST · строки 44–50

```
46 Объявляет — FPhysicsConstraintHandle PhysicsHandle;
47 Записывает в PhysicsHandle.Constraint значение Constraint
48 Вызывает FChaosEngineInterface::ReleaseConstraint(PhysicsHandle)
49 Записывает в Constraint значение nullptr
```

<a id="sym-224619"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 52 · function

```
FJointConstraintHandle Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetHandle() const
```

AST · строки 52–55

```
54 Возвращает FJointConstraintHandle(Scene->GetId(), ConstraintId)
```

<a id="sym-224620"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::Activate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 57 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::Activate()
```

Передаёт управление Scene->ActivateConstraint с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Scene->ActivateConstraint(this)
```

<a id="sym-224621"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetBodies

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 62 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetBodies(IRigidBody * Body0,IRigidBody * Body1)
```

AST · строки 62–71

```
64 Объявляет — FRigidBodyAsyncGT* TypedBody0 = Body0->AsA<FRigidBodyAsyncGT>();
65 Объявляет — FRigidBodyAsyncGT* TypedBody1 = Body1->AsA<FRigidBodyAsyncGT>();
67 Если (TypedBody0 && TypedBody1)
69   Вызывает Constraint->SetParticleProxies({ TypedBody0->GetProxy(), TypedBody1->GetProxy() })
```

<a id="sym-224622"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetJointTransforms

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 73 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetJointTransforms(const FTransform3d & InTransform0,const FTransform3d & InTransform1)
```

Передаёт управление Constraint->SetJointTransforms с аргументами { InTransform0,InTransform1 }. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Constraint->SetJointTransforms({ InTransform0,InTransform1 })
```

<a id="sym-224623"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 78 · function

```
double Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearLimit() const
```

Возвращает результат Constraint->GetLinearLimit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Constraint->GetLinearLimit()
```

<a id="sym-224624"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 83 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearLimit(const double InLinearLimit)
```

Передаёт управление Constraint->SetLinearLimit с аргументами InLinearLimit. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Constraint->SetLinearLimit(InLinearLimit)
```

<a id="sym-224625"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 88 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesX() const
```

AST · строки 88–91

```
90 Возвращает Convert(Constraint->GetLinearMotionTypesX())
```

<a id="sym-224626"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 93 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesX(const EJointMotionType InMotionType)
```

AST · строки 93–96

```
95 Вызывает Constraint->SetLinearMotionTypesX(Convert(InMotionType))
```

<a id="sym-224627"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 98 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesY() const
```

AST · строки 98–101

```
100 Возвращает Convert(Constraint->GetLinearMotionTypesY())
```

<a id="sym-224628"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 103 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesY(const EJointMotionType InMotionType)
```

AST · строки 103–106

```
105 Вызывает Constraint->SetLinearMotionTypesY(Convert(InMotionType))
```

<a id="sym-224629"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 108 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesZ() const
```

AST · строки 108–111

```
110 Возвращает Convert(Constraint->GetLinearMotionTypesZ())
```

<a id="sym-224630"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 113 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesZ(const EJointMotionType InMotionType)
```

AST · строки 113–116

```
115 Вызывает Constraint->SetLinearMotionTypesZ(Convert(InMotionType))
```

<a id="sym-224631"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 118 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesX(const EJointMotionType InMotionType)
```

AST · строки 118–121

```
120 Вызывает Constraint->SetAngularMotionTypesX(Convert(InMotionType))
```

<a id="sym-224632"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 123 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesY(const EJointMotionType InMotionType)
```

AST · строки 123–126

```
125 Вызывает Constraint->SetAngularMotionTypesY(Convert(InMotionType))
```

<a id="sym-224633"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 128 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesZ(const EJointMotionType InMotionType)
```

AST · строки 128–131

```
130 Вызывает Constraint->SetAngularMotionTypesZ(Convert(InMotionType))
```

<a id="sym-224634"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularLimits

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 133 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularLimits(const FVector3d & InAngularLimits)
```

Передаёт управление Constraint->SetAngularLimits с аргументами InAngularLimits. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Constraint->SetAngularLimits(InAngularLimits)
```

<a id="sym-224635"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetCollisionEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 138 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetCollisionEnabled(const bool bCollisionEnabled)
```

Передаёт управление Constraint->SetCollisionEnabled с аргументами bCollisionEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Constraint->SetCollisionEnabled(bCollisionEnabled)
```

<a id="sym-224636"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 143 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionEnabled(const bool bProjectionEnabled)
```

Передаёт управление Constraint->SetProjectionEnabled с аргументами bProjectionEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Constraint->SetProjectionEnabled(bProjectionEnabled)
```

<a id="sym-224637"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetMassConditioningEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 148 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetMassConditioningEnabled(const bool bMassConditioningEnabled)
```

Передаёт управление Constraint->SetMassConditioningEnabled с аргументами bMassConditioningEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Constraint->SetMassConditioningEnabled(bMassConditioningEnabled)
```

<a id="sym-224638"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetUseLinearSolver

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 153 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetUseLinearSolver(const bool bUseLinearSolver)
```

Передаёт управление Constraint->SetUseLinearSolver с аргументами bUseLinearSolver. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает Constraint->SetUseLinearSolver(bUseLinearSolver)
```

<a id="sym-224639"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 158 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearLimitsEnabled(const bool bSoftLinearLimitsEnabled)
```

Передаёт управление Constraint->SetSoftLinearLimitsEnabled с аргументами bSoftLinearLimitsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Constraint->SetSoftLinearLimitsEnabled(bSoftLinearLimitsEnabled)
```

<a id="sym-224640"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 163 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistLimitsEnabled(const bool bSoftTwistLimitsEnabled)
```

Передаёт управление Constraint->SetSoftTwistLimitsEnabled с аргументами bSoftTwistLimitsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Constraint->SetSoftTwistLimitsEnabled(bSoftTwistLimitsEnabled)
```

<a id="sym-224641"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 168 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingLimitsEnabled(const bool bSoftSwingLimitsEnabled)
```

Передаёт управление Constraint->SetSoftSwingLimitsEnabled с аргументами bSoftSwingLimitsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Constraint->SetSoftSwingLimitsEnabled(bSoftSwingLimitsEnabled)
```

<a id="sym-224642"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 173 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearStiffness(const double InSoftLinearStiffness)
```

Передаёт управление Constraint->SetSoftLinearStiffness с аргументами InSoftLinearStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Constraint->SetSoftLinearStiffness(InSoftLinearStiffness)
```

<a id="sym-224643"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 178 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearDamping(const double InSoftLinearDamping)
```

Передаёт управление Constraint->SetSoftLinearDamping с аргументами InSoftLinearDamping. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает Constraint->SetSoftLinearDamping(InSoftLinearDamping)
```

<a id="sym-224644"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 183 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistStiffness(const double InSoftTwistStiffness)
```

Передаёт управление Constraint->SetSoftTwistStiffness с аргументами InSoftTwistStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Constraint->SetSoftTwistStiffness(InSoftTwistStiffness)
```

<a id="sym-224645"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 188 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistDamping(const double InSoftTwistDamping)
```

Передаёт управление Constraint->SetSoftTwistDamping с аргументами InSoftTwistDamping. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает Constraint->SetSoftTwistDamping(InSoftTwistDamping)
```

<a id="sym-224646"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 193 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingStiffness(const double InSoftSwingStiffness)
```

Передаёт управление Constraint->SetSoftSwingStiffness с аргументами InSoftSwingStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает Constraint->SetSoftSwingStiffness(InSoftSwingStiffness)
```

<a id="sym-224647"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 198 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingDamping(const double InSoftSwingDamping)
```

Передаёт управление Constraint->SetSoftSwingDamping с аргументами InSoftSwingDamping. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Constraint->SetSoftSwingDamping(InSoftSwingDamping)
```

<a id="sym-224648"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearAlpha

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 203 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearAlpha(const double InProjectionLinearAlpha)
```

Передаёт управление Constraint->SetProjectionLinearAlpha с аргументами InProjectionLinearAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Constraint->SetProjectionLinearAlpha(InProjectionLinearAlpha)
```

<a id="sym-224649"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularAlpha

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 208 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularAlpha(const double InProjectionAngularAlpha)
```

Передаёт управление Constraint->SetProjectionAngularAlpha с аргументами InProjectionAngularAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Constraint->SetProjectionAngularAlpha(InProjectionAngularAlpha)
```

<a id="sym-224650"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearTolerance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 213 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearTolerance(const double InProjectionLinearTolerance)
```

Передаёт управление Constraint->SetProjectionLinearTolerance с аргументами InProjectionLinearTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Constraint->SetProjectionLinearTolerance(InProjectionLinearTolerance)
```

<a id="sym-224651"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularTolerance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 218 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularTolerance(const double InProjectionAngularTolerance)
```

Передаёт управление Constraint->SetProjectionAngularTolerance с аргументами InProjectionAngularTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Constraint->SetProjectionAngularTolerance(InProjectionAngularTolerance)
```

<a id="sym-224652"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 223 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearContactDistance(const double InLinearContactDistance)
```

Передаёт управление Constraint->SetLinearContactDistance с аргументами InLinearContactDistance. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Constraint->SetLinearContactDistance(InLinearContactDistance)
```

<a id="sym-224653"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetTwistContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 228 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetTwistContactDistance(const double InTwistContactDistance)
```

Передаёт управление Constraint->SetTwistContactDistance с аргументами InTwistContactDistance. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Constraint->SetTwistContactDistance(InTwistContactDistance)
```

<a id="sym-224654"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSwingContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 233 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSwingContactDistance(const double InSwingContactDistance)
```

Передаёт управление Constraint->SetSwingContactDistance с аргументами InSwingContactDistance. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Constraint->SetSwingContactDistance(InSwingContactDistance)
```

<a id="sym-224655"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 238 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveStiffness(const FVector3d & InAngularDriveStiffness)
```

Передаёт управление Constraint->SetAngularDriveStiffness с аргументами InAngularDriveStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Constraint->SetAngularDriveStiffness(InAngularDriveStiffness)
```

<a id="sym-224656"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 243 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveDamping(const FVector3d & InAngularDriveDamping)
```

Передаёт управление Constraint->SetAngularDriveDamping с аргументами InAngularDriveDamping. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Constraint->SetAngularDriveDamping(InAngularDriveDamping)
```

<a id="sym-224657"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 248 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveStiffness(const FVector3d & InLinearDriveStiffness)
```

Передаёт управление Constraint->SetLinearDriveStiffness с аргументами InLinearDriveStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Constraint->SetLinearDriveStiffness(InLinearDriveStiffness)
```

<a id="sym-224658"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 253 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveDamping(const FVector3d & InLinearDriveDamping)
```

Передаёт управление Constraint->SetLinearDriveDamping с аргументами InLinearDriveDamping. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Constraint->SetLinearDriveDamping(InLinearDriveDamping)
```

<a id="sym-224659"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 259 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetId(const FRigidObjectId & InId)
```

Выполняет присваивание ConstraintId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в ConstraintId значение InId
```

<a id="sym-224660"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 264 · function

```
Chaos::FJointConstraint * Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint()
```

AST · строки 264–267

```
266 Возвращает Constraint
```

<a id="sym-224661"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 269 · function

```
const Chaos::FJointConstraint * Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint() const
```

AST · строки 269–272

```
271 Возвращает Constraint
```

<a id="sym-224662"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 274 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FJointConstraint6DOFAsyncPT,UE::Physics::IJointConstraint6DOF)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224663"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::FJointConstraint6DOFAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 276 · function

```
Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::FJointConstraint6DOFAsyncPT(const FJointConstraintHandle & InHandle,FRigidSceneAsyncPT * InScene,Chaos::FJointConstraint * InConstraint)
```

AST · строки 276–281

```
277 Инициализирует — : Handle(InHandle) , Scene(InScene) , Constraint(InConstraint)
280 Пустое тело функции.
```

<a id="sym-224664"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 283 · function

```
FJointConstraintHandle Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetHandle() const
```

AST · строки 283–286

```
285 Возвращает Handle
```

<a id="sym-224665"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 288 · function

```
double Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearLimit() const
```

Возвращает результат Constraint->GetLinearLimit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает Constraint->GetLinearLimit()
```

<a id="sym-224666"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 293 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearLimit(const double InLinearLimit)
```

Передаёт управление Constraint->SetLinearLimit с аргументами InLinearLimit. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает Constraint->SetLinearLimit(InLinearLimit)
```

<a id="sym-224667"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 298 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesX() const
```

AST · строки 298–301

```
300 Возвращает Convert(Constraint->GetLinearMotionTypesX())
```

<a id="sym-224668"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 303 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesX(const EJointMotionType InMotionType)
```

AST · строки 303–306

```
305 Вызывает Constraint->SetLinearMotionTypesX(Convert(InMotionType))
```

<a id="sym-224669"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 308 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesY() const
```

AST · строки 308–311

```
310 Возвращает Convert(Constraint->GetLinearMotionTypesY())
```

<a id="sym-224670"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 313 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesY(const EJointMotionType InMotionType)
```

AST · строки 313–316

```
315 Вызывает Constraint->SetLinearMotionTypesY(Convert(InMotionType))
```

<a id="sym-224671"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 318 · function

```
UE::Physics::EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesZ() const
```

AST · строки 318–321

```
320 Возвращает Convert(Constraint->GetLinearMotionTypesZ())
```

<a id="sym-224672"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.cpp, строка 323 · function

```
void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesZ(const EJointMotionType InMotionType)
```

AST · строки 323–326

```
325 Вызывает Constraint->SetLinearMotionTypesZ(Convert(InMotionType))
```

<a id="sym-224673"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 12 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidBodyAsyncGT,UE::Physics::IRigidBody)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224674"></a>

## Chaos::Rigids::Async::SafeInvert

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 14 · function

```
double Chaos::Rigids::Async::SafeInvert(double InValue,double InDefaultInverse=0.0)
```

AST · строки 14–21

```
16 Если (InValue != 0.0)
18   Возвращает 1.0 / InValue
20 Возвращает InDefaultInverse
```

<a id="sym-224675"></a>

## Chaos::Rigids::Async::SafeInvert

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 23 · function

```
FVector3d Chaos::Rigids::Async::SafeInvert(const FVector3d & InValue,double InDefaultInverse=0.0)
```

AST · строки 23–29

```
25 Возвращает FVector3d( SafeInvert(InValue.X, InDefaultInverse), SafeInvert(InValue.Y, InDefaultInverse), SafeInvert(InValue.Z, InDefaultInverse))
```

<a id="sym-224676"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::FRigidBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 31 · function

```
Chaos::Rigids::Async::FRigidBodyAsyncGT::FRigidBodyAsyncGT(FRigidSceneAsyncGT * InScene,const UE::Physics::FRigidDebugName & InName,UE::Physics::ERigidMovementType InMovementType)
```

AST · строки 31–62

```
32 Инициализирует — : BodyId() , SceneAsync(InScene) , Proxy(nullptr)
36 Объявляет — using namespace UE::Physics;
37 Вызывает UE_RIGIDPHYSICS_CHECK(SceneAsync != nullptr)
39 Объявляет — TUniquePtr<FGeometryParticle> Particle = nullptr;
40 Если (InMovementType == ERigidMovementType::Static)
42   Записывает в Particle значение FGeometryParticle::CreateParticle()
44 Иначе
46   Объявляет — TUniquePtr<FPBDRigidParticle> RigidParticle = FPBDRigidParticle::CreateParticle();
47   Если (InMovementType == ERigidMovementType::Kinematic)
49     Вызывает RigidParticle->SetObjectState(EObjectStateType::Kinematic)
51   Записывает в Particle значение MoveTemp(RigidParticle)
54 Вызывает UE_RIGIDPHYSICS_CHECK(Particle != nullptr)
55 Если (Particle != nullptr)
57   Ветка препроцессора — #if CHAOS_DEBUG_NAME
58     Вызывает Particle->SetDebugName(InName.SharedValue())
60   Записывает в Proxy значение FSingleParticlePhysicsProxy::Create(MoveTemp(Particle))
```

<a id="sym-224677"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::~FRigidBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 64 · function

```
Chaos::Rigids::Async::FRigidBodyAsyncGT::~FRigidBodyAsyncGT()
```

AST · строки 64–73

```
66 Вызывает UE_RIGIDPHYSICS_CHECK(!IsActive())
69 Если (Proxy != nullptr)
71   Операция — delete Proxy
```

<a id="sym-224678"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 75 · function

```
UE::Physics::FRigidBodyHandle Chaos::Rigids::Async::FRigidBodyAsyncGT::GetHandle() const
```

AST · строки 75–80

```
77 Объявляет — using namespace UE::Physics;
79 Возвращает FRigidBodyHandle(GetScene()->GetId(), BodyId)
```

<a id="sym-224679"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 82 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetId(const UE::Physics::FRigidObjectId & InId)
```

Выполняет присваивание BodyId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в BodyId значение InId
```

<a id="sym-224680"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsValid

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 87 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsValid() const
```

AST · строки 87–90

```
89 Возвращает (Proxy != nullptr) && (Proxy->GetParticle_LowLevel() != nullptr)
```

<a id="sym-224681"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxy

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 92 · function

```
const FSingleParticlePhysicsProxy * Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxy() const
```

AST · строки 92–95

```
94 Возвращает Proxy
```

<a id="sym-224682"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxy

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 97 · function

```
FSingleParticlePhysicsProxy * Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxy()
```

AST · строки 97–100

```
99 Возвращает Proxy
```

<a id="sym-224683"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxyAPI

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 102 · function

```
const FRigidBodyHandle_External & Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxyAPI() const
```

Границы Ctags · строки 102–106

```
104 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
105 Возвращает Proxy->GetGameThreadAPI()
```

<a id="sym-224684"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxyAPI

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 108 · function

```
FRigidBodyHandle_External & Chaos::Rigids::Async::FRigidBodyAsyncGT::GetProxyAPI()
```

Границы Ctags · строки 108–112

```
110 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
111 Возвращает Proxy->GetGameThreadAPI()
```

<a id="sym-224685"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetScene

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 114 · function

```
FRigidSceneAsyncGT * Chaos::Rigids::Async::FRigidBodyAsyncGT::GetScene() const
```

AST · строки 114–117

```
116 Возвращает SceneAsync
```

<a id="sym-224686"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsActive

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 119 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsActive() const
```

AST · строки 119–125

```
124 Возвращает (Proxy != nullptr) && !Proxy->GetMarkedDeleted() && (Proxy->GetParticle_LowLevel() != nullptr) && Proxy->GetParticle_LowLevel()->UniqueIdx().IsValid()
```

<a id="sym-224687"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::Activate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 127 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::Activate()
```

AST · строки 127–139

```
132 Если (Proxy != nullptr)
134   Если (FRigidSceneAsyncGT* Scene = GetScene())
136     Вызывает Scene->ActivateBody(this)
```

<a id="sym-224688"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::Deactivate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 141 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::Deactivate()
```

AST · строки 141–150

```
143 Если (FRigidSceneAsyncGT* Scene = GetScene())
145   Вызывает Scene->DeactivateBody(this)
148   Записывает в Proxy значение nullptr
```

<a id="sym-224689"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsStatic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 152 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsStatic() const
```

AST · строки 152–155

```
154 Возвращает (GetProxyAPI().ObjectState() == EObjectStateType::Static)
```

<a id="sym-224690"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsKinematic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 157 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsKinematic() const
```

AST · строки 157–160

```
159 Возвращает (GetProxyAPI().ObjectState() == EObjectStateType::Kinematic)
```

<a id="sym-224691"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsDynamic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 162 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsDynamic() const
```

AST · строки 162–165

```
164 Возвращает (GetProxyAPI().ObjectState() == EObjectStateType::Dynamic) || (GetProxyAPI().ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-224692"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::IsSleeping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 167 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncGT::IsSleeping() const
```

AST · строки 167–170

```
169 Возвращает (GetProxyAPI().ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-224693"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetNumShapes

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 172 · function

```
int32 Chaos::Rigids::Async::FRigidBodyAsyncGT::GetNumShapes() const
```

Возвращает результат ShapeInstanceView.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает ShapeInstanceView.Num()
```

<a id="sym-224694"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 177 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidBodyAsyncGT::GetShape(int32 InShapeIndex) const
```

Возвращает результат SceneAsync->GetShape с аргументами ShapeInstanceView, InShapeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает SceneAsync->GetShape(ShapeInstanceView, InShapeIndex)
```

<a id="sym-224695"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 182 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShape(const UE::Physics::FRigidShapeInstanceSetup & InSetup)
```

AST · строки 182–185

```
184 Возвращает CreateShapeInternal(FRigidShapeInstanceAsync::Create(InSetup))
```

<a id="sym-224696"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 187 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShape(TUniquePtr<Chaos::FPerShapeData> && InShapeData)
```

AST · строки 187–190

```
189 Возвращает CreateShapeInternal(InShapeData.Release())
```

<a id="sym-224697"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::DestroyShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 192 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::DestroyShape(IRigidShapeInstance * InShape,bool bWakeTouching)
```

AST · строки 192–205

```
194 Если (FRigidShapeInstanceAsync* CastedShape = InShape->AsAChecked<FRigidShapeInstanceAsync>())
197   Вызывает SceneAsync->RemoveShape(*this, *CastedShape)
200   Вызывает GetProxyAPI().RemoveShape(CastedShape->PerShapeData, bWakeTouching)
201   Записывает в CastedShape->PerShapeData значение nullptr
203   Вызывает SceneAsync->DestroyShape(CastedShape)
```

<a id="sym-224698"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetShapeInstanceView

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 207 · function

```
FShapeInstanceView & Chaos::Rigids::Async::FRigidBodyAsyncGT::GetShapeInstanceView()
```

Границы Ctags · строки 207–210

```
209 Возвращает ShapeInstanceView
```

<a id="sym-224699"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::InitTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 212 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::InitTransform(const FTransform & InTransform)
```

Передаёт управление UpdateTransform с аргументами InTransform. Сам вызов записан как отдельная инструкция.

AST · строки 212–217

```
216 Вызывает UpdateTransform(InTransform)
```

<a id="sym-224700"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::UpdateTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 219 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::UpdateTransform(const FTransform & InTransform)
```

AST · строки 219–247

```
221 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
223 Объявляет — FRigidBodyHandle_External& ProxyAPI = GetProxyAPI();
224 Если (!IsKinematic() && !IsSleeping() && FVec3::IsNearlyEqual(InTransform.GetLocation(), ProxyAPI.X(), SMALL_NUMBER) && FRotation3::IsNearlyEqual(InTransform.GetRotation(), ProxyAPI.R(), SMALL_NUMBER))
227   Завершает вызов без значения
230 Если (IsKinematic())
234   Вызывает ProxyAPI.SetKinematicTarget(InTransform)
235   Вызывает ProxyAPI.SetV(FVector::Zero())
236   Вызывает ProxyAPI.SetW(FVector::Zero())
239 Вызывает ProxyAPI.SetX(InTransform.GetTranslation())
240 Вызывает ProxyAPI.SetR(InTransform.GetRotation())
241 Вызывает ProxyAPI.UpdateShapeBounds()
243 Если (FRigidSceneAsyncGT* Scene = GetScene())
245   Вызывает Scene->OnRigidBodyTransformUpdated(this)
```

<a id="sym-224701"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetKinematicTarget

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 249 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetKinematicTarget(const FTransform & InTransform)
```

AST · строки 249–253

```
251 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
252 Вызывает GetProxyAPI().SetKinematicTarget(FKinematicTarget::MakePositionTarget(InTransform.GetTranslation(), InTransform.GetRotation()))
```

<a id="sym-224702"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 255 · function

```
FTransform Chaos::Rigids::Async::FRigidBodyAsyncGT::GetTransform() const
```

AST · строки 255–259

```
257 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
258 Возвращает FTransform(GetProxyAPI().R(), GetProxyAPI().X())
```

<a id="sym-224703"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetBounds

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 261 · function

```
FBounds3d Chaos::Rigids::Async::FRigidBodyAsyncGT::GetBounds() const
```

AST · строки 261–275

```
263 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
264 Объявляет — FConstGenericParticleHandle ParticleHandle = Proxy->GetHandle_LowLevel();
265 Объявляет — FAABB3 Bounds;
266 Если (GetProxyAPI().GetGeometry()->HasBoundingBox())
268   Записывает в Bounds значение GetProxyAPI().GetGeometry()->CalculateTransformedBounds(GetTransform())
270 Иначе
272   Записывает в Bounds значение FAABB3::FullAABB()
274 Возвращает FBounds3d(Bounds.Min(), Bounds.Max())
```

<a id="sym-224704"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 277 · function

```
double Chaos::Rigids::Async::FRigidBodyAsyncGT::GetMass() const
```

AST · строки 277–281

```
279 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
280 Возвращает GetProxyAPI().M()
```

<a id="sym-224705"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 283 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetMass(double InMass)
```

AST · строки 283–288

```
285 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
286 Вызывает GetProxyAPI().SetM(InMass)
287 Вызывает GetProxyAPI().SetInvM(SafeInvert(InMass))
```

<a id="sym-224706"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetInertia

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 290 · function

```
FVector3d Chaos::Rigids::Async::FRigidBodyAsyncGT::GetInertia() const
```

AST · строки 290–293

```
292 Возвращает FVector3d(GetProxyAPI().I())
```

<a id="sym-224707"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetInertia

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 295 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetInertia(const FVector3d & InInertia)
```

AST · строки 295–299

```
297 Вызывает GetProxyAPI().SetI(FVec3f(InInertia))
298 Вызывает GetProxyAPI().SetInvI(FVec3f(SafeInvert(InInertia)))
```

<a id="sym-224708"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetCenterOfMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 310 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetCenterOfMass(const FVector3d & InCenterOfMass)
```

AST · строки 310–313

```
312 Вызывает GetProxyAPI().SetCenterOfMass(InCenterOfMass)
```

<a id="sym-224709"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetRotationOfMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 315 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetRotationOfMass(const FQuat & InRotationOfMass)
```

AST · строки 315–318

```
317 Вызывает GetProxyAPI().SetRotationOfMass(InRotationOfMass)
```

<a id="sym-224710"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetGravityScale

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 320 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetGravityScale(float InScale)
```

AST · строки 320–324

```
322 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
323 Вызывает GetProxyAPI().SetGravityEnabled(InScale > 0.0f)
```

<a id="sym-224711"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::SetIsSleeping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 330 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncGT::SetIsSleeping(const bool bInSleeping)
```

AST · строки 330–350

```
332 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
334 Объявляет — Chaos::FRigidBodyHandle_External& BodyHandle_External = GetProxyAPI();
335 Объявляет — const Chaos::EObjectStateType ObjectState = BodyHandle_External.ObjectState();
338 Если (ObjectState == Chaos::EObjectStateType::Dynamic || ObjectState == Chaos::EObjectStateType::Sleeping)
340   Если (bInSleeping)
342     Вызывает BodyHandle_External.SetObjectState(Chaos::EObjectStateType::Sleeping)
344   Иначе
346     Вызывает BodyHandle_External.SetObjectState(Chaos::EObjectStateType::Dynamic)
347     Вызывает BodyHandle_External.ClearEvents()
```

<a id="sym-224712"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShapeInternal

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 352 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidBodyAsyncGT::CreateShapeInternal(Chaos::FPerShapeData * InShapeData)
```

AST · строки 352–370

```
354 Объявляет — using namespace Chaos;
355 Объявляет — TArray<FImplicitObjectPtr> ImplicitsObjects;
356 Записывает в ImplicitsObjects значение { InShapeData->GetGeometry() }
357 Вызывает GetProxyAPI().MergeGeometry(MoveTemp(ImplicitsObjects))
362 Объявляет — FShapesArray Shapes;
363 Вызывает Shapes.Add(TUniquePtr<FPerShapeData>(InShapeData))
364 Вызывает GetProxyAPI().MergeShapesArray(MoveTemp(Shapes))
366 Объявляет — FRigidShapeInstanceAsync* ShapeInstance = SceneAsync->AllocateShape();
367 Записывает в ShapeInstance->PerShapeData значение InShapeData
368 Вызывает SceneAsync->AddShape(*this, *ShapeInstance)
369 Возвращает ShapeInstance
```

<a id="sym-224713"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 375 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidBodyAsyncPT,UE::Physics::IRigidBody)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224714"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::FRigidBodyAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 377 · function

```
Chaos::Rigids::Async::FRigidBodyAsyncPT::FRigidBodyAsyncPT(FRigidSceneAsyncPT * InScene,const UE::Physics::FRigidBodyHandle & InBodyHandle,FSingleParticlePhysicsProxy * InProxy)
```

AST · строки 377–385

```
381 Инициализирует — : Scene(InScene) , Handle(InBodyHandle) , Proxy(InProxy)
384 Пустое тело функции.
```

<a id="sym-224715"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::~FRigidBodyAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 387 · function

```
Chaos::Rigids::Async::FRigidBodyAsyncPT::~FRigidBodyAsyncPT()
```

AST · строки 387–389

```
388 Пустое тело функции.
```

<a id="sym-224716"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 391 · function

```
UE::Physics::FRigidBodyHandle Chaos::Rigids::Async::FRigidBodyAsyncPT::GetHandle() const
```

AST · строки 391–395

```
393 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
394 Возвращает Handle
```

<a id="sym-224717"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::IsValid

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 397 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncPT::IsValid() const
```

AST · строки 397–400

```
399 Возвращает (Proxy != nullptr) && (Proxy->GetHandle_LowLevel() != nullptr)
```

<a id="sym-224718"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::IsStatic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 402 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncPT::IsStatic() const
```

AST · строки 402–405

```
404 Возвращает (GetProxyAPI()->ObjectState() == EObjectStateType::Static)
```

<a id="sym-224719"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::IsKinematic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 407 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncPT::IsKinematic() const
```

AST · строки 407–410

```
409 Возвращает (GetProxyAPI()->ObjectState() == EObjectStateType::Kinematic)
```

<a id="sym-224720"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::IsDynamic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 412 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncPT::IsDynamic() const
```

AST · строки 412–415

```
414 Возвращает (GetProxyAPI()->ObjectState() == EObjectStateType::Dynamic) || (GetProxyAPI()->ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-224721"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::IsSleeping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 417 · function

```
bool Chaos::Rigids::Async::FRigidBodyAsyncPT::IsSleeping() const
```

AST · строки 417–420

```
419 Возвращает (GetProxyAPI()->ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-224722"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetNumShapes

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 422 · function

```
int32 Chaos::Rigids::Async::FRigidBodyAsyncPT::GetNumShapes() const
```

Возвращает результат ShapeInstanceView.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает ShapeInstanceView.Num()
```

<a id="sym-224723"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 427 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidBodyAsyncPT::GetShape(int32 InShapeIndex) const
```

Возвращает результат Scene->GetShape с аргументами ShapeInstanceView, InShapeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает Scene->GetShape(ShapeInstanceView, InShapeIndex)
```

<a id="sym-224724"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetShapeInstanceView

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 432 · function

```
FShapeInstanceView & Chaos::Rigids::Async::FRigidBodyAsyncPT::GetShapeInstanceView()
```

Границы Ctags · строки 432–435

```
434 Возвращает ShapeInstanceView
```

<a id="sym-224725"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::UpdateShapeInstance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 437 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::UpdateShapeInstance(FRigidShapeInstanceAsync & ShapeInstance,const int32 InShapeIndex)
```

AST · строки 437–449

```
439 Объявляет — const Chaos::FShapesArray& ShapesArray = GetProxyAPI()->ShapesArray();
441 Если (ShapesArray.IsValidIndex(InShapeIndex))
443   Записывает в ShapeInstance.PerShapeData значение ShapesArray[InShapeIndex].Get()
445 Иначе
447   Записывает в ShapeInstance.PerShapeData значение nullptr
```

<a id="sym-224726"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::InitTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 451 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::InitTransform(const FTransform & InTransform)
```

Передаёт управление SetTransform с аргументами InTransform, /*bIsTeleport*/true. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает SetTransform(InTransform, /*bIsTeleport*/true)
```

<a id="sym-224727"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::UpdateTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 456 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::UpdateTransform(const FTransform & InTransform)
```

Передаёт управление SetTransform с аргументами InTransform, /*bIsTeleport*/false. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает SetTransform(InTransform, /*bIsTeleport*/false)
```

<a id="sym-224728"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::SetTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 461 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::SetTransform(const FTransform & InTransform,bool bIsTeleport)
```

AST · строки 461–485

```
463 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
464 Если (!IsDynamic())
468   Вызывает UE_LOGFMT( LogRigidPhysics, Error, "InitTransform and UpdateTransform on Static or Kinematic Body '{0}' not supported on the Physics Thread. Transform would diverge from Game Thread.", *GetDebugName() )
473   Завершает вызов без значения
476 Если (FPBDRigidsSolver* Solver = Proxy->GetSolver<FPBDRigidsSolver>())
481   Объявляет — FGeometryParticleHandle* ParticleHandle = Proxy->GetHandle_LowLevel();
482   Вызывает Solver->GetEvolution()->SetParticleTransform(ParticleHandle, InTransform.GetTranslation(), InTransform.GetRotation(), bIsTeleport)
483   Вызывает Solver->GetEvolution()->DirtyParticle(*ParticleHandle)
```

<a id="sym-224729"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::SetKinematicTarget

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 487 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::SetKinematicTarget(const FTransform & InTransform)
```

AST · строки 487–496

```
489 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
490 Если (FPBDRigidsSolver* Solver = Proxy->GetSolver<FPBDRigidsSolver>())
492   Объявляет — FGeometryParticleHandle* ParticleHandle = Proxy->GetHandle_LowLevel();
493   Вызывает Solver->GetEvolution()->SetParticleKinematicTarget(ParticleHandle, FKinematicTarget::MakePositionTarget(InTransform.GetTranslation(), InTransform.GetRotation()))
494   Вызывает Solver->GetEvolution()->DirtyParticle(*ParticleHandle)
```

<a id="sym-224730"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 498 · function

```
FTransform Chaos::Rigids::Async::FRigidBodyAsyncPT::GetTransform() const
```

AST · строки 498–503

```
500 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
501 Объявляет — FConstGenericParticleHandle ParticleHandle = Proxy->GetHandle_LowLevel();
502 Возвращает FTransform(ParticleHandle->Q(), ParticleHandle->P())
```

<a id="sym-224731"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetBounds

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 505 · function

```
FBounds3d Chaos::Rigids::Async::FRigidBodyAsyncPT::GetBounds() const
```

AST · строки 505–510

```
507 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
508 Объявляет — FConstGenericParticleHandle ParticleHandle = Proxy->GetHandle_LowLevel();
509 Возвращает FBounds3d(ParticleHandle->WorldSpaceInflatedBounds().Min(), ParticleHandle->WorldSpaceInflatedBounds().Max())
```

<a id="sym-224732"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 512 · function

```
double Chaos::Rigids::Async::FRigidBodyAsyncPT::GetMass() const
```

AST · строки 512–517

```
514 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
515 Объявляет — FConstGenericParticleHandle ParticleHandle = Proxy->GetHandle_LowLevel();
516 Возвращает ParticleHandle->M()
```

<a id="sym-224733"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::SetMass

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 519 · function

```
void Chaos::Rigids::Async::FRigidBodyAsyncPT::SetMass(double InMass)
```

AST · строки 519–526

```
521 Вызывает UE_RIGIDPHYSICS_CHECK(IsValid())
522 Вызывает ensure(false)
```

<a id="sym-224734"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncPT::GetDebugName

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidBodyAsync.cpp, строка 528 · function

```
const FString Chaos::Rigids::Async::FRigidBodyAsyncPT::GetDebugName() const
```

AST · строки 528–537

```
530 Объявляет — static FString UnknownName(TEXT("Unknown"));
531 Ветка препроцессора — #if CHAOS_DEBUG_NAME
532   Объявляет — const FRigidBodyHandle_Internal* ProxyAPI = GetProxyAPI();
533   Возвращает ProxyAPI->DebugName().IsValid() ? *ProxyAPI->DebugName() : UnknownName
534   Ветка препроцессора — #else
535     Возвращает UnknownName
```

<a id="sym-224735"></a>

## Chaos::Rigids::Async::FRigidFactoryAsync::FRigidFactoryAsync

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidFactoryAsync.cpp, строка 15 · function

```
Chaos::Rigids::Async::FRigidFactoryAsync::FRigidFactoryAsync()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-224736"></a>

## Chaos::Rigids::Async::FRigidFactoryAsync::~FRigidFactoryAsync

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidFactoryAsync.cpp, строка 19 · function

```
Chaos::Rigids::Async::FRigidFactoryAsync::~FRigidFactoryAsync()
```

AST · строки 19–23

```
22 Вызывает check(Scenes.IsEmpty())
```

<a id="sym-224737"></a>

## Chaos::Rigids::Async::FRigidFactoryAsync::GetSceneTypeId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidFactoryAsync.cpp, строка 25 · function

```
const UE::Physics::FRigidTypeId & Chaos::Rigids::Async::FRigidFactoryAsync::GetSceneTypeId() const
```

Возвращает результат FRigidSceneAsyncGT::GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–28

```
27 Возвращает FRigidSceneAsyncGT::GetStaticTypeId()
```

<a id="sym-224738"></a>

## Chaos::Rigids::Async::FRigidFactoryAsync::CreateScene

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidFactoryAsync.cpp, строка 30 · function

```
UE::Physics::FRigidSceneHandle Chaos::Rigids::Async::FRigidFactoryAsync::CreateScene(const UE::Physics::FRigidDebugName & InName,const UE::Physics::IRigidSceneSettings * InSettings)
```

AST · строки 30–57

```
32 Объявляет — using namespace UE::Physics;
33 Вызывает check(InSettings != nullptr)
35 Объявляет — const FRigidSceneSettingsAsync* SettingsAsync = InSettings->AsA<FRigidSceneSettingsAsync>();
37 Вызывает UE_CLOGFMT((SettingsAsync == nullptr), LogRigidPhysics, Error, "FRigidFactoryAsync::CreateScene: Cannot create scene. Expected settings of type '{0}' but received '{1}'.", FRigidSceneSettingsAsync::GetStaticTypeId().GetTypeName().GetCharArray().GetData(), InSettings->GetTypeId().GetTypeName().GetCharArray().GetData())
43 Если (SettingsAsync != nullptr)
45   Если (FRigidSceneAsyncGT* Scene = new FRigidSceneAsyncGT(InName, *SettingsAsync))
47     Вызывает Scene->SetId(FRigidSceneRegistry::GetInstance().Register(Scene))
48     Вызывает Scenes.Add(Scene)
50     Вызывает Scene->Startup()
52     Возвращает FRigidSceneHandle(Scene)
56 Возвращает FRigidSceneHandle()
```

<a id="sym-224739"></a>

## Chaos::Rigids::Async::FRigidFactoryAsync::DestroyScene

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidFactoryAsync.cpp, строка 59 · function

```
void Chaos::Rigids::Async::FRigidFactoryAsync::DestroyScene(const UE::Physics::FRigidSceneHandle & InSceneHandle)
```

AST · строки 59–77

```
61 Объявляет — using namespace UE::Physics;
63 Если (IRigidScene* Scene = InSceneHandle.GetScene())
65   Если (FRigidSceneAsyncGT* SceneGT = Scene->AsA<FRigidSceneAsyncGT>())
67     Вызывает check(Scenes.Contains(SceneGT))
69     Вызывает SceneGT->Shutdown()
71     Вызывает Scenes.Remove(SceneGT)
72     Вызывает FRigidSceneRegistry::GetInstance().Unregister(SceneGT->GetId())
74     Операция — delete SceneGT
```

<a id="sym-224740"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 10 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidGeometryCollectionBodyAsyncGT,UE::Physics::IRigidBody)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224741"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::FRigidGeometryCollectionBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 13 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::FRigidGeometryCollectionBodyAsyncGT(FRigidGeometryCollectionAsyncGT * InGeometryCollection)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-224742"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::~FRigidGeometryCollectionBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 17 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::~FRigidGeometryCollectionBodyAsyncGT()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-224743"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 21 · function

```
UE::Physics::FRigidBodyHandle Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetHandle() const
```

AST · строки 21–26

```
23 Объявляет — using namespace UE::Physics;
25 Возвращает FRigidBodyHandle()
```

<a id="sym-224744"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsActive

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 28 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-224745"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::Activate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 33 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::Activate()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-224746"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::Deactivate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 37 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::Deactivate()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-224747"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsStatic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 41 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsStatic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-224748"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsKinematic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 46 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsKinematic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-224749"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsDynamic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 51 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-224750"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsSleeping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 56 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::IsSleeping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-224751"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetNumShapes

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 61 · function

```
int32 Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetNumShapes() const
```

AST · строки 61–64

```
63 Возвращает 0
```

<a id="sym-224752"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 66 · function

```
UE::Physics::IRigidShapeInstance * Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncGT::GetShape(int32 InShapeIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–69

```
68 Возвращает nullptr
```

<a id="sym-224753"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 75 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidGeometryCollectionBodyAsyncPT,UE::Physics::IRigidBody)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224754"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::FRigidGeometryCollectionBodyAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 78 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::FRigidGeometryCollectionBodyAsyncPT(FRigidGeometryCollectionAsyncPT * InGeometryCollection)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-224755"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::~FRigidGeometryCollectionBodyAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 82 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::~FRigidGeometryCollectionBodyAsyncPT()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-224756"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 86 · function

```
UE::Physics::FRigidBodyHandle Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetHandle() const
```

AST · строки 86–91

```
88 Объявляет — using namespace UE::Physics;
90 Возвращает FRigidBodyHandle()
```

<a id="sym-224757"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsActive

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 93 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-224758"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::Activate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 98 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::Activate()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-224759"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::Deactivate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 102 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::Deactivate()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-224760"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsStatic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 106 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsStatic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-224761"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsKinematic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 111 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsKinematic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-224762"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsDynamic

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 116 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-224763"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsSleeping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 121 · function

```
bool Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::IsSleeping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-224764"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetNumShapes

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 126 · function

```
int32 Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetNumShapes() const
```

AST · строки 126–129

```
128 Возвращает 0
```

<a id="sym-224765"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 131 · function

```
UE::Physics::IRigidShapeInstance * Chaos::Rigids::Async::FRigidGeometryCollectionBodyAsyncPT::GetShape(int32 InShapeIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 131–134

```
133 Возвращает nullptr
```

<a id="sym-224766"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 140 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidGeometryCollectionAsyncGT,UE::Physics::IRigidGeometryCollection)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224767"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::FRigidGeometryCollectionAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 143 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::FRigidGeometryCollectionAsyncGT(FRigidSceneAsyncGT * InScene,const UE::Physics::FRigidDebugName & InName,const FSimulationParameters & InParameters)
```

AST · строки 143–151

```
144 Инициализирует — : Name(InName) , BodyContainerId() , Scene(InScene) , Proxy(nullptr)
149 Вызывает UE_RIGIDPHYSICS_CHECK(Scene != nullptr)
```

<a id="sym-224768"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::~FRigidGeometryCollectionAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 153 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::~FRigidGeometryCollectionAsyncGT()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-224769"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 157 · function

```
UE::Physics::FRigidBodyContainerHandle Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetHandle() const
```

AST · строки 157–162

```
159 Объявляет — using namespace UE::Physics;
161 Возвращает FRigidBodyContainerHandle(Scene->GetId(), BodyContainerId)
```

<a id="sym-224770"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetNumBodies

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 164 · function

```
int32 Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetNumBodies() const
```

AST · строки 164–171

```
166 Если (Proxy != nullptr)
168   Возвращает Proxy->GetNumTransforms()
170 Возвращает 0
```

<a id="sym-224771"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetBodyAt

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 173 · function

```
FRigidGeometryCollectionBodyAsyncGT * Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetBodyAt(int32 BodyIndex) const
```

AST · строки 173–179

```
175 Если (Proxy != nullptr)
178 Возвращает nullptr
```

<a id="sym-224772"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 181 · function

```
FRigidGeometryCollectionBodyAsyncGT * Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::GetBody(const UE::Physics::FRigidObjectId & InBodyId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 181–184

```
183 Возвращает nullptr
```

<a id="sym-224773"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 186 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionAsyncGT::SetId(const UE::Physics::FRigidObjectId & InBodyContainerId)
```

Выполняет присваивание BodyContainerId из InBodyContainerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в BodyContainerId значение InBodyContainerId
```

<a id="sym-224774"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 195 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidGeometryCollectionAsyncPT,UE::Physics::IRigidGeometryCollection)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224775"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::FRigidGeometryCollectionAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 197 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::FRigidGeometryCollectionAsyncPT(FRigidSceneAsyncPT * InScene,const UE::Physics::FRigidObjectId & InId,FGeometryCollectionPhysicsProxy * InProxy)
```

AST · строки 197–203

```
198 Инициализирует — : BodyContainerId(InId) , Scene(InScene) , Proxy(InProxy)
201 Пустое тело функции.
```

<a id="sym-224776"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::~FRigidGeometryCollectionAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 205 · function

```
Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::~FRigidGeometryCollectionAsyncPT()
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-224777"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 210 · function

```
UE::Physics::FRigidBodyContainerHandle Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetHandle() const
```

AST · строки 210–215

```
212 Объявляет — using namespace UE::Physics;
214 Возвращает FRigidBodyContainerHandle(Scene->GetId(), BodyContainerId)
```

<a id="sym-224778"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 217 · function

```
void Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::SetId(const UE::Physics::FRigidObjectId & InBodyContainerId)
```

Текст тела в диапазоне Ctags · строки 217–221

```
220 Строка реализации — UE_RIGIDPHYSICS_CHECK(false)
```

<a id="sym-224779"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetNumBodies

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 223 · function

```
int32 Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetNumBodies() const
```

Возвращает результат Proxy->GetNumTransforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает Proxy->GetNumTransforms()
```

<a id="sym-224780"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 228 · function

```
FRigidGeometryCollectionBodyAsyncGT * Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetBody(const UE::Physics::FRigidObjectId & InBodyId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 228–231

```
230 Возвращает nullptr
```

<a id="sym-224781"></a>

## Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetBodyAt

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidGeometryCollectionAsync.cpp, строка 233 · function

```
FRigidGeometryCollectionBodyAsyncGT * Chaos::Rigids::Async::FRigidGeometryCollectionAsyncPT::GetBodyAt(int32 BodyIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 233–236

```
235 Возвращает nullptr
```

<a id="sym-224782"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 12 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidSceneAsyncGT,UE::Physics::FRigidScene)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224783"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::FRigidSceneAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 14 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::FRigidSceneAsyncGT(const UE::Physics::FRigidDebugName & InName,const FRigidSceneSettingsAsync & InSceneSettings)
```

AST · строки 14–28

```
17 Инициализирует — : UE::Physics::FRigidScene() , Name(InName) , SceneSettings(InSceneSettings) , Scene(nullptr) , Owner() , BodyPool(10) , SceneModifiers() , ScenePT() , bOwnsScene(false)
27 Вызывает ConstructScene()
```

<a id="sym-224784"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::~FRigidSceneAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 30 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::~FRigidSceneAsyncGT()
```

Передаёт управление DestructScene без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает DestructScene()
```

<a id="sym-224785"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetSolver

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 35 · function

```
FPBDRigidsSolver * Chaos::Rigids::Async::FRigidSceneAsyncGT::GetSolver() const
```

AST · строки 35–42

```
37 Если (Scene != nullptr)
39   Возвращает Scene->GetSolver()
41 Возвращает nullptr
```

<a id="sym-224786"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::ConstructScene

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 44 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::ConstructScene()
```

AST · строки 44–51

```
46 Объявляет — using namespace UE::Physics;
48 Объявляет — FString StaticName = FString::Format(TEXT("{0} Static"), { Name.Value() });
50 Записывает в ScenePT значение MakeUnique<FRigidSceneAsyncPT>(Name)
```

<a id="sym-224787"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestructScene

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 53 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DestructScene()
```

AST · строки 53–62

```
55 Объявляет — using namespace UE::Physics;
57 Вызывает ScenePT.Reset()
59 Вызывает FRigidScene::DestructScene()
61 Вызывает BodyPool.Reset()
```

<a id="sym-224788"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::Startup

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 64 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::Startup()
```

AST · строки 64–75

```
66 Объявляет — using namespace UE::Physics;
68 Если (Scene == nullptr)
70   Записывает в Scene значение new FChaosScene(Owner.Get(), SceneSettings.AsyncDt, FName(*Name.Value()))
71   Записывает в bOwnsScene значение true
74 Вызывает ScenePT->Startup(GetHandle(), Scene->GetSolver())
```

<a id="sym-224789"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::Shutdown

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 77 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::Shutdown()
```

AST · строки 77–93

```
79 Вызывает ScenePT->Shutdown()
81 Если (Scene != nullptr)
83   Вызывает Scene->Flush()
85   Если (bOwnsScene)
87     Операция — delete Scene
91 Записывает в Scene значение nullptr
92 Записывает в bOwnsScene значение false
```

<a id="sym-224790"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 95 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterBody(UE::Physics::IRigidBody * InBody)
```

AST · строки 95–99

```
97 Объявляет — const FRigidObjectId BodyId = GetBodyRegistry()->AddObject(InBody);
98 Вызывает InBody->SetId(BodyId)
```

<a id="sym-224791"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::UnRegisterBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 101 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::UnRegisterBody(const UE::Physics::FRigidBodyHandle & InBodyHandle,const UE::Physics::IRigidBody * InBody)
```

AST · строки 101–104

```
103 Вызывает GetBodyRegistry()->RemoveObjectChecked(InBodyHandle.GetId(), InBody)
```

<a id="sym-224792"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterBodyContainer

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 106 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterBodyContainer(UE::Physics::IRigidBodyContainer * InContainer)
```

AST · строки 106–112

```
108 Объявляет — using namespace UE::Physics;
110 Объявляет — FRigidObjectId ContainerId = GetBodyContainerRegistry()->AddObject(InContainer);
111 Вызывает InContainer->SetId(ContainerId)
```

<a id="sym-224793"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterBodyContainer

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 114 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterBodyContainer(UE::Physics::IRigidBodyContainer * InContainer)
```

AST · строки 114–120

```
116 Объявляет — using namespace UE::Physics;
118 Вызывает GetBodyContainerRegistry()->RemoveObject(InContainer->GetHandle().GetId())
119 Вызывает InContainer->SetId(FRigidObjectId())
```

<a id="sym-224794"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 122 · function

```
UE::Physics::FRigidSceneId Chaos::Rigids::Async::FRigidSceneAsyncGT::GetId() const
```

AST · строки 122–125

```
124 Возвращает SceneId
```

<a id="sym-224795"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 127 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::SetId(const UE::Physics::FRigidSceneId InId)
```

Выполняет присваивание SceneId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в SceneId значение InId
```

<a id="sym-224796"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 132 · function

```
UE::Physics::FRigidSceneHandle Chaos::Rigids::Async::FRigidSceneAsyncGT::GetHandle() const
```

AST · строки 132–135

```
134 Возвращает UE::Physics::FRigidSceneHandle(const_cast<FRigidSceneAsyncGT*>(this))
```

<a id="sym-224797"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::Lock

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 137 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::Lock(UE::Physics::ERigidLockType InLockType) const
```

AST · строки 137–155

```
139 Объявляет — using namespace UE::Physics;
141 Вызывает UE_RIGIDPHYSICS_CHECK(IsInGameThreadContext())
143 Если (FPBDRigidsSolver* Solver = GetSolver())
145   Выбор ветви — switch (InLockType)
147     Ветка ERigidLockType::ReadOnly
148       Вызывает Solver->GetExternalDataLock_External().ReadLock()
149       Выходит из ближайшего цикла или switch — break;
150     Ветка ERigidLockType::ReadWrite
151       Вызывает Solver->GetExternalDataLock_External().WriteLock()
152       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-224798"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::Unlock

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 157 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::Unlock(UE::Physics::ERigidLockType InLockType) const
```

AST · строки 157–175

```
159 Объявляет — using namespace UE::Physics;
161 Вызывает UE_RIGIDPHYSICS_CHECK(IsInGameThreadContext())
163 Если (FPBDRigidsSolver* Solver = GetSolver())
165   Выбор ветви — switch (InLockType)
167     Ветка ERigidLockType::ReadOnly
168       Вызывает Solver->GetExternalDataLock_External().ReadUnlock()
169       Выходит из ближайшего цикла или switch — break;
170     Ветка ERigidLockType::ReadWrite
171       Вызывает Solver->GetExternalDataLock_External().WriteUnlock()
172       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-224799"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 177 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateBody(FRigidBodyAsyncGT * InBody)
```

AST · строки 177–199

```
179 Если (FPBDRigidsSolver* Solver = GetSolver())
181   Если (!InBody->IsActive())
183     Вызывает UE_RIGIDPHYSICS_CHECK(InBody->GetProxy() != nullptr)
186     Объявляет — TArray<FPhysicsActorHandle> ActorHandles;
187     Вызывает ActorHandles.Add(InBody->GetProxy())
188     Вызывает Scene->AddActorsToScene_AssumesLocked(ActorHandles)
192     Вызывает Solver->EnqueueCommandImmediate( [BodyHandle = InBody->GetHandle(), this]() { ScenePT->ActivateBody(BodyHandle); })
```

<a id="sym-224800"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateBody::__anon87a764b00102

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 194 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateBody::__anon87a764b00102()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [BodyHandle = InBody->GetHandle(), this]
195 Вызывает ScenePT->ActivateBody(BodyHandle)
```

<a id="sym-224801"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 201 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateBody(FRigidBodyAsyncGT * InBody)
```

AST · строки 201–220

```
203 Если (FPBDRigidsSolver* Solver = GetSolver())
205   Если (InBody->IsActive())
207     Вызывает UE_RIGIDPHYSICS_CHECK(InBody->GetProxy() != nullptr)
209     Вызывает Solver->EnqueueCommandImmediate( [BodyHandle = InBody->GetHandle(), this]() { ScenePT->DeactivateBody(BodyHandle); })
216     Вызывает FChaosEngineInterface::RemoveActorFromSolver(InBody->GetProxy(), Solver)
217     Вызывает Scene->RemoveActorFromAccelerationStructure(InBody->GetProxy())
```

<a id="sym-224802"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateBody::__anon87a764b00202

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 211 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateBody::__anon87a764b00202()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [BodyHandle = InBody->GetHandle(), this]
212 Вызывает ScenePT->DeactivateBody(BodyHandle)
```

<a id="sym-224803"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 222 · function

```
FRigidBodyAsyncGT * Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateBody(const UE::Physics::FRigidDebugName & InName,UE::Physics::ERigidMovementType InMovementType)
```

AST · строки 222–245

```
224 Объявляет — using namespace UE::Physics;
225 Вызывает CheckGameWriteLocked()
227 Объявляет — FRigidBodyAsyncGT* BodyGT = BodyPool.Alloc(this, InName, InMovementType);
228 Вызывает UE_RIGIDPHYSICS_CHECK(BodyGT != nullptr)
230 Если (BodyGT != nullptr)
232   Вызывает RegisterBody(BodyGT)
234   Если (FPBDRigidsSolver* Solver = GetSolver())
236     Вызывает Solver->EnqueueCommandImmediate( [this, BodyHandle = BodyGT->GetHandle(), Proxy = BodyGT->GetProxy()]() { ScenePT->CreateBodyPT(BodyHandle, Proxy); })
244 Возвращает BodyGT
```

<a id="sym-224804"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateBody::__anon87a764b00302

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 238 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateBody::__anon87a764b00302()
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [this, BodyHandle = BodyGT->GetHandle(), Proxy = BodyGT->GetProxy()]
239 Вызывает ScenePT->CreateBodyPT(BodyHandle, Proxy)
```

<a id="sym-224805"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 247 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyBody(UE::Physics::IRigidBody * InBody)
```

AST · строки 247–275

```
249 Объявляет — using namespace UE::Physics;
250 Вызывает CheckGameWriteLocked()
252 Вызывает UE_RIGIDPHYSICS_CHECK(InBody != nullptr)
254 Объявляет — FRigidBodyAsyncGT* Body = InBody->AsAChecked<FRigidBodyAsyncGT>();
255 Вызывает UE_RIGIDPHYSICS_CHECK(Body)
256 Если (Body != nullptr)
258   Объявляет — const FRigidBodyHandle BodyHandle = Body->GetHandle();
259   Если (FPBDRigidsSolver* Solver = GetSolver())
261     Вызывает Solver->EnqueueCommandImmediate( [this, BodyHandle]() { ScenePT->DestroyBodyPT(BodyHandle); })
269   Вызывает ShapeInstanceContainer.Free(Body->GetShapeInstanceView())
271   Вызывает Body->Deactivate()
272   Вызывает UnRegisterBody(BodyHandle, Body)
273   Вызывает BodyPool.Free(Body)
```

<a id="sym-224806"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyBody::__anon87a764b00402

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 263 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyBody::__anon87a764b00402()
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [this, BodyHandle]
264 Вызывает ScenePT->DestroyBodyPT(BodyHandle)
```

<a id="sym-224807"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateGeometryCollection

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 277 · function

```
FRigidGeometryCollectionAsyncGT * Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateGeometryCollection(const UE::Physics::FRigidDebugName & InName,const FSimulationParameters & InParameters)
```

AST · строки 277–295

```
279 Объявляет — using namespace UE::Physics;
281 Объявляет — FRigidGeometryCollectionAsyncGT* GC = new FRigidGeometryCollectionAsyncGT(this, InName, InParameters);
283 Вызывает RegisterBodyContainer(GC)
285 Если (FPBDRigidsSolver* Solver = GetSolver())
287   Вызывает Solver->EnqueueCommandImmediate( [this, Handle = GC->GetHandle(), Proxy = GC->GetProxy()]() { ScenePT->CreateGeometryCollectionPT(Handle, Proxy); })
294 Возвращает GC
```

<a id="sym-224808"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateGeometryCollection::__anon87a764b00502

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 289 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateGeometryCollection::__anon87a764b00502()
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [this, Handle = GC->GetHandle(), Proxy = GC->GetProxy()]
290 Вызывает ScenePT->CreateGeometryCollectionPT(Handle, Proxy)
```

<a id="sym-224809"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyGeometryCollection

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 297 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyGeometryCollection(UE::Physics::IRigidGeometryCollection * InGC)
```

AST · строки 297–314

```
299 Если (FRigidGeometryCollectionAsyncGT* GC = InGC->AsAChecked<FRigidGeometryCollectionAsyncGT>())
301   Если (FPBDRigidsSolver* Solver = GetSolver())
303     Вызывает Solver->EnqueueCommandImmediate( [this, Handle = GC->GetHandle()]() { ScenePT->DestroyGeometryCollectionPT(Handle); })
310   Вызывает UnregisterBodyContainer(GC)
312   Операция — delete GC
```

<a id="sym-224810"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyGeometryCollection::__anon87a764b00602

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 305 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyGeometryCollection::__anon87a764b00602()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this, Handle = GC->GetHandle()]
306 Вызывает ScenePT->DestroyGeometryCollectionPT(Handle)
```

<a id="sym-224811"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::AddDisabledCollisions

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 316 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::AddDisabledCollisions(const TMap<UE::Physics::FRigidBodyHandle,TArray<UE::Physics::FRigidBodyHandle>> & InMap)
```

AST · строки 316–348

```
318 Если (FPBDRigidsSolver* Solver = GetSolver())
320   Объявляет — TMap<FPhysicsActorHandle, TArray<FPhysicsActorHandle>> IgnoreMap;
322   Перебор — for (const TPair<UE::Physics::FRigidBodyHandle, TArray<UE::Physics::FRigidBodyHandle>>& Pair : InMap)
324     Если (UE::Physics::IRigidBody* Key = GetBody(Pair.Key.GetId()))
326       Объявляет — FRigidBodyAsyncGT* KeyBody = Key->AsAChecked<FRigidBodyAsyncGT>();
328       Объявляет — const TArray<UE::Physics::FRigidBodyHandle>& Values = Pair.Value;
330       Объявляет — TArray<FPhysicsActorHandle> Handles;
331       Вызывает Handles.Reserve(Values.Num())
333       Перебор — for (const UE::Physics::FRigidBodyHandle& Value : Values)
335         Если (UE::Physics::IRigidBody* ValuePtr = GetBody(Value.GetId()))
337           Объявляет — FRigidBodyAsyncGT* ValueBody = ValuePtr->AsAChecked<FRigidBodyAsyncGT>();
338           Вызывает Handles.Add(ValueBody->GetProxy())
342       Вызывает IgnoreMap.Add(KeyBody->GetProxy(), Handles)
346   Вызывает FChaosEngineInterface::AddDisabledCollisionsFor_AssumesLocked(IgnoreMap)
```

<a id="sym-224812"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::AllocateShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 350 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidSceneAsyncGT::AllocateShape()
```

Возвращает результат ShapeInstanceContainer.Allocate с аргументами SceneId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает ShapeInstanceContainer.Allocate(SceneId)
```

<a id="sym-224813"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 355 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyShape(FRigidShapeInstanceAsync * InShape)
```

Передаёт управление ShapeInstanceContainer.Free с аргументами InShape. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает ShapeInstanceContainer.Free(InShape)
```

<a id="sym-224814"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 360 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidSceneAsyncGT::GetShape(const FRigidObjectId & InId) const
```

Возвращает результат ShapeInstanceContainer.Find с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает ShapeInstanceContainer.Find(InId)
```

<a id="sym-224815"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::AddShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 365 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::AddShape(FRigidBodyAsyncGT & Body,FRigidShapeInstanceAsync & InShapeInstance)
```

AST · строки 365–380

```
367 Объявляет — const FRigidBodyHandle BodyHandle = Body.GetHandle();
368 Объявляет — const FRigidShapeInstanceHandle ShapeInstanceHandle = InShapeInstance.GetHandle();
369 Объявляет — FShapeInstanceView& View = Body.GetShapeInstanceView();
370 Объявляет — const int32 ShapeIndex = ShapeInstanceContainer.Add(InShapeInstance, View);
372 Если (FPBDRigidsSolver* Solver = GetSolver())
374   Вызывает Solver->EnqueueCommandImmediate( [this, BodyHandle, ShapeInstanceHandle, ShapeIndex]() { ScenePT->AddShapePT(BodyHandle, ShapeInstanceHandle, ShapeIndex); })
```

<a id="sym-224816"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::AddShape::__anon87a764b00702

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 376 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::AddShape::__anon87a764b00702()
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [this, BodyHandle, ShapeInstanceHandle, ShapeIndex]
377 Вызывает ScenePT->AddShapePT(BodyHandle, ShapeInstanceHandle, ShapeIndex)
```

<a id="sym-224817"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RemoveShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 382 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::RemoveShape(FRigidBodyAsyncGT & Body,FRigidShapeInstanceAsync & InShapeInstance)
```

AST · строки 382–398

```
384 Объявляет — const FRigidBodyHandle BodyHandle = Body.GetHandle();
385 Объявляет — FShapeInstanceView& View = Body.GetShapeInstanceView();
386 Объявляет — FRigidShapeInstanceHandle ShapeInstanceHandle = InShapeInstance.GetHandle();
388 Если (FPBDRigidsSolver* Solver = GetSolver())
390   Вызывает Solver->EnqueueCommandImmediate( [this, BodyHandle, ShapeInstanceHandle]() { ScenePT->RemoveShapePT(BodyHandle, ShapeInstanceHandle); })
397 Вызывает ShapeInstanceContainer.Remove(InShapeInstance, View)
```

<a id="sym-224818"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RemoveShape::__anon87a764b00802

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 392 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::RemoveShape::__anon87a764b00802()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [this, BodyHandle, ShapeInstanceHandle]
393 Вызывает ScenePT->RemoveShapePT(BodyHandle, ShapeInstanceHandle)
```

<a id="sym-224819"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 400 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidSceneAsyncGT::GetShape(const FShapeInstanceView & InView,const int32 InIndex) const
```

Возвращает результат ShapeInstanceContainer.Get с аргументами InView, InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает ShapeInstanceContainer.Get(InView, InIndex)
```

<a id="sym-224820"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateJointConstraint6DOF

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 405 · function

```
FJointConstraint6DOFAsyncGT * Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateJointConstraint6DOF()
```

AST · строки 405–422

```
407 Объявляет — FJointConstraint6DOFAsyncGT* Constraint = new FJointConstraint6DOFAsyncGT(this);
408 Объявляет — const FRigidObjectId Id = GetJointConstraintRegistry()->AddObject(Constraint);
409 Вызывает Constraint->SetId(Id)
411 Если (FPBDRigidsSolver* Solver = GetSolver())
414   Объявляет — const FJointConstraint6DOFHandle Handle = Constraint->GetTypedHandle();
415   Объявляет — Chaos::FJointConstraint* ChaosJointConstraint = Constraint->GetJointConstraint();
416   Вызывает Solver->EnqueueCommandImmediate([this, Handle, ChaosJointConstraint]() { ScenePT->CreateJointConstraint6DOFPT(Handle, ChaosJointConstraint); })
421 Возвращает Constraint
```

<a id="sym-224821"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateJointConstraint6DOF::__anon87a764b00902

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 417 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::CreateJointConstraint6DOF::__anon87a764b00902()
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this, Handle, ChaosJointConstraint]
418 Вызывает ScenePT->CreateJointConstraint6DOFPT(Handle, ChaosJointConstraint)
```

<a id="sym-224822"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 424 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyJointConstraint(IJointConstraint * InConstraint)
```

AST · строки 424–441

```
426 Если (FJointConstraint6DOFAsyncGT* Constraint6DOF = InConstraint->AsAChecked<FJointConstraint6DOFAsyncGT>())
428   Объявляет — const FJointConstraint6DOFHandle Handle = Constraint6DOF->GetTypedHandle();
429   Если (FPBDRigidsSolver* Solver = GetSolver())
431     Вызывает Solver->EnqueueCommandImmediate( [this, Handle]() { ScenePT->DestroyJointConstraintPT(Handle); })
438   Вызывает GetJointConstraintRegistry()->RemoveObject(Handle.GetId())
439   Операция — delete Constraint6DOF
```

<a id="sym-224823"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyJointConstraint::__anon87a764b00a02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 433 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::DestroyJointConstraint::__anon87a764b00a02()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this, Handle]
434 Вызывает ScenePT->DestroyJointConstraintPT(Handle)
```

<a id="sym-224824"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 443 · function

```
IJointConstraint * Chaos::Rigids::Async::FRigidSceneAsyncGT::GetJointConstraint(const FRigidObjectId & InConstraintId) const
```

AST · строки 443–446

```
445 Возвращает GetJointConstraintRegistry()->FindObject(InConstraintId)
```

<a id="sym-224825"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 448 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateConstraint(FJointConstraint6DOFAsyncGT * InConstraint)
```

AST · строки 448–457

```
450 Если (FPBDRigidsSolver* Solver = GetSolver())
452   Вызывает Solver->EnqueueCommandImmediate([this, Solver, InConstraint]() { Solver->RegisterObject(InConstraint->GetJointConstraint()); })
```

<a id="sym-224826"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateConstraint::__anon87a764b00b02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 453 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::ActivateConstraint::__anon87a764b00b02()
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [this, Solver, InConstraint]
454 Вызывает Solver->RegisterObject(InConstraint->GetJointConstraint())
```

<a id="sym-224827"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 459 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::DeactivateConstraint(FJointConstraint6DOFAsyncGT * InConstraint)
```

AST · строки 459–462

```
460 Пустое тело функции.
```

<a id="sym-224828"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterModifier

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 464 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterModifier(UE::Physics::IRigidSceneModifier * Modifier)
```

AST · строки 464–478

```
466 Вызывает CheckGameWriteLocked()
468 Вызывает SceneModifiers.Add(Modifier)
470 Если (FPBDRigidsSolver* Solver = GetSolver())
472   Вызывает Solver->EnqueueCommandImmediate( [Modifier, this]() { ScenePT->RegisterModifier(Modifier); })
```

<a id="sym-224829"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterModifier::__anon87a764b00c02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 474 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::RegisterModifier::__anon87a764b00c02()
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [Modifier, this]
475 Вызывает ScenePT->RegisterModifier(Modifier)
```

<a id="sym-224830"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterModifier

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 480 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterModifier(UE::Physics::IRigidSceneModifier * Modifier)
```

AST · строки 480–494

```
482 Вызывает CheckGameWriteLocked()
484 Вызывает SceneModifiers.Remove(Modifier)
486 Если (FPBDRigidsSolver* Solver = GetSolver())
488   Вызывает Solver->EnqueueCommandImmediate( [Modifier, this]() { ScenePT->UnregisterModifier(Modifier); })
```

<a id="sym-224831"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterModifier::__anon87a764b00d02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 490 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncGT::UnregisterModifier::__anon87a764b00d02()
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [Modifier, this]
491 Вызывает ScenePT->UnregisterModifier(Modifier)
```

<a id="sym-224832"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::Query

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 496 · function

```
bool Chaos::Rigids::Async::FRigidSceneAsyncGT::Query(const UE::Physics::FRigidQueryDesc & QueryDesc,TArray<UE::Physics::FRigidQueryHit> & OutHits)
```

AST · строки 496–502

```
498 Вызывает CheckGameReadLocked()
501 Возвращает false
```

<a id="sym-224833"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::StartTick

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 504 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::StartTick(const float InDt)
```

AST · строки 504–514

```
506 Вызывает CheckGameWriteLocked()
508 Вызывает OnPreSimulate(InDt)
510 Если (FPBDRigidsSolver* Solver = GetSolver())
512   Вызывает Solver->AdvanceAndDispatch_External(InDt)
```

<a id="sym-224834"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::WaitOnTick

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 516 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::WaitOnTick()
```

AST · строки 516–524

```
518 Вызывает CheckGameWriteLocked()
520 Если (FPBDRigidsSolver* Solver = GetSolver())
522   Вызывает Solver->WaitOnPendingTasks_External()
```

<a id="sym-224835"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::EndTick

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 526 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::EndTick()
```

AST · строки 526–544

```
528 Вызывает CheckGameWriteLocked()
530 Вызывает WaitOnTick()
533 Если (FPBDRigidsSolver* Solver = GetSolver())
535   Вызывает Solver->UpdateGameThreadStructures()
542 Вызывает OnPostSimulate()
```

<a id="sym-224836"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::OnRigidBodyTransformUpdated

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 546 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::OnRigidBodyTransformUpdated(FRigidBodyAsyncGT * Body)
```

Передаёт управление UpdateRigidBodyInAccelerationStructure с аргументами Body. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает UpdateRigidBodyInAccelerationStructure(Body)
```

<a id="sym-224837"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::UpdateRigidBodyInAccelerationStructure

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 551 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::UpdateRigidBodyInAccelerationStructure(FRigidBodyAsyncGT * Body)
```

AST · строки 551–562

```
553 Объявляет — using namespace Chaos;
555 Если ((Body != nullptr) && (Body->GetProxy() != nullptr) && (Scene != nullptr))
557   Если (Body->IsActive())
559     Вызывает Scene->UpdateActorInAccelerationStructure(Body->GetProxy())
```

<a id="sym-224838"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CheckGameReadLocked

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 564 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::CheckGameReadLocked() const
```

AST · строки 564–573

```
566 Вызывает UE_RIGIDPHYSICS_CHECK(IsInGameThreadContext())
```

<a id="sym-224839"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::CheckGameWriteLocked

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 575 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::CheckGameWriteLocked() const
```

AST · строки 575–584

```
577 Вызывает UE_RIGIDPHYSICS_CHECK(IsInGameThreadContext())
```

<a id="sym-224840"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::OnPreSimulate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 586 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::OnPreSimulate(FReal Dt)
```

AST · строки 586–597

```
588 Объявляет — using namespace UE::Physics;
590 Вызывает CheckGameWriteLocked()
592 Объявляет — FRigidContextGameRW Context = FRigidContextGameRW(this);
593 Перебор — for (IRigidSceneModifier* SceneModifier : SceneModifiers)
595   Вызывает SceneModifier->PreSimulate(Context)
```

<a id="sym-224841"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncGT::OnPostSimulate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 599 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncGT::OnPostSimulate()
```

AST · строки 599–610

```
601 Объявляет — using namespace UE::Physics;
603 Вызывает CheckGameWriteLocked()
605 Объявляет — FRigidContextGameRW Context = FRigidContextGameRW(this);
606 Перебор — for (IRigidSceneModifier* SceneModifier : SceneModifiers)
608   Вызывает SceneModifier->PostSimulate(Context)
```

<a id="sym-224842"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 616 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidSceneAsyncPT,UE::Physics::IRigidScene)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224843"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::FRigidSceneAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 618 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::FRigidSceneAsyncPT(const UE::Physics::FRigidDebugName & InName)
```

AST · строки 618–625

```
619 Инициализирует — : Name(InName) , Solver(nullptr) , BodyPool(10) , SceneModifiers() , bIsStarted(false)
624 Пустое тело функции.
```

<a id="sym-224844"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::~FRigidSceneAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 627 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::~FRigidSceneAsyncPT()
```

AST · строки 627–630

```
629 Вызывает UE_RIGIDPHYSICS_CHECK(BodyContainerRegistry.IsEmpty())
```

<a id="sym-224845"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Lock

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 632 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::Lock(UE::Physics::ERigidLockType InLockType) const
```

AST · строки 632–634

```
633 Пустое тело функции.
```

<a id="sym-224846"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Unlock

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 636 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::Unlock(UE::Physics::ERigidLockType InLockType) const
```

AST · строки 636–638

```
637 Пустое тело функции.
```

<a id="sym-224847"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 640 · function

```
UE::Physics::FRigidSceneId Chaos::Rigids::Async::FRigidSceneAsyncPT::GetId() const
```

Возвращает результат SceneHandle.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает SceneHandle.GetId()
```

<a id="sym-224848"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 645 · function

```
UE::Physics::FRigidSceneHandle Chaos::Rigids::Async::FRigidSceneAsyncPT::GetHandle() const
```

AST · строки 645–648

```
647 Возвращает SceneHandle
```

<a id="sym-224849"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterModifier

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 650 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterModifier(UE::Physics::IRigidSceneModifier * Modifier)
```

AST · строки 650–654

```
652 Вызывает CheckSimContext()
653 Вызывает SceneModifiers.Add(Modifier)
```

<a id="sym-224850"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::UnregisterModifier

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 656 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::UnregisterModifier(UE::Physics::IRigidSceneModifier * Modifier)
```

AST · строки 656–660

```
658 Вызывает CheckSimContext()
659 Вызывает SceneModifiers.Remove(Modifier)
```

<a id="sym-224851"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Query

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 662 · function

```
bool Chaos::Rigids::Async::FRigidSceneAsyncPT::Query(const UE::Physics::FRigidQueryDesc & QueryDesc,TArray<UE::Physics::FRigidQueryHit> & OutHits)
```

AST · строки 662–669

```
664 Вызывает CheckSimContext()
668 Возвращает false
```

<a id="sym-224852"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetSceneHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 671 · function

```
UE::Physics::FRigidSceneHandle Chaos::Rigids::Async::FRigidSceneAsyncPT::GetSceneHandle() const
```

AST · строки 671–675

```
673 Вызывает CheckSimContext()
674 Возвращает SceneHandle
```

<a id="sym-224853"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 677 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup(UE::Physics::FRigidSceneHandle InSceneHandle,FPBDRigidsSolver * InSolver)
```

AST · строки 677–698

```
679 Вызывает CheckGameContext()
681 Записывает в SceneHandle значение InSceneHandle
683 Записывает в Solver значение InSolver
685 Записывает в bIsStarted значение true
687 Вызывает Solver->GetEvolution()->SetPreIntegrateCallback( [this](FReal Dt) { OnPreTick(Dt); })
693 Вызывает Solver->GetEvolution()->SetPostSolveCallback( [this](FReal Dt) { OnPostTick(Dt); })
```

<a id="sym-224854"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup::__anon87a764b00e02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 689 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup::__anon87a764b00e02(FReal Dt)
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [this]
690 Вызывает OnPreTick(Dt)
```

<a id="sym-224855"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup::__anon87a764b00f02

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 695 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::Startup::__anon87a764b00f02(FReal Dt)
```

Лямбда AST · строки 695–697

```
694 Захват лямбды — [this]
696 Вызывает OnPostTick(Dt)
```

<a id="sym-224856"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 700 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown()
```

AST · строки 700–711

```
702 Вызывает CheckGameContext()
704 Если (Solver != nullptr)
706   Вызывает Solver->GetEvolution()->SetPreIntegrateCallback([](FReal Dt) {})
707   Вызывает Solver->GetEvolution()->SetPostSolveCallback([](FReal Dt) {})
710 Записывает в bIsStarted значение false
```

<a id="sym-224857"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown::__anon87a764b01002

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 706 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown::__anon87a764b01002(FReal Dt)
```

Лямбда AST · строки 706–706

```
706 Захват лямбды — []
706 Пустое тело функции.
```

<a id="sym-224858"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown::__anon87a764b01102

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 707 · function

```
Chaos::Rigids::Async::FRigidSceneAsyncPT::Shutdown::__anon87a764b01102(FReal Dt)
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — []
707 Пустое тело функции.
```

<a id="sym-224859"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterBodyContainer

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 713 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterBodyContainer(UE::Physics::IRigidBodyContainer * InContainer)
```

AST · строки 713–719

```
715 Вызывает UE_RIGIDPHYSICS_CHECK(InContainer != nullptr)
716 Вызывает UE_RIGIDPHYSICS_CHECK(GetBodyContainer(InContainer->GetHandle().GetId()) == nullptr)
718 Вызывает BodyContainerRegistry.Add(InContainer->GetHandle().GetId(), InContainer)
```

<a id="sym-224860"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::UnregisterBodyContainer

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 721 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::UnregisterBodyContainer(UE::Physics::IRigidBodyContainer * InContainer)
```

AST · строки 721–727

```
723 Вызывает UE_RIGIDPHYSICS_CHECK(InContainer != nullptr)
724 Вызывает UE_RIGIDPHYSICS_CHECK(GetBodyContainer(InContainer->GetHandle().GetId()) == InContainer)
726 Вызывает BodyContainerRegistry.Remove(InContainer->GetHandle().GetId())
```

<a id="sym-224861"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateGeometryCollectionPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 729 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateGeometryCollectionPT(const UE::Physics::FRigidBodyContainerHandle & InHandle,FGeometryCollectionPhysicsProxy * InProxy)
```

AST · строки 729–735

```
731 Вызывает UE_RIGIDPHYSICS_CHECK(GetBodyContainer(InHandle.GetId()) == nullptr)
733 Объявляет — FRigidGeometryCollectionAsyncPT* GC = new FRigidGeometryCollectionAsyncPT(this, InHandle.GetId(), InProxy);
734 Вызывает RegisterBodyContainer(GC)
```

<a id="sym-224862"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyGeometryCollectionPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 737 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyGeometryCollectionPT(const UE::Physics::FRigidBodyContainerHandle & InHandle)
```

AST · строки 737–744

```
739 Если (FRigidGeometryCollectionAsyncPT* GC = GetGeometryCollection(InHandle.GetId()))
741   Вызывает UnregisterBodyContainer(GC)
742   Операция — delete GC
```

<a id="sym-224863"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::ActivateBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 746 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::ActivateBody(const UE::Physics::FRigidBodyHandle & InBodyHandle)
```

Передаёт управление CheckSimContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 746–749

```
748 Вызывает CheckSimContext()
```

<a id="sym-224864"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::DeactivateBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 751 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::DeactivateBody(const UE::Physics::FRigidBodyHandle & InBodyHandle)
```

Передаёт управление CheckSimContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает CheckSimContext()
```

<a id="sym-224865"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateBodyPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 756 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateBodyPT(const UE::Physics::FRigidBodyHandle & InBodyHandle,FSingleParticlePhysicsProxy * InProxy)
```

AST · строки 756–763

```
758 Вызывает CheckSimContext()
759 Вызывает UE_RIGIDPHYSICS_CHECK(GetBody(InBodyHandle.GetId()) == nullptr)
761 Объявляет — FRigidBodyAsyncPT* Body = BodyPool.Alloc(this, InBodyHandle, InProxy);
762 Вызывает RegisterBody(InBodyHandle, Body)
```

<a id="sym-224866"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyBodyPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 765 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyBodyPT(const UE::Physics::FRigidBodyHandle & InBodyHandle)
```

AST · строки 765–777

```
767 Объявляет — using UE::Physics::IRigidBodyContainer;
769 Объявляет — UE::Physics::IRigidBody* Body = GetBody(InBodyHandle.GetId());
770 Вызывает UnRegisterBody(InBodyHandle, Body)
771 Если (FRigidBodyAsyncPT* TypedBody = Body->AsAChecked<FRigidBodyAsyncPT>())
773   Вызывает ShapeInstanceContainer.Free(TypedBody->GetShapeInstanceView())
775   Вызывает BodyPool.Free(TypedBody)
```

<a id="sym-224867"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 779 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::RegisterBody(const UE::Physics::FRigidBodyHandle & InBodyHandle,UE::Physics::IRigidBody * InBody)
```

AST · строки 779–782

```
781 Вызывает BodyRegistry.Add(InBodyHandle.GetId(), InBody)
```

<a id="sym-224868"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::UnRegisterBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 784 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::UnRegisterBody(const UE::Physics::FRigidBodyHandle & InBodyHandle,const UE::Physics::IRigidBody * InBody)
```

AST · строки 784–788

```
786 Вызывает UE_RIGIDPHYSICS_CHECK(GetBody(InBodyHandle.GetId()) == InBody)
787 Вызывает BodyRegistry.Remove(InBodyHandle.GetId())
```

<a id="sym-224869"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetBody

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 790 · function

```
UE::Physics::IRigidBody * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetBody(const UE::Physics::FRigidObjectId & InBodyId) const
```

AST · строки 790–801

```
792 Объявляет — using namespace UE::Physics;
793 Вызывает CheckSimContext()
795 Если (IRigidBody*const* BodyValuePtr = BodyRegistry.Find(InBodyId))
797   Возвращает *BodyValuePtr
800 Возвращает nullptr
```

<a id="sym-224870"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetBodyContainer

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 803 · function

```
UE::Physics::IRigidBodyContainer * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetBodyContainer(const UE::Physics::FRigidObjectId & InBodyContainerId) const
```

AST · строки 803–814

```
805 Объявляет — using namespace UE::Physics;
806 Вызывает CheckSimContext()
808 Если (IRigidBodyContainer*const* BodyContainerValuePtr = BodyContainerRegistry.Find(InBodyContainerId))
810   Возвращает *BodyContainerValuePtr
813 Возвращает nullptr
```

<a id="sym-224871"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetGeometryCollection

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 816 · function

```
FRigidGeometryCollectionAsyncPT * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetGeometryCollection(const UE::Physics::FRigidObjectId & InGeometryCollectionId) const
```

AST · строки 816–827

```
818 Объявляет — using namespace UE::Physics;
819 Вызывает CheckSimContext()
821 Если (IRigidBodyContainer* BodyContainer = GetBodyContainer(InGeometryCollectionId))
823   Возвращает BodyContainer->AsA<FRigidGeometryCollectionAsyncPT>()
826 Возвращает nullptr
```

<a id="sym-224872"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 829 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetShape(const FRigidObjectId & InId) const
```

AST · строки 829–834

```
831 Вызывает CheckSimContext()
833 Возвращает ShapeInstanceContainer.Find(InId)
```

<a id="sym-224873"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::AddShapePT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 836 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::AddShapePT(const FRigidBodyHandle BodyHandle,const FRigidShapeInstanceHandle ShapeInstanceHandle,const int32 ShapeIndex)
```

AST · строки 836–854

```
838 Вызывает CheckSimContext()
840 Если (UE::Physics::IRigidBody* Body = GetBody(BodyHandle.GetId()))
842   Если (FRigidBodyAsyncPT* TypedBody = Body->AsAChecked<FRigidBodyAsyncPT>())
844     Если (TypedBody->IsValid())
846       Объявляет — FRigidShapeInstanceAsync* ShapeInstance = ShapeInstanceContainer.Allocate(ShapeInstanceHandle);
847       Объявляет — FShapeInstanceView& View = TypedBody->GetShapeInstanceView();
849       Вызывает ShapeInstanceContainer.Add(*ShapeInstance, ShapeIndex, View)
850       Вызывает TypedBody->UpdateShapeInstance(*ShapeInstance, ShapeIndex)
```

<a id="sym-224874"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::RemoveShapePT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 856 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::RemoveShapePT(const FRigidBodyHandle BodyHandle,const FRigidShapeInstanceHandle ShapeInstanceHandle)
```

AST · строки 856–882

```
858 Вызывает CheckSimContext()
860 Если (UE::Physics::IRigidBody* Body = GetBody(BodyHandle.GetId()))
862   Если (FRigidBodyAsyncPT* TypedBody = Body->AsAChecked<FRigidBodyAsyncPT>())
864     Если (TypedBody->IsValid())
866       Объявляет — FShapeInstanceView& View = TypedBody->GetShapeInstanceView();
867       Объявляет — FRigidShapeInstanceAsync* ShapeInstance = GetShape(ShapeInstanceHandle.GetId());
870       Вызывает ShapeInstanceContainer.Remove(*ShapeInstance, View)
873       Цикл — for (int32 I = 0; I < View.Num(); ++I)
875         Вызывает TypedBody->UpdateShapeInstance(*GetShape(View, I), I)
878       Вызывает ShapeInstanceContainer.Free(ShapeInstance)
```

<a id="sym-224875"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetShape

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 884 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetShape(const FShapeInstanceView & InView,const int32 InIndex) const
```

AST · строки 884–889

```
886 Вызывает CheckSimContext()
888 Возвращает ShapeInstanceContainer.Get(InView, InIndex)
```

<a id="sym-224876"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateJointConstraint6DOFPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 891 · function

```
FJointConstraint6DOFAsyncPT * Chaos::Rigids::Async::FRigidSceneAsyncPT::CreateJointConstraint6DOFPT(const FJointConstraint6DOFHandle & InHandle,Chaos::FJointConstraint * InJointConstraint)
```

AST · строки 891–898

```
893 Вызывает CheckSimContext()
895 Объявляет — FJointConstraint6DOFAsyncPT* Result = new FJointConstraint6DOFAsyncPT(InHandle, this, InJointConstraint);
896 Вызывает JointConstraintRegistry.Add(InHandle.GetId(), Result)
897 Возвращает Result
```

<a id="sym-224877"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyJointConstraintPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 900 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::DestroyJointConstraintPT(const FJointConstraint6DOFHandle & InHandle)
```

AST · строки 900–908

```
902 Если (IJointConstraint** JointConstraintPtr = JointConstraintRegistry.Find(InHandle.GetId()))
904   Объявляет — IJointConstraint* JointConstraint = *JointConstraintPtr;
905   Вызывает JointConstraintRegistry.Remove(InHandle.GetId())
906   Операция — delete JointConstraint
```

<a id="sym-224878"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 910 · function

```
IJointConstraint * Chaos::Rigids::Async::FRigidSceneAsyncPT::GetJointConstraint(const FRigidObjectId & InConstraintId) const
```

AST · строки 910–919

```
912 Вызывает CheckSimContext()
914 Если (IJointConstraint*const* JointPtr = JointConstraintRegistry.Find(InConstraintId))
916   Возвращает *JointPtr
918 Возвращает nullptr
```

<a id="sym-224879"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::ActiveJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 921 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::ActiveJointConstraint(const FJointConstraint6DOFHandle & InHandle)
```

Передаёт управление CheckSimContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 921–924

```
923 Вызывает CheckSimContext()
```

<a id="sym-224880"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::DeactivateJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 926 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::DeactivateJointConstraint(const FJointConstraint6DOFHandle & InHandle)
```

Передаёт управление CheckSimContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает CheckSimContext()
```

<a id="sym-224881"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::CheckGameContext

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 931 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::CheckGameContext() const
```

AST · строки 931–934

```
933 Вызывает UE_RIGIDPHYSICS_CHECK(IsInGameThreadContext())
```

<a id="sym-224882"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::CheckSimContext

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 936 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::CheckSimContext() const
```

AST · строки 936–939

```
938 Вызывает UE_RIGIDPHYSICS_CHECK(!bIsStarted || IsInPhysicsThreadContext())
```

<a id="sym-224883"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::OnPreTick

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 941 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::OnPreTick(FReal Dt)
```

AST · строки 941–955

```
943 Объявляет — using namespace UE::Physics;
945 Вызывает CheckSimContext()
947 Объявляет — FRigidContextSimRW Context = FRigidContextSimRW(this);
948 Перебор — for (IRigidSceneModifier* SceneModifier : SceneModifiers)
950   Вызывает SceneModifier->PreTick(Context)
954 Вызывает Solver->OnEvolutionPreIntegrate(Dt)
```

<a id="sym-224884"></a>

## Chaos::Rigids::Async::FRigidSceneAsyncPT::OnPostTick

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneAsync.cpp, строка 957 · function

```
void Chaos::Rigids::Async::FRigidSceneAsyncPT::OnPostTick(FReal Dt)
```

AST · строки 957–971

```
959 Объявляет — using namespace UE::Physics;
961 Вызывает CheckSimContext()
963 Объявляет — FRigidContextSimRW Context = FRigidContextSimRW(this);
964 Перебор — for (IRigidSceneModifier* SceneModifier : SceneModifiers)
966   Вызывает SceneModifier->PostTick(Context)
970 Вызывает Solver->OnEvolutionPostIntegrate(Dt)
```

<a id="sym-224885"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidSceneSettingsAsync.cpp, строка 8 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidSceneSettingsAsync,UE::Physics::IRigidSceneSettings)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224886"></a>

## Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 29 · prototype

```
Chaos::Rigids::Async::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(FRigidShapeInstanceAsync,UE::Physics::IRigidShapeInstance)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-224887"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 31 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FBoxGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 31–56

```
33 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
34 Объявляет — const FVector InScale(InLocalTransform.GetScale3D());
35 Объявляет — const FQuat InRotation(InLocalTransform.GetRotation());
36 Объявляет — const FVector InTranslation(InLocalTransform.GetTranslation());
38 Объявляет — float MinScale, MinScaleAbs;
39 Объявляет — FVector Scale3DAbs;
40 Вызывает SetupNonUniformHelper(InScale, MinScale, MinScaleAbs, Scale3DAbs)
42 Объявляет — const FVector3f ScaledExtents = Geometry.GetExtents() * FVector3f(Scale3DAbs);
43 Объявляет — Chaos::FVec3 HalfExtents = ScaledExtents * 0.5;
44 Записывает в HalfExtents.X значение FMath::Max(HalfExtents.X, UE_KINDA_SMALL_NUMBER)
45 Записывает в HalfExtents.Y значение FMath::Max(HalfExtents.Y, UE_KINDA_SMALL_NUMBER)
46 Записывает в HalfExtents.Z значение FMath::Max(HalfExtents.Z, UE_KINDA_SMALL_NUMBER)
48 Если (!InRotation.IsIdentity())
50   Объявляет — const FTransform LocalTransform(InRotation, InTranslation);
51   Объявляет — Chaos::FImplicitObjectPtr BoxImpl = MakeImplicitObjectPtr<Chaos::FImplicitBox3>(-HalfExtents, HalfExtents);
52   Возвращает MakeImplicitObjectPtr<Chaos::FImplicitObjectTransformed>(MoveTemp(BoxImpl), LocalTransform)
54 Объявляет — const Chaos::FVec3 Center(InTranslation);
55 Возвращает MakeImplicitObjectPtr<Chaos::FImplicitBox3>(Center - HalfExtents, Center + HalfExtents)
```

<a id="sym-224888"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 58 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FSphereGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 58–70

```
60 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
61 Объявляет — const FVector InScale(InLocalTransform.GetScale3D());
63 Объявляет — float MinScale, MinScaleAbs;
64 Объявляет — FVector Scale3DAbs;
65 Вызывает SetupNonUniformHelper(InScale, MinScale, MinScaleAbs, Scale3DAbs)
67 Объявляет — const float ScaledRadius = Geometry.GetRadius() * MinScaleAbs;
68 Объявляет — const Chaos::FVec3 Center(InLocalTransform.GetTranslation());
69 Возвращает MakeImplicitObjectPtr<Chaos::FSphere>(Center, ScaledRadius)
```

<a id="sym-224889"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 72 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FCapsuleGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 72–96

```
74 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
75 Объявляет — const FQuat InRotation(InLocalTransform.GetRotation());
76 Объявляет — const FVector InTranslation(InLocalTransform.GetTranslation());
78 Объявляет — float MinScale, MinScaleAbs;
79 Объявляет — FVector Scale3DAbs;
80 Вызывает SetupNonUniformHelper(FVector(InLocalTransform.GetScale3D()), MinScale, MinScaleAbs, Scale3DAbs)
82 Объявляет — const float Radius = Geometry.GetRadius();
83 Объявляет — const float SegmentHalfLen = Geometry.GetSegmentHalfLength();
84 Объявляет — const float RadiusScale = FMath::Max(Scale3DAbs.X, Scale3DAbs.Y);
85 Объявляет — const float LengthScale = Scale3DAbs.Z;
87 Объявляет — const float ScaledHalfLength = FMath::Max((Radius + SegmentHalfLen) * LengthScale, 0.1);
88 Объявляет — const float ScaledRadius = FMath::Clamp(RadiusScale * Radius, 0.1f, ScaledHalfLength);
89 Объявляет — const float FinalSegmentHalfLen = FMath::Max(0.05f, ScaledHalfLength - ScaledRadius);
91 Объявляет — const Chaos::FVec3 Axis = InRotation.RotateVector(FVector::ZAxisVector);
92 Объявляет — const Chaos::FVec3 Center(InTranslation);
93 Объявляет — const Chaos::FVec3 X1 = Center - Axis * FinalSegmentHalfLen;
94 Объявляет — const Chaos::FVec3 X2 = Center + Axis * FinalSegmentHalfLen;
95 Возвращает MakeImplicitObjectPtr<Chaos::FCapsule>(X1, X2, ScaledRadius)
```

<a id="sym-224890"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 98 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FConvexGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 98–141

```
100 Объявляет — const Chaos::FConvexPtr ConvexImplicit = Geometry.GetImplicit();
101 Если (!ensure(ConvexImplicit))
103   Возвращает nullptr
106 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
107 Объявляет — const FVector InScale(InLocalTransform.GetScale3D());
108 Объявляет — const FQuat InRotation(InLocalTransform.GetRotation());
109 Объявляет — const FVector InTranslation(InLocalTransform.GetTranslation());
112 Объявляет — FVector NetScale = InScale;
113 Записывает в NetScale.X значение FMath::Abs(NetScale.X) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.X
114 Записывает в NetScale.Y значение FMath::Abs(NetScale.Y) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.Y
115 Записывает в NetScale.Z значение FMath::Abs(NetScale.Z) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.Z
118 Объявляет — const FTransform ConvexTransform(InRotation, InTranslation, FVector(1, 1, 1));
119 Объявляет — const bool bHasTranslationOrRotation = !ConvexTransform.GetTranslation().IsNearlyZero() || !ConvexTransform.GetRotation().IsIdentity();
120 Объявляет — const bool bNoScale = FVector::PointsAreNear(NetScale, FVector(1), UE_KINDA_SMALL_NUMBER);
124 Объявляет — Chaos::FImplicitObjectPtr Implicit;
125 Если (bNoScale)
127   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectInstanced<Chaos::FConvex>>(ConvexImplicit)
129 Иначе
131   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectScaled<Chaos::FConvex>>(ConvexImplicit, NetScale)
135 Если (bHasTranslationOrRotation)
137   Записывает в Implicit значение MakeImplicitObjectPtr<FImplicitTransformed>(MoveTemp(Implicit), ConvexTransform)
140 Возвращает Implicit
```

<a id="sym-224891"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 143 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FTriangleMeshGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 143–178

```
145 Объявляет — Chaos::FTriangleMeshImplicitObjectPtr TrimeshImplicit = Geometry.GetImplicit();
146 Если (!ensure(TrimeshImplicit))
148   Возвращает nullptr
151 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
152 Объявляет — const FVector InScale(InLocalTransform.GetScale3D());
153 Объявляет — const FQuat InRotation(InLocalTransform.GetRotation());
154 Объявляет — const FVector InTranslation(InLocalTransform.GetTranslation());
156 Объявляет — const FTransform MeshTransform = FTransform(InRotation, InTranslation, FVector(1, 1, 1));
157 Объявляет — const bool bHasTranslationOrRotation = !MeshTransform.GetTranslation().IsNearlyZero() || !MeshTransform.GetRotation().IsIdentity();
160 Объявляет — const bool bNoScale = FVector::PointsAreNear(InScale, FVector(1), UE_KINDA_SMALL_NUMBER);
162 Объявляет — Chaos::FImplicitObjectPtr Implicit;
163 Если (bNoScale)
165   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectInstanced<Chaos::FTriangleMeshImplicitObject>>(TrimeshImplicit)
167 Иначе
169   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>>(TrimeshImplicit, InScale)
173 Если (bHasTranslationOrRotation)
175   Записывает в Implicit значение MakeImplicitObjectPtr<FImplicitObjectTransformed>(MoveTemp(Implicit), MeshTransform)
177 Возвращает Implicit
```

<a id="sym-224892"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 180 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const FHeightFieldGeometry & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 180–212

```
182 Объявляет — const TRefCountPtr<Chaos::FHeightField> HeightFieldImplicit = Geometry.GetImplicit();
183 Если (!ensure(HeightFieldImplicit))
185   Возвращает nullptr
188 Объявляет — const FTransform3f& InLocalTransform = InSetup.LocalTransform;
189 Объявляет — const FVector InScale(InLocalTransform.GetScale3D());
190 Объявляет — const FQuat InRotation(InLocalTransform.GetRotation());
191 Объявляет — const FVector InTranslation(InLocalTransform.GetTranslation());
193 Объявляет — const FTransform MeshTransform = FTransform(InRotation, InTranslation, FVector(1, 1, 1));
194 Объявляет — const bool bHasTranslationOrRotation = !MeshTransform.GetTranslation().IsNearlyZero() || !MeshTransform.GetRotation().IsIdentity();
195 Объявляет — const bool bNoScale = FVector::PointsAreNear(InScale, FVector(1), UE_KINDA_SMALL_NUMBER);
197 Объявляет — Chaos::FImplicitObjectPtr Implicit;
198 Если (bNoScale)
200   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectInstanced<Chaos::FHeightField>>(HeightFieldImplicit)
202 Иначе
204   Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectScaled<Chaos::FHeightField>>(HeightFieldImplicit, InScale)
207 Если (bHasTranslationOrRotation)
209   Записывает в Implicit значение MakeImplicitObjectPtr<FImplicitTransformed>(MoveTemp(Implicit), MeshTransform)
211 Возвращает Implicit
```

<a id="sym-224893"></a>

## Chaos::Rigids::Async::MakeImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 215 · function

```
Chaos::FImplicitObjectPtr Chaos::Rigids::Async::MakeImplicit(const GeometryType & Geometry,const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 215–220

```
218 Операция — static_assert(std::is_same_v<GeometryType, void>, "Unsupported shape type");
219 Возвращает nullptr
```

<a id="sym-224894"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::Create

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 222 · function

```
Chaos::FPerShapeData * Chaos::Rigids::Async::FRigidShapeInstanceAsync::Create(const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 222–272

```
224 Объявляет — const FAnyGeometry& InGeometry = InSetup.Geometry;
226 Объявляет — Chaos::FImplicitObjectPtr ImplicitPtr = InGeometry.Visit([&InSetup]<typename GeometryType>(const GeometryType& Geometry) { return MakeImplicit(Geometry, InSetup); });
231 Если (!ensure(ImplicitPtr))
233   Возвращает nullptr
236 Объявляет — TArray<Chaos::FMaterialHandle> MaterialHandles;
237 Вызывает MaterialHandles.Reserve(InSetup.Materials.Num())
238 Перебор — for (const UE::Physics::FMaterialHandle& Handle : InSetup.Materials)
240   Вызывает MaterialHandles.Add(Handle.GetMaterialHandle())
242 Объявляет — TArray<Chaos::FMaterialMaskHandle> MaskHandles;
243 Вызывает MaskHandles.Reserve(InSetup.MaterialMaskHandles.Num())
244 Перебор — for (const UE::Physics::FMaterialMaskHandle& Handle : InSetup.MaterialMaskHandles)
246   Вызывает MaskHandles.Add(Handle.GetMaterialMaskHandle())
248 Объявляет — TArray<Chaos::FMaterialHandle> MaskMapMaterialHandles;
249 Вызывает MaskMapMaterialHandles.Reserve(InSetup.MaterialMaskMapMaterials.Num())
250 Перебор — for (const UE::Physics::FMaterialHandle& Handle : InSetup.MaterialMaskMapMaterials)
252   Вызывает MaskMapMaterialHandles.Add(Handle.GetMaterialHandle())
255 Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = Chaos::FShapeInstanceProxy::Make(0, ImplicitPtr);
256 Объявляет — Chaos::FPerShapeData* PerShapeData = NewShape.Release();
258 Вызывает PerShapeData->SetQueryEnabled(InSetup.bEnableQuery)
259 Вызывает PerShapeData->SetSimEnabled(InSetup.bEnableSim)
260 Вызывает PerShapeData->SetIsProbe(InSetup.bEnableProbe)
261 Вызывает PerShapeData->SetShapeFilterData(InSetup.ShapeFilterData)
262 Вызывает PerShapeData->SetFilterInstanceData(InSetup.FilterInstanceData)
263 Вызывает PerShapeData->SetCollisionTraceType(ConvertCollisionTraceFlag(InSetup.CollisionTraceType))
265 Вызывает PerShapeData->SetMaterials(MoveTemp(MaterialHandles))
266 Вызывает PerShapeData->SetMaterialMasks(MoveTemp(MaskHandles))
267 Вызывает PerShapeData->SetMaterialMaskMaps(InSetup.MaterialMaskMaps)
268 Вызывает PerShapeData->SetMaterialMaskMapMaterials(MoveTemp(MaskMapMaterialHandles))
269 Вызывает PerShapeData->SetUserData(InSetup.UserData)
271 Возвращает PerShapeData
```

<a id="sym-224895"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 274 · function

```
UE::Physics::FRigidShapeInstanceHandle Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetHandle() const
```

AST · строки 274–277

```
276 Возвращает Handle
```

<a id="sym-224896"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetGeometry

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 279 · function

```
UE::Physics::FAnyGeometry Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetGeometry() const
```

AST · строки 279–322

```
281 Объявляет — FImplicitObject* ImplicitGeom = PerShapeData->GetGeometry();
282 Объявляет — auto EmptyCallback = []<typename ImplicitType>(ImplicitType& Implicit){};
283 Объявляет — const EImplicitObjectType ImplicitType = GetLeafImplicit(ImplicitGeom, EmptyCallback);
285 Выбор ветви — switch (ImplicitType)
287   Ветка ImplicitObjectType::Sphere
289     Возвращает FSphereGeometry(ImplicitGeom->GetObjectChecked<FImplicitSphere3>().GetRadiusf())
291   Ветка ImplicitObjectType::Box
293     Возвращает FBoxGeometry(FVector3f(ImplicitGeom->GetObjectChecked<FImplicitBox3>().Extents()))
295   Ветка ImplicitObjectType::Capsule
297     Объявляет — const FImplicitCapsule3& Capsule = ImplicitGeom->GetObjectChecked<FImplicitCapsule3>();
298     Возвращает FCapsuleGeometry(Capsule.GetRadiusf(), Capsule.GetHeightf() / 2.0f)
300   Ветка ImplicitObjectType::Convex
302     Объявляет — FConvex& Convex = ImplicitGeom->GetObjectChecked<FConvex>();
303     Возвращает UE::Physics::FConvexGeometry(&Convex)
305   Ветка ImplicitObjectType::TriangleMesh
307     Объявляет — FTriangleMeshImplicitObject& TriMesh = ImplicitGeom->GetObjectChecked<FTriangleMeshImplicitObject>();
308     Возвращает UE::Physics::FTriangleMeshGeometry(&TriMesh)
310   Ветка ImplicitObjectType::HeightField
312     Объявляет — FHeightField& HeightField = ImplicitGeom->GetObjectChecked<FHeightField>();
313     Возвращает UE::Physics::FHeightFieldGeometry(&HeightField)
315   Ветка default
317     Вызывает ensureMsgf(false, TEXT("Unhandled implicit leaf type"))
318     Выходит из ближайшего цикла или switch — break;
321 Возвращает FAnyGeometry()
```

<a id="sym-224897"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetLocalTransform

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 324 · function

```
FTransform3f Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetLocalTransform() const
```

AST · строки 324–391

```
326 Объявляет — FTransform3f Transform;
327 Объявляет — auto AccumulateInternalTransformCallback = [&Transform]<typename ImplicitType>(ImplicitType& Implicit) { if constexpr (std::is_same_v<ImplicitType, FImplicitTransformed>) { FTransform3f ImplicitTransform = FTransform3f(Implicit.GetTransform()); FTransform3f::Multiply(&Transform, &ImplicitTransform, &Transform); } else if constexpr (std::is_same_v<ImplicitType, FImplicitObjectScaled>) { FTransform3f ImplicitTransform; ImplicitTransform.SetScale3D(FVector3f(Implicit.GetScale())); FTransform3f::Multiply(&Transform, &ImplicitTransform, &Transform); } };
343 Объявляет — FImplicitObjectRef ImplicitGeom = PerShapeData->GetGeometry();
344 Объявляет — const EImplicitObjectType ImplicitType = GetLeafImplicit(ImplicitGeom, AccumulateInternalTransformCallback);
348 Выбор ветви — switch (ImplicitType)
350   Ветка ImplicitObjectType::Sphere
352     Объявляет — const FImplicitSphere3& Sphere = ImplicitGeom->GetObjectChecked<FImplicitSphere3>();
353     Объявляет — FTransform3f LeafTransform(Sphere.GetCenterf());
354     Вызывает FTransform3f::Multiply(&Transform, &LeafTransform, &Transform)
355     Выходит из ближайшего цикла или switch — break;
357   Ветка ImplicitObjectType::Box
359     Объявляет — const FImplicitBox3& Box = ImplicitGeom->GetObjectChecked<FImplicitBox3>();
360     Объявляет — FTransform3f LeafTransform(FVector3f(Box.Center()));
361     Вызывает FTransform3f::Multiply(&Transform, &LeafTransform, &Transform)
362     Выходит из ближайшего цикла или switch — break;
364   Ветка ImplicitObjectType::Capsule
366     Объявляет — const FImplicitCapsule3& Capsule = ImplicitGeom->GetObjectChecked<FImplicitCapsule3>();
367     Объявляет — const FQuat4f Rotation = FQuat4f::FindBetween(FVector3f(0, 0, 1), Capsule.GetAxisf());
368     Объявляет — FTransform3f LeafTransform(Rotation, Capsule.GetCenterf());
369     Вызывает FTransform3f::Multiply(&Transform, &LeafTransform, &Transform)
370     Выходит из ближайшего цикла или switch — break;
372   Ветка ImplicitObjectType::Convex
374     Выходит из ближайшего цикла или switch — break;
376   Ветка ImplicitObjectType::TriangleMesh
378     Выходит из ближайшего цикла или switch — break;
380   Ветка ImplicitObjectType::HeightField
382     Выходит из ближайшего цикла или switch — break;
384   Ветка default
386     Вызывает ensureMsgf(false, TEXT("Unhandled implicit leaf type"))
387     Выходит из ближайшего цикла или switch — break;
390 Возвращает Transform
```

<a id="sym-224898"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetQueryEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 393 · function

```
bool Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetQueryEnabled() const
```

Возвращает результат PerShapeData->GetQueryEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает PerShapeData->GetQueryEnabled()
```

<a id="sym-224899"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetQueryEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 398 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetQueryEnabled(const bool bInEnabled)
```

Передаёт управление PerShapeData->SetQueryEnabled с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает PerShapeData->SetQueryEnabled(bInEnabled)
```

<a id="sym-224900"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetSimEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 403 · function

```
bool Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetSimEnabled() const
```

Возвращает результат PerShapeData->GetSimEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает PerShapeData->GetSimEnabled()
```

<a id="sym-224901"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetSimEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 408 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetSimEnabled(const bool bInEnabled)
```

Передаёт управление PerShapeData->SetSimEnabled с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает PerShapeData->SetSimEnabled(bInEnabled)
```

<a id="sym-224902"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetIsProbe

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 413 · function

```
bool Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetIsProbe() const
```

Возвращает результат PerShapeData->GetIsProbe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает PerShapeData->GetIsProbe()
```

<a id="sym-224903"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetIsProbe

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 418 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetIsProbe(const bool bInIsProbe)
```

Передаёт управление PerShapeData->SetIsProbe с аргументами bInIsProbe. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает PerShapeData->SetIsProbe(bInIsProbe)
```

<a id="sym-224904"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetCollisionTraceType

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 423 · function

```
ECollisionTraceFlag Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetCollisionTraceType() const
```

AST · строки 423–426

```
425 Возвращает ConvertCollisionTraceFlag(PerShapeData->GetCollisionTraceType())
```

<a id="sym-224905"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetCollisionTraceType

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 428 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetCollisionTraceType(const ECollisionTraceFlag InTraceFlag)
```

AST · строки 428–431

```
430 Вызывает PerShapeData->SetCollisionTraceType(ConvertCollisionTraceFlag(InTraceFlag))
```

<a id="sym-224906"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetShapeFilter

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 433 · function

```
Chaos::Filter::FShapeFilterData Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetShapeFilter() const
```

Возвращает результат PerShapeData->GetShapeFilterData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает PerShapeData->GetShapeFilterData()
```

<a id="sym-224907"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetShapeFilter

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 438 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetShapeFilter(const FShapeFilterData & InShapeFilter)
```

Передаёт управление PerShapeData->SetShapeFilterData с аргументами InShapeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает PerShapeData->SetShapeFilterData(InShapeFilter)
```

<a id="sym-224908"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetFilterInstanceData

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 443 · function

```
Chaos::Filter::FInstanceData Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetFilterInstanceData() const
```

Возвращает результат PerShapeData->GetFilterInstanceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает PerShapeData->GetFilterInstanceData()
```

<a id="sym-224909"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetFilterInstanceData

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 448 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetFilterInstanceData(const Chaos::Filter::FInstanceData & InInstanceData)
```

Передаёт управление PerShapeData->SetFilterInstanceData с аргументами InInstanceData. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает PerShapeData->SetFilterInstanceData(InInstanceData)
```

<a id="sym-224910"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterials

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 453 · function

```
int32 Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterials() const
```

Возвращает результат PerShapeData->NumMaterials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает PerShapeData->NumMaterials()
```

<a id="sym-224911"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterial

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 458 · function

```
UE::Physics::FMaterialHandle Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterial(const int32 InIndex) const
```

AST · строки 458–461

```
460 Возвращает UE::Physics::FMaterialHandle(PerShapeData->GetMaterial(InIndex))
```

<a id="sym-224912"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterials

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 463 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterials(TArray<UE::Physics::FMaterialHandle> && InMaterials)
```

AST · строки 463–472

```
465 Объявляет — TArray<Chaos::FMaterialHandle> MaterialHandles;
466 Вызывает MaterialHandles.Reserve(InMaterials.Num())
467 Перебор — for (const UE::Physics::FMaterialHandle& MaterialHandle : InMaterials)
469   Вызывает MaterialHandles.Add(MaterialHandle.GetMaterialHandle())
471 Вызывает PerShapeData->SetMaterials(MoveTemp(MaterialHandles))
```

<a id="sym-224913"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMasks

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 474 · function

```
int32 Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMasks() const
```

AST · строки 474–477

```
476 Возвращает PerShapeData->GetMaterialMasks().Num()
```

<a id="sym-224914"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMask

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 479 · function

```
UE::Physics::FMaterialMaskHandle Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMask(const int32 InIndex) const
```

AST · строки 479–482

```
481 Возвращает UE::Physics::FMaterialMaskHandle(PerShapeData->GetMaterialMasks()[InIndex])
```

<a id="sym-224915"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMasks

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 484 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMasks(TArray<UE::Physics::FMaterialMaskHandle> && InMaterialMasks)
```

AST · строки 484–493

```
486 Объявляет — TArray<Chaos::FMaterialMaskHandle> MaskHandles;
487 Вызывает MaskHandles.Reserve(InMaterialMasks.Num())
488 Перебор — for (const UE::Physics::FMaterialMaskHandle& MaterialMaskHandle : InMaterialMasks)
490   Вызывает MaskHandles.Add(MaterialMaskHandle.GetMaterialMaskHandle())
492 Вызывает PerShapeData->SetMaterialMasks(MoveTemp(MaskHandles))
```

<a id="sym-224916"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMaskMaps

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 495 · function

```
int32 Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMaskMaps() const
```

AST · строки 495–498

```
497 Возвращает PerShapeData->GetMaterialMaskMaps().Num()
```

<a id="sym-224917"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMaskMap

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 500 · function

```
uint32 Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMaskMap(const int32 InIndex) const
```

AST · строки 500–503

```
502 Возвращает PerShapeData->GetMaterialMaskMaps()[InIndex]
```

<a id="sym-224918"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMaskMaps

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 505 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMaskMaps(TArray<uint32> && InMaterialMaskMaps)
```

AST · строки 505–508

```
507 Вызывает PerShapeData->SetMaterialMaskMaps(MoveTemp(InMaterialMaskMaps))
```

<a id="sym-224919"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMaskMapMaterials

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 510 · function

```
int32 Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetNumMaterialMaskMapMaterials() const
```

AST · строки 510–513

```
512 Возвращает PerShapeData->GetMaterialMaskMapMaterials().Num()
```

<a id="sym-224920"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMaskMapMaterial

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 515 · function

```
UE::Physics::FMaterialHandle Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetMaterialMaskMapMaterial(const int32 InIndex) const
```

AST · строки 515–518

```
517 Возвращает UE::Physics::FMaterialHandle(PerShapeData->GetMaterialMaskMapMaterials()[InIndex])
```

<a id="sym-224921"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMaskMapMaterials

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 520 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetMaterialMaskMapMaterials(TArray<UE::Physics::FMaterialHandle> && InMaterialMaskMapMaterials)
```

AST · строки 520–529

```
522 Объявляет — TArray<Chaos::FMaterialHandle> MaskMapMaterialHandles;
523 Вызывает MaskMapMaterialHandles.Reserve(InMaterialMaskMapMaterials.Num())
524 Перебор — for (const UE::Physics::FMaterialHandle& MaterialHandle : InMaterialMaskMapMaterials)
526   Вызывает MaskMapMaterialHandles.Add(MaterialHandle.GetMaterialHandle())
528 Вызывает PerShapeData->SetMaterialMaskMapMaterials(MoveTemp(MaskMapMaterialHandles))
```

<a id="sym-224922"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetUserData

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 531 · function

```
void * Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetUserData() const
```

Возвращает результат PerShapeData->GetUserData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает PerShapeData->GetUserData()
```

<a id="sym-224923"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetUserData

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 536 · function

```
void Chaos::Rigids::Async::FRigidShapeInstanceAsync::SetUserData(void * InUserData)
```

Передаёт управление PerShapeData->SetUserData с аргументами InUserData. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает PerShapeData->SetUserData(InUserData)
```

<a id="sym-224924"></a>

## Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetLeafImplicit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/RigidShapeInstanceAsync.cpp, строка 542 · function

```
EImplicitObjectType Chaos::Rigids::Async::FRigidShapeInstanceAsync::GetLeafImplicit(FImplicitObject * & InOutImplicit,const Lambda & Func)
```

AST · строки 542–574

```
544 Объявляет — EImplicitObjectType ImplicitType = InOutImplicit->GetType();
545 Цикл с условием — while (true)
547   Если (ImplicitType == ImplicitObjectType::Transformed)
549     Объявляет — FImplicitTransformed& Transformed = InOutImplicit->GetObjectChecked<FImplicitTransformed>();
550     Вызывает Func(Transformed)
551     Записывает в InOutImplicit значение Transformed.MObject.GetReference()
552     Записывает в ImplicitType значение InOutImplicit->GetType()
553     Переходит к следующей итерации — continue;
555   Иначе
555     Если (Chaos::IsInstanced(ImplicitType))
557       Объявляет — FImplicitObjectInstanced* Instanced = InOutImplicit->AsAChecked<FImplicitObjectInstanced>();
558       Вызывает Func(*Instanced)
559       Записывает в InOutImplicit значение Instanced->GetInnerObjectInternal()
560       Записывает в ImplicitType значение InOutImplicit->GetType()
561       Переходит к следующей итерации — continue;
563     Иначе
563       Если (Chaos::IsScaled(ImplicitType))
565         Объявляет — FImplicitObjectScaled* Scaled = InOutImplicit->AsAChecked<FImplicitObjectScaled>();
566         Вызывает Func(*Scaled)
567         Записывает в InOutImplicit значение Scaled->GetInnerObjectInternal()
568         Записывает в ImplicitType значение InOutImplicit->GetType()
569         Переходит к следующей итерации — continue;
571   Выходит из ближайшего цикла или switch — break;
573 Возвращает ImplicitType
```

<a id="sym-224925"></a>

## Chaos::Rigids::Async::FShapeInstanceView::Num

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 10 · function

```
int32 Chaos::Rigids::Async::FShapeInstanceView::Num() const
```

Возвращает результат Ids.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Ids.Num()
```

<a id="sym-224926"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::FShapeInstanceContainerAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 15 · function

```
Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::FShapeInstanceContainerAsyncGT()
```

AST · строки 15–19

```
16 Инициализирует — : Pool(10) , Registry(10)
18 Пустое тело функции.
```

<a id="sym-224927"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Allocate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 21 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Allocate(const FRigidSceneId InSceneId)
```

AST · строки 21–27

```
23 Объявляет — FRigidShapeInstanceAsync* Result = Pool.Alloc();
24 Объявляет — const FRigidObjectId Id = Registry.AddObject(Result);
25 Записывает в Result->Handle значение UE::Physics::FRigidShapeInstanceHandle(InSceneId, Id)
26 Возвращает Result
```

<a id="sym-224928"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Free

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 29 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Free(FRigidShapeInstanceAsync * InInstance)
```

AST · строки 29–33

```
31 Вызывает Registry.RemoveObjectChecked(InInstance->Handle.GetId(), InInstance)
32 Вызывает Pool.Free(InInstance)
```

<a id="sym-224929"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Find

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 35 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Find(const FRigidObjectId & InId) const
```

Возвращает результат Registry.FindObject с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Registry.FindObject(InId)
```

<a id="sym-224930"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Add

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 40 · function

```
int32 Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Add(FRigidShapeInstanceAsync & InInstance,FShapeInstanceView & InOutView)
```

AST · строки 40–46

```
42 Вызывает UE_RIGIDPHYSICS_CHECK(InInstance.bAttachedToBody == false)
43 Записывает в InInstance.bAttachedToBody значение true
44 Вызывает InOutView.Ids.Add(InInstance.Handle.GetId())
45 Возвращает InOutView.Ids.Num() - 1
```

<a id="sym-224931"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Remove

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 48 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Remove(FRigidShapeInstanceAsync & InInstance,FShapeInstanceView & InOutView)
```

AST · строки 48–53

```
50 Вызывает UE_RIGIDPHYSICS_CHECK(InInstance.bAttachedToBody == true)
51 Записывает в InInstance.bAttachedToBody значение false
52 Вызывает InOutView.Ids.Remove(InInstance.Handle.GetId())
```

<a id="sym-224932"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Get

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 55 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Get(const FShapeInstanceView & InView,const int32 InIndex) const
```

AST · строки 55–60

```
57 Объявляет — const bool bIsValidIndex = InView.Ids.IsValidIndex(InIndex);
58 Вызывает ensure(bIsValidIndex)
59 Возвращает bIsValidIndex ? Find(InView.Ids[InIndex]) : nullptr
```

<a id="sym-224933"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Free

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 62 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncGT::Free(FShapeInstanceView & InView)
```

AST · строки 62–71

```
64 Цикл — for (int32 I = 0; I < InView.Num(); ++I)
66   Объявляет — FRigidShapeInstanceAsync* ShapeInstance = Find(InView.Ids[I]);
67   Вызывает UE_RIGIDPHYSICS_CHECK(ShapeInstance)
68   Вызывает Free(ShapeInstance)
70 Вызывает InView.Ids.Reset()
```

<a id="sym-224934"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::FShapeInstanceContainerAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 73 · function

```
Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::FShapeInstanceContainerAsyncPT()
```

AST · строки 73–76

```
74 Инициализирует — : Pool(10)
75 Пустое тело функции.
```

<a id="sym-224935"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Allocate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 78 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Allocate(const FRigidShapeInstanceHandle & InHandle)
```

AST · строки 78–95

```
80 Вызывает UE_RIGIDPHYSICS_CHECK(InHandle.GetId().IsValid())
82 Объявляет — FRigidShapeInstanceAsync* Result = Pool.Alloc();
83 Записывает в Result->Handle значение InHandle
85 Объявляет — const FRigidObjectId& Id = InHandle.GetId();
86 Объявляет — const int32 ArrayIndex = Id.GetArrayIndex();
87 Вызывает Registry.SetNum(ArrayIndex + 1)
88 Объявляет — FRegistryItem& Item = Registry[ArrayIndex];
90 Вызывает UE_RIGIDPHYSICS_CHECK(Item.Object == nullptr)
91 Записывает в Item.Object значение Result
92 Записывает в Item.Epoch значение Id.GetEpoch()
94 Возвращает Result
```

<a id="sym-224936"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Free

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 97 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Free(FRigidShapeInstanceAsync * InInstance)
```

AST · строки 97–110

```
99 Объявляет — const FRigidShapeInstanceHandle& Handle = InInstance->Handle;
100 Объявляет — const FRigidObjectId& Id = Handle.GetId();
101 Объявляет — const int32 ArrayIndex = Id.GetArrayIndex();
103 Вызывает UE_RIGIDPHYSICS_CHECK(Registry.IsValidIndex(ArrayIndex))
104 Объявляет — FRegistryItem& Item = Registry[ArrayIndex];
105 Вызывает UE_RIGIDPHYSICS_CHECK(Item.Object == InInstance)
106 Вызывает UE_RIGIDPHYSICS_CHECK(Item.Epoch == Id.GetEpoch())
107 Записывает в Item значение FRegistryItem()
109 Вызывает Pool.Free(InInstance)
```

<a id="sym-224937"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Find

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 112 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Find(const FRigidObjectId & InId) const
```

AST · строки 112–124

```
114 Объявляет — const int32 ArrayIndex = InId.GetArrayIndex();
115 Если (Registry.IsValidIndex(ArrayIndex))
117   Объявляет — const FRegistryItem& Item = Registry[ArrayIndex];
118   Если (Item.Epoch == InId.GetEpoch())
120     Возвращает Item.Object
123 Возвращает nullptr
```

<a id="sym-224938"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Add

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 126 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Add(FRigidShapeInstanceAsync & InInstance,const int32 InShapeIndex,FShapeInstanceView & InOutView)
```

AST · строки 126–133

```
129 Вызывает UE_RIGIDPHYSICS_CHECK(InOutView.Num() == InShapeIndex)
130 Вызывает UE_RIGIDPHYSICS_CHECK(InInstance.bAttachedToBody == false)
131 Записывает в InInstance.bAttachedToBody значение true
132 Вызывает InOutView.Ids.Add(InInstance.Handle.GetId())
```

<a id="sym-224939"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Remove

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 135 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Remove(FRigidShapeInstanceAsync & InInstance,FShapeInstanceView & InOutView)
```

AST · строки 135–140

```
137 Вызывает UE_RIGIDPHYSICS_CHECK(InInstance.bAttachedToBody == true)
138 Записывает в InInstance.bAttachedToBody значение false
139 Вызывает InOutView.Ids.Remove(InInstance.Handle.GetId())
```

<a id="sym-224940"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Get

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 142 · function

```
FRigidShapeInstanceAsync * Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Get(const FShapeInstanceView & InView,const int32 InIndex) const
```

AST · строки 142–147

```
144 Объявляет — const bool bIsValidIndex = InView.Ids.IsValidIndex(InIndex);
145 Вызывает ensure(bIsValidIndex)
146 Возвращает bIsValidIndex ? Find(InView.Ids[InIndex]) : nullptr
```

<a id="sym-224941"></a>

## Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Free

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Private/ChaosRigidPhysicsAsync/ShapeInstanceContainerAsync.cpp, строка 149 · function

```
void Chaos::Rigids::Async::FShapeInstanceContainerAsyncPT::Free(FShapeInstanceView & InView)
```

AST · строки 149–158

```
151 Цикл — for (int32 I = 0; I < InView.Num(); ++I)
153   Объявляет — FRigidShapeInstanceAsync* ShapeInstance = Find(InView.Ids[I]);
154   Вызывает check(ShapeInstance)
155   Вызывает Free(ShapeInstance)
157 Вызывает InView.Ids.Reset()
```

<a id="sym-224942"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::FJointConstraint6DOFAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 25 · prototype

```
UE_INTERNAL Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::FJointConstraint6DOFAsyncGT(FRigidSceneAsyncGT * InScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-224943"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::~FJointConstraint6DOFAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 26 · prototype

```
UE_INTERNAL Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::~FJointConstraint6DOFAsyncGT()
```

Реализация для этой записи пока не установлена.

<a id="sym-224944"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 28 · prototype

```
UE_INTERNAL FJointConstraintHandle Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224945"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::Activate

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 30 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::Activate()
```

Реализация для этой записи пока не установлена.

<a id="sym-224946"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetBodies

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 31 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetBodies(IRigidBody * Body0,IRigidBody * Body1)
```

Реализация для этой записи пока не установлена.

<a id="sym-224947"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetJointTransforms

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 32 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetJointTransforms(const FTransform3d & InTransform0,const FTransform3d & InTransform1)
```

Реализация для этой записи пока не установлена.

<a id="sym-224948"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 34 · prototype

```
UE_INTERNAL double Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearLimit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224949"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 35 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearLimit(const double InLinearLimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-224950"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 37 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesX() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224951"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 38 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesX(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224952"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 40 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224953"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 41 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesY(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224954"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 43 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetLinearMotionTypesZ() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224955"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 44 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearMotionTypesZ(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224956"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 46 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesX(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224957"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 47 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesY(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224958"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 48 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularMotionTypesZ(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224959"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularLimits

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 50 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularLimits(const FVector3d & InAngularLimits)
```

Реализация для этой записи пока не установлена.

<a id="sym-224960"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetCollisionEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 52 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetCollisionEnabled(const bool bCollisionEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224961"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 53 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionEnabled(const bool bProjectionEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224962"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetMassConditioningEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 54 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetMassConditioningEnabled(const bool bMassConditioningEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224963"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetUseLinearSolver

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 55 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetUseLinearSolver(const bool bUseLinearSolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-224964"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 57 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearLimitsEnabled(const bool bSoftLinearLimitsEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224965"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 58 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistLimitsEnabled(const bool bSoftTwistLimitsEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224966"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingLimitsEnabled

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 59 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingLimitsEnabled(const bool bSoftSwingLimitsEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-224967"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 61 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearStiffness(const double InSoftLinearStiffness)
```

Реализация для этой записи пока не установлена.

<a id="sym-224968"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 62 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftLinearDamping(const double InSoftLinearDamping)
```

Реализация для этой записи пока не установлена.

<a id="sym-224969"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 63 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistStiffness(const double InSoftTwistStiffness)
```

Реализация для этой записи пока не установлена.

<a id="sym-224970"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 64 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftTwistDamping(const double InSoftTwistDamping)
```

Реализация для этой записи пока не установлена.

<a id="sym-224971"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 65 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingStiffness(const double InSoftSwingStiffness)
```

Реализация для этой записи пока не установлена.

<a id="sym-224972"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 66 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSoftSwingDamping(const double InSoftSwingDamping)
```

Реализация для этой записи пока не установлена.

<a id="sym-224973"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearAlpha

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 68 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearAlpha(const double InProjectionLinearAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-224974"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularAlpha

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 69 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularAlpha(const double InProjectionAngularAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-224975"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearTolerance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 70 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionLinearTolerance(const double InProjectionLinearTolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-224976"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularTolerance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 71 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetProjectionAngularTolerance(const double InProjectionAngularTolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-224977"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 73 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearContactDistance(const double InLinearContactDistance)
```

Реализация для этой записи пока не установлена.

<a id="sym-224978"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetTwistContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 74 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetTwistContactDistance(const double InTwistContactDistance)
```

Реализация для этой записи пока не установлена.

<a id="sym-224979"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSwingContactDistance

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 75 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetSwingContactDistance(const double InSwingContactDistance)
```

Реализация для этой записи пока не установлена.

<a id="sym-224980"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 77 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveStiffness(const FVector3d & InAngularDriveStiffness)
```

Реализация для этой записи пока не установлена.

<a id="sym-224981"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 78 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetAngularDriveDamping(const FVector3d & InAngularDriveDamping)
```

Реализация для этой записи пока не установлена.

<a id="sym-224982"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveStiffness

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 79 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveStiffness(const FVector3d & InLinearDriveStiffness)
```

Реализация для этой записи пока не установлена.

<a id="sym-224983"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveDamping

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 80 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetLinearDriveDamping(const FVector3d & InLinearDriveDamping)
```

Реализация для этой записи пока не установлена.

<a id="sym-224984"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetId

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 82 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::SetId(const FRigidObjectId & InId)
```

Реализация для этой записи пока не установлена.

<a id="sym-224985"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 83 · prototype

```
UE_INTERNAL Chaos::FJointConstraint * Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint()
```

Реализация для этой записи пока не установлена.

<a id="sym-224986"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 84 · prototype

```
UE_INTERNAL const Chaos::FJointConstraint * Chaos::Rigids::Async::FJointConstraint6DOFAsyncGT::GetJointConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224987"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::FJointConstraint6DOFAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 99 · prototype

```
UE_INTERNAL Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::FJointConstraint6DOFAsyncPT(const FJointConstraintHandle & InHandle,FRigidSceneAsyncPT * InScene,Chaos::FJointConstraint * InConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-224988"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::~FJointConstraint6DOFAsyncPT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 100 · prototype

```
UE_INTERNAL Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::~FJointConstraint6DOFAsyncPT()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-224989"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 102 · prototype

```
UE_INTERNAL FJointConstraintHandle Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224990"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 104 · prototype

```
UE_INTERNAL double Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearLimit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224991"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearLimit

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 105 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearLimit(const double InLinearLimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-224992"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 107 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesX() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224993"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesX

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 108 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesX(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224994"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 110 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224995"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesY

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 111 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesY(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224996"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 113 · prototype

```
UE_INTERNAL EJointMotionType Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::GetLinearMotionTypesZ() const
```

Реализация для этой записи пока не установлена.

<a id="sym-224997"></a>

## Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesZ

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/JointConstraint6DOFAsync.h, строка 114 · prototype

```
UE_INTERNAL void Chaos::Rigids::Async::FJointConstraint6DOFAsyncPT::SetLinearMotionTypesZ(const EJointMotionType InMotionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224998"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::FRigidBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/RigidBodyAsync.h, строка 39 · prototype

```
UE_INTERNAL Chaos::Rigids::Async::FRigidBodyAsyncGT::FRigidBodyAsyncGT(FRigidSceneAsyncGT * InScene,const UE::Physics::FRigidDebugName & InName,UE::Physics::ERigidMovementType InMovementType)
```

Реализация для этой записи пока не установлена.

<a id="sym-224999"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::~FRigidBodyAsyncGT

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/RigidBodyAsync.h, строка 41 · prototype

```
Chaos::Rigids::Async::FRigidBodyAsyncGT::~FRigidBodyAsyncGT()
```

[Разбор связанной реализации](symbols-0225.md#sym-224677)

<a id="sym-225000"></a>

## Chaos::Rigids::Async::FRigidBodyAsyncGT::GetHandle

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/Public/ChaosRigidPhysicsAsync/RigidBodyAsync.h, строка 46 · prototype

```
UE_INTERNAL UE::Physics::FRigidBodyHandle Chaos::Rigids::Async::FRigidBodyAsyncGT::GetHandle() const
```

Комментарий исходника

```

Begin IRigidBody
```

