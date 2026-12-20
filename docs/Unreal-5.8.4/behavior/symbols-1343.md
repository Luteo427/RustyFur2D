# Записи 1342001–1343000

[По модулям](README.md) · [Предыдущий том](symbols-1342.md) · [Следующий том](symbols-1344.md)

<a id="sym-1342001"></a>

## FDynamicEmitterDataBase::FDynamicEmitterDataBase

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 4002 · function

```
FDynamicEmitterDataBase::FDynamicEmitterDataBase(const UParticleModuleRequired * RequiredModule)
```

AST · строки 4002–4006

```
4003 Инициализирует — : bSelected(false) , EmitterIndex(INDEX_NONE)
4005 Пустое тело функции.
```

<a id="sym-1342002"></a>

## FDynamicSpriteEmitterReplayDataBase::FDynamicSpriteEmitterReplayDataBase

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 4008 · function

```
FDynamicSpriteEmitterReplayDataBase::FDynamicSpriteEmitterReplayDataBase()
```

AST · строки 4008–4035

```
4009 Инициализирует — : MaterialInterface(nullptr) , RequiredModule(nullptr) , NormalsSphereCenter(FVector::ZeroVector) , NormalsCylinderDirection(FVector::ZeroVector) , InvDeltaSeconds(0.0f) , MaxDrawCount(0) , OrbitModuleOffset(0) , DynamicParameterDataOffset(0) , LightDataOffset(0) , LightVolumetricScatteringIntensity(0) , CameraPayloadOffset(0) , SubUVDataOffset(0) , SubImages_Horizontal(1) , SubImages_Vertical(1) , bUseLocalSpace(false) , bLockAxis(false) , ScreenAlignment(0) , LockAxisFlag(0) , EmitterRenderMode(0) , EmitterNormalsMode(0) , PivotOffset(-0.5f, -0.5f) , bUseVelocityForMotionBlur(false) , bRemoveHMDRoll(false) , MinFacingCameraBlendDistance(0.f) , MaxFacingCameraBlendDistance(0.f)
4034 Пустое тело функции.
```

<a id="sym-1342003"></a>

## FDynamicSpriteEmitterReplayDataBase::~FDynamicSpriteEmitterReplayDataBase

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 4038 · function

```
FDynamicSpriteEmitterReplayDataBase::~FDynamicSpriteEmitterReplayDataBase()
```

AST · строки 4038–4041

```
4040 Операция — delete RequiredModule
```

<a id="sym-1342004"></a>

## FDynamicSpriteEmitterReplayDataBase::Serialize

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 4044 · function

```
void FDynamicSpriteEmitterReplayDataBase::Serialize(FArchive & Ar)
```

AST · строки 4044–4077

```
4047 Вызывает FDynamicEmitterReplayDataBase::Serialize( Ar )
4049 Операция — Ar << ScreenAlignment
4050 Операция — Ar << bUseLocalSpace
4051 Операция — Ar << bLockAxis
4052 Операция — Ar << LockAxisFlag
4053 Операция — Ar << MaxDrawCount
4055 Объявляет — int32 EmitterRenderModeInt = EmitterRenderMode;
4056 Операция — Ar << EmitterRenderModeInt
4057 Записывает в EmitterRenderMode значение EmitterRenderModeInt
4059 Операция — Ar << OrbitModuleOffset
4060 Операция — Ar << DynamicParameterDataOffset
4061 Операция — Ar << LightDataOffset
4062 Операция — Ar << LightVolumetricScatteringIntensity
4063 Операция — Ar << CameraPayloadOffset
4065 Операция — Ar << EmitterNormalsMode
4066 Операция — Ar << NormalsSphereCenter
4067 Операция — Ar << NormalsCylinderDirection
4069 Операция — Ar << MaterialInterface
4071 Операция — Ar << PivotOffset
4073 Операция — Ar << bUseVelocityForMotionBlur
4074 Операция — Ar << bRemoveHMDRoll
4075 Операция — Ar << MinFacingCameraBlendDistance
4076 Операция — Ar << MaxFacingCameraBlendDistance
```

<a id="sym-1342005"></a>

## AParticleEventManager::AParticleEventManager

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 13 · function

```
AParticleEventManager::AParticleEventManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает SetCanBeDamaged(false)
17 Записывает в bReplayRewindable значение true
```

<a id="sym-1342006"></a>

## AParticleEventManager::EndPlay

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 20 · function

```
void AParticleEventManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 20–33

```
22 Вызывает Super::EndPlay(EndPlayReason)
23 Если (EndPlayReason == EEndPlayReason::Destroyed)
25   Если (UWorld* World = GetWorld())
27     Если (World->MyParticleEventManager == this)
29       Записывает в World->MyParticleEventManager значение nullptr
```

<a id="sym-1342007"></a>

## AParticleEventManager::HandleParticleSpawnEvents

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 35 · function

```
void AParticleEventManager::HandleParticleSpawnEvents(UParticleSystemComponent * Component,const TArray<FParticleEventSpawnData> & SpawnEvents)
```

AST · строки 35–47

```
37 Объявляет — AEmitter* Emitter = Cast<AEmitter>(Component->GetOwner());
38 Цикл — for (int32 EventIndex = 0; EventIndex < SpawnEvents.Num(); ++EventIndex)
40   Объявляет — const FParticleEventSpawnData& SpawnEvent = SpawnEvents[EventIndex];
41   Вызывает Component->OnParticleSpawn.Broadcast(SpawnEvent.EventName, SpawnEvent.EmitterTime, SpawnEvent.Location, SpawnEvent.Velocity)
42   Если (Emitter)
44     Вызывает Emitter->OnParticleSpawn.Broadcast(SpawnEvent.EventName, SpawnEvent.EmitterTime, SpawnEvent.Location, SpawnEvent.Velocity)
```

<a id="sym-1342008"></a>

## AParticleEventManager::HandleParticleDeathEvents

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 49 · function

```
void AParticleEventManager::HandleParticleDeathEvents(UParticleSystemComponent * Component,const TArray<FParticleEventDeathData> & DeathEvents)
```

AST · строки 49–61

```
51 Объявляет — AEmitter* Emitter = Cast<AEmitter>(Component->GetOwner());
52 Цикл — for (int32 EventIndex = 0; EventIndex < DeathEvents.Num(); ++EventIndex)
54   Объявляет — const FParticleEventDeathData& DeathEvent = DeathEvents[EventIndex];
55   Вызывает Component->OnParticleDeath.Broadcast(DeathEvent.EventName, DeathEvent.EmitterTime, DeathEvent.ParticleTime, DeathEvent.Location, DeathEvent.Velocity, DeathEvent.Direction)
56   Если (Emitter)
58     Вызывает Emitter->OnParticleDeath.Broadcast(DeathEvent.EventName, DeathEvent.EmitterTime, DeathEvent.ParticleTime, DeathEvent.Location, DeathEvent.Velocity, DeathEvent.Direction)
```

<a id="sym-1342009"></a>

## AParticleEventManager::HandleParticleCollisionEvents

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 63 · function

```
void AParticleEventManager::HandleParticleCollisionEvents(UParticleSystemComponent * Component,const TArray<FParticleEventCollideData> & CollisionEvents)
```

AST · строки 63–75

```
65 Объявляет — AEmitter* Emitter = Cast<AEmitter>(Component->GetOwner());
66 Цикл — for (int32 EventIndex = 0; EventIndex < CollisionEvents.Num(); ++EventIndex)
68   Объявляет — const FParticleEventCollideData& CollisionEvent = CollisionEvents[EventIndex];
69   Вызывает Component->OnParticleCollide.Broadcast(CollisionEvent.EventName, CollisionEvent.EmitterTime, CollisionEvent.ParticleTime, CollisionEvent.Location, CollisionEvent.Velocity, CollisionEvent.Direction, CollisionEvent.Normal, CollisionEvent.BoneName, CollisionEvent.PhysMat)
70   Если (Emitter)
72     Вызывает Emitter->OnParticleCollide.Broadcast(CollisionEvent.EventName, CollisionEvent.EmitterTime, CollisionEvent.ParticleTime, CollisionEvent.Location, CollisionEvent.Velocity, CollisionEvent.Direction, CollisionEvent.Normal, CollisionEvent.BoneName, CollisionEvent.PhysMat)
```

<a id="sym-1342010"></a>

## AParticleEventManager::HandleParticleBurstEvents

Source/Runtime/Engine/Private/Particles/ParticleEventManager.cpp, строка 77 · function

```
void AParticleEventManager::HandleParticleBurstEvents(UParticleSystemComponent * Component,const TArray<FParticleEventBurstData> & BurstEvents)
```

AST · строки 77–89

```
79 Объявляет — AEmitter* Emitter = Cast<AEmitter>(Component->GetOwner());
80 Цикл — for (int32 EventIndex = 0; EventIndex < BurstEvents.Num(); ++EventIndex)
82   Объявляет — const FParticleEventBurstData& BurstEvent = BurstEvents[EventIndex];
83   Вызывает Component->OnParticleBurst.Broadcast(BurstEvent.EventName, BurstEvent.EmitterTime, BurstEvent.ParticleCount)
84   Если (Emitter)
86     Вызывает Emitter->OnParticleBurst.Broadcast(BurstEvent.EventName, BurstEvent.EmitterTime, BurstEvent.ParticleCount)
```

<a id="sym-1342011"></a>

## FParticleTileAllocator::FParticleTileAllocator

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 147 · function

```
FParticleTileAllocator::FParticleTileAllocator()
```

AST · строки 147–152

```
148 Инициализирует — : bDirtyAlloc(false)
150 Записывает в InitialTileCount значение 0
151 Записывает в bAllowResizing значение false
```

<a id="sym-1342012"></a>

## FParticleTileAllocator::Init

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 158 · function

```
void FParticleTileAllocator::Init(bool bAllowTileResizing,uint32 TileCount,uint32 InMaxTileCount)
```

AST · строки 158–173

```
161 Записывает в bAllowResizing значение bAllowTileResizing
162 Записывает в InitialTileCount значение TileCount
163 Записывает в MaxTileCount значение InMaxTileCount
165 Вызывает FreeTiles.AddUninitialized(InitialTileCount)
167 Цикл — for (uint32 TileIndex = 0; TileIndex < InitialTileCount; ++TileIndex)
169   Записывает в FreeTiles[TileIndex] значение InitialTileCount - TileIndex - 1
172 Записывает в ResizeTileAllocCount значение 0
```

<a id="sym-1342013"></a>

## FParticleTileAllocator::Resize

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 186 · function

```
bool FParticleTileAllocator::Resize()
```

AST · строки 186–211

```
188 Вызывает check(bAllowResizing)
190 Объявляет — static uint32 MaxMortonIndex = 65535;
191 Объявляет — uint32 OldTileCount = InitialTileCount * FMath::Pow(4, (float)ResizeTileAllocCount);
192 Объявляет — uint32 ResizedTileCount = OldTileCount * 4;
196 Если (ResizedTileCount <= MaxTileCount && ResizedTileCount <= MaxMortonIndex)
198   Вызывает FreeTiles.AddUninitialized(ResizedTileCount - OldTileCount)
200   Цикл — for (uint32 TileIndex = 0; TileIndex < (ResizedTileCount - OldTileCount); ++TileIndex)
202     Записывает в FreeTiles[TileIndex] значение ResizedTileCount - TileIndex - 1
205   Записывает в bDirtyAlloc значение true
206   Операция — ResizeTileAllocCount++
207   Возвращает true
210 Возвращает false
```

<a id="sym-1342014"></a>

## FParticleTileAllocator::Allocate

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 217 · function

```
uint32 FParticleTileAllocator::Allocate()
```

AST · строки 217–231

```
219 Объявляет — FScopeLock Lock(&CriticalSection);
220 Если (FreeTiles.Num() > 0)
222   Возвращает FreeTiles.Pop()
225 Если (bAllowResizing && Resize())
227   Возвращает FreeTiles.Pop()
230 Возвращает INDEX_NONE
```

<a id="sym-1342015"></a>

## FParticleTileAllocator::Free

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 237 · function

```
void FParticleTileAllocator::Free(int32 TileIndex)
```

AST · строки 237–243

```
239 Объявляет — FScopeLock Lock(&CriticalSection);
240 Вызывает check( TileIndex < GetAllocatedTileCount())
241 Вызывает check( FreeTiles.Num() < GetAllocatedTileCount())
242 Вызывает FreeTiles.Add(TileIndex)
```

<a id="sym-1342016"></a>

## FParticleTileAllocator::GetFreeTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 248 · function

```
int32 FParticleTileAllocator::GetFreeTileCount() const
```

AST · строки 248–252

```
250 Объявляет — FScopeLock Lock(&CriticalSection);
251 Возвращает FreeTiles.Num()
```

<a id="sym-1342017"></a>

## FParticleTileAllocator::GetResizeFactor

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 257 · function

```
int32 FParticleTileAllocator::GetResizeFactor() const
```

AST · строки 257–261

```
259 Объявляет — FScopeLock Lock(&CriticalSection);
260 Возвращает FMath::Pow(2, (float)ResizeTileAllocCount)
```

<a id="sym-1342018"></a>

## FParticleTileAllocator::GetAllocatedTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 266 · function

```
int32 FParticleTileAllocator::GetAllocatedTileCount() const
```

AST · строки 266–270

```
268 Объявляет — FScopeLock Lock(&CriticalSection);
269 Возвращает InitialTileCount * FMath::Pow(4, (float)ResizeTileAllocCount)
```

<a id="sym-1342019"></a>

## FParticleTileAllocator::SupportResizingTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 275 · function

```
bool FParticleTileAllocator::SupportResizingTiles() const
```

AST · строки 275–278

```
277 Возвращает bAllowResizing
```

<a id="sym-1342020"></a>

## FParticleStateTextures::GetParticlePositionFormat

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 339 · function

```
EPixelFormat FParticleStateTextures::GetParticlePositionFormat()
```

AST · строки 339–342

```
341 Возвращает PF_A32B32G32R32F
```

<a id="sym-1342021"></a>

## FParticleStateTextures::GetParticleVelocityFormat

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 344 · function

```
EPixelFormat FParticleStateTextures::GetParticleVelocityFormat()
```

AST · строки 344–347

```
346 Возвращает PF_FloatRGBA
```

<a id="sym-1342022"></a>

## FParticleStateTextures::CreateStateTextureRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 349 · function

```
FTextureRHIRef FParticleStateTextures::CreateStateTextureRHI(FRHICommandListBase & RHICmdList,const TCHAR * Name,EPixelFormat PixelFormat)
```

AST · строки 349–360

```
351 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(Name) .SetExtent(RenderTargetSize.X, RenderTargetSize.Y) .SetFormat(PixelFormat) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::RTV);
359 Возвращает RHICmdList.CreateTexture(Desc)
```

<a id="sym-1342023"></a>

## FParticleStateTextures::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 365 · function

```
void FParticleStateTextures::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 365–391

```
368 Вызывает check( !IsValidRef( PositionTextureRHI ) )
369 Записывает в PositionTextureRHI значение CreateStateTextureRHI(RHICmdList, ParticlePositionTextureName, GetParticlePositionFormat())
372 Вызывает check(!IsValidRef(VelocityTextureRHI))
373 Записывает в VelocityTextureRHI значение CreateStateTextureRHI(RHICmdList, ParticleVelocityTextureName, GetParticleVelocityFormat())
376 Объявляет — FName PositionTextureName(ParticlePositionTextureName, ParticleStateIndex + 1);
377 Объявляет — FName VelocityTextureName(ParticleVelocityTextureName, ParticleStateIndex + 1);
378 Вызывает PositionTextureRHI->SetName(PositionTextureName)
379 Вызывает VelocityTextureRHI->SetName(VelocityTextureName)
380 Вызывает RHICmdList.BindDebugLabelName(PositionTextureRHI, ParticlePositionTextureName)
381 Вызывает RHICmdList.BindDebugLabelName(VelocityTextureRHI, ParticleVelocityTextureName)
384 Вызывает ClearRenderTarget(RHICmdList.GetAsImmediate(), PositionTextureRHI)
385 Вызывает ClearRenderTarget(RHICmdList.GetAsImmediate(), VelocityTextureRHI)
386 Вызывает RHICmdList.GetAsImmediate().Transition({ FRHITransitionInfo(PositionTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(VelocityTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask) })
390 Записывает в bTexturesCleared значение true
```

<a id="sym-1342024"></a>

## FParticleStateTextures::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 396 · function

```
void FParticleStateTextures::ReleaseRHI()
```

AST · строки 396–400

```
398 Вызывает PositionTextureRHI.SafeRelease()
399 Вызывает VelocityTextureRHI.SafeRelease()
```

<a id="sym-1342025"></a>

## FParticleStateTextures::ResizeRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 405 · function

```
void FParticleStateTextures::ResizeRHI(FRHICommandListImmediate & RHICmdList,int32 SizeX,int32 SizeY)
```

AST · строки 405–448

```
407 Записывает в RenderTargetSize.X значение SizeX
408 Записывает в RenderTargetSize.Y значение SizeY
411 Объявляет — FTextureRHIRef NewPositionTextureRHI = CreateStateTextureRHI(RHICmdList, ParticlePositionTextureName, GetParticlePositionFormat());
412 Объявляет — FTextureRHIRef NewVelocityTextureRHI = CreateStateTextureRHI(RHICmdList, ParticleVelocityTextureName, GetParticleVelocityFormat());
414 Если (bTexturesCleared)
417   Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All())
419   Объявляет — FRHITexture* NewRenderTargets[] = { NewPositionTextureRHI, NewVelocityTextureRHI };
420   Объявляет — FRHIRenderPassInfo RenderPassInfo(UE_ARRAY_COUNT(NewRenderTargets), NewRenderTargets, ERenderTargetActions::Clear_Store);
421   Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("GPUParticlesClearStateTextures"))
422   Вызывает RHICmdList.EndRenderPass()
425   Вызывает RHICmdList.Transition({ FRHITransitionInfo(NewPositionTextureRHI, ERHIAccess::RTV, ERHIAccess::CopyDest), FRHITransitionInfo(PositionTextureRHI, ERHIAccess::SRVMask, ERHIAccess::CopySrc), FRHITransitionInfo(NewVelocityTextureRHI, ERHIAccess::RTV, ERHIAccess::CopyDest), FRHITransitionInfo(VelocityTextureRHI, ERHIAccess::SRVMask, ERHIAccess::CopySrc) })
431   Объявляет — FRHICopyTextureInfo CopyTextureInfo;
432   Записывает в CopyTextureInfo.Size значение FIntVector(PositionTextureRHI->GetSizeX(), PositionTextureRHI->GetSizeY(), 0)
434   Вызывает RHICmdList.CopyTexture(PositionTextureRHI, NewPositionTextureRHI, CopyTextureInfo)
435   Вызывает RHICmdList.CopyTexture(VelocityTextureRHI, NewVelocityTextureRHI, CopyTextureInfo)
437   Вызывает RHICmdList.Transition({ FRHITransitionInfo(NewPositionTextureRHI, ERHIAccess::CopyDest, ERHIAccess::SRVMask), FRHITransitionInfo(NewVelocityTextureRHI, ERHIAccess::CopyDest, ERHIAccess::SRVMask) })
443 Вызывает ReleaseRHI()
446 Записывает в PositionTextureRHI значение NewPositionTextureRHI
447 Записывает в VelocityTextureRHI значение NewVelocityTextureRHI
```

<a id="sym-1342026"></a>

## FParticleAttributesTexture::CreateAttributesTextureRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 465 · function

```
FTextureRHIRef FParticleAttributesTexture::CreateAttributesTextureRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 465–476

```
467 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(ParticleAttributeTextureName) .SetExtent(RenderTargetSize.X, RenderTargetSize.Y) .SetFormat(PF_B8G8R8A8) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::NoFastClear) .SetInitialState(ERHIAccess::RTV);
475 Возвращает RHICmdList.CreateTexture(Desc)
```

<a id="sym-1342027"></a>

## FParticleAttributesTexture::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 481 · function

```
void FParticleAttributesTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 481–487

```
483 Записывает в TextureRHI значение CreateAttributesTextureRHI(RHICmdList)
485 Вызывает ClearRenderTarget(RHICmdList.GetAsImmediate(), TextureRHI)
486 Вызывает RHICmdList.GetAsImmediate().Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-1342028"></a>

## FParticleAttributesTexture::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 492 · function

```
void FParticleAttributesTexture::ReleaseRHI()
```

Передаёт управление TextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-1342029"></a>

## FParticleAttributesTexture::ResizeRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 500 · function

```
void FParticleAttributesTexture::ResizeRHI(FRHICommandListImmediate & RHICmdList,int32 SizeX,int32 SizeY)
```

AST · строки 500–526

```
502 Записывает в RenderTargetSize.X значение SizeX
503 Записывает в RenderTargetSize.Y значение SizeY
506 Объявляет — FTextureRHIRef NewAttributesTextureRHI = CreateAttributesTextureRHI(RHICmdList);
508 Вызывает ClearRenderTarget(RHICmdList, NewAttributesTextureRHI)
510 Вызывает RHICmdList.Transition({ FRHITransitionInfo(NewAttributesTextureRHI, ERHIAccess::RTV, ERHIAccess::CopyDest), FRHITransitionInfo(TextureRHI, ERHIAccess::SRVMask, ERHIAccess::CopySrc) })
514 Объявляет — FRHICopyTextureInfo CopyTextureInfo;
515 Записывает в CopyTextureInfo.Size значение FIntVector(TextureRHI->GetSizeX(), TextureRHI->GetSizeY(), 0)
517 Вызывает RHICmdList.CopyTexture(TextureRHI, NewAttributesTextureRHI, CopyTextureInfo)
519 Вызывает RHICmdList.Transition(FRHITransitionInfo(NewAttributesTextureRHI, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
522 Вызывает ReleaseRHI()
525 Записывает в TextureRHI значение NewAttributesTextureRHI
```

<a id="sym-1342030"></a>

## FParticleSimulationResources::Init

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 557 · function

```
void FParticleSimulationResources::Init()
```

AST · строки 557–596

```
559 Объявляет — bool bAllowTileResizing = GFXCascadeGpuSpriteAllowDynAllocs;
560 Записывает в SimulationResourcesSize.X значение bAllowTileResizing ? GParticleSimulationDynTextureSizeXY : GParticleSimulationTextureSizeX
561 Записывает в SimulationResourcesSize.Y значение bAllowTileResizing ? GParticleSimulationDynTextureSizeXY : GParticleSimulationTextureSizeY
563 Вызывает check((SimulationResourcesSize.X & (SimulationResourcesSize.X - 1)) == 0)
564 Вызывает check((SimulationResourcesSize.Y & (SimulationResourcesSize.Y - 1)) == 0)
565 Вызывает check(GParticleSimulationTileSize <= SimulationResourcesSize.X)
566 Вызывает check(GParticleSimulationTileSize <= SimulationResourcesSize.Y)
569 Записывает в ParticleSimulationTileCountX значение SimulationResourcesSize.X / GParticleSimulationTileSize
570 Записывает в ParticleSimulationTileCountY значение SimulationResourcesSize.Y / GParticleSimulationTileSize
571 Записывает в ParticleSimulationTileCount значение ParticleSimulationTileCountX * ParticleSimulationTileCountY
574 Объявляет — uint32 MaxParticleSimulationTileCount = GParticleSimulationTextureSizeX / GParticleSimulationTileSize * GParticleSimulationTextureSizeY / GParticleSimulationTileSize;
577 Вызывает TileAllocator.Init(bAllowTileResizing, ParticleSimulationTileCount, MaxParticleSimulationTileCount)
580 Записывает в StateTextures[0].ParticleStateIndex значение 0
581 Записывает в StateTextures[0].RenderTargetSize значение SimulationResourcesSize
582 Записывает в StateTextures[1].ParticleStateIndex значение 1
583 Записывает в StateTextures[1].RenderTargetSize значение SimulationResourcesSize
585 Записывает в RenderAttributesTexture.RenderTargetSize значение SimulationResourcesSize
586 Записывает в SimulationAttributesTexture.RenderTargetSize значение SimulationResourcesSize
588 Объявляет — FParticleSimulationResources* ParticleResources = this;
589 Вызывает ENQUEUE_RENDER_COMMAND(FInitParticleSimulationResourcesCommand)([ParticleResources](FRHICommandList& RHICmdList) { ParticleResources->StateTextures[0].InitResource(RHICmdList); ParticleResources->StateTextures[1].InitResource(RHICmdList); ParticleResources->RenderAttributesTexture.InitResource(RHICmdList); ParticleResources->SimulationAttributesTexture.InitResource(RHICmdList); })
```

<a id="sym-1342031"></a>

## FParticleSimulationResources::Init::__anonf233abb30402

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 590 · function

```
FParticleSimulationResources::Init::__anonf233abb30402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [ParticleResources]
591 Вызывает ParticleResources->StateTextures[0].InitResource(RHICmdList)
592 Вызывает ParticleResources->StateTextures[1].InitResource(RHICmdList)
593 Вызывает ParticleResources->RenderAttributesTexture.InitResource(RHICmdList)
594 Вызывает ParticleResources->SimulationAttributesTexture.InitResource(RHICmdList)
```

<a id="sym-1342032"></a>

## FParticleSimulationResources::Resize

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 601 · function

```
void FParticleSimulationResources::Resize(FRHICommandListImmediate & RHICmdList)
```

AST · строки 601–616

```
603 Вызывает check(IsInRenderingThread())
604 Вызывает check(TileAllocator.SupportResizingTiles())
606 Объявляет — uint32 ScaleFactor = TileAllocator.GetResizeFactor();
607 Записывает в SimulationResourcesSize.X значение GParticleSimulationDynTextureSizeXY * ScaleFactor
608 Записывает в SimulationResourcesSize.Y значение GParticleSimulationDynTextureSizeXY * ScaleFactor
611 Вызывает StateTextures[0].ResizeRHI(RHICmdList, SimulationResourcesSize.X, SimulationResourcesSize.Y)
612 Вызывает StateTextures[1].ResizeRHI(RHICmdList, SimulationResourcesSize.X, SimulationResourcesSize.Y)
614 Вызывает RenderAttributesTexture.ResizeRHI(RHICmdList, SimulationResourcesSize.X, SimulationResourcesSize.Y)
615 Вызывает SimulationAttributesTexture.ResizeRHI(RHICmdList, SimulationResourcesSize.X, SimulationResourcesSize.Y)
```

<a id="sym-1342033"></a>

## FParticleSimulationResources::Release

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 621 · function

```
void FParticleSimulationResources::Release()
```

AST · строки 621–631

```
623 Объявляет — FParticleSimulationResources* ParticleResources = this;
624 Вызывает ENQUEUE_RENDER_COMMAND(FReleaseParticleSimulationResourcesCommand)([ParticleResources](FRHICommandList& RHICmdList) { ParticleResources->StateTextures[0].ReleaseResource(); ParticleResources->StateTextures[1].ReleaseResource(); ParticleResources->RenderAttributesTexture.ReleaseResource(); ParticleResources->SimulationAttributesTexture.ReleaseResource(); })
```

<a id="sym-1342034"></a>

## FParticleSimulationResources::Release::__anonf233abb30502

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 625 · function

```
FParticleSimulationResources::Release::__anonf233abb30502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 625–630

```
624 Захват лямбды — [ParticleResources]
626 Вызывает ParticleResources->StateTextures[0].ReleaseResource()
627 Вызывает ParticleResources->StateTextures[1].ReleaseResource()
628 Вызывает ParticleResources->RenderAttributesTexture.ReleaseResource()
629 Вызывает ParticleResources->SimulationAttributesTexture.ReleaseResource()
```

<a id="sym-1342035"></a>

## FParticleSimulationResources::Destroy

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 636 · function

```
void FParticleSimulationResources::Destroy()
```

AST · строки 636–644

```
638 Объявляет — FParticleSimulationResources* ParticleResources = this;
639 Вызывает ENQUEUE_RENDER_COMMAND(FDestroyParticleSimulationResourcesCommand)( [ParticleResources](FRHICommandList& RHICmdList) { delete ParticleResources; })
```

<a id="sym-1342036"></a>

## FParticleSimulationResources::Destroy::__anonf233abb30602

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 641 · function

```
FParticleSimulationResources::Destroy::__anonf233abb30602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [ParticleResources]
642 Операция — delete ParticleResources
```

<a id="sym-1342037"></a>

## FParticleSimulationResources::GetCurrentStateTextures

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 649 · function

```
FParticleStateTextures & FParticleSimulationResources::GetCurrentStateTextures()
```

Возвращает результат индексирования StateTextures значением FrameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа StateTextures.

Границы Ctags · строки 649–652

```
651 Возвращает StateTextures[FrameIndex]
```

<a id="sym-1342038"></a>

## FParticleSimulationResources::GetPreviousStateTextures

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 657 · function

```
FParticleStateTextures & FParticleSimulationResources::GetPreviousStateTextures()
```

Границы Ctags · строки 657–660

```
659 Возвращает StateTextures[FrameIndex ^ 0x1]
```

<a id="sym-1342039"></a>

## FParticleSimulationResources::GetVisualizeStateTextures

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 662 · function

```
FParticleStateTextures & FParticleSimulationResources::GetVisualizeStateTextures()
```

Границы Ctags · строки 662–673

```
664 Объявляет — const float FixDeltaSeconds = CVarGPUParticleFixDeltaSeconds.GetValueOnRenderThread();
665 Если (FixDeltaSeconds > 0)
667   Возвращает GetPreviousStateTextures()
669 Иначе
671   Возвращает GetCurrentStateTextures()
```

<a id="sym-1342040"></a>

## FParticleSimulationResources::Update

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 678 · function

```
void FParticleSimulationResources::Update(FRHICommandListImmediate & RHICmdList)
```

AST · строки 678–689

```
680 Если (TileAllocator.SupportResizingTiles())
682   Вызывает check(IsInRenderingThread())
683   Если (TileAllocator.bDirtyAlloc)
685     Вызывает Resize(RHICmdList)
686     Записывает в TileAllocator.bDirtyAlloc значение false
```

<a id="sym-1342041"></a>

## FParticleSimulationResources::AllocateTile

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 694 · function

```
uint32 FParticleSimulationResources::AllocateTile()
```

Возвращает результат TileAllocator.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает TileAllocator.Allocate()
```

<a id="sym-1342042"></a>

## FParticleSimulationResources::FreeTile

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 702 · function

```
void FParticleSimulationResources::FreeTile(uint32 Tile)
```

Передаёт управление TileAllocator.Free с аргументами  Tile . Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает TileAllocator.Free( Tile )
```

<a id="sym-1342043"></a>

## FParticleSimulationResources::GetFreeTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 710 · function

```
int32 FParticleSimulationResources::GetFreeTileCount() const
```

Возвращает результат TileAllocator.GetFreeTileCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает TileAllocator.GetFreeTileCount()
```

<a id="sym-1342044"></a>

## FParticleSimulationResources::GetAllocatedTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 718 · function

```
int32 FParticleSimulationResources::GetAllocatedTileCount() const
```

Возвращает результат TileAllocator.GetAllocatedTileCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает TileAllocator.GetAllocatedTileCount()
```

<a id="sym-1342045"></a>

## FParticleSimulationResources::SupportTileResizing

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 726 · function

```
bool FParticleSimulationResources::SupportTileResizing() const
```

Возвращает результат TileAllocator.SupportResizingTiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–729

```
728 Возвращает TileAllocator.SupportResizingTiles()
```

<a id="sym-1342046"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 746 · prototype

```
FGPUSpriteEmitterUniformParameters, SHADER_PARAMETER(FVector4f,ColorCurve)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342047"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 772 · prototype

```
FGPUSpriteEmitterDynamicUniformParameters, SHADER_PARAMETER(FVector3f,LWCTile)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342048"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 790 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT(FGPUSpriteVertexFactoryShaderParametersVS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1342049"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::Bind

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 792 · function

```
void FGPUSpriteVertexFactoryShaderParametersVS::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 792–805

```
794 Вызывает ParticleIndices.Bind(ParameterMap, TEXT("ParticleIndices"))
795 Вызывает ParticleIndicesOffset.Bind(ParameterMap, TEXT("ParticleIndicesOffset"))
796 Вызывает TilePageScale.Bind(ParameterMap, TEXT("TilePageScale"))
797 Вызывает PositionTexture.Bind(ParameterMap, TEXT("PositionTexture"))
798 Вызывает PositionTextureSampler.Bind(ParameterMap, TEXT("PositionTextureSampler"))
799 Вызывает VelocityTexture.Bind(ParameterMap, TEXT("VelocityTexture"))
800 Вызывает VelocityTextureSampler.Bind(ParameterMap, TEXT("VelocityTextureSampler"))
801 Вызывает AttributesTexture.Bind(ParameterMap, TEXT("AttributesTexture"))
802 Вызывает AttributesTextureSampler.Bind(ParameterMap, TEXT("AttributesTextureSampler"))
803 Вызывает CurveTexture.Bind(ParameterMap, TEXT("CurveTexture"))
804 Вызывает CurveTextureSampler.Bind(ParameterMap, TEXT("CurveTextureSampler"))
```

<a id="sym-1342050"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 807 · prototype

```
void FGPUSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342072)

<a id="sym-1342051"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 819 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,ParticleIndices)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Buffer containing particle indices.
```

<a id="sym-1342052"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 821 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderParameter,ParticleIndicesOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Offset in to the particle indices buffer.
```

<a id="sym-1342053"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 823 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderParameter,TilePageScale)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Tile Page Offset when tileAllocator can dynamically resize
```

<a id="sym-1342054"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 825 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,PositionTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Texture containing positions for all particles.
```

<a id="sym-1342055"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 826 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,PositionTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1342056"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 828 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,VelocityTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Texture containing velocities for all particles.
```

<a id="sym-1342057"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 829 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,VelocityTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1342058"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 831 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,AttributesTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Texture containint attributes for all particles.
```

<a id="sym-1342059"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 832 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,AttributesTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1342060"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 834 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,CurveTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Texture containing curves from which attributes are sampled.
```

<a id="sym-1342061"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 835 · prototype

```
FGPUSpriteVertexFactoryShaderParametersVS::LAYOUT_FIELD(FShaderResourceParameter,CurveTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1342062"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 838 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGPUSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1342063"></a>

## FGPUSpriteVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 845 · prototype

```
FGPUSpriteVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT(FGPUSpriteVertexFactoryShaderParametersPS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1342064"></a>

## FGPUSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 847 · prototype

```
void FGPUSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342073)

<a id="sym-1342065"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 859 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGPUSpriteVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1342066"></a>

## FGPUSpriteVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 874 · function

```
void FGPUSpriteVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 874–882

```
876 Объявляет — FVertexDeclarationElementList Elements;
879 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f), false))
881 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1342067"></a>

## FGPUSpriteVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 887 · function

```
void FGPUSpriteVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1342068"></a>

## FGPUSpriteVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 908 · function

```
void FGPUSpriteVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

Передаёт управление GGPUSpriteVertexDeclaration.VertexDeclarationRHI->GetInitializer с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 908–911

```
910 Вызывает GGPUSpriteVertexDeclaration.VertexDeclarationRHI->GetInitializer(Elements)
```

<a id="sym-1342069"></a>

## FGPUSpriteVertexFactory::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 916 · function

```
void FGPUSpriteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 916–931

```
918 Объявляет — FVertexStream Stream;
921 Вызывает check(Streams.Num() == 0)
924 Записывает в Stream.VertexBuffer значение &GParticleTexCoordVertexBuffer
925 Записывает в Stream.Stride значение sizeof(FVector2f)
926 Записывает в Stream.Offset значение 0
927 Вызывает Streams.Add( Stream )
930 Вызывает SetDeclaration(GGPUSpriteVertexDeclaration.VertexDeclarationRHI)
```

<a id="sym-1342070"></a>

## FGPUSpriteVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 936 · function

```
bool FGPUSpriteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 936–939

```
938 Возвращает (Parameters.MaterialParameters.bIsUsedWithParticleSprites || Parameters.MaterialParameters.bIsSpecialEngineMaterial) && SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342071"></a>

## FGPUSpriteVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 944 · function

```
void FGPUSpriteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 944–951

```
946 Вызывает FParticleVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
947 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLES_PER_INSTANCE"), MAX_PARTICLES_PER_INSTANCE)
950 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_SPRITE_FACTORY"), TEXT("1"))
```

<a id="sym-1342072"></a>

## FGPUSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 953 · function

```
void FGPUSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 953–987

```
964 Объявляет — FGPUSpriteVertexFactory* GPUVF = (FGPUSpriteVertexFactory*)VertexFactory;
965 Объявляет — FRHISamplerState* SamplerStatePoint = TStaticSamplerState<SF_Point>::GetRHI();
966 Объявляет — FRHISamplerState* SamplerStateLinear = TStaticSamplerState<SF_Bilinear>::GetRHI();
967 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGPUSpriteEmitterUniformParameters>(), GPUVF->EmitterUniformBuffer)
968 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGPUSpriteEmitterDynamicUniformParameters>(), GPUVF->EmitterDynamicUniformBuffer)
970 Объявляет — const FGPUSpriteMeshDataUserData* UserData = reinterpret_cast<const FGPUSpriteMeshDataUserData*>(BatchElement.UserData);
971 Если (UserData != nullptr)
973   Вызывает ShaderBindings.Add(ParticleIndices, UserData->SortedParticleIndicesSRV)
974   Вызывает ShaderBindings.Add(ParticleIndicesOffset, UserData->SortedOffset)
976 Иначе
978   Вызывает ShaderBindings.Add(ParticleIndices, GPUVF->UnsortedParticleIndicesSRV ? GPUVF->UnsortedParticleIndicesSRV : (FRHIShaderResourceView*)GNullColorVertexBuffer.VertexBufferSRV)
979   Вызывает ShaderBindings.Add(ParticleIndicesOffset, 0)
982 Вызывает ShaderBindings.AddTexture(PositionTexture, PositionTextureSampler, SamplerStatePoint, GPUVF->PositionTextureRHI)
983 Вызывает ShaderBindings.AddTexture(VelocityTexture, VelocityTextureSampler, SamplerStatePoint, GPUVF->VelocityTextureRHI)
984 Вызывает ShaderBindings.AddTexture(AttributesTexture, AttributesTextureSampler, SamplerStatePoint, GPUVF->AttributesTextureRHI)
985 Вызывает ShaderBindings.AddTexture(CurveTexture, CurveTextureSampler, SamplerStateLinear, GParticleCurveTexture.GetCurveTexture())
986 Вызывает ShaderBindings.Add(TilePageScale, GPUVF->TilePageScale)
```

<a id="sym-1342073"></a>

## FGPUSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 989 · function

```
void FGPUSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 989–1002

```
1000 Объявляет — FGPUSpriteVertexFactory* GPUVF = (FGPUSpriteVertexFactory*)VertexFactory;
1001 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FGPUSpriteEmitterDynamicUniformParameters>(), GPUVF->EmitterDynamicUniformBuffer)
```

<a id="sym-1342074"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1004 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGPUSpriteVertexFactory,SF_Vertex,FGPUSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1342075"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1005 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FGPUSpriteVertexFactory,SF_Pixel,FGPUSpriteVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1342076"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1020 · prototype

```
FParticleSimulationParameters, SHADER_PARAMETER(FVector4f,AttributeCurve)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342077"></a>

## FParticlePerFrameSimulationParameters::FParticlePerFrameSimulationParameters

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1075 · function

```
FParticlePerFrameSimulationParameters::FParticlePerFrameSimulationParameters()
```

AST · строки 1075–1087

```
1076 Инициализирует — : PointAttractor(FVector3f::ZeroVector,0.0f) , PositionOffsetAndAttractorStrength(FVector3f::ZeroVector,0.0f) , LocalToWorldScale(1.0f, 1.0f) , DeltaSecondsInFix(0.0f) , NumIterationsInFix(0) , DeltaSecondsInVar(0.0f) , NumIterationsInVar(0) , DeltaSeconds(0.0f) , LWCTile(FVector3f::ZeroVector)
1086 Пустое тело функции.
```

<a id="sym-1342078"></a>

## FParticlePerFrameSimulationParameters::ResetDeltaSeconds

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1089 · function

```
void FParticlePerFrameSimulationParameters::ResetDeltaSeconds()
```

AST · строки 1089–1096

```
1091 Записывает в DeltaSecondsInFix значение 0.0f
1092 Записывает в NumIterationsInFix значение 0
1093 Записывает в DeltaSecondsInVar значение 0.0f
1094 Записывает в NumIterationsInVar значение 0
1095 Записывает в DeltaSeconds значение 0.0f
```

<a id="sym-1342079"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1101 · function

```
FParticlePerFrameSimulationShaderParameters, SHADER_PARAMETER(FVector4f,PointAttractor)
```

Границы Ctags · строки 1101–1126

```
1111 Объявляет — FParticlePerFrameSimulationShaderParameters Result{};
1114 Объявляет — const float FixDeltaSeconds = CVarGPUParticleFixDeltaSeconds.GetValueOnRenderThread();
1115 Объявляет — const bool bApplyOffset = FixDeltaSeconds <= 0 || bUseFixDT;
1116 Объявляет — const FVector4f OnlyAttractorStrength = FVector4f(0, 0, 0, Parameters.PositionOffsetAndAttractorStrength.W);
1118 Записывает в Result.PointAttractor значение Parameters.PointAttractor
1119 Записывает в Result.PositionOffsetAndAttractorStrength значение bApplyOffset ? Parameters.PositionOffsetAndAttractorStrength : OnlyAttractorStrength
1120 Записывает в Result.LocalToWorldScale значение Parameters.LocalToWorldScale
1121 Записывает в Result.DeltaSeconds значение bUseFixDT ? Parameters.DeltaSecondsInFix : Parameters.DeltaSecondsInVar
1122 Записывает в Result.NumIterations значение bUseFixDT ? Parameters.NumIterationsInFix : Parameters.NumIterationsInVar
1123 Записывает в Result.LWCTile значение Parameters.LWCTile
1125 Возвращает Result
```

<a id="sym-1342080"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1133 · prototype

```
FVectorFieldUniformParameters, SHADER_PARAMETER(int32,Count)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342081"></a>

## FParticleTileVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1152 · prototype

```
FParticleTileVS::DECLARE_GLOBAL_SHADER(FParticleTileVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342082"></a>

## FParticleTileVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1153 · function

```
FParticleTileVS::SHADER_USE_PARAMETER_STRUCT(FParticleTileVS,FGlobalShader)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1153–1158

```
1157 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342083"></a>

## FParticleTileVS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1160 · function

```
void FParticleTileVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1160–1164

```
1162 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
1163 Вызывает OutEnvironment.SetDefine(TEXT("TILES_PER_INSTANCE"), TILES_PER_INSTANCE)
```

<a id="sym-1342084"></a>

## FParticleTileVS::SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1167 · function

```
FParameters, FParticleTileVS::SHADER_PARAMETER(FVector2f,TexCoordScale)
```

Границы Ctags · строки 1167–1188

```
1174 Объявляет — FParameters Result{};
1175 Записывает в Result.TexCoordScale.X значение (float)(GParticleSimulationTileSize) / (float)ParticleSimulationResources->SimulationResourcesSize.X
1176 Записывает в Result.TexCoordScale.Y значение (float)(GParticleSimulationTileSize) / (float)ParticleSimulationResources->SimulationResourcesSize.Y
1178 Записывает в Result.TilePageScale значение FVector2f::UnitVector
1180 Если (ParticleSimulationResources->SupportTileResizing())
1182   Записывает в Result.TilePageScale.X значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.X
1183   Записывает в Result.TilePageScale.Y значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.Y
1186 Записывает в Result.TileOffsets значение TileOffsetsRef
1187 Возвращает Result
```

<a id="sym-1342085"></a>

## TParticleSimulationPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1223 · prototype

```
TParticleSimulationPS::DECLARE_GLOBAL_SHADER(TParticleSimulationPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342086"></a>

## TParticleSimulationPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1226 · function

```
TParticleSimulationPS::SHADER_USE_PARAMETER_STRUCT(TParticleSimulationPS,FGlobalShader)
```

Границы Ctags · строки 1226–1231

```
1230 Возвращает SupportsGPUParticles(Parameters.Platform) && IsParticleCollisionModeSupported(Parameters.Platform, CollisionMode)
```

<a id="sym-1342087"></a>

## TParticleSimulationPS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1233 · function

```
void TParticleSimulationPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1233–1241

```
1235 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1236 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_SIMULATION_PIXELSHADER"), 1)
1237 Вызывает OutEnvironment.SetDefine(TEXT("MAX_VECTOR_FIELDS"), MAX_VECTOR_FIELDS)
1238 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_BUFFER_COLLISION"), CollisionMode == PCM_DepthBuffer)
1239 Вызывает OutEnvironment.SetDefine(TEXT("DISTANCE_FIELD_COLLISION"), CollisionMode == PCM_DistanceField)
1240 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
```

<a id="sym-1342088"></a>

## FParticleSimulationClearPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1249 · prototype

```
FParticleSimulationClearPS::DECLARE_GLOBAL_SHADER(FParticleSimulationClearPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342089"></a>

## FParticleSimulationClearPS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1253 · function

```
bool FParticleSimulationClearPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1256

```
1255 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342090"></a>

## FParticleSimulationClearPS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1258 · function

```
void FParticleSimulationClearPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1258–1263

```
1260 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
1261 Вызывает OutEnvironment.SetDefine( TEXT("PARTICLE_CLEAR_PIXELSHADER"), 1 )
1262 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
```

<a id="sym-1342091"></a>

## FParticleSimulationClearPS::FParticleSimulationClearPS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1266 · function

```
FParticleSimulationClearPS::FParticleSimulationClearPS()
```

AST · строки 1266–1268

```
1267 Пустое тело функции.
```

<a id="sym-1342092"></a>

## FParticleSimulationClearPS::FParticleSimulationClearPS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1271 · function

```
FParticleSimulationClearPS::FParticleSimulationClearPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1271–1274

```
1272 Инициализирует — : FGlobalShader(Initializer)
1273 Пустое тело функции.
```

<a id="sym-1342093"></a>

## FParticleTileVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1294 · function

```
void FParticleTileVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1294–1300

```
1296 Объявляет — FVertexDeclarationElementList Elements;
1298 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f), /*bUseInstanceIndex=*/ false))
1299 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration( Elements )
```

<a id="sym-1342094"></a>

## FParticleTileVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1302 · function

```
void FParticleTileVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1302–1305

```
1304 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1342095"></a>

## FInstancedParticleTileVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1321 · function

```
void FInstancedParticleTileVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1321–1329

```
1323 Объявляет — FVertexDeclarationElementList Elements;
1325 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f), /*bUseInstanceIndex=*/ false))
1327 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float4, 1, sizeof(FVector4f), /*bUseInstanceIndex=*/ true))
1328 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration( Elements )
```

<a id="sym-1342096"></a>

## FInstancedParticleTileVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1331 · function

```
void FInstancedParticleTileVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1331–1334

```
1333 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1342097"></a>

## GetParticleTileVertexDeclaration

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1339 · function

```
FRHIVertexDeclaration * GetParticleTileVertexDeclaration(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 1339–1349

```
1341 Если (FeatureLevel <= ERHIFeatureLevel::ES3_1)
1343   Возвращает GInstancedParticleTileVertexDeclaration.VertexDeclarationRHI
1345 Иначе
1347   Возвращает GParticleTileVertexDeclaration.VertexDeclarationRHI
```

<a id="sym-1342098"></a>

## ComputeAlignedTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1354 · function

```
int32 ComputeAlignedTileCount(int32 TileCount)
```

AST · строки 1354–1357

```
1356 Возвращает (TileCount + (TILES_PER_INSTANCE-1)) & (~(TILES_PER_INSTANCE-1))
```

<a id="sym-1342099"></a>

## BuildTileVertexBuffer

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1366 · function

```
void BuildTileVertexBuffer(FRHICommandListBase & RHICmdList,FParticleBufferParamRef TileOffsetsRef,const uint32 * Tiles,int32 TileCount,int32 AlignedTileCount,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 1366–1389

```
1368 Объявляет — FVector4f* TileOffset = (FVector4f*)RHICmdList.LockBuffer( TileOffsetsRef, 0, AlignedTileCount * sizeof(FVector4f), RLM_WriteOnly );
1370 Объявляет — float TileCountX = ParticleSimulationResources->ParticleSimulationTileCountX;
1371 Объявляет — float TileCountY = ParticleSimulationResources->ParticleSimulationTileCountY;
1373 Цикл — for ( int32 Index = 0; Index < TileCount; ++Index )
1377   Объявляет — const uint32 TileIndex = Tiles[Index] % ParticleSimulationResources->ParticleSimulationTileCount;
1378   Записывает в TileOffset[Index].X значение FMath::Fractional( (float)TileIndex / TileCountX)
1379   Записывает в TileOffset[Index].Y значение FMath::Fractional( FMath::TruncToFloat( (float)TileIndex / TileCountX) / TileCountY)
1380   Записывает в TileOffset[Index].Z значение Tiles[Index] / ParticleSimulationResources->ParticleSimulationTileCount
1382 Цикл — for ( int32 Index = TileCount; Index < AlignedTileCount; ++Index )
1384   Записывает в TileOffset[Index].X значение 100.0f
1385   Записывает в TileOffset[Index].Y значение 100.0f
1386   Записывает в TileOffset[Index].Z значение 0.0
1388 Вызывает RHICmdList.UnlockBuffer( TileOffsetsRef )
```

<a id="sym-1342100"></a>

## DrawAlignedParticleTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1395 · function

```
void DrawAlignedParticleTiles(FRHICommandList & RHICmdList,int32 TileCount)
```

AST · строки 1395–1416

```
1397 Вызывает check((TileCount & (TILES_PER_INSTANCE-1)) == 0)
1400 Вызывает RHICmdList.SetStreamSource( 0, GParticleTexCoordVertexBuffer.VertexBufferRHI, /*Offset=*/ 0 )
1407 Вызывает RHICmdList.DrawIndexedPrimitive( GParticleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2 * TILES_PER_INSTANCE, /*NumInstances=*/ TileCount / TILES_PER_INSTANCE )
```

<a id="sym-1342101"></a>

## DrawParticleTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1418 · function

```
void DrawParticleTiles(FRHICommandList & RHICmdList,FParticleBufferParamRef TileOffsetsRef,int32 TileCount)
```

AST · строки 1418–1444

```
1421 Вызывает RHICmdList.SetStreamSource( 0, GParticleTexCoordVertexBuffer.VertexBufferRHI, /*Offset=*/ 0 )
1428 Вызывает RHICmdList.SetStreamSource( 1, TileOffsetsRef, /*Offset=*/ 0 )
1435 Вызывает RHICmdList.DrawIndexedPrimitive( GParticleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ TileCount )
```

<a id="sym-1342102"></a>

## FSimulationCommandGPU::FSimulationCommandGPU

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1466 · function

```
FSimulationCommandGPU::FSimulationCommandGPU(FParticleShaderParamRef InTileOffsetsShaderRef,FParticleBufferParamRef InTileOffsetsBufferRef,const FParticleSimulationBufferRef & InUniformBuffer,const FParticlePerFrameSimulationParameters & InPerFrameParameters,FVectorFieldUniformBufferRef & InVectorFieldsUniformBuffer,int32 InTileCount)
```

AST · строки 1466–1479

```
1467 Инициализирует — : TileOffsetsShaderRef(InTileOffsetsShaderRef) , TileOffsetsBufferRef(InTileOffsetsBufferRef) , UniformBuffer(InUniformBuffer) , PerFrameParameters(InPerFrameParameters) , VectorFieldsUniformBuffer(InVectorFieldsUniformBuffer) , UnalignedTileCount(InTileCount)
1474 Объявляет — FRHITexture* BlackVolumeTextureRHI = (FRHITexture*)(FRHITexture*)GBlackVolumeTexture->TextureRHI;
1475 Цикл — for (int32 i = 0; i < MAX_VECTOR_FIELDS; ++i)
1477   Записывает в VectorFieldTexturesRHI[i] значение BlackVolumeTextureRHI
```

<a id="sym-1342103"></a>

## ExecuteSimulationCommands

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1491 · function

```
void ExecuteSimulationCommands(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type FeatureLevel,const TArray<FSimulationCommandGPU> & SimulationCommands,FParticleSimulationResources * ParticleSimulationResources,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FGlobalDistanceFieldParameterData * GlobalDistanceFieldParameterData,FRHIUniformBuffer * SceneTexturesUniformBuffer,bool bUseFixDT)
```

AST · строки 1491–1615

```
1502 Если (!CVarSimulateGPUParticles.GetValueOnAnyThread())
1504   Завершает вызов без значения
1507 Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUParticlesSimulationCommands)
1508 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ParticleSimulation, "ParticleSimulation")
1510 Объявляет — FUniformBufferStaticBindings StaticUniformBuffers;
1511 Если (SceneTexturesUniformBuffer)
1513   Вызывает StaticUniformBuffers.AddUniformBuffer(SceneTexturesUniformBuffer)
1515 Если (ViewUniformBuffer)
1517   Вызывает StaticUniformBuffers.AddUniformBuffer(ViewUniformBuffer)
1519 Вызывает SCOPED_UNIFORM_BUFFER_STATIC_BINDINGS(RHICmdList, StaticUniformBuffers)
1521 Объявляет — const float FixDeltaSeconds = CVarGPUParticleFixDeltaSeconds.GetValueOnRenderThread();
1522 Объявляет — const FParticleStateTextures& TextureResources = (FixDeltaSeconds <= 0 || bUseFixDT) ? ParticleSimulationResources->GetPreviousStateTextures() : ParticleSimulationResources->GetCurrentStateTextures();
1523 Объявляет — const FParticleAttributesTexture& AttributeTexture = ParticleSimulationResources->SimulationAttributesTexture;
1524 Объявляет — const FParticleAttributesTexture& RenderAttributeTexture = ParticleSimulationResources->RenderAttributesTexture;
1527 Объявляет — TShaderMapRef<FParticleTileVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
1528 Объявляет — TShaderMapRef<TParticleSimulationPS<CollisionMode> > PixelShader(GetGlobalShaderMap(FeatureLevel));
1530 Объявляет — FParticleSimulationPsParameters PsParameters{};
1532 Объявляет — FRHISamplerState* SamplerStatePoint = TStaticSamplerState<SF_Point>::GetRHI();
1533 Объявляет — FRHISamplerState* SamplerStateLinear = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
1535 Записывает в PsParameters.PositionTexture значение TextureResources.PositionTextureRHI
1536 Записывает в PsParameters.PositionTextureSampler значение SamplerStatePoint
1538 Записывает в PsParameters.VelocityTexture значение TextureResources.VelocityTextureRHI
1539 Записывает в PsParameters.VelocityTextureSampler значение SamplerStatePoint
1541 Записывает в PsParameters.AttributesTexture значение AttributeTexture.TextureRHI
1542 Записывает в PsParameters.AttributesTextureSampler значение SamplerStatePoint
1544 Записывает в PsParameters.CurveTexture значение GParticleCurveTexture.GetCurveTexture()
1545 Записывает в PsParameters.CurveTextureSampler значение SamplerStateLinear
1547 Цикл — for (int32 i = 0; i < MAX_VECTOR_FIELDS; ++i)
1549   Записывает в PsParameters.VectorFieldTexturesSampler[i] значение SamplerStateLinear
1552 Если (CollisionMode != PCM_None)
1554   Записывает в PsParameters.RenderAttributesTexture значение RenderAttributeTexture.TextureRHI
1555   Записывает в PsParameters.RenderAttributesTextureSampler значение SamplerStatePoint
1557   Вызывает check(ViewUniformBuffer != NULL)
1558   Записывает в PsParameters.View значение ViewUniformBuffer
1560   Если (CollisionMode == PCM_DepthBuffer)
1562     Записывает в PsParameters.CollisionDepthBounds значение FXConsoleVariables::GPUCollisionDepthBounds
1564   Иначе
1564     Если (CollisionMode == PCM_DistanceField)
1566       Записывает в PsParameters.GlobalDistanceFieldParameters значение SetupGlobalDistanceFieldParameters_Minimal(*GlobalDistanceFieldParameterData)
1568       Записывает в PsParameters.GlobalDistanceFieldParameters.GlobalDistanceFieldCoverageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1569       Записывает в PsParameters.GlobalDistanceFieldParameters.GlobalDistanceFieldPageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1570       Записывает в PsParameters.GlobalDistanceFieldParameters.GlobalDistanceFieldMipTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1575 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetParticleTileVertexDeclaration(FeatureLevel)
1576 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1577 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1578 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1580 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1583 Объявляет — const int32 CommandCount = SimulationCommands.Num();
1584 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandCount; ++CommandIndex)
1586   Объявляет — const FSimulationCommandGPU& Command = SimulationCommands[CommandIndex];
1588   Объявляет — const FParticleTileVS::FParameters VsParameters = VertexShader->GetParameters(Command.TileOffsetsShaderRef, ParticleSimulationResources);
1590   Записывает в PsParameters.PerFrameParameters значение GetParticlePerFrameSimulationShaderParameters(Command.PerFrameParameters, bUseFixDT)
1591   Цикл — for (int32 i = 0; i < MAX_VECTOR_FIELDS; ++i)
1593     Записывает в PsParameters.VectorFieldTextures[i] значение Command.VectorFieldTexturesRHI[i]
1596   Записывает в PsParameters.ParticleSimulationParameters значение Command.UniformBuffer
1597   Записывает в PsParameters.VectorFieldUniformParameters значение Command.VectorFieldsUniformBuffer
1599   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VsParameters)
1600   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PsParameters)
1602   Если (FeatureLevel <= ERHIFeatureLevel::ES3_1)
1604     Вызывает DrawParticleTiles(RHICmdList, Command.TileOffsetsBufferRef, Command.UnalignedTileCount)
1606   Иначе
1608     Объявляет — int32 AlignedTileCount = ComputeAlignedTileCount(Command.UnalignedTileCount);
1609     Вызывает DrawAlignedParticleTiles(RHICmdList, AlignedTileCount)
1614 Вызывает UnsetShaderSRVs(RHICmdList, PixelShader, PixelShader.GetPixelShader())
```

<a id="sym-1342104"></a>

## ExecuteSimulationCommands

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1618 · function

```
void ExecuteSimulationCommands(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type FeatureLevel,const TArray<FSimulationCommandGPU> & SimulationCommands,FParticleSimulationResources * ParticleSimulationResources,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FGlobalDistanceFieldParameterData * GlobalDistanceFieldParameterData,FRHIUniformBuffer * SceneTexturesUniformBuffer,EParticleSimulatePhase::Type Phase,bool bUseFixDT)
```

AST · строки 1618–1669

```
1630 Если (Phase == EParticleSimulatePhase::CollisionDepthBuffer && ViewUniformBuffer)
1632   Вызывает ExecuteSimulationCommands<PCM_DepthBuffer>( RHICmdList, GraphicsPSOInit, FeatureLevel, SimulationCommands, ParticleSimulationResources, ViewUniformBuffer, GlobalDistanceFieldParameterData, SceneTexturesUniformBuffer, bUseFixDT)
1643 Иначе
1643   Если (Phase == EParticleSimulatePhase::CollisionDistanceField && GlobalDistanceFieldParameterData)
1645     Вызывает ExecuteSimulationCommands<PCM_DistanceField>( RHICmdList, GraphicsPSOInit, FeatureLevel, SimulationCommands, ParticleSimulationResources, ViewUniformBuffer, GlobalDistanceFieldParameterData, SceneTexturesUniformBuffer, bUseFixDT)
1656   Иначе
1658     Вызывает ExecuteSimulationCommands<PCM_None>( RHICmdList, GraphicsPSOInit, FeatureLevel, SimulationCommands, ParticleSimulationResources, {}, GlobalDistanceFieldParameterData, SceneTexturesUniformBuffer, bUseFixDT)
```

<a id="sym-1342105"></a>

## ClearTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1675 · function

```
void ClearTiles(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type FeatureLevel,const TArray<uint32> & Tiles,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 1675–1734

```
1677 Если (!CVarSimulateGPUParticles.GetValueOnAnyThread())
1679   Завершает вызов без значения
1682 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ParticleSimulation, "ClearTiles")
1684 Объявляет — FParticleShaderParamRef ShaderParam = GParticleScratchVertexBuffer.GetShaderParam();
1685 Вызывает check(ShaderParam)
1686 Объявляет — FParticleBufferParamRef BufferParam = GParticleScratchVertexBuffer.GetBufferParam();
1687 Вызывает check(BufferParam)
1690 Объявляет — TShaderMapRef<FParticleTileVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
1691 Объявляет — TShaderMapRef<FParticleSimulationClearPS> PixelShader(GetGlobalShaderMap(FeatureLevel));
1693 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetParticleTileVertexDeclaration(FeatureLevel)
1694 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1695 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1696 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1698 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1700 Объявляет — const int32 MaxTilesPerDrawCallUnaligned = GParticleScratchVertexBufferSize / sizeof(FVector4f);
1701 Объявляет — const int32 MaxTilesPerDrawCall = (FeatureLevel <= ERHIFeatureLevel::ES3_1 ? MaxTilesPerDrawCallUnaligned : MaxTilesPerDrawCallUnaligned & (~(TILES_PER_INSTANCE-1)));
1702 Объявляет — int32 TileCount = Tiles.Num();
1703 Объявляет — int32 FirstTile = 0;
1705 Цикл с условием — while (TileCount > 0)
1708   Объявляет — const int32 TilesThisDrawCall = FMath::Min<int32>( TileCount, MaxTilesPerDrawCall );
1709   Объявляет — const uint32* TilesPtr = Tiles.GetData() + FirstTile;
1711   Если (FeatureLevel <= ERHIFeatureLevel::ES3_1)
1713     Вызывает BuildTileVertexBuffer(RHICmdList, BufferParam, TilesPtr, TilesThisDrawCall, TilesThisDrawCall, ParticleSimulationResources)
1715     Объявляет — const FParticleTileVS::FParameters VsParameters = VertexShader->GetParameters(ShaderParam, ParticleSimulationResources);
1716     Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VsParameters)
1718     Вызывает DrawParticleTiles(RHICmdList, BufferParam, TilesThisDrawCall)
1720   Иначе
1722     Объявляет — const int32 AlignedTilesThisDrawCall = ComputeAlignedTileCount(TilesThisDrawCall);
1723     Вызывает BuildTileVertexBuffer(RHICmdList, BufferParam, TilesPtr, TilesThisDrawCall, AlignedTilesThisDrawCall, ParticleSimulationResources)
1725     Объявляет — const FParticleTileVS::FParameters VsParameters = VertexShader->GetParameters(ShaderParam, ParticleSimulationResources);
1726     Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VsParameters)
1728     Вызывает DrawAlignedParticleTiles(RHICmdList, AlignedTilesThisDrawCall)
1731   Обновляет TileCount операцией -= с TilesThisDrawCall
1732   Обновляет FirstTile операцией += с TilesThisDrawCall
```

<a id="sym-1342106"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1740 · prototype

```
FParticleInjectionParameters, SHADER_PARAMETER(FVector2f,TexCoordScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342107"></a>

## FParticleInjectionVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1753 · prototype

```
FParticleInjectionVS::DECLARE_GLOBAL_SHADER(FParticleInjectionVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342108"></a>

## FParticleInjectionVS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1757 · function

```
bool FParticleInjectionVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1760

```
1759 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342109"></a>

## FParticleInjectionVS::FParticleInjectionVS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1763 · function

```
FParticleInjectionVS::FParticleInjectionVS()
```

AST · строки 1763–1765

```
1764 Пустое тело функции.
```

<a id="sym-1342110"></a>

## FParticleInjectionVS::FParticleInjectionVS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1768 · function

```
FParticleInjectionVS::FParticleInjectionVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1768–1771

```
1769 Инициализирует — : FGlobalShader(Initializer)
1770 Пустое тело функции.
```

<a id="sym-1342111"></a>

## FParticleInjectionVS::SetParameters

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1776 · function

```
void FParticleInjectionVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 1776–1792

```
1778 Объявляет — FParticleInjectionParameters Parameters;
1779 Записывает в Parameters.TexCoordScale.X значение 1.0f / ParticleSimulationResources->SimulationResourcesSize.X
1780 Записывает в Parameters.TexCoordScale.Y значение 1.0f / ParticleSimulationResources->SimulationResourcesSize.Y
1782 Записывает в Parameters.TilePageScale значение FVector2f::UnitVector
1784 Если (ParticleSimulationResources->SupportTileResizing())
1786   Записывает в Parameters.TilePageScale.X значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.X
1787   Записывает в Parameters.TilePageScale.Y значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.Y
1790 Объявляет — FParticleInjectionBufferRef UniformBuffer = FParticleInjectionBufferRef::CreateUniformBufferImmediate( Parameters, UniformBuffer_SingleDraw );
1791 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FParticleInjectionParameters>(), UniformBuffer )
```

<a id="sym-1342112"></a>

## TParticleInjectionPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1801 · prototype

```
TParticleInjectionPS::DECLARE_GLOBAL_SHADER(TParticleInjectionPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342113"></a>

## TParticleInjectionPS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1805 · function

```
bool TParticleInjectionPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1805–1808

```
1807 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342114"></a>

## TParticleInjectionPS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1810 · function

```
void TParticleInjectionPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1810–1817

```
1812 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1814 Вызывает OutEnvironment.SetDefine(TEXT("STATIC_PROPERTIES_ONLY"), StaticPropertiesOnly)
1816 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, StaticPropertiesOnly ? PF_A8R8G8B8 : PF_A32B32G32R32F)
```

<a id="sym-1342115"></a>

## TParticleInjectionPS::TParticleInjectionPS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1820 · function

```
TParticleInjectionPS::TParticleInjectionPS()
```

AST · строки 1820–1822

```
1821 Пустое тело функции.
```

<a id="sym-1342116"></a>

## TParticleInjectionPS::TParticleInjectionPS

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1825 · function

```
TParticleInjectionPS::TParticleInjectionPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1825–1828

```
1826 Инициализирует — : FGlobalShader(Initializer)
1827 Пустое тело функции.
```

<a id="sym-1342117"></a>

## FParticleInjectionVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1847 · function

```
void FParticleInjectionVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1847–1881

```
1849 Объявляет — FVertexDeclarationElementList Elements;
1853 Объявляет — int32 Offset = 0;
1854 Объявляет — uint16 Stride = sizeof(FNewParticle);
1856 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 0, Stride, /*bUseInstanceIndex=*/ true))
1857 Обновляет Offset операцией += с sizeof(FVector4f)
1859 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 1, Stride, /*bUseInstanceIndex=*/ true))
1860 Обновляет Offset операцией += с sizeof(FVector4f)
1862 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 2, Stride, /*bUseInstanceIndex=*/ true))
1863 Обновляет Offset операцией += с sizeof(FVector4f)
1865 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 3, Stride, /*bUseInstanceIndex=*/ true))
1866 Обновляет Offset операцией += с sizeof(FVector4f)
1868 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float3, 4, Stride, /*bUseInstanceIndex=*/ true))
1869 Обновляет Offset операцией += с sizeof(FVector3f)
1874 Объявляет — int32 Offset = 0;
1876 Вызывает Elements.Add(FVertexElement(1, Offset, VET_Float2, 5, sizeof(FVector2f), /*bUseInstanceIndex=*/ false))
1877 Обновляет Offset операцией += с sizeof(FVector2f)
1880 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration( Elements )
```

<a id="sym-1342118"></a>

## FParticleInjectionVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1883 · function

```
void FParticleInjectionVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1883–1886

```
1885 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1342119"></a>

## InjectNewParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1897 · function

```
void InjectNewParticles(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type FeatureLevel,const TArray<FNewParticle> & NewParticles,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 1897–1961

```
1899 Если (!CVarSimulateGPUParticles.GetValueOnAnyThread())
1901   Завершает вызов без значения
1904 Объявляет — const int32 MaxParticlesPerDrawCall = GParticleScratchVertexBufferSize / sizeof(FNewParticle);
1905 Объявляет — FRHIBuffer* ScratchVertexBufferRHI = GParticleScratchVertexBuffer.VertexBufferRHI;
1906 Объявляет — int32 ParticleCount = NewParticles.Num();
1907 Объявляет — int32 FirstParticle = 0;
1910 Цикл с условием — while ( ParticleCount > 0 )
1913   Объявляет — const int32 ParticlesThisDrawCall = FMath::Min<int32>( ParticleCount, MaxParticlesPerDrawCall );
1914   Объявляет — const void* Src = NewParticles.GetData() + FirstParticle;
1916   Объявляет — const uint32 AlignedLockSize = AlignArbitrary(ParticlesThisDrawCall * sizeof(FNewParticle), GParticleScratchVertexBuffer.Stride);
1917   Объявляет — void* Dest = RHICmdList.LockBuffer( ScratchVertexBufferRHI, 0, AlignedLockSize, RLM_WriteOnly);
1918   Вызывает FMemory::Memcpy( Dest, Src, ParticlesThisDrawCall * sizeof(FNewParticle) )
1919   Вызывает RHICmdList.UnlockBuffer( ScratchVertexBufferRHI )
1920   Обновляет ParticleCount операцией -= с ParticlesThisDrawCall
1921   Обновляет FirstParticle операцией += с ParticlesThisDrawCall
1924   Объявляет — TShaderMapRef<FParticleInjectionVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
1925   Объявляет — TShaderMapRef<TParticleInjectionPS<StaticPropertiesOnly> > PixelShader(GetGlobalShaderMap(FeatureLevel));
1927   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GParticleInjectionVertexDeclaration.VertexDeclarationRHI
1928   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1929   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1930   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1932   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1934   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, ParticleSimulationResources)
1937   Вызывает RHICmdList.SetStreamSource( 0, ScratchVertexBufferRHI, /*Offset=*/ 0 )
1944   Вызывает RHICmdList.SetStreamSource( 1, GParticleTexCoordVertexBuffer.VertexBufferRHI, /*Offset=*/ 0 )
1951   Вызывает RHICmdList.DrawIndexedPrimitive( GParticleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ ParticlesThisDrawCall )
```

<a id="sym-1342120"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1971 · prototype

```
FParticleSimVisualizeParameters, SHADER_PARAMETER(FVector4f,ScaleBias)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342121"></a>

## FParticleSimVisualizeVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1984 · prototype

```
FParticleSimVisualizeVS::DECLARE_GLOBAL_SHADER(FParticleSimVisualizeVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342122"></a>

## FParticleSimVisualizeVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 1985 · function

```
FParticleSimVisualizeVS::SHADER_USE_PARAMETER_STRUCT(FParticleSimVisualizeVS,FGlobalShader)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1985–1994

```
1993 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342123"></a>

## FParticleSimVisualizePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2003 · prototype

```
FParticleSimVisualizePS::DECLARE_GLOBAL_SHADER(FParticleSimVisualizePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342124"></a>

## FParticleSimVisualizePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2004 · function

```
FParticleSimVisualizePS::SHADER_USE_PARAMETER_STRUCT(FParticleSimVisualizePS,FGlobalShader)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2004–2017

```
2016 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1342125"></a>

## FParticleSimVisualizeVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2034 · function

```
void FParticleSimVisualizeVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2034–2039

```
2036 Объявляет — FVertexDeclarationElementList Elements;
2037 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f)))
2038 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration( Elements )
```

<a id="sym-1342126"></a>

## FParticleSimVisualizeVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2041 · function

```
void FParticleSimVisualizeVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2041–2044

```
2043 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1342127"></a>

## VisualizeGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2054 · function

```
void VisualizeGPUSimulation(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,int32 VisualizationMode,FRenderTarget * RenderTarget,const FParticleStateTextures & StateTextures,FRHITexture * CurveTextureRHI)
```

AST · строки 2054–2146

```
2063 Вызывает check(IsInRenderingThread())
2064 Вызывает SCOPED_DRAW_EVENT(RHICmdList, ParticleSimDebugDraw)
2067 Объявляет — const float DisplaySizeX = 256.0f;
2068 Объявляет — const float DisplaySizeY = 256.0f;
2069 Объявляет — const float DisplayOffsetX = 60.0f;
2070 Объявляет — const float DisplayOffsetY = 60.0f;
2072 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
2075 Объявляет — FIntPoint TargetSize = RenderTarget->GetSizeXY();
2077 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Load_Store);
2078 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("VisualizeGPUSimulation"))
2080 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
2082 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)TargetSize.X, (float)TargetSize.Y, 1.0f)
2083 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
2084 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
2085 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
2088 Объявляет — TShaderMapRef<FParticleSimVisualizeVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
2089 Объявляет — TShaderMapRef<FParticleSimVisualizePS> PixelShader(GetGlobalShaderMap(FeatureLevel));
2091 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GParticleSimVisualizeVertexDeclaration.VertexDeclarationRHI
2092 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
2093 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
2094 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
2096 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
2100 Объявляет — FParticleSimVisualizeParameters Parameters;
2101 Записывает в Parameters.ScaleBias.X значение 2.0f * DisplaySizeX / (float)TargetSize.X
2102 Записывает в Parameters.ScaleBias.Y значение 2.0f * DisplaySizeY / (float)TargetSize.Y
2103 Записывает в Parameters.ScaleBias.Z значение 2.0f * DisplayOffsetX / (float)TargetSize.X - 1.0f
2104 Записывает в Parameters.ScaleBias.W значение 2.0f * DisplayOffsetY / (float)TargetSize.Y - 1.0f
2106 Объявляет — FParticleSimVisualizeVS::FParameters VsParameters{};
2107 Записывает в VsParameters.ParticleSimVisualizeParameters значение FParticleSimVisualizeBufferRef::CreateUniformBufferImmediate(Parameters, UniformBuffer_SingleDraw)
2109 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VsParameters)
2113 Объявляет — FRHISamplerState* SamplerStatePoint = TStaticSamplerState<SF_Point>::GetRHI();
2115 Объявляет — FParticleSimVisualizePS::FParameters PsParameters{};
2116 Записывает в PsParameters.VisualizationMode значение VisualizationMode
2117 Записывает в PsParameters.PositionTexture значение StateTextures.PositionTextureRHI
2118 Записывает в PsParameters.PositionTextureSampler значение SamplerStatePoint
2119 Записывает в PsParameters.CurveTexture значение CurveTextureRHI
2120 Записывает в PsParameters.CurveTextureSampler значение SamplerStatePoint
2122 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PsParameters)
2125 Объявляет — const int32 VertexStride = sizeof(FVector2f);
2128 Вызывает RHICmdList.SetStreamSource( 0, GParticleTexCoordVertexBuffer.VertexBufferRHI, /*VertexOffset=*/ 0 )
2135 Вызывает RHICmdList.DrawIndexedPrimitive( GParticleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ 1 )
2145 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-1342128"></a>

## BuildParticleVertexBuffer

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2153 · function

```
void BuildParticleVertexBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * VertexBufferRHI,const TArray<uint32> & InTiles,const FParticleSimulationResources * ParticleSimulationResources)
```

AST с фрагментами · строки 2153–2198

```
2155 Объявляет — const int32 TileCount = InTiles.Num();
2156 Объявляет — const int32 IndexCount = TileCount * GParticlesPerTile;
2157 Объявляет — const int32 BufferSize = IndexCount * sizeof(FParticleIndex);
2158 Объявляет — const int32 Stride = 1;
2159 Операция — FParticleIndex* RESTRICT ParticleIndices = (FParticleIndex*)RHICmdList.LockBuffer( VertexBufferRHI, 0, BufferSize, RLM_WriteOnly )
2161 Объявляет — bool bAllowResizing = ParticleSimulationResources->SupportTileResizing();
2163 Объявляет — float TileCountX = (float)ParticleSimulationResources->ParticleSimulationTileCountX;
2164 Объявляет — float TileCountY = (float)ParticleSimulationResources->ParticleSimulationTileCountY;
2165 Объявляет — float TextureSizeX = bAllowResizing ? GParticleSimulationDynTextureSizeXY: GParticleSimulationTextureSizeX;
2166 Объявляет — float TextureSizeY = bAllowResizing ? GParticleSimulationDynTextureSizeXY : GParticleSimulationTextureSizeY;
2168 Цикл — for ( int32 Index = 0; Index < TileCount; ++Index )
2172   Объявляет — const uint32 TileIndex = InTiles[Index] % ParticleSimulationResources->ParticleSimulationTileCount;
2173   Объявляет — const uint32 PageIndex = InTiles[Index] / ParticleSimulationResources->ParticleSimulationTileCount;
2175   Объявляет — const FVector2D TileOffset( FMath::Fractional( (float)TileIndex / TileCountX), FMath::Fractional( FMath::TruncToFloat( (float)TileIndex / TileCountX) / TileCountY) );
2179   Цикл — for ( int32 ParticleY = 0; ParticleY < GParticleSimulationTileSize; ++ParticleY )
2181     Цикл — for ( int32 ParticleX = 0; ParticleX < GParticleSimulationTileSize; ++ParticleX )
2183       Объявляет — const float IndexX = TileOffset.X + ((float)ParticleX / TextureSizeX + (0.5f / TextureSizeX));
2184       Объявляет — const float IndexY = TileOffset.Y + ((float)ParticleY / TextureSizeY + (0.5f / TextureSizeY));
2188       Вызывает ParticleIndices->X.Set(IndexX)
2189       Вызывает ParticleIndices->Y.Set(IndexY)
2190       Вызывает ParticleIndices->Z.Set(PageIndex)
2191       Вызывает ParticleIndices->W.Set(0.0f)
2193       Обновляет ParticleIndices операцией += с Stride
2197 Вызывает RHICmdList.UnlockBuffer( VertexBufferRHI )
```

<a id="sym-1342129"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2211 · prototype

```
FParticleBoundsParameters, SHADER_PARAMETER(uint32,ChunksPerGroup)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342130"></a>

## FParticleBoundsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2226 · prototype

```
FParticleBoundsCS::DECLARE_GLOBAL_SHADER(FParticleBoundsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1342131"></a>

## FParticleBoundsCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2227 · function

```
FParticleBoundsCS::SHADER_USE_PARAMETER_STRUCT(FParticleBoundsCS,FGlobalShader)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2227–2243

```
2242 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1342132"></a>

## FParticleBoundsCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2245 · function

```
void FParticleBoundsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 2245–2250

```
2247 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
2248 Вызывает OutEnvironment.SetDefine( TEXT("THREAD_COUNT"), PARTICLE_BOUNDS_THREADS )
2249 Вызывает OutEnvironment.CompilerFlags.Add( CFLAG_StandardOptimization )
```

<a id="sym-1342133"></a>

## AreBoundsValid

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2257 · function

```
bool AreBoundsValid(const FVector & Mins,const FVector & Maxs)
```

AST · строки 2257–2260

```
2259 Возвращает Mins.X <= Maxs.X && Mins.Y <= Maxs.Y && Mins.Z <= Maxs.Z
```

<a id="sym-1342134"></a>

## ComputeParticleBounds

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2269 · function

```
FBox ComputeParticleBounds(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIShaderResourceView * VertexBufferSRV,FRHITexture * PositionTextureRHI,int32 ParticleCount,FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 2269–2393

```
2277 Объявляет — FBox BoundingBox;
2278 Объявляет — FParticleBoundsParameters ParticleBoundsParameters;
2280 Если (ParticleCount > 0 && FeatureLevel >= ERHIFeatureLevel::SM5)
2282   Объявляет — bool bSupportTileResizing = ParticleSimulationResources->SupportTileResizing();
2285   Объявляет — const uint32 MaxGroupCount = 128;
2286   Объявляет — const uint32 AlignedParticleCount = ((ParticleCount + PARTICLE_BOUNDS_THREADS - 1) & (~(PARTICLE_BOUNDS_THREADS - 1)));
2287   Объявляет — const uint32 ChunkCount = AlignedParticleCount / PARTICLE_BOUNDS_THREADS;
2288   Объявляет — const uint32 GroupCount = FMath::Clamp<uint32>( ChunkCount, 1, MaxGroupCount );
2291   Записывает в ParticleBoundsParameters.ChunksPerGroup значение ChunkCount / GroupCount
2292   Записывает в ParticleBoundsParameters.ExtraChunkCount значение ChunkCount % GroupCount
2293   Записывает в ParticleBoundsParameters.ParticleCount значение ParticleCount
2296   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("BoundsVertexBuffer"), GroupCount * 2) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::KeepCPUAccessible) .DetermineInitialState();
2301   Объявляет — const int32 BufferSize = CreateDesc.Size;
2303   Объявляет — FBufferRHIRef BoundsVertexBufferRHI = RHICmdList.CreateBuffer(CreateDesc);
2304   Объявляет — FUnorderedAccessViewRHIRef BoundsVertexBufferUAV = RHICmdList.CreateUnorderedAccessView( BoundsVertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F));
2311   Объявляет — TShaderMapRef<FParticleBoundsCS> ParticleBoundsCS(GetGlobalShaderMap(FeatureLevel));
2312   Вызывает SetComputePipelineState(RHICmdList, ParticleBoundsCS.GetComputeShader())
2315   Объявляет — FParticleBoundsCS::FParameters Parameters{};
2316   Записывает в Parameters.TextureSizeX значение ParticleSimulationResources->SimulationResourcesSize.X
2317   Записывает в Parameters.TextureSizeY значение ParticleSimulationResources->SimulationResourcesSize.Y
2318   Записывает в Parameters.OutBounds значение BoundsVertexBufferUAV
2319   Записывает в Parameters.InParticleIndices значение VertexBufferSRV
2320   Записывает в Parameters.PositionTexture значение PositionTextureRHI
2321   Записывает в Parameters.ParticleBoundsParameters значение FParticleBoundsUniformBufferRef::CreateUniformBufferImmediate(ParticleBoundsParameters, UniformBuffer_SingleFrame)
2323   Объявляет — FVector2f TilePageScale = FVector2f::UnitVector;
2325   Если (bSupportTileResizing)
2327     Записывает в TilePageScale.X значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.X
2328     Записывает в TilePageScale.Y значение (float)GParticleSimulationDynTextureSizeXY / (float)ParticleSimulationResources->SimulationResourcesSize.Y
2331   Записывает в Parameters.TilePageScale значение TilePageScale
2333   Вызывает SetShaderParameters(RHICmdList, ParticleBoundsCS, ParticleBoundsCS.GetComputeShader(), Parameters)
2338   Вызывает DispatchComputeShader( RHICmdList, ParticleBoundsCS.GetShader(), GroupCount, 1, 1 )
2345   Вызывает UnsetShaderSRVs(RHICmdList, ParticleBoundsCS, ParticleBoundsCS.GetComputeShader())
2346   Вызывает UnsetShaderUAVs(RHICmdList, ParticleBoundsCS, ParticleBoundsCS.GetComputeShader())
2349   Объявляет — FVector4f* GroupBounds = (FVector4f*)RHICmdList.LockBuffer( BoundsVertexBufferRHI, 0, BufferSize, RLM_ReadOnly );
2352   Объявляет — uint32 GroupIndex = 0;
2353   Тело цикла — do
2355     Записывает в BoundingBox.Min значение FVector(FVector4(GroupBounds[GroupIndex * 2 + 0]))
2356     Записывает в BoundingBox.Max значение FVector(FVector4(GroupBounds[GroupIndex * 2 + 1]))
2357     Операция — GroupIndex++
2353   Условие продолжения — ( GroupIndex < GroupCount && !AreBoundsValid( BoundingBox.Min, BoundingBox.Max ) )
2360   Если ( GroupIndex == GroupCount )
2363     Вызывает BoundingBox.Init()
2365   Иначе
2368     Записывает в BoundingBox.IsValid значение true
2369     Цикл с условием — while ( GroupIndex < GroupCount )
2371       Объявляет — FVector Mins( (FVector4)GroupBounds[GroupIndex * 2 + 0] );
2372       Объявляет — FVector Maxs( (FVector4)GroupBounds[GroupIndex * 2 + 1] );
2373       Если ( AreBoundsValid( Mins, Maxs ) )
2375         Обновляет BoundingBox операцией += с Mins
2376         Обновляет BoundingBox операцией += с Maxs
2378       Операция — GroupIndex++
2383   Вызывает RHICmdList.UnlockBuffer(BoundsVertexBufferRHI)
2384   Вызывает BoundsVertexBufferUAV.SafeRelease()
2385   Вызывает BoundsVertexBufferRHI.SafeRelease()
2387 Иначе
2389   Вызывает BoundingBox.Init()
2392 Возвращает BoundingBox
```

<a id="sym-1342135"></a>

## FParticleTileVertexBuffer::FParticleTileVertexBuffer

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2426 · function

```
FParticleTileVertexBuffer::FParticleTileVertexBuffer()
```

AST · строки 2426–2430

```
2427 Инициализирует — : TileCount(0) , AlignedTileCount(0)
2429 Пустое тело функции.
```

<a id="sym-1342136"></a>

## FParticleTileVertexBuffer::GetShaderParam

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2433 · function

```
FParticleShaderParamRef FParticleTileVertexBuffer::GetShaderParam()
```

AST · строки 2433–2433

```
2433 Возвращает VertexBufferSRV
```

<a id="sym-1342137"></a>

## FParticleTileVertexBuffer::Init

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2438 · function

```
void FParticleTileVertexBuffer::Init(FRHICommandListBase & RHICmdList,const TArray<uint32> & Tiles,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 2438–2448

```
2440 Записывает в TileCount значение Tiles.Num()
2441 Записывает в AlignedTileCount значение ComputeAlignedTileCount(TileCount)
2442 Вызывает InitResource(FRHICommandListImmediate::Get())
2443 Если (Tiles.Num())
2445   Объявляет — int32 BufferAlignedTileCount = (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 ? TileCount : AlignedTileCount);
2446   Вызывает BuildTileVertexBuffer(RHICmdList, VertexBufferRHI, Tiles.GetData(), Tiles.Num(), BufferAlignedTileCount, ParticleSimulationResources)
```

<a id="sym-1342138"></a>

## FParticleTileVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2453 · function

```
void FParticleTileVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2453–2472

```
2455 Если (AlignedTileCount > 0)
2457   Объявляет — int32 BufferAlignedTileCount = (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 ? TileCount : AlignedTileCount);
2458   Объявляет — const uint32 Stride = sizeof(FVector4f);
2460   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("FParticleTileVertexBuffer"), BufferAlignedTileCount) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::KeepCPUAccessible | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
2465   Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
2466   Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1342139"></a>

## FParticleTileVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2477 · function

```
void FParticleTileVertexBuffer::ReleaseRHI()
```

AST · строки 2477–2483

```
2479 Записывает в TileCount значение 0
2480 Записывает в AlignedTileCount значение 0
2481 Вызывает VertexBufferSRV.SafeRelease()
2482 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1342140"></a>

## FGPUParticleVertexBuffer::FGPUParticleVertexBuffer

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2500 · function

```
FGPUParticleVertexBuffer::FGPUParticleVertexBuffer()
```

AST · строки 2500–2503

```
2501 Инициализирует — : ParticleCount(0)
2502 Пустое тело функции.
```

<a id="sym-1342141"></a>

## FGPUParticleVertexBuffer::Init

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2508 · function

```
void FGPUParticleVertexBuffer::Init(FRHICommandListBase & RHICmdList,const TArray<uint32> & Tiles,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 2508–2516

```
2510 Записывает в ParticleCount значение Tiles.Num() * GParticlesPerTile
2511 Вызывает InitResource(FRHICommandListImmediate::Get())
2512 Если ( Tiles.Num() )
2514   Вызывает BuildParticleVertexBuffer( RHICmdList, VertexBufferRHI, Tiles, ParticleSimulationResources)
```

<a id="sym-1342142"></a>

## FGPUParticleVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2519 · function

```
void FGPUParticleVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2519–2539

```
2521 Если ( RHISupportsGPUParticles() )
2524   Объявляет — int32 Count = FMath::Max(ParticleCount, 1);
2525   Объявляет — const int32 BufferStride = sizeof(FParticleIndex);
2527   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FParticleIndex>(TEXT("FGPUParticleVertexBuffer"), Count) .AddUsage(EBufferUsageFlags::Static | /*EBufferUsageFlags::KeepCPUAccessible |*/ EBufferUsageFlags::ShaderResource) .DetermineInitialState();
2532   Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
2533   Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_FloatRGBA))
```

<a id="sym-1342143"></a>

## FGPUParticleVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2542 · function

```
void FGPUParticleVertexBuffer::ReleaseRHI()
```

AST · строки 2542–2546

```
2544 Вызывает VertexBufferSRV.SafeRelease()
2545 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1342144"></a>

## FParticleSimulationGPU::FParticleSimulationGPU

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2609 · function

```
FParticleSimulationGPU::FParticleSimulationGPU()
```

AST · строки 2609–2625

```
2610 Инициализирует — : FXSystem(nullptr) , EmitterSimulationResources(NULL) , VectorFieldVisualizationVertexFactory(NULL) #if GPUPARTICLE_LOCAL_VF_ONLY , LocalIntensity(0.0f) #endif , SimulationIndex(INDEX_NONE) , SimulationPhase(EParticleSimulatePhase::Main) , bWantsCollision(false) , CollisionMode(EParticleCollisionMode::SceneDepth) , bDirty_GameThread(true) , bReleased_GameThread(true) , bDestroyed_GameThread(false) , bEnabled(true)
2624 Пустое тело функции.
```

<a id="sym-1342145"></a>

## FParticleSimulationGPU::~FParticleSimulationGPU

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2628 · function

```
FParticleSimulationGPU::~FParticleSimulationGPU()
```

AST · строки 2628–2632

```
2630 Операция — delete VectorFieldVisualizationVertexFactory
2631 Записывает в VectorFieldVisualizationVertexFactory значение NULL
```

<a id="sym-1342146"></a>

## FParticleSimulationGPU::InitResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2639 · prototype

```
void FParticleSimulationGPU::InitResources(const TArray<uint32> & Tiles,FGPUSpriteResources * InGPUSpriteResources)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342159)

Комментарий исходника

```
Initializes resources for simulating particles on the GPU.
@param Tiles							The list of tiles to include in the simulation.
@param InEmitterSimulationResources	The emitter resources used by this simulation.
```

<a id="sym-1342147"></a>

## FParticleSimulationGPU::CreateVectorFieldVisualizationVertexFactory

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2644 · function

```
void FParticleSimulationGPU::CreateVectorFieldVisualizationVertexFactory(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 2644–2651

```
2646 Если (VectorFieldVisualizationVertexFactory == NULL)
2648   Записывает в VectorFieldVisualizationVertexFactory значение new FVectorFieldVisualizationVertexFactory(InFeatureLevel)
2649   Вызывает VectorFieldVisualizationVertexFactory->InitResource(RHICmdList)
```

<a id="sym-1342148"></a>

## FParticleSimulationGPU::Destroy

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2656 · function

```
void FParticleSimulationGPU::Destroy()
```

AST · строки 2656–2665

```
2658 Записывает в bDestroyed_GameThread значение true
2659 Объявляет — FParticleSimulationGPU* Simulation = this;
2660 Вызывает ENQUEUE_RENDER_COMMAND(FReleaseParticleSimulationGPUCommand)( [Simulation](FRHICommandList& RHICmdList) { Simulation->Destroy_RenderThread(); })
```

<a id="sym-1342149"></a>

## FParticleSimulationGPU::Destroy::__anonf233abb30702

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2662 · function

```
FParticleSimulationGPU::Destroy::__anonf233abb30702(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2662–2664

```
2661 Захват лямбды — [Simulation]
2663 Вызывает Simulation->Destroy_RenderThread()
```

<a id="sym-1342150"></a>

## FParticleSimulationGPU::Destroy_RenderThread

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2670 · function

```
void FParticleSimulationGPU::Destroy_RenderThread()
```

AST · строки 2670–2676

```
2673 Вызывает check(IsEngineExitRequested() || SimulationIndex == INDEX_NONE)
2674 Вызывает ReleaseRenderResources()
2675 Операция — delete this
```

<a id="sym-1342151"></a>

## FParticleSimulationGPU::BeginReleaseResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2681 · function

```
void FParticleSimulationGPU::BeginReleaseResources()
```

AST · строки 2681–2690

```
2683 Записывает в bReleased_GameThread значение true
2684 Объявляет — FParticleSimulationGPU* Simulation = this;
2685 Вызывает ENQUEUE_RENDER_COMMAND(FReleaseParticleSimulationResourcesGPUCommand)( [Simulation](FRHICommandList& RHICmdList) { Simulation->ReleaseRenderResources(); })
```

<a id="sym-1342152"></a>

## FParticleSimulationGPU::BeginReleaseResources::__anonf233abb30802

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2687 · function

```
FParticleSimulationGPU::BeginReleaseResources::__anonf233abb30802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2687–2689

```
2686 Захват лямбды — [Simulation]
2688 Вызывает Simulation->ReleaseRenderResources()
```

<a id="sym-1342153"></a>

## FParticleSimulationGPU::ReleaseRenderResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2697 · function

```
void FParticleSimulationGPU::ReleaseRenderResources()
```

AST · строки 2697–2706

```
2699 Вызывает check( IsInRenderingThread() )
2700 Вызывает VertexBuffer.ReleaseResource()
2701 Вызывает TileVertexBuffer.ReleaseResource()
2702 Если ( VectorFieldVisualizationVertexFactory )
2704   Вызывает VectorFieldVisualizationVertexFactory->ReleaseResource()
```

<a id="sym-1342154"></a>

## FGPUSpriteResources::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2738 · function

```
void FGPUSpriteResources::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2738–2743

```
2740 Записывает в UniformBuffer значение FGPUSpriteEmitterUniformBufferRef::CreateUniformBufferImmediate( UniformParameters, UniformBuffer_MultiFrame )
2741 Записывает в EmitterSimulationResources.SimulationUniformBuffer значение FParticleSimulationBufferRef::CreateUniformBufferImmediate( SimulationParameters, UniformBuffer_MultiFrame )
```

<a id="sym-1342155"></a>

## FGPUSpriteResources::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2748 · function

```
void FGPUSpriteResources::ReleaseRHI()
```

AST · строки 2748–2752

```
2750 Вызывает UniformBuffer.SafeRelease()
2751 Вызывает EmitterSimulationResources.SimulationUniformBuffer.SafeRelease()
```

<a id="sym-1342156"></a>

## FGPUSpriteResources::AddRef

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2754 · function

```
uint32 FGPUSpriteResources::AddRef()
```

Возвращает результат NumRefs.Increment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2754–2757

```
2756 Возвращает NumRefs.Increment()
```

<a id="sym-1342157"></a>

## FGPUSpriteResources::Release

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2759 · function

```
uint32 FGPUSpriteResources::Release()
```

AST · строки 2759–2777

```
2761 Объявляет — int32 Refs = NumRefs.Decrement();
2762 Вызывает check(Refs >= 0)
2764 Если (Refs == 0)
2768   Объявляет — FRenderResource* Resource = this;
2769   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseCommand)( [Resource](FRHICommandList& RHICmdList) { Resource->ReleaseResource(); delete Resource; })
2776 Возвращает Refs
```

<a id="sym-1342158"></a>

## FGPUSpriteResources::Release::__anonf233abb30902

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2771 · function

```
FGPUSpriteResources::Release::__anonf233abb30902(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2771–2774

```
2770 Захват лямбды — [Resource]
2772 Вызывает Resource->ReleaseResource()
2773 Операция — delete Resource
```

<a id="sym-1342159"></a>

## FParticleSimulationGPU::InitResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2783 · function

```
void FParticleSimulationGPU::InitResources(const TArray<uint32> & Tiles,FGPUSpriteResources * InGPUSpriteResources)
```

AST · строки 2783–2816

```
2785 Вызывает ensure(InGPUSpriteResources)
2787 Если (InGPUSpriteResources)
2789   Объявляет — TRefCountPtr<FGPUSpriteResources> InGPUSpriteResourcesRef = InGPUSpriteResources;
2790   Объявляет — FParticleSimulationGPU* Simulation = this;
2791   Вызывает ENQUEUE_RENDER_COMMAND(FInitParticleSimulationGPUCommand)( [Simulation, Tiles, InGPUSpriteResourcesRef](FRHICommandListImmediate& RHICmdList) { // Release vertex buffers. Simulation->VertexBuffer.ReleaseResource(); Simulation->TileVertexBuffer.ReleaseResource(); // Initialize new buffers with list of tiles. Simulation->VertexBuffer.Init(RHICmdList, Tiles, Simulation->FXSystem->GetParticleSimulationResources()); Simulation->TileVertexBuffer.Init(RHICmdList, Tiles, Simulation->FXSystem->GetParticleSimulationResources()); // Store simulation resources for this emitter. Simulation->GPUSpriteResources = InGPUSpriteResourcesRef; Simulation->EmitterSimulationResources = &InGPUSpriteResourcesRef->EmitterSimulationResources; // If a visualization vertex factory has been created, initialize it. if (Simulation->VectorFieldVisualizationVertexFactory) { Simulation->VectorFieldVisualizationVertexFactory->InitResource(RHICmdList); } })
2814 Записывает в bDirty_GameThread значение false
2815 Записывает в bReleased_GameThread значение false
```

<a id="sym-1342160"></a>

## FParticleSimulationGPU::InitResources::__anonf233abb30a02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2793 · function

```
FParticleSimulationGPU::InitResources::__anonf233abb30a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2793–2811

```
2792 Захват лямбды — [Simulation, Tiles, InGPUSpriteResourcesRef]
2795 Вызывает Simulation->VertexBuffer.ReleaseResource()
2796 Вызывает Simulation->TileVertexBuffer.ReleaseResource()
2799 Вызывает Simulation->VertexBuffer.Init(RHICmdList, Tiles, Simulation->FXSystem->GetParticleSimulationResources())
2800 Вызывает Simulation->TileVertexBuffer.Init(RHICmdList, Tiles, Simulation->FXSystem->GetParticleSimulationResources())
2803 Записывает в Simulation->GPUSpriteResources значение InGPUSpriteResourcesRef
2804 Записывает в Simulation->EmitterSimulationResources значение &InGPUSpriteResourcesRef->EmitterSimulationResources
2807 Если (Simulation->VectorFieldVisualizationVertexFactory)
2809   Вызывает Simulation->VectorFieldVisualizationVertexFactory->InitResource(RHICmdList)
```

<a id="sym-1342161"></a>

## FGPUSpriteCollectorResources::FGPUSpriteCollectorResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2821 · function

```
FGPUSpriteCollectorResources::FGPUSpriteCollectorResources(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 2821–2824

```
2822 Инициализирует — : VertexFactory(InFeatureLevel)
2823 Пустое тело функции.
```

<a id="sym-1342162"></a>

## FGPUSpriteCollectorResources::~FGPUSpriteCollectorResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2826 · function

```
FGPUSpriteCollectorResources::~FGPUSpriteCollectorResources()
```

Передаёт управление VertexFactory.ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2826–2829

```
2828 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-1342163"></a>

## FreeNewParticleArray

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2836 · function

```
void FreeNewParticleArray(TArray<FNewParticle> & NewParticles)
```

Передаёт управление NewParticles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2836–2839

```
2838 Вызывает NewParticles.Reset()
```

<a id="sym-1342164"></a>

## GetNewParticleArray

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2841 · function

```
void GetNewParticleArray(TArray<FNewParticle> & NewParticles,int32 NumParticlesNeeded=-1)
```

AST · строки 2841–2847

```
2843 Если (NumParticlesNeeded > 0)
2845   Вызывает NewParticles.Reserve(NumParticlesNeeded)
```

<a id="sym-1342165"></a>

## FGPUSpriteDynamicEmitterData::FGPUSpriteDynamicEmitterData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2898 · function

```
FGPUSpriteDynamicEmitterData::FGPUSpriteDynamicEmitterData(const UParticleModuleRequired * InRequiredModule)
```

AST · строки 2898–2912

```
2899 Инициализирует — : FDynamicEmitterDataBase( InRequiredModule ) , MaterialProxy(nullptr) , bIsMaterialTranslucent(true) , FXSystem(nullptr) , Resources(nullptr) , Simulation(nullptr) , SortMode(PSORTMODE_None) , bLocalVectorFieldTileX(false) , bLocalVectorFieldTileY(false) , bLocalVectorFieldTileZ(false) , bLocalVectorFieldUseFixDT(false)
2911 Вызывает GetNewParticleArray(NewParticles)
```

<a id="sym-1342166"></a>

## FGPUSpriteDynamicEmitterData::~FGPUSpriteDynamicEmitterData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2913 · function

```
FGPUSpriteDynamicEmitterData::~FGPUSpriteDynamicEmitterData()
```

Передаёт управление FreeNewParticleArray с аргументами NewParticles. Сам вызов записан как отдельная инструкция.

AST · строки 2913–2916

```
2915 Вызывает FreeNewParticleArray(NewParticles)
```

<a id="sym-1342167"></a>

## FGPUSpriteDynamicEmitterData::RendersWithTranslucentMaterial

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2918 · function

```
bool FGPUSpriteDynamicEmitterData::RendersWithTranslucentMaterial() const
```

AST · строки 2918–2921

```
2920 Возвращает bIsMaterialTranslucent
```

<a id="sym-1342168"></a>

## FGPUSpriteDynamicEmitterData::UpdateRenderThreadResourcesEmitter

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2926 · function

```
void FGPUSpriteDynamicEmitterData::UpdateRenderThreadResourcesEmitter(const FParticleSystemSceneProxy * InOwnerProxy)
```

AST · строки 2926–2990

```
2928 Вызывает check(Simulation)
2931 Записывает в Simulation->PerFrameSimulationParameters значение PerFrameSimulationParameters
2934 Записывает в Simulation->LocalVectorField.Intensity значение LocalVectorFieldIntensity
2935 Записывает в Simulation->LocalVectorField.Tightness значение LocalVectorFieldTightness
2936 Записывает в Simulation->LocalVectorField.bTileX значение bLocalVectorFieldTileX
2937 Записывает в Simulation->LocalVectorField.bTileY значение bLocalVectorFieldTileY
2938 Записывает в Simulation->LocalVectorField.bTileZ значение bLocalVectorFieldTileZ
2939 Записывает в Simulation->LocalVectorField.bUseFixDT значение bLocalVectorFieldUseFixDT
2941 Если (Simulation->LocalVectorField.Resource)
2943   Вызывает Simulation->LocalVectorField.UpdateTransforms(LocalVectorFieldToWorld)
2947 Записывает в Simulation->Bounds значение SimulationBounds
2950 Если (NewParticles.Num())
2952   Вызывает Exchange(Simulation->NewParticles, NewParticles)
2954 Если (TilesToClear.Num())
2956   Вызывает Exchange(Simulation->TilesToClear, TilesToClear)
2959 Объявляет — const bool bTranslucent = RendersWithTranslucentMaterial();
2960 Объявляет — const bool bSupportsDepthBufferCollision = IsParticleCollisionModeSupported(FXSystem->GetShaderPlatform(), PCM_DepthBuffer);
2965 Объявляет — const EParticleSimulatePhase::Type PrevPhase = Simulation->SimulationPhase;
2966 Если (bTranslucent && Simulation->bWantsCollision && Simulation->CollisionMode == EParticleCollisionMode::SceneDepth)
2968   Записывает в Simulation->SimulationPhase значение bSupportsDepthBufferCollision ? EParticleSimulatePhase::CollisionDepthBuffer : EParticleSimulatePhase::Main
2970 Иначе
2970   Если (Simulation->bWantsCollision && Simulation->CollisionMode == EParticleCollisionMode::DistanceField)
2972     Если (IsParticleCollisionModeSupported(FXSystem->GetShaderPlatform(), PCM_DistanceField))
2974       Записывает в Simulation->SimulationPhase значение EParticleSimulatePhase::CollisionDistanceField
2976     Иначе
2976       Если (bTranslucent && bSupportsDepthBufferCollision)
2979         Записывает в Simulation->SimulationPhase значение EParticleSimulatePhase::CollisionDepthBuffer
2981       Иначе
2983         Записывает в Simulation->SimulationPhase значение EParticleSimulatePhase::Main
2986 Если (Simulation->SimulationPhase != PrevPhase)
2988   Вызывает FXSystem->OnSimulationPhaseChanged(Simulation, PrevPhase)
```

<a id="sym-1342169"></a>

## FGPUSpriteDynamicEmitterData::ReleaseRenderThreadResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2995 · function

```
void FGPUSpriteDynamicEmitterData::ReleaseRenderThreadResources(const FParticleSystemSceneProxy * InOwnerProxy)
```

AST · строки 2995–2997

```
2996 Пустое тело функции.
```

<a id="sym-1342170"></a>

## FGPUSpriteDynamicEmitterData::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 2999 · function

```
void FGPUSpriteDynamicEmitterData::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 2999–3129

```
3001 Объявляет — auto FeatureLevel = ViewFamily.GetFeatureLevel();
3003 Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
3005 Если (RHISupportsGPUParticles() && GFXCascadeGpuSpriteRenderingEnabled)
3007   Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUSpritePreRenderTime)
3009   Вызывает check(Simulation)
3014   Если (Simulation->SimulationIndex != INDEX_NONE && Simulation->VertexBuffer.ParticleCount > 0)
3017     Объявляет — FGPUSpriteEmitterDynamicUniformParameters PerViewDynamicParameters = EmitterDynamicParameters;
3018     Объявляет — FVector2D ObjectNDCPosition;
3019     Объявляет — FVector2D ObjectMacroUVScales;
3020     Вызывает Proxy->GetObjectPositionAndScale(*View,ObjectNDCPosition, ObjectMacroUVScales)
3021     Записывает в PerViewDynamicParameters.MacroUVParameters значение FVector4f(ObjectNDCPosition.X, ObjectNDCPosition.Y, ObjectMacroUVScales.X, ObjectMacroUVScales.Y)
3023     Если (bUseLocalSpace == false)
3025       Вызывает Proxy->UpdateWorldSpacePrimitiveUniformBuffer(RHICmdList)
3028     Объявляет — const bool bTranslucent = RendersWithTranslucentMaterial();
3029     Объявляет — const bool bAllowSorting = FXConsoleVariables::bAllowGPUSorting && bTranslucent;
3033     Объявляет — FParticleSimulationResources* SimulationResources = FXSystem->GetParticleSimulationResources();
3034     Объявляет — FGPUSpriteCollectorResources& CollectorResources = Collector.AllocateOneFrameResource<FGPUSpriteCollectorResources>(FeatureLevel);
3035     Объявляет — FGPUSpriteVertexFactory& VertexFactory = CollectorResources.VertexFactory;
3036     Вызывает VertexFactory.InitResource(RHICmdList)
3040     Записывает в CollectorResources.UniformBuffer значение FGPUSpriteEmitterDynamicUniformBufferRef::CreateUniformBufferImmediate(PerViewDynamicParameters, UniformBuffer_SingleFrame)
3042     Объявляет — FGPUSpriteMeshDataUserData* MeshBatchUserData = nullptr;
3043     Если (bAllowSorting && SortMode == PSORTMODE_DistanceToView)
3045       Если (FXSystem->GetParticleSimulationResources()->SupportTileResizing())
3047         Вызывает UE_LOGF(LogParticles, Warning, "Cascade doesn't support gpu sorting with particle gpu simulation resources resizing")
3049       Иначе
3054         Объявляет — FGPUSortManager::FAllocationInfo SortedIndicesInfo;
3055         Если (FXSystem->AddSortedGPUSimulation(RHICmdList, Simulation, View->ViewMatrices.GetViewOrigin(), bTranslucent, SortedIndicesInfo))
3057           Записывает в MeshBatchUserData значение &Collector.AllocateOneFrameResource<FGPUSpriteMeshDataUserData>()
3058           Записывает в MeshBatchUserData->SortedOffset значение SortedIndicesInfo.BufferOffset
3059           Записывает в MeshBatchUserData->SortedParticleIndicesSRV значение SortedIndicesInfo.BufferSRV
3063     Вызывает check(Simulation->VertexBuffer.IsInitialized())
3064     Вызывает VertexFactory.SetUnsortedParticleIndicesSRV(Simulation->VertexBuffer.VertexBufferSRV)
3066     Объявляет — const int32 ParticleCount = Simulation->VertexBuffer.ParticleCount;
3067     Объявляет — const bool bIsWireframe = ViewFamily.EngineShowFlags.Wireframe;
3070     Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUSpriteRenderingTime)
3072     Объявляет — FParticleSimulationResources* ParticleSimulationResources = FXSystem->GetParticleSimulationResources();
3073     Объявляет — FParticleStateTextures& StateTextures = ParticleSimulationResources->GetVisualizeStateTextures();
3075     Записывает в VertexFactory.EmitterUniformBuffer значение Resources->UniformBuffer
3076     Записывает в VertexFactory.EmitterDynamicUniformBuffer значение CollectorResources.UniformBuffer
3077     Записывает в VertexFactory.PositionTextureRHI значение StateTextures.PositionTextureRHI
3078     Записывает в VertexFactory.VelocityTextureRHI значение StateTextures.VelocityTextureRHI
3079     Записывает в VertexFactory.AttributesTextureRHI значение ParticleSimulationResources->RenderAttributesTexture.TextureRHI
3080     Записывает в VertexFactory.LWCTile значение ParticleSimulationResources->LWCTile
3082     Объявляет — FVector3f TilePageScale;
3083     Записывает в TilePageScale.X значение SimulationResources->SupportTileResizing() ? ((float)(GParticleSimulationDynTextureSizeXY) / (float)SimulationResources->SimulationResourcesSize.X) : 1.0f
3084     Записывает в TilePageScale.Y значение SimulationResources->SupportTileResizing() ? ((float)(GParticleSimulationDynTextureSizeXY) / (float)SimulationResources->SimulationResourcesSize.Y) : 1.0f
3085     Записывает в TilePageScale.Z значение SimulationResources->SupportTileResizing() ? 1.0f : 0.0f
3086     Записывает в VertexFactory.TilePageScale значение TilePageScale
3088     Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
3089     Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
3090     Записывает в BatchElement.IndexBuffer значение &GParticleIndexBuffer
3091     Записывает в BatchElement.NumPrimitives значение MAX_PARTICLES_PER_INSTANCE * 2
3092     Записывает в BatchElement.NumInstances значение ParticleCount / MAX_PARTICLES_PER_INSTANCE
3093     Записывает в BatchElement.FirstIndex значение 0
3094     Записывает в BatchElement.UserData значение MeshBatchUserData
3095     Записывает в Mesh.VertexFactory значение &VertexFactory
3096     Записывает в Mesh.LCI значение NULL
3097     Если ( bUseLocalSpace )
3099       Записывает в BatchElement.PrimitiveUniformBuffer значение Proxy->GetUniformBuffer()
3101     Иначе
3103       Записывает в BatchElement.PrimitiveUniformBuffer значение Proxy->GetWorldSpacePrimitiveUniformBuffer()
3105     Записывает в BatchElement.MinVertexIndex значение 0
3106     Записывает в BatchElement.MaxVertexIndex значение 3
3107     Записывает в Mesh.ReverseCulling значение Proxy->IsLocalToWorldDeterminantNegative()
3108     Записывает в Mesh.CastShadow значение Proxy->GetCastShadow()
3109     Записывает в Mesh.DepthPriorityGroup значение (ESceneDepthPriorityGroup)Proxy->GetDepthPriorityGroup(View)
3110     Записывает в Mesh.MaterialRenderProxy значение GetMaterialRenderProxy()
3111     Записывает в Mesh.Type значение PT_TriangleList
3112     Записывает в Mesh.bCanApplyViewModeOverrides значение true
3113     Записывает в Mesh.bUseWireframeSelectionColoring значение Proxy->IsSelected()
3115     Вызывает Collector.AddMesh(ViewIndex, Mesh)
3118     Объявляет — const bool bHaveLocalVectorField = Simulation && Simulation->LocalVectorField.Resource;
3119     Если (bHaveLocalVectorField && ViewFamily.EngineShowFlags.VectorFields)
3122       Вызывает Simulation->CreateVectorFieldVisualizationVertexFactory(RHICmdList, FeatureLevel)
3123       Вызывает check(Simulation->VectorFieldVisualizationVertexFactory)
3124       Вызывает DrawVectorFieldBounds(Collector.GetPDI(ViewIndex), View, &Simulation->LocalVectorField)
3125       Вызывает GetVectorFieldMesh(Simulation->VectorFieldVisualizationVertexFactory, &Simulation->LocalVectorField, ViewIndex, Collector)
```

<a id="sym-1342171"></a>

## FGPUSpriteDynamicEmitterData::GetMaterialRenderProxy

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3135 · function

```
const FMaterialRenderProxy * FGPUSpriteDynamicEmitterData::GetMaterialRenderProxy() const
```

AST · строки 3135–3139

```
3137 Вызывает check(MaterialProxy)
3138 Возвращает MaterialProxy
```

<a id="sym-1342172"></a>

## FGPUSpriteDynamicEmitterData::GetMaterialRenderProxy

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3141 · function

```
const FMaterialRenderProxy * FGPUSpriteDynamicEmitterData::GetMaterialRenderProxy()
```

AST · строки 3141–3145

```
3143 Вызывает check(MaterialProxy)
3144 Возвращает MaterialProxy
```

<a id="sym-1342173"></a>

## FGPUSpriteDynamicEmitterData::GetSource

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3150 · function

```
const FDynamicEmitterReplayDataBase & FGPUSpriteDynamicEmitterData::GetSource() const
```

Границы Ctags · строки 3150–3154

```
3152 Объявляет — static FDynamicEmitterReplayDataBase DummyData;
3153 Возвращает DummyData
```

<a id="sym-1342174"></a>

## FGPUSpriteDynamicEmitterData::GetMacroUVOverride

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3157 · function

```
const FMacroUVOverride & FGPUSpriteDynamicEmitterData::GetMacroUVOverride() const
```

Границы Ctags · строки 3157–3157

```
3157 Возвращает MacroUVOverride
```

<a id="sym-1342175"></a>

## FGPUSpriteParticleEmitterInstance::FSpawnInfo::FSpawnInfo

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3229 · function

```
FGPUSpriteParticleEmitterInstance::FSpawnInfo::FSpawnInfo()
```

AST · строки 3229–3234

```
3230 Инициализирует — : Count(0) , StartTime(0.0f) , Increment(0.0f)
3233 Пустое тело функции.
```

<a id="sym-1342176"></a>

## FGPUSpriteParticleEmitterInstance::FGPUSpriteParticleEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3240 · function

```
FGPUSpriteParticleEmitterInstance::FGPUSpriteParticleEmitterInstance(IParticleEmitterInstanceOwner & InComponent,FFXSystem * InFXSystem,FGPUSpriteEmitterInfo & InEmitterInfo)
```

AST · строки 3240–3269

```
3241 Инициализирует — : FParticleEmitterInstance(InComponent) , FXSystem(InFXSystem) , EmitterInfo(InEmitterInfo) , LocalVectorFieldRotation(FRotator::ZeroRotator) , PointAttractorStrength(0.0f) , PendingDeltaSeconds(0.0f) , OffsetSeconds(0.0f) , TileToAllocateFrom(INDEX_NONE) , FreeParticlesInTile(0) , AllowedLoopCount(0)
3252 Записывает в Simulation значение new FParticleSimulationGPU()
3253 Если (EmitterInfo.LocalVectorField.Field)
3255   Вызывает EmitterInfo.LocalVectorField.Field->InitInstance(&Simulation->LocalVectorField, /*bPreviewInstance=*/ false)
3257 Записывает в Simulation->bWantsCollision значение InEmitterInfo.bEnableCollision
3258 Записывает в Simulation->CollisionMode значение InEmitterInfo.CollisionMode
3259 Записывает в Simulation->FXSystem значение InFXSystem
3261 Ветка препроцессора — #if TRACK_TILE_ALLOCATIONS
3262   Объявляет — TSet<class FGPUSpriteParticleEmitterInstance*>* EmitterSet = GPUSpriteParticleEmitterInstances.Find(FXSystem);
3263   Если (!EmitterSet)
3265     Записывает в EmitterSet значение &GPUSpriteParticleEmitterInstances.Add(FXSystem,TSet<class FGPUSpriteParticleEmitterInstance*>())
3267   Вызывает EmitterSet->Add(this)
```

<a id="sym-1342177"></a>

## FGPUSpriteParticleEmitterInstance::~FGPUSpriteParticleEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3272 · function

```
FGPUSpriteParticleEmitterInstance::~FGPUSpriteParticleEmitterInstance()
```

AST · строки 3272–3287

```
3274 Вызывает ReleaseSimulationResources()
3275 Вызывает Simulation->Destroy()
3276 Записывает в Simulation значение NULL
3278 Ветка препроцессора — #if TRACK_TILE_ALLOCATIONS
3279   Объявляет — TSet<class FGPUSpriteParticleEmitterInstance*>* EmitterSet = GPUSpriteParticleEmitterInstances.Find(FXSystem);
3280   Вызывает check(EmitterSet)
3281   Вызывает EmitterSet->Remove(this)
3282   Если (EmitterSet->Num() == 0)
3284     Вызывает GPUSpriteParticleEmitterInstances.Remove(FXSystem)
```

<a id="sym-1342178"></a>

## FGPUSpriteParticleEmitterInstance::GetAllocatedTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3292 · function

```
int32 FGPUSpriteParticleEmitterInstance::GetAllocatedTileCount() const
```

Возвращает результат AllocatedTiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3292–3295

```
3294 Возвращает AllocatedTiles.Num()
```

<a id="sym-1342179"></a>

## FGPUSpriteParticleEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3302 · function

```
bool FGPUSpriteParticleEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 3302–3307

```
3304 Объявляет — bool bShouldRender = (ActiveParticles >= 0 || TilesToClear.Num() || NewParticles.Num());
3305 Объявляет — bool bCanRender = (FXSystem != NULL) && (Component.GetFXSystem() == FXSystem);
3306 Возвращает bShouldRender && bCanRender
```

<a id="sym-1342180"></a>

## FGPUSpriteParticleEmitterInstance::GetDynamicData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3312 · function

```
FDynamicEmitterDataBase * FGPUSpriteParticleEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 3312–3533

```
3314 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicEmitterDataBase_GetDynamicData)
3315 Вызывает check(SpriteTemplate)
3316 Вызывает check(FXSystem)
3317 Вызывает check(Component.GetFXSystem() == FXSystem)
3320 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
3321 Если (LODLevel->bEnabled == false || !bEnabled)
3323   Возвращает NULL
3326 Объявляет — const UParticleSystem* Template = Component.GetTemplate();
3328 Объявляет — const bool bLocalSpace = EmitterInfo.RequiredModule->bUseLocalSpace;
3329 Объявляет — const bool bUseTileOffset = bLocalSpace == false && EmitterInfo.RequiredModule->bSupportLargeWorldCoordinates;
3330 Объявляет — FTransform ComponentTransform = Component.GetComponentTransform();
3331 Если (bUseTileOffset)
3333   Вызывает ComponentTransform.AddToTranslation(FVector(Component.GetLWCTile()) * -FLargeWorldRenderScalar::GetTileSize())
3335 Объявляет — const FMatrix ComponentToWorldMatrix = ComponentTransform.ToMatrixWithScale();
3336 Объявляет — const FMatrix ComponentToWorld = (bLocalSpace || EmitterInfo.LocalVectorField.bIgnoreComponentTransform) ? FMatrix::Identity : ComponentToWorldMatrix;
3338 Объявляет — FGPUSpriteDynamicEmitterData* DynamicData = new FGPUSpriteDynamicEmitterData(EmitterInfo.RequiredModule);
3339 Записывает в DynamicData->FXSystem значение FXSystem
3340 Записывает в DynamicData->Resources значение EmitterInfo.Resources
3341 Записывает в DynamicData->MaterialProxy значение GetCurrentMaterial()->GetRenderProxy()
3342 Записывает в DynamicData->bIsMaterialTranslucent значение IsTranslucentBlendMode(*GetCurrentMaterial())
3343 Записывает в DynamicData->Simulation значение Simulation
3344 Записывает в DynamicData->SimulationBounds значение Template->bUseFixedRelativeBoundingBox ? Template->FixedRelativeBoundingBox.TransformBy(Component.GetComponentTransform()) : Component.GetBounds().GetBox()
3345 Записывает в DynamicData->SortMode значение EmitterInfo.RequiredModule->SortMode
3346 Записывает в DynamicData->bSelected значение bSelected
3347 Записывает в DynamicData->bUseLocalSpace значение EmitterInfo.RequiredModule->bUseLocalSpace
3350 Объявляет — const FMatrix VectorFieldComponentToWorld = (bLocalSpace || EmitterInfo.LocalVectorField.bIgnoreComponentTransform) ? FMatrix::Identity : Component.GetComponentTransform().ToMatrixWithScale();
3351 Объявляет — const FRotationMatrix VectorFieldTransform(LocalVectorFieldRotation);
3352 Объявляет — const FMatrix VectorFieldToWorld = VectorFieldTransform * EmitterInfo.LocalVectorField.Transform.ToMatrixWithScale() * VectorFieldComponentToWorld;
3353 Записывает в DynamicData->LocalVectorFieldToWorld значение VectorFieldToWorld
3354 Записывает в DynamicData->LocalVectorFieldIntensity значение EmitterInfo.LocalVectorField.Intensity
3355 Записывает в DynamicData->LocalVectorFieldTightness значение EmitterInfo.LocalVectorField.Tightness
3356 Записывает в DynamicData->bLocalVectorFieldTileX значение EmitterInfo.LocalVectorField.bTileX
3357 Записывает в DynamicData->bLocalVectorFieldTileY значение EmitterInfo.LocalVectorField.bTileY
3358 Записывает в DynamicData->bLocalVectorFieldTileZ значение EmitterInfo.LocalVectorField.bTileZ
3359 Записывает в DynamicData->bLocalVectorFieldUseFixDT значение EmitterInfo.LocalVectorField.bUseFixDT
3362 Записывает в DynamicData->EmitterDynamicParameters.LWCTile значение bUseTileOffset ? Component.GetLWCTile() : FVector3f::ZeroVector
3365 Объявляет — FVector ComponentScale = ComponentTransform.GetScale3D();
3367 Объявляет — const bool bSquare = (EmitterInfo.ScreenAlignment == PSA_Square) || (EmitterInfo.ScreenAlignment == PSA_FacingCameraPosition) || (EmitterInfo.ScreenAlignment == PSA_FacingCameraDistanceBlend);
3371 Записывает в DynamicData->EmitterDynamicParameters.LocalToWorldScale.X значение ComponentScale.X
3372 Записывает в DynamicData->EmitterDynamicParameters.LocalToWorldScale.Y значение (bSquare) ? ComponentScale.X : ComponentScale.Y
3375 Объявляет — const FMatrix& LocalToWorld = ComponentToWorld;
3376 Объявляет — const EParticleAxisLock LockAxisFlag = (EParticleAxisLock)EmitterInfo.LockAxisFlag;
3377 Записывает в DynamicData->EmitterDynamicParameters.AxisLockRight значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
3378 Записывает в DynamicData->EmitterDynamicParameters.AxisLockUp значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
3380 Если (LockAxisFlag != EPAL_NONE)
3382   Объявляет — FVector AxisLockUp, AxisLockRight;
3383   Объявляет — const FMatrix& AxisLocalToWorld = bLocalSpace ? LocalToWorld : FMatrix::Identity;
3384   Объявляет — extern void ComputeLockedAxes(EParticleAxisLock, const FMatrix&, FVector&, FVector&);
3385   Вызывает ComputeLockedAxes( LockAxisFlag, AxisLocalToWorld, AxisLockUp, AxisLockRight )
3387   Записывает в DynamicData->EmitterDynamicParameters.AxisLockRight значение (FVector3f)AxisLockRight
3388   Записывает в DynamicData->EmitterDynamicParameters.AxisLockRight.W значение 1.0f
3389   Записывает в DynamicData->EmitterDynamicParameters.AxisLockUp значение (FVector3f)AxisLockUp
3390   Записывает в DynamicData->EmitterDynamicParameters.AxisLockUp.W значение 1.0f
3395 Объявляет — FVector4 ColorOverLife(1.0f, 1.0f, 1.0f, 1.0f);
3396 Объявляет — FVector4 ColorScaleOverLife(1.0f, 1.0f, 1.0f, 1.0f);
3397 Если ( EmitterInfo.DynamicColorScale.IsCreated() )
3399   Записывает в ColorScaleOverLife значение EmitterInfo.DynamicColorScale.GetValue(0.0f,Component.GetDistributionData())
3401 Если ( EmitterInfo.DynamicAlphaScale.IsCreated() )
3403   Записывает в ColorScaleOverLife.W значение EmitterInfo.DynamicAlphaScale.GetValue(0.0f,Component.GetDistributionData())
3406 Если ( EmitterInfo.DynamicColor.IsCreated() )
3408   Записывает в ColorOverLife значение EmitterInfo.DynamicColor.GetValue(0.0f,Component.GetDistributionData())
3410 Если ( EmitterInfo.DynamicAlpha.IsCreated() )
3412   Записывает в ColorOverLife.W значение EmitterInfo.DynamicAlpha.GetValue(0.0f,Component.GetDistributionData())
3414 Записывает в DynamicData->EmitterDynamicParameters.DynamicColor значение FVector4f(ColorOverLife * ColorScaleOverLife)
3416 Записывает в DynamicData->MacroUVOverride.bOverride значение LODLevel->RequiredModule->bOverrideSystemMacroUV
3417 Записывает в DynamicData->MacroUVOverride.Radius значение LODLevel->RequiredModule->MacroUVRadius
3418 Записывает в DynamicData->MacroUVOverride.Position значение FVector3f(LODLevel->RequiredModule->MacroUVPosition)
3420 Записывает в DynamicData->EmitterDynamicParameters.EmitterInstRandom значение EmitterInstRandom
3422 Объявляет — const bool bSimulateGPUParticles = FXConsoleVariables::bFreezeGPUSimulation == false && FXConsoleVariables::bFreezeParticleSimulation == false && RHISupportsGPUParticles();
3427 Если (bSimulateGPUParticles)
3429   Объявляет — float& DeltaSecondsInFix = DynamicData->PerFrameSimulationParameters.DeltaSecondsInFix;
3430   Объявляет — int32& NumIterationsInFix = DynamicData->PerFrameSimulationParameters.NumIterationsInFix;
3432   Объявляет — float& DeltaSecondsInVar = DynamicData->PerFrameSimulationParameters.DeltaSecondsInVar;
3433   Объявляет — int32& NumIterationsInVar = DynamicData->PerFrameSimulationParameters.NumIterationsInVar;
3435   Объявляет — const float FixDeltaSeconds = CVarGPUParticleFixDeltaSeconds.GetValueOnAnyThread();
3436   Объявляет — const float FixTolerance = CVarGPUParticleFixTolerance.GetValueOnAnyThread();
3437   Объявляет — const int32 MaxNumIterations = CVarGPUParticleMaxNumIterations.GetValueOnAnyThread();
3439   Записывает в DeltaSecondsInFix значение FixDeltaSeconds
3440   Записывает в NumIterationsInFix значение 0
3442   Записывает в DeltaSecondsInVar значение PendingDeltaSeconds + OffsetSeconds
3443   Записывает в NumIterationsInVar значение 1
3444   Записывает в OffsetSeconds значение 0
3447   Если (FixDeltaSeconds > 0)
3449     Если (!DynamicData->bLocalVectorFieldUseFixDT)
3452       Вызывает Swap(DeltaSecondsInFix, DeltaSecondsInVar)
3453       Вызывает Swap(NumIterationsInFix, NumIterationsInVar)
3455     Иначе
3458       Записывает в NumIterationsInFix значение FMath::FloorToInt(DeltaSecondsInVar / FixDeltaSeconds)
3459       Обновляет DeltaSecondsInVar операцией -= с NumIterationsInFix * FixDeltaSeconds
3461       Объявляет — float SecondsInFix = NumIterationsInFix * FixDeltaSeconds;
3463       Объявляет — const float RelativeVar = DeltaSecondsInVar / FixDeltaSeconds;
3466       Если (NumIterationsInFix > 0 && RelativeVar < FixTolerance)
3468         Обновляет SecondsInFix операцией += с DeltaSecondsInVar
3469         Записывает в DeltaSecondsInVar значение 0
3470         Записывает в NumIterationsInVar значение 0
3473       Иначе
3473         Если (1.f - RelativeVar < FixTolerance)
3475           Обновляет SecondsInFix операцией += с DeltaSecondsInVar
3476           Обновляет NumIterationsInFix операцией += с 1
3477           Записывает в DeltaSecondsInVar значение 0
3478           Записывает в NumIterationsInVar значение 0
3482         Иначе
3482           Если (NumIterationsInFix > 0)
3484             Объявляет — const float TransferedSeconds = FixTolerance * FixDeltaSeconds;
3485             Обновляет DeltaSecondsInVar операцией -= с TransferedSeconds
3486             Обновляет SecondsInFix операцией += с TransferedSeconds
3489       Если (NumIterationsInFix > 0)
3492         Записывает в NumIterationsInFix значение FMath::Min<int32>(NumIterationsInFix, MaxNumIterations)
3493         Записывает в DeltaSecondsInFix значение SecondsInFix / (float)NumIterationsInFix
3496       Записывает в OffsetSeconds значение DeltaSecondsInVar
3499     Ветка препроцессора — #if STATS
3500       Если (NumIterationsInFix + NumIterationsInVar == 1)
3502         Вызывает INC_DWORD_STAT_BY(STAT_GPUSingleIterationEmitters, 1)
3504       Иначе
3504         Если (NumIterationsInFix + NumIterationsInVar > 1)
3506           Вызывает INC_DWORD_STAT_BY(STAT_GPUMultiIterationsEmitters, 1)
3512   Объявляет — const FVector3f PointAttractorPosition = FVector4f(ComponentToWorld.TransformPosition(EmitterInfo.PointAttractorPosition));
3513   Записывает в DynamicData->PerFrameSimulationParameters.PointAttractor значение FVector4f(PointAttractorPosition, EmitterInfo.PointAttractorRadiusSq)
3514   Записывает в DynamicData->PerFrameSimulationParameters.PositionOffsetAndAttractorStrength значение FVector4f(FVector3f(PositionOffsetThisTick), PointAttractorStrength)
3515   Записывает в DynamicData->PerFrameSimulationParameters.LocalToWorldScale значение DynamicData->EmitterDynamicParameters.LocalToWorldScale
3516   Записывает в DynamicData->PerFrameSimulationParameters.DeltaSeconds значение PendingDeltaSeconds
3517   Записывает в DynamicData->PerFrameSimulationParameters.LWCTile значение bUseTileOffset ? Component.GetLWCTile() : FVector3f::ZeroVector
3518   Вызывает Exchange(DynamicData->TilesToClear, TilesToClear)
3519   Вызывает Exchange(DynamicData->NewParticles, NewParticles)
3521 Вызывает FreeNewParticleArray(NewParticles)
3522 Записывает в PendingDeltaSeconds значение 0.0f
3523 Записывает в PositionOffsetThisTick значение FVector::ZeroVector
3525 Если (Simulation->bDirty_GameThread)
3527   Вызывает Simulation->InitResources(AllocatedTiles, EmitterInfo.Resources)
3529 Вызывает check(!Simulation->bReleased_GameThread)
3530 Вызывает check(!Simulation->bDestroyed_GameThread)
3532 Возвращает DynamicData
```

<a id="sym-1342181"></a>

## FGPUSpriteParticleEmitterInstance::Init

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3538 · function

```
void FGPUSpriteParticleEmitterInstance::Init()
```

AST · строки 3538–3613

```
3540 Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUSpriteEmitterInstance_Init)
3542 Вызывает FParticleEmitterInstance::Init()
3544 Если (EmitterInfo.RequiredModule)
3546   Записывает в MaxActiveParticles значение 0
3547   Записывает в ActiveParticles значение 0
3548   Записывает в AllowedLoopCount значение EmitterInfo.RequiredModule->EmitterLoops
3550 Иначе
3552   Записывает в MaxActiveParticles значение 0
3553   Записывает в ActiveParticles значение 0
3554   Записывает в AllowedLoopCount значение 0
3557 Вызывает check(AllocatedTiles.Num() == TileTimeOfDeath.Num())
3558 Записывает в FreeParticlesInTile значение 0
3560 Вызывает RandomStream.Initialize(Component.GetRandomStream().FRand())
3561 Записывает в EmitterInstRandom значение RandomStream.GetFraction()
3563 Объявляет — FParticleSimulationResources* ParticleSimulationResources = FXSystem->GetParticleSimulationResources();
3564 Объявляет — const bool bUseTileOffset = EmitterInfo.RequiredModule->bUseLocalSpace == false && EmitterInfo.RequiredModule->bSupportLargeWorldCoordinates;
3565 Записывает в ParticleSimulationResources->LWCTile значение bUseTileOffset ? Component.GetLWCTile() : FVector3f::ZeroVector
3566 Объявляет — const int32 MinTileCount = GetMinTileCount();
3567 Объявляет — int32 NumAllocated = 0;
3569 Цикл с условием — while (AllocatedTiles.Num() < MinTileCount)
3571   Объявляет — uint32 TileIndex = ParticleSimulationResources->AllocateTile();
3572   Если ( TileIndex != INDEX_NONE )
3574     Вызывает AllocatedTiles.Add( TileIndex )
3575     Вызывает TileTimeOfDeath.Add( 0.0f )
3576     Операция — NumAllocated++
3578   Иначе
3580     Выходит из ближайшего цикла или switch — break;
3585 Ветка препроцессора — #if TRACK_TILE_ALLOCATIONS
3586   Вызывает UE_LOGF(LogParticles,VeryVerbose, "%ls|%ls|0x%016x [Init] %d tiles", *Component->GetName(),*Component->Template->GetName(),(PTRINT)this, AllocatedTiles.Num())
3591 Объявляет — bool bClearExistingParticles = false;
3592 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->LODLevels[0];
3593 Если (LODLevel)
3595   Объявляет — UParticleModuleTypeDataGpu* TypeDataModule = CastChecked<UParticleModuleTypeDataGpu>(LODLevel->TypeDataModule);
3596   Записывает в bClearExistingParticles значение TypeDataModule->bClearExistingParticlesOnInit
3599 Если (bClearExistingParticles || ActiveTiles.Num() != AllocatedTiles.Num())
3601   Вызывает ActiveTiles.Init(false, AllocatedTiles.Num())
3602   Вызывает ClearAllocatedTiles()
3605 Записывает в Simulation->bDirty_GameThread значение true
3606 Вызывает FXSystem->AddGPUSimulation(Simulation)
3608 Записывает в CurrentMaterial значение EmitterInfo.RequiredModule ? EmitterInfo.RequiredModule->Material : UMaterial::GetDefaultMaterial(MD_Surface)
3610 Вызывает InitLocalVectorField()
3612 Записывает в WeakWorld значение Component.GetWeakWorld()
```

<a id="sym-1342182"></a>

## FGPUSpriteParticleEmitterInstance::ReserveNewParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3615 · function

```
FORCENOINLINE void FGPUSpriteParticleEmitterInstance::ReserveNewParticles(int32 Num)
```

AST · строки 3615–3628

```
3617 Если (Num)
3619   Если (!(NewParticles.Num() + NewParticles.GetSlack()))
3621     Вызывает GetNewParticleArray(NewParticles, Num)
3623   Иначе
3625     Вызывает NewParticles.Reserve(Num)
```

<a id="sym-1342183"></a>

## FGPUSpriteParticleEmitterInstance::Tick

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3633 · function

```
void FGPUSpriteParticleEmitterInstance::Tick(float DeltaSeconds,bool bSuppressSpawning)
```

AST · строки 3633–3806

```
3635 Вызывает FreeNewParticleArray(NewParticles)
3637 Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUSpriteTickTime)
3639 Вызывает check(AllocatedTiles.Num() == TileTimeOfDeath.Num())
3641 Если (FXConsoleVariables::bFreezeGPUSimulation || FXConsoleVariables::bFreezeParticleSimulation || !RHISupportsGPUParticles())
3645   Завершает вызов без значения
3649 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
3652 Объявляет — float EmitterDelay = Tick_EmitterTimeSetup( DeltaSeconds, LODLevel );
3654 Записывает в Simulation->bEnabled значение bEnabled
3655 Если (bEnabled)
3659   Если (Component.GetIsWarmingUp() && Component.GetWarmupTime() - SecondsSinceCreation > EmitterInfo.MaxLifetime)
3662     Записывает в bSuppressSpawning значение true
3666   Объявляет — int32 ActiveTileCount = MarkTilesInactive();
3669   Вызывает Tick_ModuleUpdate(DeltaSeconds, LODLevel)
3672   Объявляет — bool bRefreshTiles = false;
3673   Объявляет — const bool bPreventSpawning = bHaltSpawning || bHaltSpawningExternal || bSuppressSpawning;
3674   Объявляет — const bool bValidEmitterTime = (EmitterTime >= 0.0f);
3675   Объявляет — const bool bValidLoop = AllowedLoopCount == 0 || LoopCount < AllowedLoopCount;
3676   Если (!bPreventSpawning && bValidEmitterTime && bValidLoop)
3678     Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUSpriteSpawnTime)
3681     Объявляет — FSpawnInfo BurstInfo;
3682     Объявляет — int32 LeftoverBurst = 0;
3684     Объявляет — float BurstDeltaTime = DeltaSeconds;
3685     Вызывает GetCurrentBurstRateOffset(BurstDeltaTime, BurstInfo.Count)
3687     Обновляет BurstInfo.Count операцией += с ForceBurstSpawnedParticles.Num()
3689     Если (BurstInfo.Count > FXConsoleVariables::MaxGPUParticlesSpawnedPerFrame)
3691       Записывает в LeftoverBurst значение BurstInfo.Count - FXConsoleVariables::MaxGPUParticlesSpawnedPerFrame
3692       Записывает в BurstInfo.Count значение FXConsoleVariables::MaxGPUParticlesSpawnedPerFrame
3698     Объявляет — FSpawnInfo SpawnInfo = GetNumParticlesToSpawn(DeltaSeconds);
3699     Обновляет SpawnInfo.Count операцией += с ForceSpawnedParticles.Num()
3701     Объявляет — float SpawnRateMult = SpriteTemplate->GetQualityLevelSpawnRateMult();
3702     Обновляет SpawnInfo.Count операцией *= с SpawnRateMult
3703     Обновляет BurstInfo.Count операцией *= с SpawnRateMult
3705     Объявляет — int32 FirstBurstParticleIndex = NewParticles.Num();
3707     Вызывает ReserveNewParticles(FirstBurstParticleIndex + BurstInfo.Count + SpawnInfo.Count)
3709     Записывает в BurstInfo.Count значение AllocateTilesForParticles(NewParticles, BurstInfo.Count, ActiveTileCount, FXSystem->GetParticleSimulationResources())
3711     Объявляет — int32 FirstSpawnParticleIndex = NewParticles.Num();
3712     Записывает в SpawnInfo.Count значение AllocateTilesForParticles(NewParticles, SpawnInfo.Count, ActiveTileCount, FXSystem->GetParticleSimulationResources())
3713     Обновляет SpawnFraction операцией += с LeftoverBurst
3715     Если (BurstInfo.Count > 0)
3718       Вызывает BuildNewParticles(NewParticles.GetData() + FirstBurstParticleIndex, BurstInfo, ForceBurstSpawnedParticles)
3721     Если (SpawnInfo.Count > 0)
3724       Вызывает BuildNewParticles(NewParticles.GetData() + FirstSpawnParticleIndex, SpawnInfo, ForceSpawnedParticles)
3727     Вызывает FreeNewParticleArray(ForceSpawnedParticles)
3728     Вызывает FreeNewParticleArray(ForceBurstSpawnedParticles)
3730     Объявляет — int32 NewParticleCount = BurstInfo.Count + SpawnInfo.Count;
3731     Вызывает INC_DWORD_STAT_BY(STAT_GPUSpritesSpawned, NewParticleCount)
3732     Ветка препроцессора — #if STATS
3733       Если (NewParticleCount > FXConsoleVariables::GPUSpawnWarningThreshold)
3735         Вызывает UE_LOGF(LogParticles,Warning,"Spawning %d GPU particles in one frame[%d]: %ls/%ls", NewParticleCount, GFrameNumber, *SpriteTemplate->GetOuter()->GetName(), *SpriteTemplate->EmitterName.ToString() )
3745     Если (Component.GetIsWarmingUp())
3747       Вызывает SimulateWarmupParticles( NewParticles.GetData() + (NewParticles.Num() - NewParticleCount), NewParticleCount, Component.GetWarmupTime() - SecondsSinceCreation )
3753   Иначе
3753     Если (bFakeBurstsWhenSpawningSupressed)
3755       Вызывает FakeBursts()
3759   Вызывает FreeInactiveTiles()
3762   Если (EmitterInfo.RequiredModule->Material)
3764     Записывает в CurrentMaterial значение EmitterInfo.RequiredModule->Material
3768   Вызывает TickLocalVectorField(DeltaSeconds)
3771   Вызывает EmitterInfo.PointAttractorStrength.GetValue(EmitterTime, &PointAttractorStrength)
3774   Записывает в PendingDeltaSeconds значение DeltaSeconds
3777   Записывает в ActiveParticles значение ActiveTileCount * GParticlesPerTile
3778   Вызывает INC_DWORD_STAT_BY(STAT_GPUSpriteParticles, ActiveParticles)
3781   Обновляет EmitterTime операцией += с EmitterDelay
3784   Вызывает UpdateBoundingBox(DeltaSeconds)
3787   Вызывает Tick_ModuleFinalUpdate(DeltaSeconds, LODLevel)
3790   Если (Simulation->bDirty_GameThread)
3792     Вызывает Simulation->InitResources(AllocatedTiles, EmitterInfo.Resources)
3795   Вызывает CheckEmitterFinished()
3797 Иначе
3800   Обновляет EmitterTime операцией += с EmitterDelay
3802   Вызывает FakeBursts()
3805 Вызывает check(AllocatedTiles.Num() == TileTimeOfDeath.Num())
```

<a id="sym-1342184"></a>

## FGPUSpriteParticleEmitterInstance::ClearAllocatedTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3811 · function

```
void FGPUSpriteParticleEmitterInstance::ClearAllocatedTiles()
```

AST · строки 3811–3818

```
3813 Вызывает TilesToClear.Reset()
3814 Записывает в TilesToClear значение AllocatedTiles
3815 Записывает в TileToAllocateFrom значение INDEX_NONE
3816 Записывает в FreeParticlesInTile значение 0
3817 Вызывает ActiveTiles.Init(false,ActiveTiles.Num())
```

<a id="sym-1342185"></a>

## FGPUSpriteParticleEmitterInstance::KillParticlesForced

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3824 · function

```
void FGPUSpriteParticleEmitterInstance::KillParticlesForced(bool bFireEvents)
```

AST · строки 3824–3835

```
3827 Вызывает ClearAllocatedTiles()
3829 Вызывает FreeInactiveTiles()
3831 Если (Simulation->bDirty_GameThread)
3833   Вызывает Simulation->InitResources(AllocatedTiles, EmitterInfo.Resources)
```

<a id="sym-1342186"></a>

## FGPUSpriteParticleEmitterInstance::OnDeactivateSystem

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3840 · function

```
void FGPUSpriteParticleEmitterInstance::OnDeactivateSystem()
```

AST · строки 3840–3842

```
3841 Пустое тело функции.
```

<a id="sym-1342187"></a>

## FGPUSpriteParticleEmitterInstance::Rewind

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3844 · function

```
void FGPUSpriteParticleEmitterInstance::Rewind()
```

AST · строки 3844–3855

```
3846 Вызывает FParticleEmitterInstance::Rewind()
3847 Вызывает InitLocalVectorField()
3849 Вызывает FreeInactiveTiles()
3851 Если (Simulation->bDirty_GameThread)
3853   Вызывает Simulation->InitResources(AllocatedTiles, EmitterInfo.Resources)
```

<a id="sym-1342188"></a>

## FGPUSpriteParticleEmitterInstance::HasCompleted

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3860 · function

```
bool FGPUSpriteParticleEmitterInstance::HasCompleted()
```

AST · строки 3860–3867

```
3862 Если ( AllowedLoopCount == 0 || LoopCount < AllowedLoopCount )
3864   Возвращает false
3866 Возвращает ActiveParticles == 0
```

<a id="sym-1342189"></a>

## FGPUSpriteParticleEmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3875 · function

```
void FGPUSpriteParticleEmitterInstance::ForceUpdateBoundingBox()
```

AST · строки 3875–3905

```
3877 Если ( !GIsEditor )
3879   Вызывает UE_LOGF(LogParticles, Warning, "ForceUpdateBoundingBox called on a GPU sprite emitter outside of the Editor!" )
3880   Завершает вызов без значения
3883 Объявляет — ERHIFeatureLevel::Type FeatureLevel = FXSystem->GetFeatureLevel();
3885 Объявляет — FGPUSpriteParticleEmitterInstance* EmitterInstance = this;
3886 Вызывает ENQUEUE_RENDER_COMMAND(FComputeGPUSpriteBoundsCommand)( [EmitterInstance, FeatureLevel](FRHICommandListImmediate& RHICmdList) { EmitterInstance->ParticleBoundingBox = ComputeParticleBounds( RHICmdList, FeatureLevel, EmitterInstance->Simulation->VertexBuffer.VertexBufferSRV, EmitterInstance->FXSystem->GetParticleSimulationResources()->GetVisualizeStateTextures().PositionTextureRHI, EmitterInstance->Simulation->VertexBuffer.ParticleCount, EmitterInstance->FXSystem->GetParticleSimulationResources() ); })
3898 Вызывает FlushRenderingCommands()
3901 Объявляет — const float MaxSizeX = EmitterInfo.Resources->UniformParameters.MiscScale.X + EmitterInfo.Resources->UniformParameters.MiscBias.X;
3902 Объявляет — const float MaxSizeY = EmitterInfo.Resources->UniformParameters.MiscScale.Y + EmitterInfo.Resources->UniformParameters.MiscBias.Y;
3903 Объявляет — const float MaxSize = FMath::Max<float>( MaxSizeX, MaxSizeY );
3904 Записывает в ParticleBoundingBox значение ParticleBoundingBox.ExpandBy( MaxSize )
```

<a id="sym-1342190"></a>

## FGPUSpriteParticleEmitterInstance::ForceUpdateBoundingBox::__anonf233abb30b02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3888 · function

```
FGPUSpriteParticleEmitterInstance::ForceUpdateBoundingBox::__anonf233abb30b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3888–3897

```
3887 Захват лямбды — [EmitterInstance, FeatureLevel]
3889 Записывает в EmitterInstance->ParticleBoundingBox значение ComputeParticleBounds( RHICmdList, FeatureLevel, EmitterInstance->Simulation->VertexBuffer.VertexBufferSRV, EmitterInstance->FXSystem->GetParticleSimulationResources()->GetVisualizeStateTextures().PositionTextureRHI, EmitterInstance->Simulation->VertexBuffer.ParticleCount, EmitterInstance->FXSystem->GetParticleSimulationResources() )
```

<a id="sym-1342191"></a>

## FGPUSpriteParticleEmitterInstance::MarkTilesInactive

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3912 · function

```
int32 FGPUSpriteParticleEmitterInstance::MarkTilesInactive()
```

AST · строки 3912–3933

```
3914 Объявляет — int32 ActiveTileCount = 0;
3915 Цикл — for (TBitArray<>::FConstIterator BitIt(ActiveTiles); BitIt; ++BitIt)
3917   Объявляет — const int32 BitIndex = BitIt.GetIndex();
3918   Если (TileTimeOfDeath[BitIndex] <= SecondsSinceCreation)
3920     Записывает в ActiveTiles.AccessCorrespondingBit(BitIt) значение false
3921     Если ( TileToAllocateFrom == BitIndex )
3923       Записывает в TileToAllocateFrom значение INDEX_NONE
3924       Записывает в FreeParticlesInTile значение 0
3927   Иначе
3929     Операция — ActiveTileCount++
3932 Возвращает ActiveTileCount
```

<a id="sym-1342192"></a>

## FGPUSpriteParticleEmitterInstance::InitLocalVectorField

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3938 · function

```
void FGPUSpriteParticleEmitterInstance::InitLocalVectorField()
```

AST · строки 3938–3961

```
3940 Записывает в LocalVectorFieldRotation значение FMath::LerpRange( EmitterInfo.LocalVectorField.MinInitialRotation, EmitterInfo.LocalVectorField.MaxInitialRotation, RandomStream.GetFraction() )
3949 Если (!Simulation->bDestroyed_GameThread)
3951   Объявляет — FVectorFieldResource* Resource = Simulation->LocalVectorField.Resource.GetReference();
3952   Если (Resource)
3954     Вызывает ENQUEUE_RENDER_COMMAND(FResetVectorFieldCommand)( [Resource](FRHICommandList& RHICmdList) { Resource->ResetVectorField(); })
```

<a id="sym-1342193"></a>

## FGPUSpriteParticleEmitterInstance::InitLocalVectorField::__anonf233abb30c02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3956 · function

```
FGPUSpriteParticleEmitterInstance::InitLocalVectorField::__anonf233abb30c02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 3956–3958

```
3955 Захват лямбды — [Resource]
3957 Вызывает Resource->ResetVectorField()
```

<a id="sym-1342194"></a>

## FGPUSpriteParticleEmitterInstance::GetMinTileCount

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3966 · function

```
int32 FGPUSpriteParticleEmitterInstance::GetMinTileCount()
```

AST · строки 3966–3975

```
3968 Если (AllowedLoopCount == 0 && Component.IsActive() && GetCurrentLODLevelChecked()->bEnabled)
3970   Объявляет — const int32 EstMaxTiles = (EmitterInfo.MaxParticleCount + GParticlesPerTile - 1) / GParticlesPerTile;
3971   Объявляет — const int32 SlackTiles = FMath::CeilToInt(FXConsoleVariables::ParticleSlackGPU * (float)EstMaxTiles);
3972   Возвращает FMath::Min<int32>(EstMaxTiles + SlackTiles, FXConsoleVariables::MaxParticleTilePreAllocation)
3974 Возвращает 0
```

<a id="sym-1342195"></a>

## FGPUSpriteParticleEmitterInstance::FreeInactiveTiles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 3981 · function

```
int32 FGPUSpriteParticleEmitterInstance::FreeInactiveTiles()
```

AST · строки 3981–4010

```
3983 Объявляет — const int32 MinTileCount = GetMinTileCount();
3984 Объявляет — int32 TilesToFree = 0;
3985 Объявляет — TBitArray<>::FConstReverseIterator BitIter(ActiveTiles);
3986 Цикл с условием — while (BitIter && BitIter.GetIndex() >= MinTileCount)
3988   Если (BitIter.GetValue())
3990     Выходит из ближайшего цикла или switch — break;
3992   Операция — ++TilesToFree
3993   Операция — ++BitIter
3995 Если (TilesToFree > 0)
3997   Объявляет — FParticleSimulationResources* SimulationResources = FXSystem->GetParticleSimulationResources();
3998   Объявляет — const int32 FirstTileIndex = AllocatedTiles.Num() - TilesToFree;
3999   Объявляет — const int32 LastTileIndex = FirstTileIndex + TilesToFree;
4000   Цикл — for (int32 TileIndex = FirstTileIndex; TileIndex < LastTileIndex; ++TileIndex)
4002     Вызывает SimulationResources->FreeTile(AllocatedTiles[TileIndex])
4004   Вызывает ActiveTiles.RemoveAt(FirstTileIndex, TilesToFree)
4005   Вызывает AllocatedTiles.RemoveAt(FirstTileIndex, TilesToFree)
4006   Вызывает TileTimeOfDeath.RemoveAt(FirstTileIndex, TilesToFree)
4007   Записывает в Simulation->bDirty_GameThread значение true
4009 Возвращает TilesToFree
```

<a id="sym-1342196"></a>

## FGPUSpriteParticleEmitterInstance::ReleaseSimulationResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4015 · function

```
void FGPUSpriteParticleEmitterInstance::ReleaseSimulationResources()
```

AST с фрагментами · строки 4015–4076

```
4017 Объявляет — auto GetWorldFXSystem = [](TWeakObjectPtr<UWorld> InWeakWorld) -> FFXSystem* { UWorld* World = InWeakWorld.Get(); if (World && World->Scene) { if (FFXSystemInterface* FXSystemInterface = World->Scene->GetFXSystem()) { return static_cast<FFXSystem*>(FXSystemInterface->GetInterface(FFXSystem::Name)); } } return nullptr; };
4031 Если (FXSystem)
4036   Объявляет — FFXSystem* WorldFXSystem = GetWorldFXSystem(WeakWorld);
4037   Если ( WorldFXSystem == FXSystem )
4039     Вызывает FXSystem->RemoveGPUSimulation(Simulation)
4040     Если ( FParticleSimulationResources* ParticleSimulationResources = FXSystem->GetParticleSimulationResources() )
4042       Объявляет — const int32 TileCount = AllocatedTiles.Num();
4043       Цикл — for (int32 ActiveTileIndex = 0; ActiveTileIndex < TileCount; ++ActiveTileIndex)
4045         Объявляет — const uint32 TileIndex = AllocatedTiles[ActiveTileIndex];
4046         Вызывает ParticleSimulationResources->FreeTile(TileIndex)
4048       Вызывает AllocatedTiles.Reset()
4049       Ветка препроцессора — #if TRACK_TILE_ALLOCATIONS
4050         Вызывает UE_LOGF(LogParticles, VeryVerbose, "%ls|%ls|0x%016p [ReleaseSimulationResources] %d tiles", *Component.GetName(), *Component.Template->GetName(), (PTRINT)this, AllocatedTiles.Num())
4057 Иначе
4059   Если (AllocatedTiles.Num())
4061     Вызывает UE_LOG(LogParticles, Warning, TEXT("%s|%s|0x%016p [ReleaseSimulationResources] LEAKING %d tiles FXSystem=0x%016" PTRINT_x_FMT), *Component.GetName(), *Component.GetTemplate()->GetName(), this, AllocatedTiles.Num(), (PTRINT)FXSystem)
4067 Вызывает ActiveTiles.Reset()
4068 Вызывает AllocatedTiles.Reset()
4069 Вызывает TileTimeOfDeath.Reset()
4070 Вызывает TilesToClear.Reset()
4072 Записывает в TileToAllocateFrom значение INDEX_NONE
4073 Записывает в FreeParticlesInTile значение 0
4075 Вызывает Simulation->BeginReleaseResources()
```

<a id="sym-1342197"></a>

## FGPUSpriteParticleEmitterInstance::ReleaseSimulationResources::__anonf233abb30d02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4019 · function

```
FFXSystem * FGPUSpriteParticleEmitterInstance::ReleaseSimulationResources::__anonf233abb30d02(TWeakObjectPtr<UWorld> InWeakWorld)
```

Лямбда AST · строки 4019–4029

```
4018 Захват лямбды — []
4020 Объявляет — UWorld* World = InWeakWorld.Get();
4021 Если (World && World->Scene)
4023   Если (FFXSystemInterface* FXSystemInterface = World->Scene->GetFXSystem())
4025     Возвращает static_cast<FFXSystem*>(FXSystemInterface->GetInterface(FFXSystem::Name))
4028 Возвращает nullptr
```

<a id="sym-1342198"></a>

## FGPUSpriteParticleEmitterInstance::AllocateTilesForParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4085 · function

```
int32 FGPUSpriteParticleEmitterInstance::AllocateTilesForParticles(TArray<FNewParticle> & InNewParticles,int32 NumNewParticles,int32 & ActiveTileCount,const FParticleSimulationResources * ParticleSimulationResources)
```

AST · строки 4085–4154

```
4087 Если (!NumNewParticles)
4089   Возвращает 0
4092 Объявляет — bool bAllowResizing = ParticleSimulationResources->SupportTileResizing();
4093 Объявляет — float TileCountX = ParticleSimulationResources->ParticleSimulationTileCountX;
4094 Объявляет — float TileCountY = ParticleSimulationResources->ParticleSimulationTileCountY;
4095 Объявляет — float TextureSizeX = bAllowResizing ? GParticleSimulationDynTextureSizeXY : GParticleSimulationTextureSizeX;
4096 Объявляет — float TextureSizeY = bAllowResizing ? GParticleSimulationDynTextureSizeXY : GParticleSimulationTextureSizeY;
4099 Объявляет — FParticleSimulationResources* SimulationResources = FXSystem->GetParticleSimulationResources();
4100 Объявляет — uint32 TileIndex = (AllocatedTiles.IsValidIndex(TileToAllocateFrom)) ? AllocatedTiles[TileToAllocateFrom] % ParticleSimulationResources->ParticleSimulationTileCount : INDEX_NONE;
4101 Объявляет — FVector2D TileOffset( FMath::Fractional((float)TileIndex / TileCountX), FMath::Fractional(FMath::TruncToFloat((float)TileIndex / TileCountX) / TileCountY) );
4106 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < NumNewParticles; ++ParticleIndex)
4108   Если (FreeParticlesInTile <= 0)
4111     Если (ActiveTileCount < AllocatedTiles.Num())
4113       Записывает в TileToAllocateFrom значение ActiveTiles.FindAndSetFirstZeroBit()
4115     Иначе
4117       Объявляет — uint32 NewTile = SimulationResources->AllocateTile();
4118       Если (NewTile == INDEX_NONE)
4121         Вызывает UE_LOGF(LogParticles,Warning, "Failed to allocate tiles for %ls! %d new particles truncated to %d.", *Component.GetTemplate()->GetName(), NumNewParticles, ParticleIndex)
4124         Возвращает ParticleIndex
4127       Записывает в TileToAllocateFrom значение AllocatedTiles.Add(NewTile)
4128       Вызывает TileTimeOfDeath.Add(0.0f)
4129       Вызывает TilesToClear.Add(NewTile)
4130       Вызывает ActiveTiles.Add(true)
4131       Записывает в Simulation->bDirty_GameThread значение true
4134     Операция — ActiveTileCount++
4137     Записывает в TileIndex значение AllocatedTiles[TileToAllocateFrom] % ParticleSimulationResources->ParticleSimulationTileCount
4138     Записывает в TileOffset.X значение FMath::Fractional((float)TileIndex / TileCountX)
4139     Записывает в TileOffset.Y значение FMath::Fractional(FMath::TruncToFloat((float)TileIndex / TileCountX) / TileCountY)
4140     Записывает в FreeParticlesInTile значение GParticlesPerTile
4142   Объявляет — FNewParticle& Particle = InNewParticles.AddDefaulted_GetRef();
4143   Объявляет — const int32 SubTileIndex = GParticlesPerTile - FreeParticlesInTile;
4144   Объявляет — const int32 SubTileX = SubTileIndex % GParticleSimulationTileSize;
4145   Объявляет — const int32 SubTileY = SubTileIndex / GParticleSimulationTileSize;
4146   Записывает в Particle.Offset.X значение TileOffset.X + ((float)SubTileX / TextureSizeX)
4147   Записывает в Particle.Offset.Y значение TileOffset.Y + ((float)SubTileY / TextureSizeY)
4148   Записывает в Particle.Offset.Z значение AllocatedTiles[TileToAllocateFrom] / ParticleSimulationResources->ParticleSimulationTileCount
4149   Записывает в Particle.ResilienceAndTileIndex.AllocatedTileIndex значение TileToAllocateFrom
4150   Операция — FreeParticlesInTile--
4153 Возвращает NumNewParticles
```

<a id="sym-1342199"></a>

## FGPUSpriteParticleEmitterInstance::GetNumParticlesToSpawn

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4160 · function

```
FSpawnInfo FGPUSpriteParticleEmitterInstance::GetNumParticlesToSpawn(float DeltaSeconds)
```

AST · строки 4160–4194

```
4162 Объявляет — UParticleModuleRequired* RequiredModule = EmitterInfo.RequiredModule;
4163 Объявляет — UParticleModuleSpawn* SpawnModule = EmitterInfo.SpawnModule;
4166 Вызывает check(SpawnModule && RequiredModule)
4167 Объявляет — const float RateScale = CurrentLODLevel->SpawnModule->RateScale.GetValue(EmitterTime, Component.GetDistributionData()) * CurrentLODLevel->SpawnModule->GetGlobalRateScale();
4168 Объявляет — float SpawnRate = CurrentLODLevel->SpawnModule->Rate.GetValue(EmitterTime, Component.GetDistributionData()) * RateScale;
4169 Записывает в SpawnRate значение FMath::Max<float>(0.0f, SpawnRate)
4171 Если (EmitterInfo.SpawnPerUnitModule)
4173   Объявляет — int32 Number = 0;
4174   Объявляет — float Rate = 0.0f;
4175   Если (EmitterInfo.SpawnPerUnitModule->GetSpawnAmount({*this}, 0, 0.0f, DeltaSeconds, Number, Rate) == false)
4177     Записывает в SpawnRate значение Rate
4179   Иначе
4181     Обновляет SpawnRate операцией += с Rate
4186 Объявляет — FSpawnInfo Info;
4187 Объявляет — float AccumSpawnCount = SpawnFraction + SpawnRate * DeltaSeconds;
4188 Записывает в Info.Count значение FMath::Min(FMath::TruncToInt(AccumSpawnCount), FXConsoleVariables::MaxGPUParticlesSpawnedPerFrame)
4189 Записывает в Info.Increment значение (SpawnRate > 0.0f) ? (1.f / SpawnRate) : 0.0f
4190 Записывает в Info.StartTime значение DeltaSeconds + SpawnFraction * Info.Increment - Info.Increment
4191 Записывает в SpawnFraction значение AccumSpawnCount - Info.Count
4193 Возвращает Info
```

<a id="sym-1342200"></a>

## FGPUSpriteParticleEmitterInstance::SimulateWarmupParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4204 · function

```
void FGPUSpriteParticleEmitterInstance::SimulateWarmupParticles(FNewParticle * InNewParticles,int32 ParticleCount,float WarmupTime)
```

AST · строки 4204–4217

```
4209 Объявляет — const FVector Acceleration = EmitterInfo.ConstantAcceleration;
4210 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < ParticleCount; ++ParticleIndex)
4212   Объявляет — FNewParticle* Particle = InNewParticles + ParticleIndex;
4213   Обновляет Particle->Position операцией += с (Particle->Velocity + 0.5f * FVector3f(Acceleration) * WarmupTime) * WarmupTime
4214   Обновляет Particle->Velocity операцией += с FVector3f(Acceleration) * WarmupTime
4215   Обновляет Particle->RelativeTime операцией += с Particle->TimeScale * WarmupTime
```

<a id="sym-1342201"></a>

## FGPUSpriteParticleEmitterInstance::BuildNewParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4226 · function

```
void FGPUSpriteParticleEmitterInstance::BuildNewParticles(FNewParticle * InNewParticles,FSpawnInfo SpawnInfo,TArray<FNewParticle> & ForceSpawned)
```

AST · строки 4226–4313

```
4228 Объявляет — const float OneOverTwoPi = 1.0f / (2.0f * UE_PI);
4229 Объявляет — UParticleModuleRequired* RequiredModule = EmitterInfo.RequiredModule;
4232 Объявляет — const UPTRINT Alignment = 16;
4233 Объявляет — uint8* Mem = (uint8*)FMemory_Alloca( ParticleSize + (int32)Alignment );
4234 Обновляет Mem операцией += с Alignment - 1
4235 Записывает в Mem значение (uint8*)(UPTRINT(Mem) & ~(Alignment - 1))
4237 Объявляет — FBaseParticle* TempParticle = (FBaseParticle*)Mem;
4241 Объявляет — const bool bSquare = (EmitterInfo.ScreenAlignment == PSA_Square) || (EmitterInfo.ScreenAlignment == PSA_FacingCameraPosition) || (EmitterInfo.ScreenAlignment == PSA_FacingCameraDistanceBlend);
4246 Объявляет — const FVector EmitterLocation = (RequiredModule->bUseLocalSpace) ? FVector::ZeroVector : Location;
4247 Объявляет — const FVector EmitterDelta = (RequiredModule->bUseLocalSpace) ? FVector::ZeroVector : (OldLocation - Location);
4250 Цикл — for (int32 i = SpawnInfo.Count; i > 0; --i)
4253   Вызывает FMemory::Memzero( TempParticle, ParticleSize )
4256   Записывает в TempParticle->Location значение EmitterToSimulation.GetOrigin()
4258   Объявляет — int32 ForceSpawnedOffset = SpawnInfo.Count - ForceSpawned.Num();
4259   Если (ForceSpawned.Num() && i > ForceSpawnedOffset)
4261     Записывает в TempParticle->Location значение FVector(ForceSpawned[i - ForceSpawnedOffset - 1].Position)
4262     Записывает в TempParticle->RelativeTime значение ForceSpawned[i - ForceSpawnedOffset - 1].RelativeTime
4263     Обновляет TempParticle->Velocity операцией += с ForceSpawned[i - ForceSpawnedOffset - 1].Velocity
4266   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < EmitterInfo.SpawnModules.Num(); ModuleIndex++)
4268     Объявляет — UParticleModule* SpawnModule = EmitterInfo.SpawnModules[ModuleIndex];
4269     Если (SpawnModule->bEnabled)
4271       Вызывает SpawnModule->Spawn({ *this, /*Offset=*/0, SpawnInfo.StartTime, TempParticle })
4275   Объявляет — const float RandomOrbit = RandomStream.GetFraction();
4276   Объявляет — FNewParticle* NewParticle = InNewParticles++;
4277   Объявляет — int32 AllocatedTileIndex = NewParticle->ResilienceAndTileIndex.AllocatedTileIndex;
4278   Объявляет — float InterpFraction = (float)i / (float)SpawnInfo.Count;
4280   Записывает в NewParticle->Velocity значение TempParticle->BaseVelocity
4281   Объявляет — FVector WSPosition = TempParticle->Location + InterpFraction * EmitterDelta + SpawnInfo.StartTime * (FVector)NewParticle->Velocity + EmitterInfo.OrbitOffsetBase + EmitterInfo.OrbitOffsetRange * RandomOrbit;
4282   Если (RequiredModule->bUseLocalSpace == false && RequiredModule->bSupportLargeWorldCoordinates)
4284     Записывает в NewParticle->Position значение FVector3f(WSPosition - FLargeWorldRenderScalar::GetTileSize() * FVector(Component.GetLWCTile()))
4286   Иначе
4288     Записывает в NewParticle->Position значение (FVector3f)WSPosition
4290   Записывает в NewParticle->RelativeTime значение TempParticle->RelativeTime
4291   Записывает в NewParticle->TimeScale значение FMath::Max<float>(TempParticle->OneOverMaxLifetime, 0.001f)
4294   Объявляет — FVector BaseSize = (FVector)GetParticleBaseSize(*TempParticle, true);
4295   Объявляет — FVector2D UVFlipSizeOffset = FVector2D(BaseSize.X < 0.0f ? 0.0f : 0.5f, BaseSize.Y < 0.0f ? 0.0f : 0.5f);
4296   Записывает в NewParticle->Size.X значение (FMath::Abs(BaseSize.X) * EmitterInfo.InvMaxSize.X * 0.5f)
4297   Записывает в NewParticle->Size.Y значение bSquare ? (NewParticle->Size.X) : (FMath::Abs(BaseSize.Y) * EmitterInfo.InvMaxSize.Y * 0.5f)
4298   Обновляет NewParticle->Size операцией += с FVector2f(UVFlipSizeOffset)
4300   Записывает в NewParticle->Rotation значение FMath::Fractional( TempParticle->Rotation * OneOverTwoPi )
4301   Записывает в NewParticle->RelativeRotationRate значение TempParticle->BaseRotationRate * OneOverTwoPi * EmitterInfo.InvRotationRateScale / NewParticle->TimeScale
4302   Записывает в NewParticle->RandomOrbit значение RandomOrbit
4303   Вызывает EmitterInfo.VectorFieldScale.GetRandomValue(EmitterTime, &NewParticle->VectorFieldScale, RandomStream)
4304   Вызывает EmitterInfo.DragCoefficient.GetRandomValue(EmitterTime, &NewParticle->DragCoefficient, RandomStream)
4305   Вызывает EmitterInfo.Resilience.GetRandomValue(EmitterTime, &NewParticle->ResilienceAndTileIndex.Resilience, RandomStream)
4306   Обновляет SpawnInfo.StartTime операцией -= с SpawnInfo.Increment
4308   Объявляет — const float PrevTileTimeOfDeath = TileTimeOfDeath[AllocatedTileIndex];
4309   Объявляет — const float ParticleTimeOfDeath = SecondsSinceCreation + 1.0f / NewParticle->TimeScale;
4310   Объявляет — const float NewTileTimeOfDeath = FMath::Max(PrevTileTimeOfDeath, ParticleTimeOfDeath);
4311   Записывает в TileTimeOfDeath[AllocatedTileIndex] значение NewTileTimeOfDeath
```

<a id="sym-1342202"></a>

## FGPUSpriteParticleEmitterInstance::TickLocalVectorField

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4319 · function

```
void FGPUSpriteParticleEmitterInstance::TickLocalVectorField(float DeltaSeconds)
```

AST · строки 4319–4322

```
4321 Обновляет LocalVectorFieldRotation операцией += с EmitterInfo.LocalVectorField.RotationRate * DeltaSeconds
```

<a id="sym-1342203"></a>

## FGPUSpriteParticleEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4324 · function

```
void FGPUSpriteParticleEmitterInstance::UpdateBoundingBox(float DeltaSeconds)
```

AST · строки 4324–4329

```
4327 Объявляет — FVector Origin = Component.GetComponentToWorld().GetTranslation();
4328 Записывает в ParticleBoundingBox значение FBox::BuildAABB(Origin, FVector(1.0f))
```

<a id="sym-1342204"></a>

## FGPUSpriteParticleEmitterInstance::Resize

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4331 · function

```
bool FGPUSpriteParticleEmitterInstance::Resize(int32 NewMaxActiveParticles,bool bSetMaxActiveCount=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4331–4334

```
4333 Возвращает false
```

<a id="sym-1342205"></a>

## FGPUSpriteParticleEmitterInstance::Tick_SpawnParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4336 · function

```
float FGPUSpriteParticleEmitterInstance::Tick_SpawnParticles(float DeltaTime,UParticleLODLevel * InCurrentLODLevel,bool bSuppressSpawning,bool bFirstTime)
```

AST · строки 4336–4339

```
4338 Возвращает 0.0f
```

<a id="sym-1342206"></a>

## FGPUSpriteParticleEmitterInstance::Tick_ModulePreUpdate

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4341 · function

```
void FGPUSpriteParticleEmitterInstance::Tick_ModulePreUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 4341–4343

```
4342 Пустое тело функции.
```

<a id="sym-1342207"></a>

## FGPUSpriteParticleEmitterInstance::Tick_ModuleUpdate

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4345 · function

```
void FGPUSpriteParticleEmitterInstance::Tick_ModuleUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 4345–4358

```
4348 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
4349 Вызывает check(HighestLODLevel)
4350 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < InCurrentLODLevel->UpdateModules.Num(); ModuleIndex++)
4352   Объявляет — UParticleModule* CurrentModule = InCurrentLODLevel->UpdateModules[ModuleIndex];
4353   Если (CurrentModule && CurrentModule->bEnabled && CurrentModule->bUpdateModule && CurrentModule->bUpdateForGPUEmitter)
4355     Вызывает CurrentModule->Update({ *this, (int32)GetModuleDataOffset(HighestLODLevel->UpdateModules[ModuleIndex]), DeltaTime })
```

<a id="sym-1342208"></a>

## FGPUSpriteParticleEmitterInstance::Tick_ModulePostUpdate

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4360 · function

```
void FGPUSpriteParticleEmitterInstance::Tick_ModulePostUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 4360–4362

```
4361 Пустое тело функции.
```

<a id="sym-1342209"></a>

## FGPUSpriteParticleEmitterInstance::Tick_ModuleFinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4364 · function

```
void FGPUSpriteParticleEmitterInstance::Tick_ModuleFinalUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 4364–4377

```
4367 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
4368 Вызывает check(HighestLODLevel)
4369 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < InCurrentLODLevel->UpdateModules.Num(); ModuleIndex++)
4371   Объявляет — UParticleModule* CurrentModule = InCurrentLODLevel->UpdateModules[ModuleIndex];
4372   Если (CurrentModule && CurrentModule->bEnabled && CurrentModule->bFinalUpdateModule && CurrentModule->bUpdateForGPUEmitter)
4374     Вызывает CurrentModule->FinalUpdate({ *this, (int32)GetModuleDataOffset(HighestLODLevel->UpdateModules[ModuleIndex]), DeltaTime })
```

<a id="sym-1342210"></a>

## FGPUSpriteParticleEmitterInstance::SetCurrentLODIndex

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4379 · function

```
void FGPUSpriteParticleEmitterInstance::SetCurrentLODIndex(int32 InLODIndex,bool bInFullyProcess)
```

AST · строки 4379–4383

```
4381 Объявляет — bool bDifferent = (InLODIndex != CurrentLODLevelIndex);
4382 Вызывает FParticleEmitterInstance::SetCurrentLODIndex(InLODIndex, bInFullyProcess)
```

<a id="sym-1342211"></a>

## FGPUSpriteParticleEmitterInstance::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4385 · function

```
uint32 FGPUSpriteParticleEmitterInstance::RequiredBytes()
```

AST · строки 4385–4388

```
4387 Возвращает 0
```

<a id="sym-1342212"></a>

## FGPUSpriteParticleEmitterInstance::GetTypeDataModuleInstanceData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4390 · function

```
uint8 * FGPUSpriteParticleEmitterInstance::GetTypeDataModuleInstanceData()
```

AST · строки 4390–4393

```
4392 Возвращает NULL
```

<a id="sym-1342213"></a>

## FGPUSpriteParticleEmitterInstance::CalculateParticleStride

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4395 · function

```
uint32 FGPUSpriteParticleEmitterInstance::CalculateParticleStride(uint32 InParticleSize)
```

AST · строки 4395–4398

```
4397 Возвращает InParticleSize
```

<a id="sym-1342214"></a>

## FGPUSpriteParticleEmitterInstance::ResetParticleParameters

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4400 · function

```
void FGPUSpriteParticleEmitterInstance::ResetParticleParameters(float DeltaTime)
```

AST · строки 4400–4402

```
4401 Пустое тело функции.
```

<a id="sym-1342215"></a>

## FGPUSpriteParticleEmitterInstance::CalculateOrbitOffset

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4404 · function

```
void FGPUSpriteParticleEmitterInstance::CalculateOrbitOffset(FOrbitChainModuleInstancePayload & Payload,FVector & AccumOffset,FVector & AccumRotation,FVector & AccumRotationRate,float DeltaTime,FVector & Result,FMatrix & RotationMat)
```

AST · строки 4404–4408

```
4407 Пустое тело функции.
```

<a id="sym-1342216"></a>

## FGPUSpriteParticleEmitterInstance::UpdateOrbitData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4410 · function

```
void FGPUSpriteParticleEmitterInstance::UpdateOrbitData(float DeltaTime)
```

AST · строки 4410–4413

```
4411 Пустое тело функции.
```

<a id="sym-1342217"></a>

## FGPUSpriteParticleEmitterInstance::ParticlePrefetch

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4415 · function

```
void FGPUSpriteParticleEmitterInstance::ParticlePrefetch()
```

AST · строки 4415–4417

```
4416 Пустое тело функции.
```

<a id="sym-1342218"></a>

## FGPUSpriteParticleEmitterInstance::Spawn

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4419 · function

```
float FGPUSpriteParticleEmitterInstance::Spawn(float DeltaTime)
```

AST · строки 4419–4422

```
4421 Возвращает 0.0f
```

<a id="sym-1342219"></a>

## FGPUSpriteParticleEmitterInstance::ForceSpawn

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4424 · function

```
void FGPUSpriteParticleEmitterInstance::ForceSpawn(float DeltaTime,int32 InSpawnCount,int32 InBurstCount,FVector & InLocation,FVector & InVelocity)
```

AST · строки 4424–4455

```
4426 Объявляет — const bool bUseLocalSpace = GetCurrentLODLevelChecked()->RequiredModule->bUseLocalSpace;
4427 Объявляет — FVector SpawnLocation = bUseLocalSpace ? FVector::ZeroVector : InLocation;
4429 Объявляет — float Increment = DeltaTime / InSpawnCount;
4430 Если (InSpawnCount && !(ForceSpawnedParticles.Num() + ForceSpawnedParticles.GetSlack()))
4432   Вызывает GetNewParticleArray(ForceSpawnedParticles, InSpawnCount)
4434 Цикл — for (int32 i = 0; i < InSpawnCount; i++)
4437   Объявляет — FNewParticle Particle;
4438   Записывает в Particle.Position значение (FVector3f)SpawnLocation
4439   Записывает в Particle.Velocity значение (FVector3f)InVelocity
4440   Записывает в Particle.RelativeTime значение Increment*i
4441   Вызывает ForceSpawnedParticles.Add(Particle)
4443 Если (InBurstCount && !(ForceBurstSpawnedParticles.Num() + ForceBurstSpawnedParticles.GetSlack()))
4445   Вызывает GetNewParticleArray(ForceBurstSpawnedParticles, InBurstCount)
4447 Цикл — for (int32 i = 0; i < InBurstCount; i++)
4449   Объявляет — FNewParticle Particle;
4450   Записывает в Particle.Position значение (FVector3f)SpawnLocation
4451   Записывает в Particle.Velocity значение (FVector3f)InVelocity
4452   Записывает в Particle.RelativeTime значение 0.0f
4453   Вызывает ForceBurstSpawnedParticles.Add(Particle)
```

<a id="sym-1342220"></a>

## FGPUSpriteParticleEmitterInstance::PreSpawn

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4457 · function

```
void FGPUSpriteParticleEmitterInstance::PreSpawn(FBaseParticle * Particle,const FVector & InitialLocation,const FVector & InitialVelocity)
```

AST · строки 4457–4459

```
4458 Пустое тело функции.
```

<a id="sym-1342221"></a>

## FGPUSpriteParticleEmitterInstance::PostSpawn

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4461 · function

```
void FGPUSpriteParticleEmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

AST · строки 4461–4463

```
4462 Пустое тело функции.
```

<a id="sym-1342222"></a>

## FGPUSpriteParticleEmitterInstance::KillParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4465 · function

```
void FGPUSpriteParticleEmitterInstance::KillParticles()
```

AST · строки 4465–4467

```
4466 Пустое тело функции.
```

<a id="sym-1342223"></a>

## FGPUSpriteParticleEmitterInstance::KillParticle

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4469 · function

```
void FGPUSpriteParticleEmitterInstance::KillParticle(int32 Index)
```

AST · строки 4469–4471

```
4470 Пустое тело функции.
```

<a id="sym-1342224"></a>

## FGPUSpriteParticleEmitterInstance::RemovedFromScene

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4473 · function

```
void FGPUSpriteParticleEmitterInstance::RemovedFromScene()
```

AST · строки 4473–4475

```
4474 Пустое тело функции.
```

<a id="sym-1342225"></a>

## FGPUSpriteParticleEmitterInstance::GetParticle

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4477 · function

```
FBaseParticle * FGPUSpriteParticleEmitterInstance::GetParticle(int32 Index)
```

AST · строки 4477–4480

```
4479 Возвращает NULL
```

<a id="sym-1342226"></a>

## FGPUSpriteParticleEmitterInstance::GetParticleDirect

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4482 · function

```
FBaseParticle * FGPUSpriteParticleEmitterInstance::GetParticleDirect(int32 InDirectIndex)
```

AST · строки 4482–4485

```
4484 Возвращает NULL
```

<a id="sym-1342227"></a>

## FGPUSpriteParticleEmitterInstance::FillReplayData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4489 · function

```
bool FGPUSpriteParticleEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4489–4492

```
4491 Возвращает true
```

<a id="sym-1342228"></a>

## DumpTileAllocations

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4496 · function

```
void DumpTileAllocations()
```

AST · строки 4496–4524

```
4498 Цикл — for (TMap<FFXSystem*,TSet<FGPUSpriteParticleEmitterInstance*> >::TConstIterator It(GPUSpriteParticleEmitterInstances); It; ++It)
4500   Объявляет — FFXSystem* FXSystem = It.Key();
4501   Объявляет — const TSet<FGPUSpriteParticleEmitterInstance*>& Emitters = It.Value();
4502   Объявляет — int32 TotalAllocatedTiles = 0;
4504   Вызывает UE_LOGF(LogParticles,Display,"---------- GPU Particle Tile Allocations : FXSystem=0x%016x ----------", (PTRINT)FXSystem)
4505   Цикл — for (TSet<FGPUSpriteParticleEmitterInstance*>::TConstIterator It(Emitters); It; ++It)
4507     Объявляет — FGPUSpriteParticleEmitterInstance* Emitter = *It;
4508     Объявляет — int32 TileCount = Emitter->GetAllocatedTileCount();
4509     Вызывает UE_LOGF(LogParticles,Display, "%ls|%ls|0x%016x %d tiles", *Emitter->Component->GetName(),*Emitter->Component->Template->GetName(),(PTRINT)Emitter, TileCount)
4512     Обновляет TotalAllocatedTiles операцией += с TileCount
4515   Вызывает UE_LOGF(LogParticles,Display,"---")
4516   Вызывает UE_LOGF(LogParticles,Display,"Total Allocated: %d", TotalAllocatedTiles)
4517   Вызывает UE_LOGF(LogParticles,Display,"Free (est.): %d", FXSystem->GetParticleSimulationResources()->GetAllocatedTileCount() - TotalAllocatedTiles)
4518   Если (FXSystem)
4520     Вызывает UE_LOGF(LogParticles,Display,"Free (actual): %d", FXSystem->GetParticleSimulationResources()->GetFreeTileCount())
4521     Вызывает UE_LOGF(LogParticles,Display,"Leaked: %d", FXSystem->GetParticleSimulationResources()->GetAllocatedTileCount() - TotalAllocatedTiles - FXSystem->GetParticleSimulationResources()->GetFreeTileCount())
```

<a id="sym-1342229"></a>

## FFXSystem::InitGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4537 · function

```
void FFXSystem::InitGPUSimulation()
```

AST · строки 4537–4547

```
4539 Вызывает LLM_SCOPE(ELLMTag::Particles)
4541 Вызывает check(ParticleSimulationResources == NULL)
4542 Вызывает ensure(GParticleSimulationTextureSizeX > 0 && GParticleSimulationTextureSizeY > 0 && GParticleSimulationDynTextureSizeXY > 0)
4544 Записывает в ParticleSimulationResources значение new FParticleSimulationResources()
4546 Вызывает InitGPUResources()
```

<a id="sym-1342230"></a>

## FFXSystem::DestroyGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4549 · function

```
void FFXSystem::DestroyGPUSimulation()
```

AST · строки 4549–4569

```
4551 Вызывает UE_LOGF(LogParticles,Verbose, "Destroying %d GPU particle simulations for FXSystem 0x%p", GPUSimulations.Num(), this )
4556 Цикл — for ( TSparseArray<FParticleSimulationGPU*>::TIterator It(GPUSimulations); It; ++It )
4558   Объявляет — FParticleSimulationGPU* Simulation = *It;
4559   Записывает в Simulation->SimulationIndex значение INDEX_NONE
4561 Вызывает GPUSimulations.Empty()
4562 Цикл — for (int32 PhaseIndex = 0; PhaseIndex < UE_ARRAY_COUNT(NumGPUSimulations); PhaseIndex++)
4564   Записывает в NumGPUSimulations[PhaseIndex] значение 0
4566 Вызывает ReleaseGPUResources()
4567 Вызывает ParticleSimulationResources->Destroy()
4568 Записывает в ParticleSimulationResources значение NULL
```

<a id="sym-1342231"></a>

## FFXSystem::InitGPUResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4571 · function

```
void FFXSystem::InitGPUResources()
```

AST · строки 4571–4578

```
4573 Если (RHISupportsGPUParticles())
4575   Вызывает check(ParticleSimulationResources)
4576   Вызывает ParticleSimulationResources->Init()
```

<a id="sym-1342232"></a>

## FFXSystem::ReleaseGPUResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4580 · function

```
void FFXSystem::ReleaseGPUResources()
```

AST · строки 4580–4586

```
4582 Если (ParticleSimulationResources)
4584   Вызывает ParticleSimulationResources->Release()
```

<a id="sym-1342233"></a>

## FFXSystem::AddGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4588 · function

```
void FFXSystem::AddGPUSimulation(FParticleSimulationGPU * Simulation)
```

AST · строки 4588–4608

```
4590 Если (!IsPendingKill())
4592   Вызывает LLM_SCOPE(ELLMTag::Particles)
4594   Объявляет — FFXSystem* FXSystem = this;
4595   Вызывает ENQUEUE_RENDER_COMMAND(FAddGPUSimulationCommand)( [FXSystem, Simulation](FRHICommandListImmediate& RHICmdList) { if (Simulation->SimulationIndex == INDEX_NONE) { FSparseArrayAllocationInfo Allocation = FXSystem->GPUSimulations.AddUninitialized(); Simulation->SimulationIndex = Allocation.Index; FXSystem->GPUSimulations[Allocation.Index] = Simulation; FXSystem->NumGPUSimulations[Simulation->SimulationPhase]++; } check(FXSystem->GPUSimulations[Simulation->SimulationIndex] == Simulation); })
```

<a id="sym-1342234"></a>

## FFXSystem::AddGPUSimulation::__anonf233abb30e02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4597 · function

```
FFXSystem::AddGPUSimulation::__anonf233abb30e02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4597–4606

```
4596 Захват лямбды — [FXSystem, Simulation]
4598 Если (Simulation->SimulationIndex == INDEX_NONE)
4600   Объявляет — FSparseArrayAllocationInfo Allocation = FXSystem->GPUSimulations.AddUninitialized();
4601   Записывает в Simulation->SimulationIndex значение Allocation.Index
4602   Записывает в FXSystem->GPUSimulations[Allocation.Index] значение Simulation
4603   Операция — FXSystem->NumGPUSimulations[Simulation->SimulationPhase]++
4605 Вызывает check(FXSystem->GPUSimulations[Simulation->SimulationIndex] == Simulation)
```

<a id="sym-1342235"></a>

## FFXSystem::RemoveGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4610 · function

```
void FFXSystem::RemoveGPUSimulation(FParticleSimulationGPU * Simulation)
```

AST · строки 4610–4627

```
4612 Если (!IsPendingKill())
4614   Объявляет — FFXSystem* FXSystem = this;
4615   Вызывает ENQUEUE_RENDER_COMMAND(FRemoveGPUSimulationCommand)( [FXSystem, Simulation](FRHICommandListImmediate& RHICmdList) { if (Simulation->SimulationIndex != INDEX_NONE) { check(FXSystem->GPUSimulations[Simulation->SimulationIndex] == Simulation); FXSystem->GPUSimulations.RemoveAt(Simulation->SimulationIndex); FXSystem->NumGPUSimulations[Simulation->SimulationPhase]--; } Simulation->SimulationIndex = INDEX_NONE; })
```

<a id="sym-1342236"></a>

## FFXSystem::RemoveGPUSimulation::__anonf233abb30f02

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4617 · function

```
FFXSystem::RemoveGPUSimulation::__anonf233abb30f02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4617–4625

```
4616 Захват лямбды — [FXSystem, Simulation]
4618 Если (Simulation->SimulationIndex != INDEX_NONE)
4620   Вызывает check(FXSystem->GPUSimulations[Simulation->SimulationIndex] == Simulation)
4621   Вызывает FXSystem->GPUSimulations.RemoveAt(Simulation->SimulationIndex)
4622   Операция — FXSystem->NumGPUSimulations[Simulation->SimulationPhase]--
4624 Записывает в Simulation->SimulationIndex значение INDEX_NONE
```

<a id="sym-1342237"></a>

## FFXSystem::AddSortedGPUSimulation

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4629 · function

```
bool FFXSystem::AddSortedGPUSimulation(FRHICommandListBase & RHICmdList,FParticleSimulationGPU * Simulation,const FVector & ViewOrigin,bool bIsTranslucent,FGPUSortManager::FAllocationInfo & OutInfo)
```

AST · строки 4629–4650

```
4631 Вызывает LLM_SCOPE(ELLMTag::Particles)
4633 Объявляет — const EGPUSortFlags SortFlags = EGPUSortFlags::KeyGenAfterPostRenderOpaque | EGPUSortFlags::ValuesAsG16R16F | EGPUSortFlags::LowPrecisionKeys | EGPUSortFlags::SortAfterPostRenderOpaque;
4640 Если (bIsTranslucent && GPUSortManager && GPUSortManager->AddTask(RHICmdList, OutInfo, Simulation->VertexBuffer.ParticleCount, SortFlags))
4642   Объявляет — UE::TScopeLock Lock(AddSortedGPUSimulationMutex);
4643   Вызывает SimulationsToSort.Emplace(Simulation->VertexBuffer.VertexBufferSRV, ViewOrigin, (uint32)Simulation->VertexBuffer.ParticleCount, OutInfo)
4644   Возвращает true
4646 Иначе
4648   Возвращает false
```

<a id="sym-1342238"></a>

## FFXSystem::GenerateSortKeys

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4652 · function

```
void FFXSystem::GenerateSortKeys(FRHICommandListImmediate & RHICmdList,int32 BatchId,int32 NumElementsInBatch,EGPUSortFlags Flags,FRHIUnorderedAccessView * KeysUAV,FRHIUnorderedAccessView * ValuesUAV)
```

AST · строки 4652–4671

```
4654 Вызывает check(EnumHasAnyFlags(Flags, EGPUSortFlags::KeyGenAfterPostRenderOpaque))
4657 Если (EnumHasAnyFlags(Flags, EGPUSortFlags::LowPrecisionKeys) == false)
4659   Завершает вызов без значения
4663 Объявляет — const int32 TotalParticleCount = GenerateParticleSortKeys( RHICmdList, KeysUAV, ValuesUAV, ParticleSimulationResources->GetVisualizeStateTextures().PositionTextureRHI, SimulationsToSort, FeatureLevel, BatchId);
```

<a id="sym-1342239"></a>

## FFXSystem::AdvanceGPUParticleFrame

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4673 · function

```
void FFXSystem::AdvanceGPUParticleFrame(FRHICommandListImmediate & RHICmdList,bool bAllowGPUParticleUpdate)
```

AST · строки 4673–4687

```
4676 Вызывает ParticleSimulationResources->Update(RHICmdList)
4678 Если (bAllowGPUParticleUpdate)
4681   Обновляет ParticleSimulationResources->FrameIndex операцией ^= с 0x1
4686 Вызывает SimulationsToSort.Reset()
```

<a id="sym-1342240"></a>

## SetParametersForVectorField

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4697 · function

```
void SetParametersForVectorField(FVectorFieldUniformParameters & OutParameters,FVectorFieldInstance * VectorFieldInstance,float EmitterScale,float EmitterTightness,int32 Index)
```

AST · строки 4697–4725

```
4699 Вызывает check(VectorFieldInstance && VectorFieldInstance->Resource)
4700 Вызывает check(Index < MAX_VECTOR_FIELDS)
4702 Объявляет — FVectorFieldResource* Resource = VectorFieldInstance->Resource.GetReference();
4703 Если (Resource)
4705   Объявляет — const float Intensity = VectorFieldInstance->Intensity * Resource->Intensity * EmitterScale;
4708   Объявляет — float Tightness = EmitterTightness;
4709   Если (EmitterTightness == -1)
4711     Записывает в Tightness значение FMath::Clamp<float>(VectorFieldInstance->Tightness, 0.0f, 1.0f)
4714   Объявляет — const FLargeWorldRenderPosition WorldToVolumeOrigin(VectorFieldInstance->VolumeToWorld.GetOrigin());
4716   Записывает в OutParameters.WorldToVolumeTile[Index] значение WorldToVolumeOrigin.GetTile()
4717   Записывает в OutParameters.WorldToVolume[Index] значение FLargeWorldRenderScalar::MakeToRelativeWorldMatrix(WorldToVolumeOrigin.GetTileOffset(), VectorFieldInstance->VolumeToWorld).Inverse()
4718   Записывает в OutParameters.VolumeToWorld[Index] значение FMatrix44f(VectorFieldInstance->VolumeToWorldNoScale)
4719   Записывает в OutParameters.VolumeSize[Index] значение FVector4f(Resource->SizeX, Resource->SizeY, Resource->SizeZ, 0)
4720   Записывает в OutParameters.IntensityAndTightness[Index] значение FVector4f(Intensity, Tightness, 0, 0 )
4721   Записывает в OutParameters.TilingAxes[Index].X значение VectorFieldInstance->bTileX ? 1.0f : 0.0f
4722   Записывает в OutParameters.TilingAxes[Index].Y значение VectorFieldInstance->bTileY ? 1.0f : 0.0f
4723   Записывает в OutParameters.TilingAxes[Index].Z значение VectorFieldInstance->bTileZ ? 1.0f : 0.0f
```

<a id="sym-1342241"></a>

## FFXSystem::UsesGlobalDistanceFieldInternal

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4727 · function

```
bool FFXSystem::UsesGlobalDistanceFieldInternal() const
```

AST · строки 4727–4741

```
4729 Цикл — for (TSparseArray<FParticleSimulationGPU*>::TConstIterator It(GPUSimulations); It; ++It)
4731   Объявляет — const FParticleSimulationGPU* Simulation = *It;
4733   Если (Simulation->SimulationPhase == EParticleSimulatePhase::CollisionDistanceField && Simulation->TileVertexBuffer.AlignedTileCount > 0)
4736     Возвращает true
4740 Возвращает false
```

<a id="sym-1342242"></a>

## FFXSystem::UsesDepthBufferInternal

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4743 · function

```
bool FFXSystem::UsesDepthBufferInternal() const
```

AST · строки 4743–4757

```
4745 Цикл — for (TSparseArray<FParticleSimulationGPU*>::TConstIterator It(GPUSimulations); It; ++It)
4747   Объявляет — const FParticleSimulationGPU* Simulation = *It;
4749   Если (Simulation->SimulationPhase == EParticleSimulatePhase::CollisionDepthBuffer && Simulation->TileVertexBuffer.AlignedTileCount > 0)
4752     Возвращает true
4756 Возвращает false
```

<a id="sym-1342243"></a>

## FFXSystem::RequiresEarlyViewUniformBufferInternal

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4759 · function

```
bool FFXSystem::RequiresEarlyViewUniformBufferInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4759–4762

```
4761 Возвращает false
```

<a id="sym-1342244"></a>

## FFXSystem::RequiresRayTracingSceneInternal

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4764 · function

```
bool FFXSystem::RequiresRayTracingSceneInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4764–4767

```
4766 Возвращает false
```

<a id="sym-1342245"></a>

## FFXSystem::SimulateGPUParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4770 · function

```
void FFXSystem::SimulateGPUParticles(FRHICommandListImmediate & RHICmdList,EParticleSimulatePhase::Type Phase,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FGlobalDistanceFieldParameterData * GlobalDistanceFieldParameterData)
```

AST · строки 4770–5190

```
4777 Вызывает LLM_SCOPE(ELLMTag::Particles)
4778 Вызывает check(IsInRenderingThread())
4779 Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUParticleTickTime)
4781 Объявляет — const float FixDeltaSeconds = CVarGPUParticleFixDeltaSeconds.GetValueOnRenderThread();
4784 Объявляет — FParticleStateTextures& CurrentStateTextures = ParticleSimulationResources->GetCurrentStateTextures();
4785 Объявляет — FParticleStateTextures& PrevStateTextures = ParticleSimulationResources->GetPreviousStateTextures();
4788 Объявляет — FRHITexture* CurrentStateRenderTargets[2] = { CurrentStateTextures.PositionTextureRHI, CurrentStateTextures.VelocityTextureRHI };
4789 Объявляет — FRHITexture* PreviousStateRenderTargets[2] = { PrevStateTextures.PositionTextureRHI, PrevStateTextures.VelocityTextureRHI };
4791 Ветка препроцессора — #if WITH_MGPU
4792   Объявляет — TArray<FTransferResourceParams, TInlineAllocator<4>> CrossGPUTransferResources;
4793   Объявляет — const bool bCrossTransferEnabled = GNumExplicitGPUsForRendering > 1;
4794   Объявляет — auto AddCrossGPUTransferResource = [&](FRHITexture* TextureToTransfer) { const bool bPullData = false; const bool bLockStep = false; const FRHIGPUMask GPUMask = RHICmdList.GetGPUMask(); for (uint32 GPUIndex : FRHIGPUMask::All()) { if (!GPUMask.Contains(GPUIndex)) { CrossGPUTransferResources.Emplace(TextureToTransfer, GPUMask.GetFirstIndex(), GPUIndex, bPullData, bLockStep); } } };
4809   Если (bCrossTransferEnabled)
4811     Вызывает AddCrossGPUTransferResource(CurrentStateRenderTargets[0])
4812     Вызывает AddCrossGPUTransferResource(CurrentStateRenderTargets[1])
4817 Объявляет — bool bIsCurrentTextureAccessRTV = false;
4819 Объявляет — const auto PrepareCurrentRenderTargetsAccess = [&]() { if (bIsCurrentTextureAccessRTV == false) { bIsCurrentTextureAccessRTV = true; RHICmdList.Transition({ FRHITransitionInfo(CurrentStateTextures.PositionTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV), FRHITransitionInfo(CurrentStateTextures.VelocityTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV) }); } };
4832 Объявляет — const auto FinalizeCurrentRenderTargetsAccess = [&]() { if (bIsCurrentTextureAccessRTV) { RHICmdList.Transition({ FRHITransitionInfo(CurrentStateTextures.PositionTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(CurrentStateTextures.VelocityTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask) }); } };
4846 Если (!CurrentStateTextures.bTexturesCleared)
4848   Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All())
4850   Объявляет — FRHIRenderPassInfo RenderPassInfo(UE_ARRAY_COUNT(CurrentStateRenderTargets), CurrentStateRenderTargets, ERenderTargetActions::Clear_Store);
4851   Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("PrepareGPUSimulation_GPUParticlesClearStateTextures"))
4852   Вызывает RHICmdList.EndRenderPass()
4854   Записывает в CurrentStateTextures.bTexturesCleared значение true
4855   Записывает в bIsCurrentTextureAccessRTV значение true
4858 Если (!PrevStateTextures.bTexturesCleared)
4860   Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All())
4862   Объявляет — FRHIRenderPassInfo RPInfo(2, PreviousStateRenderTargets, ERenderTargetActions::Clear_Store);
4863   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("GPUParticlesClearPreviousStateTextures"))
4864   Вызывает RHICmdList.EndRenderPass()
4866   Вызывает RHICmdList.Transition({ FRHITransitionInfo(PreviousStateRenderTargets[0], ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(PreviousStateRenderTargets[1], ERHIAccess::RTV, ERHIAccess::SRVMask) })
4870   Записывает в PrevStateTextures.bTexturesCleared значение true
4876 Объявляет — FVectorFieldUniformBufferRef EmptyVectorFieldUniformBuffer;
4882 Если (GPUSimulations.Num() > 0)
4884   Объявляет — FVectorFieldUniformParameters VectorFieldParameters;
4885   Объявляет — FRHITexture* BlackVolumeTextureRHI = (FRHITexture*)(FRHITexture*)GBlackVolumeTexture->TextureRHI;
4886   Цикл — for (int32 Index = 0; Index < MAX_VECTOR_FIELDS; ++Index)
4888     Записывает в VectorFieldParameters.WorldToVolume[Index] значение FMatrix44f::Identity
4889     Записывает в VectorFieldParameters.VolumeToWorld[Index] значение FMatrix44f::Identity
4890     Записывает в VectorFieldParameters.VolumeSize[Index] значение FVector4f(1.0f)
4891     Записывает в VectorFieldParameters.IntensityAndTightness[Index] значение FVector4f(0.0f)
4893   Записывает в VectorFieldParameters.Count значение 0
4894   Записывает в EmptyVectorFieldUniformBuffer значение FVectorFieldUniformBufferRef::CreateUniformBufferImmediate(VectorFieldParameters, UniformBuffer_SingleFrame)
4899 Объявляет — TArray<FSimulationCommandGPU> SimulationCommands;
4900 Объявляет — TArray<uint32> TilesToClear;
4901 Объявляет — TArray<FNewParticle> NewParticles;
4905 Объявляет — int32 SimulationCommandsCount = 0;
4906 Объявляет — int32 TitlestoClearCount = 0;
4907 Объявляет — int32 NewParticlesCount = 0;
4908 Цикл — for (TSparseArray<FParticleSimulationGPU*>::TIterator It(GPUSimulations); It; ++It)
4910   Объявляет — FParticleSimulationGPU* Simulation = *It;
4911   Вызывает check(Simulation)
4912   Если (Simulation->SimulationPhase == Phase && Simulation->TileVertexBuffer.TileCount > 0 && Simulation->bEnabled)
4914     Обновляет SimulationCommandsCount операцией += с 1
4915     Обновляет TitlestoClearCount операцией += с Simulation->TilesToClear.Num()
4916     Обновляет NewParticlesCount операцией += с Simulation->NewParticles.Num()
4919 Вызывает SimulationCommands.Empty(SimulationCommandsCount)
4920 Вызывает TilesToClear.Empty(TitlestoClearCount)
4921 Вызывает NewParticles.Empty(NewParticlesCount)
4924 Цикл — for (TSparseArray<FParticleSimulationGPU*>::TIterator It(GPUSimulations); It; ++It)
4928   Объявляет — FParticleSimulationGPU* Simulation = *It;
4929   Вызывает check(Simulation)
4930   Если (Simulation->SimulationPhase == Phase && Simulation->TileVertexBuffer.TileCount > 0 && Simulation->bEnabled)
4932     Объявляет — FSimulationCommandGPU& SimulationCommand = SimulationCommands.Emplace_GetRef( Simulation->TileVertexBuffer.GetShaderParam(), Simulation->TileVertexBuffer.VertexBufferRHI, Simulation->EmitterSimulationResources->SimulationUniformBuffer, Simulation->PerFrameSimulationParameters, EmptyVectorFieldUniformBuffer, Simulation->TileVertexBuffer.TileCount );
4943     Объявляет — FVectorFieldUniformParameters VectorFieldParameters;
4944     Объявляет — const FBox SimulationBounds = Simulation->Bounds;
4947     Записывает в VectorFieldParameters.Count значение 0
4950     Объявляет — float LocalIntensity = 0.0f;
4951     Если (Simulation->LocalVectorField.Resource)
4953       Записывает в LocalIntensity значение Simulation->LocalVectorField.Intensity * Simulation->LocalVectorField.Resource->Intensity
4954       Если (FMath::Abs(LocalIntensity) > 0.0f)
4956         Вызывает Simulation->LocalVectorField.Resource->Update(RHICmdList, Simulation->PerFrameSimulationParameters.DeltaSeconds)
4957         Записывает в SimulationCommand.VectorFieldTexturesRHI[0] значение Simulation->LocalVectorField.Resource->VolumeTextureRHI
4958         Вызывает SetParametersForVectorField(VectorFieldParameters, &Simulation->LocalVectorField, /*EmitterScale=*/ 1.0f, /*EmitterTightness=*/ -1, VectorFieldParameters.Count++)
4962     Ветка препроцессора — #if !GPUPARTICLE_LOCAL_VF_ONLY
4964       Объявляет — const float GlobalVectorFieldScale = Simulation->EmitterSimulationResources->GlobalVectorFieldScale;
4965       Объявляет — const float GlobalVectorFieldTightness = Simulation->EmitterSimulationResources->GlobalVectorFieldTightness;
4966       Если (FMath::Abs(GlobalVectorFieldScale) > 0.0f)
4968         Цикл — for (TSparseArray<FVectorFieldInstance*>::TIterator VectorFieldIt(VectorFields); VectorFieldIt && VectorFieldParameters.Count < MAX_VECTOR_FIELDS; ++VectorFieldIt)
4970           Объявляет — FVectorFieldInstance* Instance = *VectorFieldIt;
4971           Вызывает check(Instance && Instance->Resource)
4972           Объявляет — const float Intensity = Instance->Intensity * Instance->Resource->Intensity;
4973           Если (SimulationBounds.Intersect(Instance->WorldBounds) && FMath::Abs(Intensity) > 0.0f)
4976             Записывает в SimulationCommand.VectorFieldTexturesRHI[VectorFieldParameters.Count] значение Instance->Resource->VolumeTextureRHI
4977             Вызывает SetParametersForVectorField(VectorFieldParameters, Instance, GlobalVectorFieldScale, GlobalVectorFieldTightness, VectorFieldParameters.Count++)
4984     Если (VectorFieldParameters.Count > 0)
4986       Ветка препроцессора — #if !GPUPARTICLE_LOCAL_VF_ONLY
4987         Объявляет — int32 PadCount = VectorFieldParameters.Count;
4988         Цикл с условием — while (PadCount < MAX_VECTOR_FIELDS)
4990           Объявляет — const int32 Index = PadCount++;
4991           Записывает в VectorFieldParameters.WorldToVolume[Index] значение FMatrix44f::Identity
4992           Записывает в VectorFieldParameters.VolumeToWorld[Index] значение FMatrix44f::Identity
4993           Записывает в VectorFieldParameters.VolumeSize[Index] значение FVector4f(1.0f)
4994           Записывает в VectorFieldParameters.IntensityAndTightness[Index] значение FVector4f(0.0f)
4999       Ветка препроцессора — #if GPUPARTICLE_LOCAL_VF_ONLY
5000         Объявляет — const bool bRecreateBuffer = !Simulation->LocalVectorFieldUniformBuffer || LocalIntensity != Simulation->LocalIntensity;
5001         Если (bRecreateBuffer)
5003           Записывает в Simulation->LocalVectorFieldUniformBuffer значение FVectorFieldUniformBufferRef::CreateUniformBufferImmediate(VectorFieldParameters, UniformBuffer_MultiFrame)
5004           Записывает в Simulation->LocalIntensity значение LocalIntensity
5006         Записывает в SimulationCommand.VectorFieldsUniformBuffer значение Simulation->LocalVectorFieldUniformBuffer
5007         Ветка препроцессора — #else
5008           Записывает в SimulationCommand.VectorFieldsUniformBuffer значение FVectorFieldUniformBufferRef::CreateUniformBufferImmediate(VectorFieldParameters, UniformBuffer_SingleFrame)
5014     Вызывает TilesToClear.Append(Simulation->TilesToClear)
5015     Вызывает Simulation->TilesToClear.Reset()
5018     Вызывает NewParticles.Append(Simulation->NewParticles)
5019     Вызывает FreeNewParticleArray(Simulation->NewParticles)
5022     Вызывает Simulation->PerFrameSimulationParameters.ResetDeltaSeconds()
5026 Если ( SimulationCommands.Num() || TilesToClear.Num())
5028   Вызывает PrepareCurrentRenderTargetsAccess()
5030   Объявляет — FRHIRenderPassInfo RPInfo(2, CurrentStateRenderTargets, ERenderTargetActions::Load_Store);
5031   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("GPUParticles_SimulateAndClear"))
5033   Вызывает SCOPED_DRAW_EVENT(RHICmdList, GPUParticles_SimulateAndClear)
5035   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
5036   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
5038   Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ParticleSimulationResources->SimulationResourcesSize.X, (float)ParticleSimulationResources->SimulationResourcesSize.X, 1.0f)
5039   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
5040   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
5041   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
5044   Если (SimulationCommands.Num())
5046     Вызывает SCOPED_DRAW_EVENT(RHICmdList, ParticleSimulationCommands)
5048     Вызывает ExecuteSimulationCommands( RHICmdList, GraphicsPSOInit, FeatureLevel, SimulationCommands, ParticleSimulationResources, ViewUniformBuffer, GlobalDistanceFieldParameterData, SceneTexturesUniformParams, Phase, FixDeltaSeconds > 0 )
5063   Если (TilesToClear.Num())
5065     Вызывает SCOPED_DRAW_EVENT(RHICmdList, ParticleTilesClear)
5067     Вызывает ClearTiles(RHICmdList, GraphicsPSOInit, FeatureLevel, TilesToClear, ParticleSimulationResources)
5070   Вызывает RHICmdList.EndRenderPass()
5074 Если (NewParticles.Num())
5076   Вызывает SCOPE_CYCLE_COUNTER(STAT_GPUParticlesInjectionTime)
5077   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ParticleSimulation, "ParticleInjection")
5080   Объявляет — FRHITexture* InjectRenderTargets[4] = { CurrentStateTextures.PositionTextureRHI, CurrentStateTextures.VelocityTextureRHI, ParticleSimulationResources->RenderAttributesTexture.TextureRHI, ParticleSimulationResources->SimulationAttributesTexture.TextureRHI };
5088   Объявляет — FRHIRenderPassInfo RPInfo(4, InjectRenderTargets, ERenderTargetActions::Load_Store);
5091   Вызывает RHICmdList.Transition({ FRHITransitionInfo(InjectRenderTargets[2], ERHIAccess::SRVMask, ERHIAccess::RTV), FRHITransitionInfo(InjectRenderTargets[3], ERHIAccess::SRVMask, ERHIAccess::RTV) })
5096   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ParticleInjection"))
5098   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
5099   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
5101   Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ParticleSimulationResources->SimulationResourcesSize.X, ParticleSimulationResources->SimulationResourcesSize.Y, 1.0f)
5102   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
5103   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
5104   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
5107   Вызывает InjectNewParticles<false>(RHICmdList, GraphicsPSOInit, this->FeatureLevel, NewParticles, ParticleSimulationResources)
5109   Вызывает RHICmdList.EndRenderPass()
5111   Вызывает RHICmdList.Transition({ FRHITransitionInfo(InjectRenderTargets[2], ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(InjectRenderTargets[3], ERHIAccess::RTV, ERHIAccess::SRVMask) })
5117   Ветка препроцессора — #if WITH_MGPU
5118     Если (bCrossTransferEnabled)
5120       Вызывает AddCrossGPUTransferResource(ParticleSimulationResources->RenderAttributesTexture.TextureRHI)
5121       Вызывает AddCrossGPUTransferResource(ParticleSimulationResources->SimulationAttributesTexture.TextureRHI)
5126 Вызывает FinalizeCurrentRenderTargetsAccess()
5128 Если (SimulationCommands.Num() && FixDeltaSeconds > 0)
5132   Объявляет — FParticleStateTextures& VisualizeStateTextures = ParticleSimulationResources->GetPreviousStateTextures();
5134   Вызывает RHICmdList.Transition({ FRHITransitionInfo(VisualizeStateTextures.PositionTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV), FRHITransitionInfo(VisualizeStateTextures.VelocityTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV) })
5139   Объявляет — FRHITexture* VisualizeStateRHIs[2] = { VisualizeStateTextures.PositionTextureRHI, VisualizeStateTextures.VelocityTextureRHI };
5140   Объявляет — FRHIRenderPassInfo RPInfo(2, VisualizeStateRHIs, ERenderTargetActions::Load_Store);
5142   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ExecuteSimulationCommands"))
5143   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
5144   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
5146   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
5147   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
5148   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
5150   Вызывает ExecuteSimulationCommands( RHICmdList, GraphicsPSOInit, FeatureLevel, SimulationCommands, ParticleSimulationResources, ViewUniformBuffer, GlobalDistanceFieldParameterData, SceneTexturesUniformParams, Phase, false )
5163   Вызывает RHICmdList.EndRenderPass()
5166   Вызывает RHICmdList.Transition({ FRHITransitionInfo(VisualizeStateTextures.PositionTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(VisualizeStateTextures.VelocityTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask) })
5171   Ветка препроцессора — #if WITH_MGPU
5175     Если (Phase == PhaseToBroadcastResourceTransfer)
5177       Если (CrossGPUTransferResources.Num() > 0)
5179         Вызывает RHICmdList.TransferResources(CrossGPUTransferResources)
5186 Если (Phase == GetLastParticleSimulationPhase(GetShaderPlatform()))
5188   Вызывает INC_DWORD_STAT_BY(STAT_FreeGPUTiles,ParticleSimulationResources->GetFreeTileCount())
```

<a id="sym-1342246"></a>

## FFXSystem::SimulateGPUParticles::__anonf233abb31002

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4796 · function

```
FFXSystem::SimulateGPUParticles::__anonf233abb31002(FRHITexture* TextureToTransfer)
```

Лямбда AST · строки 4796–4808

```
4795 Захват лямбды — [&]
4797 Объявляет — const bool bPullData = false;
4798 Объявляет — const bool bLockStep = false;
4800 Объявляет — const FRHIGPUMask GPUMask = RHICmdList.GetGPUMask();
4801 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
4803   Если (!GPUMask.Contains(GPUIndex))
4805     Вызывает CrossGPUTransferResources.Emplace(TextureToTransfer, GPUMask.GetFirstIndex(), GPUIndex, bPullData, bLockStep)
```

<a id="sym-1342247"></a>

## FFXSystem::SimulateGPUParticles::__anonf233abb31102

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4821 · function

```
FFXSystem::SimulateGPUParticles::__anonf233abb31102()
```

Лямбда AST · строки 4821–4830

```
4820 Захват лямбды — [&]
4822 Если (bIsCurrentTextureAccessRTV == false)
4824   Записывает в bIsCurrentTextureAccessRTV значение true
4825   Вызывает RHICmdList.Transition({ FRHITransitionInfo(CurrentStateTextures.PositionTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV), FRHITransitionInfo(CurrentStateTextures.VelocityTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV) })
```

<a id="sym-1342248"></a>

## FFXSystem::SimulateGPUParticles::__anonf233abb31202

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 4834 · function

```
FFXSystem::SimulateGPUParticles::__anonf233abb31202()
```

Лямбда AST · строки 4834–4842

```
4833 Захват лямбды — [&]
4835 Если (bIsCurrentTextureAccessRTV)
4837   Вызывает RHICmdList.Transition({ FRHITransitionInfo(CurrentStateTextures.PositionTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask), FRHITransitionInfo(CurrentStateTextures.VelocityTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask) })
```

<a id="sym-1342249"></a>

## FFXSystem::OnSimulationPhaseChanged

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5192 · function

```
void FFXSystem::OnSimulationPhaseChanged(const FParticleSimulationGPU * GPUSimulation,EParticleSimulatePhase::Type PrevPhase)
```

AST · строки 5192–5200

```
5198 Операция — NumGPUSimulations[PrevPhase]--
5199 Операция — NumGPUSimulations[GPUSimulation->SimulationPhase]++
```

<a id="sym-1342250"></a>

## FFXSystem::UpdateMultiGPUResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5202 · function

```
void FFXSystem::UpdateMultiGPUResources(FRHICommandListImmediate & RHICmdList)
```

AST · строки 5202–5256

```
5204 Если (LastFrameNewParticles.Num())
5207   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ParticleSimulation, "ParticleInjection")
5210   Объявляет — FRHITexture* InjectRenderTargets[2] = { ParticleSimulationResources->RenderAttributesTexture.TextureRHI, ParticleSimulationResources->SimulationAttributesTexture.TextureRHI };
5216   Объявляет — FRHIRenderPassInfo RPInfo(2, InjectRenderTargets, ERenderTargetActions::Load_Store);
5217   Записывает в RPInfo.ColorRenderTargets[0].ResolveTarget значение ParticleSimulationResources->RenderAttributesTexture.TextureRHI
5218   Записывает в RPInfo.ColorRenderTargets[1].ResolveTarget значение ParticleSimulationResources->SimulationAttributesTexture.TextureRHI
5220   Вызывает RHICmdList.Transition({ FRHITransitionInfo(ParticleSimulationResources->RenderAttributesTexture.TextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV), FRHITransitionInfo(ParticleSimulationResources->SimulationAttributesTexture.TextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV) })
5224   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("UpdateMultiGPUResources"))
5226   Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ParticleSimulationResources->SimulationResourcesSize.X, (float)ParticleSimulationResources->SimulationResourcesSize.Y, 1.0f)
5227   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
5228   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
5229   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
5230   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
5231   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
5234   Вызывает InjectNewParticles<true>(RHICmdList, GraphicsPSOInit, this->FeatureLevel, this->LastFrameNewParticles, ParticleSimulationResources)
5236   Вызывает RHICmdList.EndRenderPass()
5241 Вызывает LastFrameNewParticles.Reset()
5243 Ветка препроцессора — #if WITH_MGPU
5244   Записывает в PhaseToBroadcastResourceTransfer значение EParticleSimulatePhase::Last
5245   Цикл с условием — while (PhaseToBroadcastResourceTransfer > EParticleSimulatePhase::First && NumGPUSimulations[PhaseToBroadcastResourceTransfer] == 0)
5247     Записывает в PhaseToBroadcastResourceTransfer значение static_cast<EParticleSimulatePhase::Type>(PhaseToBroadcastResourceTransfer - 1)
5250   Записывает в PhaseToWaitForResourceTransfer значение EParticleSimulatePhase::First
5251   Цикл с условием — while (PhaseToWaitForResourceTransfer < PhaseToBroadcastResourceTransfer && NumGPUSimulations[PhaseToWaitForResourceTransfer] == 0)
5253     Записывает в PhaseToWaitForResourceTransfer значение static_cast<EParticleSimulatePhase::Type>(PhaseToWaitForResourceTransfer + 1)
```

<a id="sym-1342251"></a>

## FFXSystem::VisualizeGPUParticles

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5258 · function

```
void FFXSystem::VisualizeGPUParticles(FCanvas * Canvas)
```

AST · строки 5258–5274

```
5260 Если (!IsPendingKill())
5262   Объявляет — FFXSystem* FXSystem = this;
5263   Объявляет — int32 VisualizationMode = FXConsoleVariables::VisualizeGPUSimulation;
5264   Объявляет — FRenderTarget* RenderTarget = Canvas->GetRenderTarget();
5265   Объявляет — ERHIFeatureLevel::Type InFeatureLevel = FeatureLevel;
5266   Вызывает ENQUEUE_RENDER_COMMAND(FVisualizeGPUParticlesCommand)( [FXSystem, VisualizationMode, RenderTarget, InFeatureLevel](FRHICommandList& RHICmdList) { FParticleSimulationResources* Resources = FXSystem->GetParticleSimulationResources(); FParticleStateTextures& CurrentStateTextures = Resources->GetVisualizeStateTextures(); VisualizeGPUSimulation(RHICmdList, InFeatureLevel, VisualizationMode, RenderTarget, CurrentStateTextures, GParticleCurveTexture.GetCurveTexture()); })
```

<a id="sym-1342252"></a>

## FFXSystem::VisualizeGPUParticles::__anonf233abb31302

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5268 · function

```
FFXSystem::VisualizeGPUParticles::__anonf233abb31302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 5268–5272

```
5267 Захват лямбды — [FXSystem, VisualizationMode, RenderTarget, InFeatureLevel]
5269 Объявляет — FParticleSimulationResources* Resources = FXSystem->GetParticleSimulationResources();
5270 Объявляет — FParticleStateTextures& CurrentStateTextures = Resources->GetVisualizeStateTextures();
5271 Вызывает VisualizeGPUSimulation(RHICmdList, InFeatureLevel, VisualizationMode, RenderTarget, CurrentStateTextures, GParticleCurveTexture.GetCurveTexture())
```

<a id="sym-1342253"></a>

## FFXSystem::CreateGPUSpriteEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5280 · function

```
FParticleEmitterInstance * FFXSystem::CreateGPUSpriteEmitterInstance(IParticleEmitterInstanceOwner & InComponent,FGPUSpriteEmitterInfo & EmitterInfo)
```

AST · строки 5280–5283

```
5282 Возвращает new FGPUSpriteParticleEmitterInstance(InComponent, this, EmitterInfo )
```

<a id="sym-1342254"></a>

## SetGPUSpriteResourceData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5290 · function

```
void SetGPUSpriteResourceData(FGPUSpriteResources * Resources,const FGPUSpriteResourceData & InResourceData)
```

AST · строки 5290–5410

```
5293 Записывает в Resources->ColorTexelAllocation значение GParticleCurveTexture.AddCurve( InResourceData.QuantizedColorSamples )
5294 Записывает в Resources->MiscTexelAllocation значение GParticleCurveTexture.AddCurve( InResourceData.QuantizedMiscSamples )
5295 Записывает в Resources->SimulationAttrTexelAllocation значение GParticleCurveTexture.AddCurve( InResourceData.QuantizedSimulationAttrSamples )
5298 Записывает в Resources->UniformParameters.ColorCurve значение GParticleCurveTexture.ComputeCurveScaleBias(Resources->ColorTexelAllocation)
5299 Записывает в Resources->UniformParameters.ColorScale значение (FVector4f)InResourceData.ColorScale
5300 Записывает в Resources->UniformParameters.ColorBias значение (FVector4f)InResourceData.ColorBias
5302 Записывает в Resources->UniformParameters.MiscCurve значение GParticleCurveTexture.ComputeCurveScaleBias(Resources->MiscTexelAllocation)
5303 Записывает в Resources->UniformParameters.MiscScale значение (FVector4f)InResourceData.MiscScale
5304 Записывает в Resources->UniformParameters.MiscBias значение (FVector4f)InResourceData.MiscBias
5306 Записывает в Resources->UniformParameters.SizeBySpeed значение (FVector4f)InResourceData.SizeBySpeed
5307 Записывает в Resources->UniformParameters.SubImageSize значение (FVector4f)InResourceData.SubImageSize
5310 Объявляет — const EParticleAxisLock LockAxisFlag = (EParticleAxisLock)InResourceData.LockAxisFlag;
5311 Объявляет — const bool bRotationLock = (LockAxisFlag >= EPAL_ROTATE_X) && (LockAxisFlag <= EPAL_ROTATE_Z);
5313 Записывает в Resources->UniformParameters.TangentSelector значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
5314 Записывает в Resources->UniformParameters.RotationBias значение 0.0f
5316 Если (InResourceData.ScreenAlignment == PSA_Velocity)
5318   Записывает в Resources->UniformParameters.TangentSelector.Y значение 1
5320 Иначе
5320   Если (LockAxisFlag == EPAL_NONE )
5322     Если (InResourceData.ScreenAlignment == PSA_Square)
5324       Записывает в Resources->UniformParameters.TangentSelector.X значение 1
5326     Иначе
5326       Если (InResourceData.ScreenAlignment == PSA_FacingCameraPosition)
5328         Записывает в Resources->UniformParameters.TangentSelector.W значение 1
5331   Иначе
5333     Если ( bRotationLock )
5335       Записывает в Resources->UniformParameters.TangentSelector.Z значение 1.0f
5337     Иначе
5339       Записывает в Resources->UniformParameters.TangentSelector.X значение 1.0f
5343     Записывает в Resources->UniformParameters.RotationBias значение (LockAxisFlag == EPAL_ROTATE_Z) ? (0.5f * UE_PI) : 0.0f
5346 Записывает в Resources->UniformParameters.UseVelocityForMotionBlur значение InResourceData.bUseVelocityForMotionBlur ? 1.0f : 0.0f
5349 Записывает в Resources->UniformParameters.RemoveHMDRoll значение InResourceData.bRemoveHMDRoll ? 1.f : 0.f
5351 Если (InResourceData.ScreenAlignment == PSA_FacingCameraDistanceBlend)
5353   Объявляет — float DistanceBlendMinSq = InResourceData.MinFacingCameraBlendDistance * InResourceData.MinFacingCameraBlendDistance;
5354   Объявляет — float DistanceBlendMaxSq = InResourceData.MaxFacingCameraBlendDistance * InResourceData.MaxFacingCameraBlendDistance;
5355   Объявляет — float InvBlendRange = 1.f / FMath::Max(DistanceBlendMaxSq - DistanceBlendMinSq, 1.f);
5356   Объявляет — float BlendScaledMinDistace = DistanceBlendMinSq * InvBlendRange;
5358   Записывает в Resources->UniformParameters.CameraFacingBlend.X значение 1.f
5359   Записывает в Resources->UniformParameters.CameraFacingBlend.Y значение InvBlendRange
5360   Записывает в Resources->UniformParameters.CameraFacingBlend.Z значение BlendScaledMinDistace
5363   Записывает в Resources->UniformParameters.TangentSelector.W значение 1.0f
5365 Иначе
5367   Записывает в Resources->UniformParameters.CameraFacingBlend.X значение 0.f
5368   Записывает в Resources->UniformParameters.CameraFacingBlend.Y значение 0.f
5369   Записывает в Resources->UniformParameters.CameraFacingBlend.Z значение 0.f
5372 Записывает в Resources->UniformParameters.RotationRateScale значение InResourceData.RotationRateScale
5373 Записывает в Resources->UniformParameters.CameraMotionBlurAmount значение InResourceData.CameraMotionBlurAmount
5375 Записывает в Resources->UniformParameters.PivotOffset значение FVector2f(InResourceData.PivotOffset)
5377 Записывает в Resources->SimulationParameters.AttributeCurve значение GParticleCurveTexture.ComputeCurveScaleBias(Resources->SimulationAttrTexelAllocation)
5378 Записывает в Resources->SimulationParameters.AttributeCurveScale значение (FVector4f)InResourceData.SimulationAttrCurveScale
5379 Записывает в Resources->SimulationParameters.AttributeCurveBias значение (FVector4f)InResourceData.SimulationAttrCurveBias
5380 Записывает в Resources->SimulationParameters.AttributeScale значение FVector4f( InResourceData.DragCoefficientScale, InResourceData.PerParticleVectorFieldScale, InResourceData.ResilienceScale, 1.0f // OrbitRandom )
5386 Записывает в Resources->SimulationParameters.AttributeBias значение FVector4f( InResourceData.DragCoefficientBias, InResourceData.PerParticleVectorFieldBias, InResourceData.ResilienceBias, 0.0f // OrbitRandom )
5392 Записывает в Resources->SimulationParameters.MiscCurve значение Resources->UniformParameters.MiscCurve
5393 Записывает в Resources->SimulationParameters.MiscScale значение Resources->UniformParameters.MiscScale
5394 Записывает в Resources->SimulationParameters.MiscBias значение Resources->UniformParameters.MiscBias
5395 Записывает в Resources->SimulationParameters.Acceleration значение (FVector3f)InResourceData.ConstantAcceleration
5396 Записывает в Resources->SimulationParameters.OrbitOffsetBase значение (FVector3f)InResourceData.OrbitOffsetBase
5397 Записывает в Resources->SimulationParameters.OrbitOffsetRange значение (FVector3f)InResourceData.OrbitOffsetRange
5398 Записывает в Resources->SimulationParameters.OrbitFrequencyBase значение (FVector3f)InResourceData.OrbitFrequencyBase
5399 Записывает в Resources->SimulationParameters.OrbitFrequencyRange значение (FVector3f)InResourceData.OrbitFrequencyRange
5400 Записывает в Resources->SimulationParameters.OrbitPhaseBase значение (FVector3f)InResourceData.OrbitPhaseBase
5401 Записывает в Resources->SimulationParameters.OrbitPhaseRange значение (FVector3f)InResourceData.OrbitPhaseRange
5402 Записывает в Resources->SimulationParameters.CollisionRadiusScale значение InResourceData.CollisionRadiusScale
5403 Записывает в Resources->SimulationParameters.CollisionRadiusBias значение InResourceData.CollisionRadiusBias
5404 Записывает в Resources->SimulationParameters.CollisionTimeBias значение InResourceData.CollisionTimeBias
5405 Записывает в Resources->SimulationParameters.CollisionRandomSpread значение InResourceData.CollisionRandomSpread
5406 Записывает в Resources->SimulationParameters.CollisionRandomDistribution значение InResourceData.CollisionRandomDistribution
5407 Записывает в Resources->SimulationParameters.OneMinusFriction значение InResourceData.OneMinusFriction
5408 Записывает в Resources->EmitterSimulationResources.GlobalVectorFieldScale значение InResourceData.GlobalVectorFieldScale
5409 Записывает в Resources->EmitterSimulationResources.GlobalVectorFieldTightness значение InResourceData.GlobalVectorFieldTightness
```

<a id="sym-1342255"></a>

## ClearGPUSpriteResourceData

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5417 · function

```
void ClearGPUSpriteResourceData(FGPUSpriteResources * Resources)
```

AST · строки 5417–5422

```
5419 Вызывает GParticleCurveTexture.RemoveCurve( Resources->ColorTexelAllocation )
5420 Вызывает GParticleCurveTexture.RemoveCurve( Resources->MiscTexelAllocation )
5421 Вызывает GParticleCurveTexture.RemoveCurve( Resources->SimulationAttrTexelAllocation )
```

<a id="sym-1342256"></a>

## BeginCreateGPUSpriteResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5424 · function

```
FGPUSpriteResources * BeginCreateGPUSpriteResources(const FGPUSpriteResourceData & InResourceData)
```

AST · строки 5424–5439

```
5426 Объявляет — FGPUSpriteResources* Resources = NULL;
5427 Если (RHISupportsGPUParticles())
5429   Вызывает LLM_SCOPE(ELLMTag::Particles)
5431   Записывает в Resources значение new FGPUSpriteResources
5434   Вызывает Resources->AddRef()
5435   Вызывает SetGPUSpriteResourceData( Resources, InResourceData )
5436   Вызывает BeginInitResource( Resources )
5438 Возвращает Resources
```

<a id="sym-1342257"></a>

## BeginUpdateGPUSpriteResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5441 · function

```
void BeginUpdateGPUSpriteResources(FGPUSpriteResources * Resources,const FGPUSpriteResourceData & InResourceData)
```

AST · строки 5441–5447

```
5443 Вызывает check( Resources )
5444 Вызывает ClearGPUSpriteResourceData( Resources )
5445 Вызывает SetGPUSpriteResourceData( Resources, InResourceData )
5446 Вызывает BeginUpdateResourceRHI( Resources )
```

<a id="sym-1342258"></a>

## BeginReleaseGPUSpriteResources

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5449 · function

```
void BeginReleaseGPUSpriteResources(FGPUSpriteResources * Resources)
```

AST · строки 5449–5458

```
5451 Если ( Resources )
5453   Вызывает ClearGPUSpriteResourceData( Resources )
5456   Вызывает Resources->Release()
```

<a id="sym-1342259"></a>

## ParticleGPUSimulationGlobalPSOCollector

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5460 · function

```
void ParticleGPUSimulationGlobalPSOCollector(const FSceneTexturesConfig & SceneTexturesConfig,int32 GlobalPSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 5460–5531

```
5462 Объявляет — EShaderPlatform ShaderPlatform = SceneTexturesConfig.ShaderPlatform;
5463 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(ShaderPlatform);
5465 Объявляет — auto AddPSOInitializer = [&](FRHIPixelShader* PixelShaderRHI) { TShaderMapRef<FParticleTileVS> VertexShader(GlobalShaderMap); FGraphicsPipelineStateInitializer GraphicsPSOInit; GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetParticleTileVertexDeclaration(SceneTexturesConfig.FeatureLevel); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShaderRHI; GraphicsPSOInit.PrimitiveType = PT_TriangleList; FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo; RenderTargetsInfo.NumSamples = 1; RenderTargetsInfo.RenderTargetFormats[0] = FParticleStateTextures::GetParticlePositionFormat(); RenderTargetsInfo.RenderTargetFlags[0] = ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource; RenderTargetsInfo.RenderTargetFormats[1] = FParticleStateTextures::GetParticleVelocityFormat(); RenderTargetsInfo.RenderTargetFlags[1] = ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource; RenderTargetsInfo.RenderTargetsEnabled = 2; GraphicsPSOInit.StatePrecachePSOHash = RHIComputeStatePrecachePSOHash(GraphicsPSOInit); GraphicsPSOInit.RenderTargetsEnabled = RenderTargetsInfo.RenderTargetsEnabled; GraphicsPSOInit.RenderTargetFormats = RenderTargetsInfo.RenderTargetFormats; GraphicsPSOInit.RenderTargetFlags = RenderTargetsInfo.RenderTargetFlags; GraphicsPSOInit.NumSamples = RenderTargetsInfo.NumSamples; GraphicsPSOInit.DepthStencilTargetFormat = RenderTargetsInfo.DepthStencilTargetFormat; GraphicsPSOInit.DepthStencilTargetFlag = RenderTargetsInfo.DepthStencilTargetFlag; GraphicsPSOInit.DepthTargetLoadAction = RenderTargetsInfo.DepthTargetLoadAction; GraphicsPSOInit.DepthTargetStoreAction = RenderTargetsInfo.DepthTargetStoreAction; GraphicsPSOInit.StencilTargetLoadAction = RenderTargetsInfo.StencilTargetLoadAction; GraphicsPSOInit.StencilTargetStoreAction = RenderTargetsInfo.StencilTargetStoreAction; GraphicsPSOInit.DepthStencilAccess = RenderTargetsInfo.DepthStencilAccess; GraphicsPSOInit.MultiViewCount = RenderTargetsInfo.MultiViewCount; GraphicsPSOInit.bHasFragmentDensityAttachment = RenderTargetsInfo.bHasFragmentDensityAttachment; FPSOPrecacheData PSOPrecacheData; PSOPrecacheData.bRequired = true; PSOPrecacheData.Type = FPSOPrecacheData::EType::Graphics; PSOPrecacheData.GraphicsPSOInitializer = GraphicsPSOInit; #if PSO_PRECACHING_VALIDATE PSOPrecacheData.PSOCollectorIndex = GlobalPSOCollectorIndex; PSOPrecacheData.VertexFactoryType = nullptr; #endif // PSO_PRECACHING_VALIDATE PSOInitializers.Add(MoveTemp(PSOPrecacheData)); };
5517 Объявляет — TShaderMapRef<TParticleSimulationPS<PCM_None> > NoCollisionPixelShader(GlobalShaderMap);
5518 Вызывает AddPSOInitializer(NoCollisionPixelShader.GetPixelShader())
5520 Если (IsParticleCollisionModeSupported(ShaderPlatform, PCM_DepthBuffer))
5522   Объявляет — TShaderMapRef<TParticleSimulationPS<PCM_DepthBuffer> > DepthCollisionPixelShader(GlobalShaderMap);
5523   Вызывает AddPSOInitializer(DepthCollisionPixelShader.GetPixelShader())
5526 Если (IsParticleCollisionModeSupported(ShaderPlatform, PCM_DistanceField))
5528   Объявляет — TShaderMapRef<TParticleSimulationPS<PCM_DistanceField> > DistanceFieldCollisionPixelShader(GlobalShaderMap);
5529   Вызывает AddPSOInitializer(DistanceFieldCollisionPixelShader.GetPixelShader())
```

<a id="sym-1342260"></a>

## ParticleGPUSimulationGlobalPSOCollector::__anonf233abb31402

Source/Runtime/Engine/Private/Particles/ParticleGpuSimulation.cpp, строка 5466 · function

```
ParticleGPUSimulationGlobalPSOCollector::__anonf233abb31402(FRHIPixelShader* PixelShaderRHI)
```

Лямбда AST · строки 5466–5515

```
5465 Захват лямбды — [&]
5467 Объявляет — TShaderMapRef<FParticleTileVS> VertexShader(GlobalShaderMap);
5469 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
5470 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
5471 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
5472 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
5473 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetParticleTileVertexDeclaration(SceneTexturesConfig.FeatureLevel)
5474 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
5475 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
5476 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
5478 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
5479 Записывает в RenderTargetsInfo.NumSamples значение 1
5480 Записывает в RenderTargetsInfo.RenderTargetFormats[0] значение FParticleStateTextures::GetParticlePositionFormat()
5481 Записывает в RenderTargetsInfo.RenderTargetFlags[0] значение ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource
5482 Записывает в RenderTargetsInfo.RenderTargetFormats[1] значение FParticleStateTextures::GetParticleVelocityFormat()
5483 Записывает в RenderTargetsInfo.RenderTargetFlags[1] значение ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource
5484 Записывает в RenderTargetsInfo.RenderTargetsEnabled значение 2
5486 Записывает в GraphicsPSOInit.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(GraphicsPSOInit)
5488 Записывает в GraphicsPSOInit.RenderTargetsEnabled значение RenderTargetsInfo.RenderTargetsEnabled
5489 Записывает в GraphicsPSOInit.RenderTargetFormats значение RenderTargetsInfo.RenderTargetFormats
5490 Записывает в GraphicsPSOInit.RenderTargetFlags значение RenderTargetsInfo.RenderTargetFlags
5491 Записывает в GraphicsPSOInit.NumSamples значение RenderTargetsInfo.NumSamples
5493 Записывает в GraphicsPSOInit.DepthStencilTargetFormat значение RenderTargetsInfo.DepthStencilTargetFormat
5494 Записывает в GraphicsPSOInit.DepthStencilTargetFlag значение RenderTargetsInfo.DepthStencilTargetFlag
5496 Записывает в GraphicsPSOInit.DepthTargetLoadAction значение RenderTargetsInfo.DepthTargetLoadAction
5497 Записывает в GraphicsPSOInit.DepthTargetStoreAction значение RenderTargetsInfo.DepthTargetStoreAction
5498 Записывает в GraphicsPSOInit.StencilTargetLoadAction значение RenderTargetsInfo.StencilTargetLoadAction
5499 Записывает в GraphicsPSOInit.StencilTargetStoreAction значение RenderTargetsInfo.StencilTargetStoreAction
5500 Записывает в GraphicsPSOInit.DepthStencilAccess значение RenderTargetsInfo.DepthStencilAccess
5502 Записывает в GraphicsPSOInit.MultiViewCount значение RenderTargetsInfo.MultiViewCount
5503 Записывает в GraphicsPSOInit.bHasFragmentDensityAttachment значение RenderTargetsInfo.bHasFragmentDensityAttachment
5505 Объявляет — FPSOPrecacheData PSOPrecacheData;
5506 Записывает в PSOPrecacheData.bRequired значение true
5507 Записывает в PSOPrecacheData.Type значение FPSOPrecacheData::EType::Graphics
5508 Записывает в PSOPrecacheData.GraphicsPSOInitializer значение GraphicsPSOInit
5509 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
5510   Записывает в PSOPrecacheData.PSOCollectorIndex значение GlobalPSOCollectorIndex
5511   Записывает в PSOPrecacheData.VertexFactoryType значение nullptr
5514 Вызывает PSOInitializers.Add(MoveTemp(PSOPrecacheData))
```

<a id="sym-1342261"></a>

## UParticleLODLevel::UParticleLODLevel

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 21 · function

```
UParticleLODLevel::UParticleLODLevel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bEnabled значение true
25 Записывает в ConvertedModules значение true
26 Записывает в PeakActiveParticles значение 0
```

<a id="sym-1342262"></a>

## UParticleLODLevel::CompileModules

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 30 · function

```
void UParticleLODLevel::CompileModules(FParticleEmitterBuildInfo & EmitterBuildInfo)
```

AST · строки 30–59

```
32 Вызывает check( RequiredModule )
33 Вызывает check( SpawnModule )
36 Записывает в EmitterBuildInfo.RequiredModule значение RequiredModule
37 Записывает в EmitterBuildInfo.SpawnModule значение SpawnModule
40 Вызывает RequiredModule->CompileModule( EmitterBuildInfo )
41 Если ( SpawnModule->bEnabled )
43   Вызывает SpawnModule->CompileModule( EmitterBuildInfo )
47 Объявляет — const int32 ModuleCount = Modules.Num();
48 Цикл — for ( int32 ModuleIndex = 0; ModuleIndex < ModuleCount; ++ModuleIndex )
50   Объявляет — UParticleModule* Module = Modules[ModuleIndex];
51   Если ( Module && Module->bEnabled )
53     Вызывает Module->CompileModule( EmitterBuildInfo )
58 Записывает в EmitterBuildInfo.EstimatedMaxActiveParticleCount значение CalculateMaxActiveParticleCount()
```

<a id="sym-1342263"></a>

## UParticleLODLevel::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 61 · function

```
bool UParticleLODLevel::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-1342264"></a>

## UParticleLODLevel::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 66 · function

```
void UParticleLODLevel::PostLoad()
```

AST · строки 66–98

```
68 Вызывает Super::PostLoad()
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Вызывает checkf(SpawnModule, TEXT("Missing spawn module on %s (%s)"), *(GetPathName()), (GetOuter() ? (GetOuter()->GetOuter() ? *(GetOuter()->GetOuter()->GetPathName()) : *(GetOuter()->GetPathName())) : TEXT("???")))
76 Вызывает RequiredModule->ConditionalPostLoad()
78 Если ( SpawnModule )
80   Вызывает SpawnModule->ConditionalPostLoad()
83 Перебор — for (UParticleModule* ParticleModule : Modules)
85   Вызывает ParticleModule->ConditionalPostLoad()
```

<a id="sym-1342265"></a>

## UParticleLODLevel::UpdateModuleLists

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 100 · function

```
void UParticleLODLevel::UpdateModuleLists()
```

AST · строки 100–196

```
102 Вызывает LLM_SCOPE(ELLMTag::Particles)
104 Вызывает SpawningModules.Empty()
105 Вызывает SpawnModules.Empty()
106 Вызывает UpdateModules.Empty()
107 Вызывает OrbitModules.Empty()
108 Вызывает EventReceiverModules.Empty()
109 Записывает в EventGenerator значение NULL
111 Объявляет — UParticleModule* Module;
112 Объявляет — int32 TypeDataModuleIndex = -1;
114 Цикл — for (int32 i = 0; i < Modules.Num(); i++)
116   Записывает в Module значение Modules[i]
117   Если (!Module)
119     Переходит к следующей итерации — continue;
122   Если (Module->bSpawnModule)
124     Вызывает SpawnModules.Add(Module)
126   Если (Module->bUpdateModule || Module->bFinalUpdateModule)
128     Вызывает UpdateModules.Add(Module)
131   Если (Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
133     Записывает в TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>(Module)
134     Если (!Module->bSpawnModule && !Module->bUpdateModule)
137       Записывает в TypeDataModuleIndex значение i
140   Иначе
141     Если (Module->IsA(UParticleModuleSpawnBase::StaticClass()))
143       Объявляет — UParticleModuleSpawnBase* SpawnBase = CastChecked<UParticleModuleSpawnBase>(Module);
144       Вызывает SpawningModules.Add(SpawnBase)
146     Иначе
147       Если (Module->IsA(UParticleModuleOrbit::StaticClass()))
149         Объявляет — UParticleModuleOrbit* Orbit = CastChecked<UParticleModuleOrbit>(Module);
150         Вызывает OrbitModules.Add(Orbit)
152       Иначе
153         Если (Module->IsA(UParticleModuleEventGenerator::StaticClass()))
155           Записывает в EventGenerator значение CastChecked<UParticleModuleEventGenerator>(Module)
157         Иначе
158           Если (Module->IsA(UParticleModuleEventReceiverBase::StaticClass()))
160             Объявляет — UParticleModuleEventReceiverBase* Event = CastChecked<UParticleModuleEventReceiverBase>(Module);
161             Вызывает EventReceiverModules.Add(Event)
165 Если (EventGenerator)
168   Вызывает Modules.RemoveSingle(EventGenerator)
169   Вызывает Modules.Insert(EventGenerator, 0)
172 Если (TypeDataModuleIndex != -1)
174   Вызывает Modules.RemoveAt(TypeDataModuleIndex)
177 Если (TypeDataModule /**&& (Level == 0)**/)
179   Объявляет — UParticleModuleTypeDataMesh* MeshTD = Cast<UParticleModuleTypeDataMesh>(TypeDataModule);
180   Если (MeshTD && MeshTD->Mesh && MeshTD->Mesh->HasValidRenderData(false))
184     Объявляет — UParticleSpriteEmitter* SpriteEmitter = Cast<UParticleSpriteEmitter>(GetOuter());
185     Если (SpriteEmitter && (MeshTD->bOverrideMaterial == false))
187       Объявляет — FStaticMeshSection& Section = MeshTD->Mesh->GetRenderData()->LODResources[0].Sections[0];
188       Объявляет — UMaterialInterface* Material = MeshTD->Mesh->GetMaterial(Section.MaterialIndex);
189       Если (Material)
191         Записывает в RequiredModule->Material значение Material
```

<a id="sym-1342266"></a>

## UParticleLODLevel::GenerateFromLODLevel

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 199 · function

```
bool UParticleLODLevel::GenerateFromLODLevel(UParticleLODLevel * SourceLODLevel,float Percentage,bool bGenerateModuleData)
```

AST · строки 199–250

```
202 Если (Modules.Num() > 0)
204   Вызывает UE_LOGF(LogParticles, Log, "ERROR? - GenerateFromLODLevel - modules already present!")
205   Возвращает false
208 Объявляет — bool bResult = true;
211 Вызывает Modules.InsertZeroed(0, SourceLODLevel->Modules.Num())
214 Записывает в bEnabled значение SourceLODLevel->bEnabled
217 Вызывает SetFlags(RF_Transactional)
220 Записывает в RequiredModule значение CastChecked<UParticleModuleRequired>( SourceLODLevel->RequiredModule->GenerateLODModule(SourceLODLevel, this, Percentage, bGenerateModuleData))
224 Записывает в SpawnModule значение CastChecked<UParticleModuleSpawn>( SourceLODLevel->SpawnModule->GenerateLODModule(SourceLODLevel, this, Percentage, bGenerateModuleData))
228 Если (SourceLODLevel->TypeDataModule)
230   Записывает в TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>( SourceLODLevel->TypeDataModule->GenerateLODModule(SourceLODLevel, this, Percentage, bGenerateModuleData))
233   Вызывает check(TypeDataModule == SourceLODLevel->TypeDataModule)
237 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < SourceLODLevel->Modules.Num(); ModuleIndex++)
239   Если (SourceLODLevel->Modules[ModuleIndex])
241     Записывает в Modules[ModuleIndex] значение SourceLODLevel->Modules[ModuleIndex]->GenerateLODModule(SourceLODLevel, this, Percentage, bGenerateModuleData)
243   Иначе
245     Записывает в Modules[ModuleIndex] значение NULL
249 Возвращает bResult
```

<a id="sym-1342267"></a>

## UParticleLODLevel::CalculateMaxActiveParticleCount

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 253 · function

```
int32 UParticleLODLevel::CalculateMaxActiveParticleCount()
```

AST · строки 253–366

```
255 Вызывает check(RequiredModule != NULL)
258 Объявляет — float ParticleLifetime = 0.0f;
259 Объявляет — float MaxSpawnRate = SpawnModule->GetEstimatedSpawnRate();
260 Объявляет — int32 MaxBurstCount = SpawnModule->GetMaximumBurstCount();
261 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ModuleIndex++)
263   Объявляет — UParticleModuleLifetimeBase* LifetimeMod = Cast<UParticleModuleLifetimeBase>(Modules[ModuleIndex]);
264   Если (LifetimeMod != NULL)
266     Обновляет ParticleLifetime операцией += с LifetimeMod->GetMaxLifetime()
269   Объявляет — UParticleModuleSpawnBase* SpawnMod = Cast<UParticleModuleSpawnBase>(Modules[ModuleIndex]);
270   Если (SpawnMod != NULL)
272     Обновляет MaxSpawnRate операцией += с SpawnMod->GetEstimatedSpawnRate()
273     Обновляет MaxBurstCount операцией += с SpawnMod->GetMaximumBurstCount()
278 Объявляет — float MaxDuration = 0.0f;
279 Объявляет — float TotalDuration = 0.0f;
280 Объявляет — int32 TotalLoops = 0;
281 Если (RequiredModule != NULL)
284   Записывает в MaxDuration значение FMath::Max<float>(RequiredModule->EmitterDuration, RequiredModule->EmitterDurationLow)
285   Записывает в TotalLoops значение RequiredModule->EmitterLoops
286   Записывает в TotalDuration значение MaxDuration * TotalLoops
290 Объявляет — int32 MaxAPC = 0;
292 Если (TotalDuration != 0.0f)
294   Если (TotalLoops == 1)
297     Если (ParticleLifetime < MaxDuration)
299       Обновляет MaxAPC операцией += с FMath::CeilToInt(ParticleLifetime * MaxSpawnRate)
301     Иначе
303       Обновляет MaxAPC операцией += с FMath::CeilToInt(MaxDuration * MaxSpawnRate)
306     Обновляет MaxAPC операцией += с 1
308     Обновляет MaxAPC операцией += с MaxBurstCount
310   Иначе
312     Если (ParticleLifetime < MaxDuration)
314       Обновляет MaxAPC операцией += с FMath::CeilToInt(ParticleLifetime * MaxSpawnRate)
316     Иначе
318       Обновляет MaxAPC операцией += с (FMath::CeilToInt(FMath::CeilToInt(MaxDuration * MaxSpawnRate) * ParticleLifetime))
321     Обновляет MaxAPC операцией += с 1
323     Обновляет MaxAPC операцией += с MaxBurstCount
324     Если (ParticleLifetime > MaxDuration)
326       Обновляет MaxAPC операцией += с MaxBurstCount * FMath::CeilToInt(ParticleLifetime - MaxDuration)
330 Иначе
334   Если (ParticleLifetime < MaxDuration)
336     Обновляет MaxAPC операцией += с FMath::CeilToInt(ParticleLifetime * FMath::CeilToInt(MaxSpawnRate))
338   Иначе
340     Если (ParticleLifetime != 0.0f)
342       Если (ParticleLifetime <= MaxDuration)
344         Обновляет MaxAPC операцией += с FMath::CeilToInt(MaxDuration * MaxSpawnRate)
346       Иначе
348         Обновляет MaxAPC операцией += с FMath::CeilToInt(MaxDuration * MaxSpawnRate) * ParticleLifetime
351     Иначе
354       Обновляет MaxAPC операцией += с FMath::CeilToInt(MaxSpawnRate)
358   Обновляет MaxAPC операцией += с FMath::Max<int32>(FMath::CeilToInt(MaxSpawnRate * 0.032f), 2)
360   Обновляет MaxAPC операцией += с MaxBurstCount
363 Записывает в PeakActiveParticles значение MaxAPC
365 Возвращает MaxAPC
```

<a id="sym-1342268"></a>

## UParticleLODLevel::ConvertToSpawnModule

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 369 · function

```
void UParticleLODLevel::ConvertToSpawnModule()
```

AST · строки 369–406

```
371 Ветка препроцессора — #if WITH_EDITOR
373   Если (SpawnModule)
376     Завершает вызов без значения
379   Объявляет — UParticleEmitter* EmitterOuter = CastChecked<UParticleEmitter>(GetOuter());
380   Записывает в SpawnModule значение NewObject<UParticleModuleSpawn>(EmitterOuter->GetOuter())
381   Вызывает check(SpawnModule)
383   Объявляет — UDistributionFloat* SourceDist = RequiredModule->SpawnRate.Distribution;
384   Если (SourceDist)
386     Записывает в SpawnModule->Rate.Distribution значение Cast<UDistributionFloat>(StaticDuplicateObject(SourceDist, SpawnModule))
387     Записывает в SpawnModule->Rate.Distribution->bIsDirty значение true
388     Вызывает SpawnModule->Rate.Initialize()
392   Объявляет — int32 BurstCount = RequiredModule->BurstList.Num();
393   Если (BurstCount > 0)
395     Вызывает SpawnModule->BurstList.AddZeroed(BurstCount)
396     Цикл — for (int32 BurstIndex = 0; BurstIndex < BurstCount; BurstIndex++)
398       Записывает в SpawnModule->BurstList[BurstIndex].Count значение RequiredModule->BurstList[BurstIndex].Count
399       Записывает в SpawnModule->BurstList[BurstIndex].CountLow значение RequiredModule->BurstList[BurstIndex].CountLow
400       Записывает в SpawnModule->BurstList[BurstIndex].Time значение RequiredModule->BurstList[BurstIndex].Time
404   Вызывает MarkPackageDirty()
```

<a id="sym-1342269"></a>

## UParticleLODLevel::GetModuleIndex

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 409 · function

```
int32 UParticleLODLevel::GetModuleIndex(UParticleModule * InModule)
```

AST · строки 409–438

```
411 Если (InModule)
413   Если (InModule == RequiredModule)
415     Возвращает INDEX_REQUIREDMODULE
417   Иначе
417     Если (InModule == SpawnModule)
419       Возвращает INDEX_SPAWNMODULE
421     Иначе
421       Если (InModule == TypeDataModule)
423         Возвращает INDEX_TYPEDATAMODULE
425       Иначе
427         Цикл — for (int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ModuleIndex++)
429           Если (InModule == Modules[ModuleIndex])
431             Возвращает ModuleIndex
437 Возвращает INDEX_NONE
```

<a id="sym-1342270"></a>

## UParticleLODLevel::GetModuleAtIndex

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 441 · function

```
UParticleModule * UParticleLODLevel::GetModuleAtIndex(int32 InIndex)
```

AST · строки 441–462

```
444 Если (InIndex > INDEX_NONE)
446   Если (InIndex < Modules.Num())
448     Возвращает Modules[InIndex]
451   Возвращает NULL
454 Выбор ветви — switch (InIndex)
456   Ветка INDEX_REQUIREDMODULE
456     Возвращает RequiredModule
457   Ветка INDEX_SPAWNMODULE
457     Возвращает SpawnModule
458   Ветка INDEX_TYPEDATAMODULE
458     Возвращает TypeDataModule
461 Возвращает NULL
```

<a id="sym-1342271"></a>

## UParticleLODLevel::SetLevelIndex

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 465 · function

```
void UParticleLODLevel::SetLevelIndex(int32 InLevelIndex)
```

AST · строки 465–488

```
468 Обновляет RequiredModule->LODValidity операцией &= с ~(1 << Level)
469 Обновляет RequiredModule->LODValidity операцией |= с (1 << InLevelIndex)
470 Обновляет SpawnModule->LODValidity операцией &= с ~(1 << Level)
471 Обновляет SpawnModule->LODValidity операцией |= с (1 << InLevelIndex)
472 Если (TypeDataModule)
474   Обновляет TypeDataModule->LODValidity операцией &= с ~(1 << Level)
475   Обновляет TypeDataModule->LODValidity операцией |= с (1 << InLevelIndex)
477 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ModuleIndex++)
479   Объявляет — UParticleModule* CheckModule = Modules[ModuleIndex];
480   Если (CheckModule)
482     Обновляет CheckModule->LODValidity операцией &= с ~(1 << Level)
483     Обновляет CheckModule->LODValidity операцией |= с (1 << InLevelIndex)
487 Записывает в Level значение InLevelIndex
```

<a id="sym-1342272"></a>

## UParticleLODLevel::IsModuleEditable

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 491 · function

```
bool UParticleLODLevel::IsModuleEditable(UParticleModule * InModule)
```

AST · строки 491–517

```
494 Если ((InModule->LODValidity & (1 << Level)) == 0)
496   Возвращает false
500 Объявляет — int32 Validity = 0;
501 Если (Level > 0)
503   Объявляет — int32 Check = Level - 1;
504   Цикл с условием — while (Check >= 0)
506     Обновляет Validity операцией |= с (1 << Check)
507     Операция — Check--
510   Если ((Validity & InModule->LODValidity) != 0)
512     Возвращает false
516 Возвращает true
```

<a id="sym-1342273"></a>

## UParticleLODLevel::GetUsedMaterials

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 519 · function

```
void UParticleLODLevel::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,const TArray<FNamedEmitterMaterial> & Slots,const TArray<class UMaterialInterface * > & EmitterMaterials) const
```

AST · строки 519–626

```
522 Если (bEnabled)
524   Объявляет — const UParticleModuleTypeDataMesh* MeshTypeData = Cast<UParticleModuleTypeDataMesh>(TypeDataModule);
526   Если (MeshTypeData && MeshTypeData->Mesh && MeshTypeData->Mesh->GetRenderData())
528     Объявляет — const FStaticMeshLODResources& LODModel = MeshTypeData->Mesh->GetRenderData()->LODResources[0];
531     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
533       Объявляет — UMaterialInterface* Material = NULL;
535       Объявляет — TArray<FName>& NamedOverrides = RequiredModule->NamedMaterialOverrides;
537       Если (NamedOverrides.IsValidIndex(SectionIndex))
540         Цикл — for (int32 CheckIdx = 0; CheckIdx < Slots.Num(); ++CheckIdx)
542           Если (NamedOverrides[SectionIndex] == Slots[CheckIdx].Name)
545             Записывает в Material значение Slots[CheckIdx].Material
546             Если (EmitterMaterials.IsValidIndex(CheckIdx) && nullptr != EmitterMaterials[CheckIdx] )
549               Записывает в Material значение EmitterMaterials[CheckIdx]
552             Выходит из ближайшего цикла или switch — break;
558       Если (Material == NULL)
561         Цикл — for (int32 ModuleIndex = Modules.Num()-1; ModuleIndex >= 0; --ModuleIndex)
563           Объявляет — UParticleModuleMeshMaterial* MeshMatModule = Cast<UParticleModuleMeshMaterial>(Modules[ModuleIndex]);
564           Если (MeshMatModule && MeshMatModule->bEnabled)
566             Если (SectionIndex < MeshMatModule->MeshMaterials.Num())
568               Записывает в Material значение MeshMatModule->MeshMaterials[SectionIndex]
569               Выходит из ближайшего цикла или switch — break;
576       Если (Material == NULL && MeshTypeData->bOverrideMaterial == true)
578         Записывает в Material значение RequiredModule->Material
582       Если (Material == NULL)
584         Записывает в Material значение MeshTypeData->Mesh->GetMaterial(LODModel.Sections[SectionIndex].MaterialIndex)
587       Если (Material)
589         Вызывает OutMaterials.Add(Material)
593   Иначе
595     Объявляет — UMaterialInterface* Material = NULL;
597     Объявляет — TArray<FName>& NamedOverrides = RequiredModule->NamedMaterialOverrides;
599     Если (NamedOverrides.Num() > 0)
601       Цикл — for (int32 CheckIdx = 0; CheckIdx < Slots.Num(); ++CheckIdx)
603         Если (NamedOverrides[0] == Slots[CheckIdx].Name)
606           Записывает в Material значение Slots[CheckIdx].Material
607           Если (EmitterMaterials.IsValidIndex(CheckIdx) && nullptr != EmitterMaterials[CheckIdx])
610             Записывает в Material значение EmitterMaterials[CheckIdx]
613           Выходит из ближайшего цикла или switch — break;
618     Если (!Material)
620       Записывает в Material значение RequiredModule->Material
623     Вызывает OutMaterials.Add(Material)
```

<a id="sym-1342274"></a>

## UParticleLODLevel::GetStreamingMeshInfo

Source/Runtime/Engine/Private/Particles/ParticleLODLevel.cpp, строка 628 · function

```
void UParticleLODLevel::GetStreamingMeshInfo(const FBoxSphereBounds & Bounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 628–650

```
630 Если (bEnabled)
632   Если (const UParticleModuleTypeDataMesh* MeshTypeData = Cast<UParticleModuleTypeDataMesh>(TypeDataModule))
634     Если (UStaticMesh* Mesh = MeshTypeData->Mesh)
636       Если (Mesh->RenderResourceSupportsStreaming() && Mesh->GetRenderAssetType() == EStreamableRenderAssetType::StaticMesh)
638         Объявляет — const FBoxSphereBounds MeshBounds = Mesh->GetBounds();
639         Объявляет — const FBoxSphereBounds StreamingBounds = FBoxSphereBounds( Bounds.Origin + MeshBounds.Origin, MeshBounds.BoxExtent * MeshTypeData->LODSizeScale, MeshBounds.SphereRadius * MeshTypeData->LODSizeScale);
643         Объявляет — const float MeshTexelFactor = MeshBounds.SphereRadius * 2.0f;
645         Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(Mesh, StreamingBounds, MeshTexelFactor)
```

<a id="sym-1342275"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleMemoryStatManager.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_ParticleManagerUpdateData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1342276"></a>

## FParticleMemoryStatManager::ResetParticleMemoryMaxValues

Source/Runtime/Engine/Private/Particles/ParticleMemoryStatManager.cpp, строка 59 · function

```
void FParticleMemoryStatManager::ResetParticleMemoryMaxValues()
```

AST · строки 59–83

```
61 Записывает в DynamicPSysCompCount_MAX значение 0
62 Записывает в DynamicPSysCompMem_MAX значение 0
63 Записывает в DynamicEmitterCount_MAX значение 0
64 Записывает в DynamicEmitterMem_MAX значение 0
65 Записывает в DynamicEmitterGTMem_Waste_MAX значение 0
66 Записывает в DynamicEmitterGTMem_Largest_MAX значение 0
67 Записывает в TotalGTParticleData_MAX значение 0
68 Записывает в TotalRTParticleData_MAX значение 0
69 Записывает в LargestRTParticleData_MAX значение 0
70 Записывает в DynamicSpriteCount_MAX значение 0
71 Записывает в DynamicSubUVCount_MAX значение 0
72 Записывает в DynamicMeshCount_MAX значение 0
73 Записывает в DynamicBeamCount_MAX значение 0
74 Записывает в DynamicRibbonCount_MAX значение 0
75 Записывает в DynamicAnimTrailCount_MAX значение 0
76 Записывает в DynamicSpriteGTMem_MAX значение 0
77 Записывает в DynamicSubUVGTMem_MAX значение 0
78 Записывает в DynamicMeshGTMem_MAX значение 0
79 Записывает в DynamicBeamGTMem_MAX значение 0
80 Записывает в DynamicRibbonGTMem_MAX значение 0
81 Записывает в DynamicAnimTrailGTMem_MAX значение 0
82 Записывает в DynamicUntrackedGTMem_MAX значение 0
```

<a id="sym-1342277"></a>

## FParticleMemoryStatManager::DumpParticleMemoryStats

Source/Runtime/Engine/Private/Particles/ParticleMemoryStatManager.cpp, строка 85 · function

```
void FParticleMemoryStatManager::DumpParticleMemoryStats(FOutputDevice & Ar)
```

AST · строки 85–133

```
88 Вызывает Ar.Logf(TEXT("Particle Dynamic Memory Stats"))
90 Вызывает Ar.Logf(TEXT("Type,Count,MaxCount,Mem(Bytes),MaxMem(Bytes),GTMem(Bytes),GTMemMax(Bytes)"))
91 Вызывает Ar.Logf(TEXT("Total PSysComponents,%d,%d,%d,%d,%d,%d"), DynamicPSysCompCount, DynamicPSysCompCount_MAX, DynamicPSysCompMem,DynamicPSysCompMem_MAX, 0,0)
95 Вызывает Ar.Logf(TEXT("Total DynamicEmitters,%d,%d,%d,%d,%d,%d"), DynamicEmitterCount, DynamicEmitterCount_MAX, DynamicEmitterMem, DynamicEmitterMem_MAX, TotalGTParticleData, TotalGTParticleData_MAX)
99 Вызывает Ar.Logf(TEXT("Sprite,%d,%d,%d,%d,%d,%d"), DynamicSpriteCount, DynamicSpriteCount_MAX, DynamicSpriteCount * sizeof(FDynamicSpriteEmitterData), DynamicSpriteCount_MAX * sizeof(FDynamicSpriteEmitterData), DynamicSpriteGTMem, DynamicSpriteGTMem_MAX)
104 Вызывает Ar.Logf(TEXT("Mesh,%d,%d,%d,%d,%d,%d"), DynamicMeshCount, DynamicMeshCount_MAX, DynamicMeshCount * sizeof(FDynamicMeshEmitterData), DynamicMeshCount_MAX * sizeof(FDynamicMeshEmitterData), DynamicMeshGTMem, DynamicMeshGTMem_MAX)
109 Вызывает Ar.Logf(TEXT("Beam,%d,%d,%d,%d,%d,%d"), DynamicBeamCount, DynamicBeamCount_MAX, DynamicBeamCount * sizeof(FDynamicBeam2EmitterData), DynamicBeamCount_MAX * sizeof(FDynamicBeam2EmitterData), DynamicBeamGTMem, DynamicBeamGTMem_MAX)
114 Вызывает Ar.Logf(TEXT("Ribbon,%d,%d,%d,%d,%d,%d"), DynamicRibbonCount, DynamicRibbonCount_MAX, DynamicRibbonCount * sizeof(FDynamicRibbonEmitterData), DynamicRibbonCount_MAX * sizeof(FDynamicRibbonEmitterData), DynamicRibbonGTMem, DynamicRibbonGTMem_MAX)
119 Вызывает Ar.Logf(TEXT("AnimTrail,%d,%d,%d,%d,%d,%d"), DynamicAnimTrailCount, DynamicAnimTrailCount_MAX, DynamicAnimTrailCount * sizeof(FDynamicAnimTrailEmitterData), DynamicAnimTrailCount_MAX * sizeof(FDynamicAnimTrailEmitterData), DynamicAnimTrailGTMem, DynamicAnimTrailGTMem_MAX)
124 Вызывает Ar.Logf(TEXT("Untracked,%d,%d,%d,%d,%d,%d"), 0, 0, 0, 0, DynamicUntrackedGTMem, DynamicUntrackedGTMem_MAX)
126 Вызывает Ar.Logf(TEXT("ParticleData,Total(Bytes),FMath::Max(Bytes)"))
127 Вызывает Ar.Logf(TEXT("GameThread,%d,%d"), TotalGTParticleData, TotalGTParticleData_MAX)
128 Вызывает Ar.Logf(TEXT("RenderThread,%d,%d"), TotalRTParticleData, TotalRTParticleData_MAX)
130 Вызывает Ar.Logf(TEXT("Max wasted GT,%d"), DynamicEmitterGTMem_Waste_MAX)
131 Вызывает Ar.Logf(TEXT("Largest single GT allocation,%d"), DynamicEmitterGTMem_Largest_MAX)
132 Вызывает Ar.Logf(TEXT("Largest single RT allocation,%d"), LargestRTParticleData_MAX)
```

<a id="sym-1342278"></a>

## FParticleMemoryStatManager::UpdateStats

Source/Runtime/Engine/Private/Particles/ParticleMemoryStatManager.cpp, строка 138 · function

```
void FParticleMemoryStatManager::UpdateStats()
```

AST · строки 138–218

```
140 Ветка препроцессора — #if 0 // this is a visualization thing, not a stats thing
141   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleManagerUpdateData)
143   Записывает в DynamicPSysCompCount значение GET_DWORD_STAT(STAT_DynamicPSysCompCount)
144   Записывает в DynamicPSysCompMem значение GET_DWORD_STAT(STAT_DynamicPSysCompMem)
145   Записывает в DynamicEmitterCount значение GET_DWORD_STAT(STAT_DynamicEmitterCount)
146   Записывает в DynamicEmitterMem значение GET_DWORD_STAT(STAT_DynamicEmitterMem)
147   Записывает в TotalGTParticleData значение GET_DWORD_STAT(STAT_GTParticleData)
148   Записывает в TotalRTParticleData значение GET_DWORD_STAT(STAT_RTParticleData)
149   Объявляет — uint32 LargestRTParticleData = GET_DWORD_STAT(STAT_RTParticleData_Largest);
150   Записывает в DynamicSpriteCount значение GET_DWORD_STAT(STAT_DynamicSpriteCount)
151   Записывает в DynamicSubUVCount значение GET_DWORD_STAT(STAT_DynamicSubUVCount)
152   Записывает в DynamicMeshCount значение GET_DWORD_STAT(STAT_DynamicMeshCount)
153   Записывает в DynamicBeamCount значение GET_DWORD_STAT(STAT_DynamicBeamCount)
154   Записывает в DynamicRibbonCount значение GET_DWORD_STAT(STAT_DynamicRibbonCount)
155   Записывает в DynamicAnimTrailCount значение GET_DWORD_STAT(STAT_DynamicAnimTrailCount)
157   Записывает в DynamicSpriteGTMem значение GET_DWORD_STAT(STAT_DynamicSpriteGTMem)
158   Записывает в DynamicSubUVGTMem значение GET_DWORD_STAT(STAT_DynamicSubUVGTMem)
159   Записывает в DynamicMeshGTMem значение GET_DWORD_STAT(STAT_DynamicMeshGTMem)
160   Записывает в DynamicBeamGTMem значение GET_DWORD_STAT(STAT_DynamicBeamGTMem)
161   Записывает в DynamicRibbonGTMem значение GET_DWORD_STAT(STAT_DynamicRibbonGTMem)
162   Записывает в DynamicAnimTrailGTMem значение GET_DWORD_STAT(STAT_DynamicAnimTrailGTMem)
163   Записывает в DynamicUntrackedGTMem значение GET_DWORD_STAT(STAT_DynamicUntrackedGTMem)
165   Объявляет — uint32 DynamicEmitterGTMem_Waste = GET_DWORD_STAT(STAT_DynamicEmitterGTMem_Waste);
166   Объявляет — uint32 DynamicEmitterGTMem_Largest = GET_DWORD_STAT(STAT_DynamicEmitterGTMem_Largest);
167   Записывает в DynamicEmitterGTMem_Waste_MAX значение FMath::Max<uint32>(DynamicEmitterGTMem_Waste_MAX, DynamicEmitterGTMem_Waste)
168   Записывает в DynamicEmitterGTMem_Largest_MAX значение FMath::Max<uint32>(DynamicEmitterGTMem_Largest_MAX, DynamicEmitterGTMem_Largest)
170   Записывает в DynamicPSysCompCount_MAX значение FMath::Max<uint32>(DynamicPSysCompCount_MAX, DynamicPSysCompCount)
171   Записывает в DynamicPSysCompMem_MAX значение FMath::Max<uint32>(DynamicPSysCompMem_MAX, DynamicPSysCompMem)
172   Записывает в DynamicEmitterCount_MAX значение FMath::Max<uint32>(DynamicEmitterCount_MAX, DynamicEmitterCount)
173   Записывает в DynamicEmitterMem_MAX значение FMath::Max<uint32>(DynamicEmitterMem_MAX, DynamicEmitterMem)
174   Записывает в TotalGTParticleData_MAX значение FMath::Max<uint32>(TotalGTParticleData_MAX, TotalGTParticleData)
175   Записывает в TotalRTParticleData_MAX значение FMath::Max<uint32>(TotalRTParticleData_MAX, TotalRTParticleData)
176   Записывает в LargestRTParticleData_MAX значение FMath::Max<uint32>(LargestRTParticleData_MAX, LargestRTParticleData)
178   Записывает в DynamicSpriteCount_MAX значение FMath::Max<uint32>(DynamicSpriteCount_MAX, DynamicSpriteCount)
179   Записывает в DynamicSubUVCount_MAX значение FMath::Max<uint32>(DynamicSubUVCount_MAX, DynamicSubUVCount)
180   Записывает в DynamicMeshCount_MAX значение FMath::Max<uint32>(DynamicMeshCount_MAX, DynamicMeshCount)
181   Записывает в DynamicBeamCount_MAX значение FMath::Max<uint32>(DynamicBeamCount_MAX, DynamicBeamCount)
182   Записывает в DynamicRibbonCount_MAX значение FMath::Max<uint32>(DynamicRibbonCount_MAX, DynamicRibbonCount)
183   Записывает в DynamicAnimTrailCount_MAX значение FMath::Max<uint32>(DynamicAnimTrailCount_MAX, DynamicAnimTrailCount)
185   Записывает в DynamicSpriteGTMem_MAX значение FMath::Max<uint32>(DynamicSpriteGTMem_MAX, DynamicSpriteGTMem)
186   Записывает в DynamicSubUVGTMem_MAX значение FMath::Max<uint32>(DynamicSubUVGTMem_MAX, DynamicSubUVGTMem)
187   Записывает в DynamicMeshGTMem_MAX значение FMath::Max<uint32>(DynamicMeshGTMem_MAX, DynamicMeshGTMem)
188   Записывает в DynamicBeamGTMem_MAX значение FMath::Max<uint32>(DynamicBeamGTMem_MAX, DynamicBeamGTMem)
189   Записывает в DynamicRibbonGTMem_MAX значение FMath::Max<uint32>(DynamicRibbonGTMem_MAX, DynamicRibbonGTMem)
190   Записывает в DynamicAnimTrailGTMem_MAX значение FMath::Max<uint32>(DynamicAnimTrailGTMem_MAX, DynamicAnimTrailGTMem)
191   Записывает в DynamicUntrackedGTMem_MAX значение FMath::Max<uint32>(DynamicUntrackedGTMem_MAX, DynamicUntrackedGTMem)
193   Вызывает GStatManager.SetStatValue(STAT_DynamicPSysCompCount_MAX, DynamicPSysCompCount_MAX)
194   Вызывает GStatManager.SetStatValue(STAT_DynamicPSysCompMem_MAX, DynamicPSysCompMem_MAX)
195   Вызывает GStatManager.SetStatValue(STAT_DynamicEmitterCount_MAX, DynamicEmitterCount_MAX)
196   Вызывает GStatManager.SetStatValue(STAT_DynamicEmitterMem_MAX, DynamicEmitterMem_MAX)
197   Вызывает GStatManager.SetStatValue(STAT_DynamicEmitterGTMem_Waste_MAX, DynamicEmitterGTMem_Waste_MAX)
198   Вызывает GStatManager.SetStatValue(STAT_DynamicEmitterGTMem_Largest_MAX, DynamicEmitterGTMem_Largest_MAX)
199   Вызывает GStatManager.SetStatValue(STAT_GTParticleData_MAX, TotalGTParticleData_MAX)
200   Вызывает GStatManager.SetStatValue(STAT_RTParticleData_MAX, TotalRTParticleData_MAX)
201   Вызывает GStatManager.SetStatValue(STAT_RTParticleData_Largest_MAX, LargestRTParticleData_MAX)
203   Вызывает GStatManager.SetStatValue(STAT_DynamicSpriteCount_MAX, DynamicSpriteCount_MAX)
204   Вызывает GStatManager.SetStatValue(STAT_DynamicSubUVCount_MAX, DynamicSubUVCount_MAX)
205   Вызывает GStatManager.SetStatValue(STAT_DynamicMeshCount_MAX, DynamicMeshCount_MAX)
206   Вызывает GStatManager.SetStatValue(STAT_DynamicBeamCount_MAX, DynamicBeamCount_MAX)
207   Вызывает GStatManager.SetStatValue(STAT_DynamicRibbonCount_MAX, DynamicRibbonCount_MAX)
208   Вызывает GStatManager.SetStatValue(STAT_DynamicAnimTrailCount_MAX, DynamicAnimTrailCount_MAX)
210   Вызывает GStatManager.SetStatValue(STAT_DynamicSpriteGTMem_MAX, DynamicSpriteGTMem_MAX)
211   Вызывает GStatManager.SetStatValue(STAT_DynamicSubUVGTMem_Max, DynamicSubUVGTMem_MAX)
212   Вызывает GStatManager.SetStatValue(STAT_DynamicMeshGTMem_MAX, DynamicMeshGTMem_MAX)
213   Вызывает GStatManager.SetStatValue(STAT_DynamicBeamGTMem_MAX, DynamicBeamGTMem_MAX)
214   Вызывает GStatManager.SetStatValue(STAT_DynamicRibbonGTMem_MAX, DynamicRibbonGTMem_MAX)
215   Вызывает GStatManager.SetStatValue(STAT_DynamicAnimTrailGTMem_MAX, DynamicAnimTrailGTMem_MAX)
216   Вызывает GStatManager.SetStatValue(STAT_DynamicUntrackedGTMem_MAX, DynamicUntrackedGTMem_MAX)
```

<a id="sym-1342279"></a>

## UParticleModule::UParticleModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 109 · function

```
UParticleModule::UParticleModule(const FObjectInitializer & ObjectInitializer)
```

AST · строки 109–120

```
110 Инициализирует — : Super(ObjectInitializer)
112 Записывает в bSupported3DDrawMode значение false
113 Записывает в b3DDrawMode значение false
114 Записывает в bEnabled значение true
115 Записывает в bEditable значение true
116 Записывает в LODDuplicate значение true
117 Записывает в bSupportsRandomSeed значение false
118 Записывает в bRequiresLoopingNotification значение false
119 Записывает в bUpdateForGPUEmitter значение false
```

<a id="sym-1342280"></a>

## UParticleModule::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 122 · function

```
bool UParticleModule::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-1342281"></a>

## UParticleModule::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 128 · function

```
void UParticleModule::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 128–135

```
130 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
133 Объявляет — UParticleSystem* ParticleSystem = CastChecked<UParticleSystem>( GetOuter() );
134 Вызывает ParticleSystem->BuildEmitters()
```

<a id="sym-1342282"></a>

## UParticleModule::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 138 · function

```
void UParticleModule::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 138–144

```
140 Если ( bSpawnModule )
142   Вызывает EmitterInfo.SpawnModules.Add( this )
```

<a id="sym-1342283"></a>

## UParticleModule::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 146 · function

```
void UParticleModule::Spawn(const FSpawnContext & Context)
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1342284"></a>

## UParticleModule::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 150 · function

```
void UParticleModule::Update(const FUpdateContext & Context)
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-1342285"></a>

## UParticleModule::FinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 155 · function

```
void UParticleModule::FinalUpdate(const FUpdateContext & Context)
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1342286"></a>

## UParticleModule::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 159 · function

```
uint32 UParticleModule::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

AST · строки 159–162

```
161 Возвращает 0
```

<a id="sym-1342287"></a>

## UParticleModule::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 164 · function

```
uint32 UParticleModule::RequiredBytesPerInstance()
```

AST · строки 164–167

```
166 Возвращает 0
```

<a id="sym-1342288"></a>

## UParticleModule::PrepPerInstanceBlock

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 169 · function

```
uint32 UParticleModule::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

AST · строки 169–172

```
171 Возвращает 0xffffffff
```

<a id="sym-1342289"></a>

## UParticleModule::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 175 · function

```
void UParticleModule::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 175–178

```
176 Пустое тело функции.
```

<a id="sym-1342290"></a>

## UParticleModule::GetCurveObjects

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 180 · function

```
void UParticleModule::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

AST · строки 180–211

```
182 Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
184   Объявляет — UObject* Distribution = NULL;
185   Объявляет — FProperty* Property = *It;
186   Вызывает check(Property != NULL)
189   Если (Property->IsA(FStructProperty::StaticClass()))
191     Записывает в Distribution значение FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty((FStructProperty*)Property, (uint8*)this)
193   Иначе
193     Если (Property->IsA(FObjectPropertyBase::StaticClass()))
195       Объявляет — FObjectPropertyBase* ObjProperty = (FObjectPropertyBase*)(Property);
196       Если (ObjProperty && (ObjProperty->PropertyClass == UDistributionFloat::StaticClass() || ObjProperty->PropertyClass == UDistributionVector::StaticClass()))
199         Записывает в Distribution значение ObjProperty->GetObjectPropertyValue(ObjProperty->ContainerPtrToValuePtr<void>(this))
203   Если (Distribution)
205     Объявляет — FParticleCurvePair* NewCurve = new(OutCurves)FParticleCurvePair;
206     Вызывает check(NewCurve)
207     Записывает в NewCurve->CurveObject значение Distribution
208     Записывает в NewCurve->CurveName значение It->GetName()
```

<a id="sym-1342291"></a>

## UParticleModule::AddModuleCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 213 · function

```
bool UParticleModule::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 213–231

```
215 Объявляет — bool bNewCurve = false;
216 Ветка препроцессора — #if WITH_EDITORONLY_DATA
217   Объявляет — TArray<FParticleCurvePair> OutCurves;
218   Вызывает GetCurveObjects(OutCurves)
219   Цикл — for (int32 CurveIndex = 0; CurveIndex < OutCurves.Num(); CurveIndex++)
221     Объявляет — UObject* Distribution = OutCurves[CurveIndex].CurveObject;
222     Если (Distribution)
224       Объявляет — FCurveEdEntry* Curve = NULL;
225       Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, OutCurves[CurveIndex].CurveName, ModuleEditorColor, &Curve, bCurvesAsColor, bCurvesAsColor)
226       Вызывает OutCurveEntries.Add( Curve )
230 Возвращает bNewCurve
```

<a id="sym-1342292"></a>

## UParticleModule::RemoveModuleCurvesFromEditor

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 233 · function

```
void UParticleModule::RemoveModuleCurvesFromEditor(UInterpCurveEdSetup * EdSetup)
```

AST · строки 233–245

```
235 Объявляет — TArray<FParticleCurvePair> OutCurves;
236 Вызывает GetCurveObjects(OutCurves)
237 Цикл — for (int32 CurveIndex = 0; CurveIndex < OutCurves.Num(); CurveIndex++)
239   Объявляет — UObject* Distribution = OutCurves[CurveIndex].CurveObject;
240   Если (Distribution)
242     Вызывает EdSetup->RemoveCurve(Distribution)
```

<a id="sym-1342293"></a>

## UParticleModule::ModuleHasCurves

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 247 · function

```
bool UParticleModule::ModuleHasCurves()
```

AST · строки 247–253

```
249 Объявляет — TArray<FParticleCurvePair> Curves;
250 Вызывает GetCurveObjects(Curves)
252 Возвращает (Curves.Num() > 0)
```

<a id="sym-1342294"></a>

## UParticleModule::IsDisplayedInCurveEd

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 255 · function

```
bool UParticleModule::IsDisplayedInCurveEd(UInterpCurveEdSetup * EdSetup)
```

AST · строки 255–269

```
257 Объявляет — TArray<FParticleCurvePair> Curves;
258 Вызывает GetCurveObjects(Curves)
260 Цикл — for(int32 i=0; i<Curves.Num(); i++)
262   Если (EdSetup->ShowingCurve(Curves[i].CurveObject))
264     Возвращает true
268 Возвращает false
```

<a id="sym-1342295"></a>

## UParticleModule::ChangeEditorColor

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 271 · function

```
void UParticleModule::ChangeEditorColor(FColor & Color,UInterpCurveEdSetup * EdSetup)
```

AST · строки 271–295

```
273 Ветка препроцессора — #if WITH_EDITORONLY_DATA
274   Записывает в ModuleEditorColor значение Color
276   Объявляет — TArray<FParticleCurvePair> Curves;
277   Вызывает GetCurveObjects(Curves)
279   Цикл — for (int32 TabIndex = 0; TabIndex < EdSetup->Tabs.Num(); TabIndex++)
281     Объявляет — FCurveEdTab* Tab = &(EdSetup->Tabs[TabIndex]);
282     Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
284       Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
285       Цикл — for (int32 MyCurveIndex = 0; MyCurveIndex < Curves.Num(); MyCurveIndex++)
287         Если (Curves[MyCurveIndex].CurveObject == Entry->CurveObject)
289           Записывает в Entry->CurveColor значение Color
```

<a id="sym-1342296"></a>

## UParticleModule::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 297 · function

```
void UParticleModule::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 297–385

```
299 Вызывает check(IsInGameThread())
300 Цикл — for (TFieldIterator<FStructProperty> It(GetClass()); It; ++It)
303   Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(*It, (uint8*)this);
304   Если (Distribution)
306     Объявляет — EParticleSysParamType ParamType = PSPT_None;
307     Объявляет — FName ParamName;
310     Объявляет — UDistributionFloatParticleParameter* DistFloatParam = Cast<UDistributionFloatParticleParameter>(Distribution);
311     Объявляет — UDistributionVectorParticleParameter* DistVectorParam = Cast<UDistributionVectorParticleParameter>(Distribution);
312     Если (DistFloatParam != NULL)
314       Записывает в ParamType значение PSPT_Scalar
315       Записывает в ParamName значение DistFloatParam->ParameterName
318     Иначе
318       Если (DistVectorParam != NULL)
320         Записывает в ParamType значение PSPT_Vector
321         Записывает в ParamName значение DistVectorParam->ParameterName
324     Если (ParamType != PSPT_None)
326       Объявляет — bool bFound = false;
327       Цикл — for (int32 i = 0; i < PSysComp->InstanceParameters.Num(); i++)
329         Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[i]);
331         Если (Param->Name == ParamName)
333           Записывает в bFound значение true
334           Выходит из ближайшего цикла или switch — break;
338       Если (!bFound)
340         Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
341         Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение ParamName
342         Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение ParamType
343         Записывает в PSysComp->InstanceParameters[NewParamIndex].Actor значение NULL
345         Выбор ветви — switch (ParamType)
347           Ветка PSPT_Vector
348             Записывает в PSysComp->InstanceParameters[NewParamIndex].Vector значение DistVectorParam->GetValue()
349             Записывает в PSysComp->InstanceParameters[NewParamIndex].Vector_Low значение DistVectorParam->MinOutput
350             Выходит из ближайшего цикла или switch — break;
351           Ветка PSPT_Scalar
352             Записывает в PSysComp->InstanceParameters[NewParamIndex].Scalar значение DistFloatParam->GetValue()
353             Записывает в PSysComp->InstanceParameters[NewParamIndex].Scalar_Low значение DistFloatParam->MinOutput
354             Выходит из ближайшего цикла или switch — break;
361 Объявляет — FParticleRandomSeedInfo* SeedInfo = GetRandomSeedInfo();
362 Если (SeedInfo != NULL)
364   Если (SeedInfo->ParameterName != NAME_None)
366     Объявляет — bool bFound = false;
367     Цикл — for (int32 ParamIdx = 0; ParamIdx < PSysComp->InstanceParameters.Num(); ParamIdx++)
369       Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[ParamIdx]);
370       Если (Param->Name == SeedInfo->ParameterName)
372         Записывает в bFound значение true
373         Выходит из ближайшего цикла или switch — break;
377     Если (bFound == false)
379       Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
380       Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение SeedInfo->ParameterName
381       Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение PSPT_Scalar
```

<a id="sym-1342297"></a>

## UParticleModule::GenerateLODModuleValues

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 388 · function

```
bool UParticleModule::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 388–391

```
390 Возвращает true
```

<a id="sym-1342298"></a>

## UParticleModule::ConvertFloatDistribution

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 394 · function

```
bool UParticleModule::ConvertFloatDistribution(UDistributionFloat * FloatDist,UDistributionFloat * SourceFloatDist,float Percentage)
```

AST · строки 394–459

```
396 Объявляет — float Multiplier = Percentage / 100.0f;
398 Объявляет — UDistributionFloatConstant* DistConstant = Cast<UDistributionFloatConstant>(FloatDist);
399 Объявляет — UDistributionFloatConstantCurve* DistConstantCurve = Cast<UDistributionFloatConstantCurve>(FloatDist);
400 Объявляет — UDistributionFloatUniform* DistUniform = Cast<UDistributionFloatUniform>(FloatDist);
401 Объявляет — UDistributionFloatUniformCurve* DistUniformCurve = Cast<UDistributionFloatUniformCurve>(FloatDist);
402 Объявляет — UDistributionFloatParticleParameter* DistParticleParam = Cast<UDistributionFloatParticleParameter>(FloatDist);
404 Если (DistParticleParam)
406   Обновляет DistParticleParam->MinOutput операцией *= с Multiplier
407   Обновляет DistParticleParam->MaxOutput операцией *= с Multiplier
409 Иначе
410   Если (DistUniformCurve)
412     Цикл — for (int32 KeyIndex = 0; KeyIndex < DistUniformCurve->GetNumKeys(); KeyIndex++)
414       Цикл — for (int32 SubIndex = 0; SubIndex < DistUniformCurve->GetNumSubCurves(); SubIndex++)
416         Объявляет — float Value = DistUniformCurve->GetKeyOut(SubIndex, KeyIndex);
417         Вызывает DistUniformCurve->SetKeyOut(SubIndex, KeyIndex, Value * Multiplier)
421   Иначе
422     Если (DistConstant)
424       Объявляет — UDistributionFloatConstant* SourceConstant = Cast<UDistributionFloatConstant>(SourceFloatDist);
425       Вызывает check(SourceConstant)
426       Вызывает DistConstant->SetKeyOut(0, 0, SourceConstant->Constant * Multiplier)
428     Иначе
429       Если (DistConstantCurve)
431         Объявляет — UDistributionFloatConstantCurve* SourceConstantCurve = Cast<UDistributionFloatConstantCurve>(SourceFloatDist);
432         Вызывает check(SourceConstantCurve)
434         Цикл — for (int32 KeyIndex = 0; KeyIndex < SourceConstantCurve->GetNumKeys(); KeyIndex++)
436           Вызывает DistConstantCurve->CreateNewKey(SourceConstantCurve->GetKeyIn(KeyIndex))
437           Цикл — for (int32 SubIndex = 0; SubIndex < SourceConstantCurve->GetNumSubCurves(); SubIndex++)
439             Объявляет — float Value = SourceConstantCurve->GetKeyOut(SubIndex, KeyIndex);
440             Вызывает DistConstantCurve->SetKeyOut(SubIndex, KeyIndex, Value * Multiplier)
444       Иначе
445         Если (DistUniform)
447           Вызывает DistUniform->SetKeyOut(0, 0, DistUniform->Min * Multiplier)
448           Вызывает DistUniform->SetKeyOut(1, 0, DistUniform->Max * Multiplier)
450         Иначе
452           Вызывает UE_LOGF(LogParticles, Log, "UParticleModule::ConvertFloatDistribution> Invalid distribution?")
453           Возвращает false
457 Записывает в FloatDist->bIsDirty значение true
458 Возвращает true
```

<a id="sym-1342299"></a>

## UParticleModule::ConvertVectorDistribution

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 462 · function

```
bool UParticleModule::ConvertVectorDistribution(UDistributionVector * VectorDist,UDistributionVector * SourceVectorDist,float Percentage)
```

AST · строки 462–531

```
464 Объявляет — float Multiplier = Percentage / 100.0f;
466 Объявляет — UDistributionVectorConstant* DistConstant = Cast<UDistributionVectorConstant>(VectorDist);
467 Объявляет — UDistributionVectorConstantCurve* DistConstantCurve = Cast<UDistributionVectorConstantCurve>(VectorDist);
468 Объявляет — UDistributionVectorUniform* DistUniform = Cast<UDistributionVectorUniform>(VectorDist);
469 Объявляет — UDistributionVectorUniformCurve* DistUniformCurve = Cast<UDistributionVectorUniformCurve>(VectorDist);
470 Объявляет — UDistributionVectorParticleParameter* DistParticleParam = Cast<UDistributionVectorParticleParameter>(VectorDist);
472 Если (DistParticleParam)
474   Обновляет DistParticleParam->MinOutput.X операцией *= с Multiplier
475   Обновляет DistParticleParam->MinOutput.Y операцией *= с Multiplier
476   Обновляет DistParticleParam->MinOutput.Z операцией *= с Multiplier
477   Обновляет DistParticleParam->MaxOutput.X операцией *= с Multiplier
478   Обновляет DistParticleParam->MaxOutput.Y операцией *= с Multiplier
479   Обновляет DistParticleParam->MaxOutput.Z операцией *= с Multiplier
481 Иначе
482   Если (DistUniformCurve)
484     Цикл — for (int32 KeyIndex = 0; KeyIndex < DistUniformCurve->GetNumKeys(); KeyIndex++)
486       Цикл — for (int32 SubIndex = 0; SubIndex < DistUniformCurve->GetNumSubCurves(); SubIndex++)
488         Объявляет — float Value = DistUniformCurve->GetKeyOut(SubIndex, KeyIndex);
489         Вызывает DistUniformCurve->SetKeyOut(SubIndex, KeyIndex, Value * Multiplier)
493   Иначе
494     Если (DistConstant)
496       Обновляет DistConstant->Constant.X операцией *= с Multiplier
497       Обновляет DistConstant->Constant.Y операцией *= с Multiplier
498       Обновляет DistConstant->Constant.Z операцией *= с Multiplier
500     Иначе
501       Если (DistConstantCurve)
503         Цикл — for (int32 KeyIndex = 0; KeyIndex < DistConstantCurve->GetNumKeys(); KeyIndex++)
505           Цикл — for (int32 SubIndex = 0; SubIndex < DistConstantCurve->GetNumSubCurves(); SubIndex++)
507             Объявляет — float Value = DistConstantCurve->GetKeyOut(SubIndex, KeyIndex);
508             Вызывает DistConstantCurve->SetKeyOut(SubIndex, KeyIndex, Value * Multiplier)
512       Иначе
513         Если (DistUniform)
515           Обновляет DistUniform->Min.X операцией *= с Multiplier
516           Обновляет DistUniform->Min.Y операцией *= с Multiplier
517           Обновляет DistUniform->Min.Z операцией *= с Multiplier
518           Обновляет DistUniform->Max.X операцией *= с Multiplier
519           Обновляет DistUniform->Max.Y операцией *= с Multiplier
520           Обновляет DistUniform->Max.Z операцией *= с Multiplier
522         Иначе
524           Вызывает UE_LOGF(LogParticles, Log, "UParticleModule::ConvertVectorDistribution> Invalid distribution?")
525           Возвращает false
529 Записывает в VectorDist->bIsDirty значение true
530 Возвращает true
```

<a id="sym-1342300"></a>

## UParticleModule::GenerateLODModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 533 · function

```
UParticleModule * UParticleModule::GenerateLODModule(UParticleLODLevel * SourceLODLevel,UParticleLODLevel * DestLODLevel,float Percentage,bool bGenerateModuleData,bool bForceModuleConstruction)
```

AST · строки 533–563

```
536 Если (WillGeneratedModuleBeIdentical(SourceLODLevel, DestLODLevel, Percentage) && !bForceModuleConstruction)
538   Обновляет LODValidity операцией |= с (1 << DestLODLevel->Level)
539   Возвращает this
543 Объявляет — UParticleModule* NewModule = NULL;
545 Объявляет — UObject* DupObject = StaticDuplicateObject(this, GetOuter());
546 Если (DupObject)
548   Записывает в NewModule значение CastChecked<UParticleModule>(DupObject)
549   Записывает в NewModule->LODValidity значение (1 << DestLODLevel->Level)
550   Если (bGenerateModuleData)
552     Если (NewModule->GenerateLODModuleValues(this, Percentage, DestLODLevel) == false)
554       Объявляет — FString NameDump;
555       Вызывает GetName(NameDump)
556       Вызывает UE_LOGF(LogParticles, Log, "ERROR - GenerateFromLODLevel - Failed to generate LOD module values for %ls!", *NameDump)
557       Записывает в NewModule значение NULL
562 Возвращает NewModule
```

<a id="sym-1342301"></a>

## UParticleModule::IsUsedInLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 566 · function

```
bool UParticleModule::IsUsedInLODLevel(int32 SourceLODIndex) const
```

AST · строки 566–573

```
568 Если ((SourceLODIndex >= 0) && (SourceLODIndex <= 7))
570   Возвращает ((LODValidity & (1 << SourceLODIndex)) != 0)
572 Возвращает false
```

<a id="sym-1342302"></a>

## UParticleModule::GetParticleSysParamsUtilized

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 576 · function

```
void UParticleModule::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

AST · строки 576–578

```
577 Пустое тело функции.
```

<a id="sym-1342303"></a>

## UParticleModule::GetParticleParametersUtilized

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 581 · function

```
void UParticleModule::GetParticleParametersUtilized(TArray<FString> & ParticleParameterList)
```

AST · строки 581–643

```
583 Цикл — for (TFieldIterator<FStructProperty> It(GetClass()); It; ++It)
586   Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(*It, (uint8*)this);
587   Если (Distribution)
589     Объявляет — UDistributionFloatParticleParameter* FloatPP = Cast<UDistributionFloatParticleParameter>(Distribution);
590     Объявляет — UDistributionVectorParticleParameter* VectorPP = Cast<UDistributionVectorParticleParameter>(Distribution);
593     Если (FloatPP)
595       Вызывает ParticleParameterList.Add( FString::Printf( TEXT("float : %32s - MinIn %10.5f, MaxIn %10.5f, MinOut %10.5f, MaxOut %10.5f, Mode %10s, Constant %10.5f\n"), *(FloatPP->ParameterName.ToString()), FloatPP->MinInput, FloatPP->MaxInput, FloatPP->MinOutput, FloatPP->MaxOutput, (FloatPP->ParamMode == DPM_Normal) ? TEXT("Normal") : (FloatPP->ParamMode == DPM_Abs) ? TEXT("Absolute") : (FloatPP->ParamMode == DPM_Direct) ? TEXT("Direct") : TEXT("????"), FloatPP->Constant) )
610     Иначе
611       Если (VectorPP)
613         Объявляет — FString ParamString;
615         Записывает в ParamString значение FString::Printf(TEXT("VECTOR: %32s - "), *(VectorPP->ParameterName.ToString()))
616         Обновляет ParamString операцией += с FString::Printf(TEXT("MinIn %10.5f,%10.5f,%10.5f, "), VectorPP->MinInput.X, VectorPP->MinInput.Y, VectorPP->MinInput.Z)
618         Обновляет ParamString операцией += с FString::Printf(TEXT("MaxIn %10.5f,%10.5f,%10.5f, "), VectorPP->MaxInput.X, VectorPP->MaxInput.Y, VectorPP->MaxInput.Z)
620         Обновляет ParamString операцией += с FString::Printf(TEXT("MinOut %10.5f,%10.5f,%10.5f, "), VectorPP->MinOutput.X, VectorPP->MinOutput.Y, VectorPP->MinOutput.Z)
622         Обновляет ParamString операцией += с FString::Printf(TEXT("MaxOut %10.5f,%10.5f,%10.5f, "), VectorPP->MaxOutput.X, VectorPP->MaxOutput.Y, VectorPP->MaxOutput.Z)
624         Обновляет ParamString операцией += с FString::Printf(TEXT("Mode %10s,%10s,%10s, "), (VectorPP->ParamModes[0] == DPM_Normal) ? TEXT("Normal") : (VectorPP->ParamModes[0] == DPM_Abs) ? TEXT("Absolute") : (VectorPP->ParamModes[0] == DPM_Direct) ? TEXT("Direct") : TEXT("????"), (VectorPP->ParamModes[1] == DPM_Normal) ? TEXT("Normal") : (VectorPP->ParamModes[1] == DPM_Abs) ? TEXT("Absolute") : (VectorPP->ParamModes[1] == DPM_Direct) ? TEXT("Direct") : TEXT("????"), (VectorPP->ParamModes[2] == DPM_Normal) ? TEXT("Normal") : (VectorPP->ParamModes[2] == DPM_Abs) ? TEXT("Absolute") : (VectorPP->ParamModes[2] == DPM_Direct) ? TEXT("Direct") : TEXT("????"))
637         Обновляет ParamString операцией += с FString::Printf(TEXT("Constant %10.5f,%10.5f,%10.5f\n"), VectorPP->Constant.X, VectorPP->Constant.Y, VectorPP->Constant.Z)
639         Вызывает ParticleParameterList.Add(ParamString)
```

<a id="sym-1342304"></a>

## UParticleModule::PrepRandomSeedInstancePayload

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 646 · function

```
uint32 UParticleModule::PrepRandomSeedInstancePayload(FParticleEmitterInstance * Owner,FParticleRandomSeedInstancePayload * InRandSeedPayload,const FParticleRandomSeedInfo & InRandSeedInfo)
```

AST · строки 646–705

```
649 Если (!ensure(Owner != nullptr))
651   Возвращает 0xffffffff
654 Если (InRandSeedPayload != nullptr)
656   Операция — new(InRandSeedPayload) FParticleRandomSeedInstancePayload()
659   Если (InRandSeedInfo.bGetSeedFromInstance == true)
661     Объявляет — float SeedValue;
662     Если (Owner->Component.GetFloatParameter(InRandSeedInfo.ParameterName, SeedValue) == true)
664       Если (InRandSeedInfo.bInstanceSeedIsIndex == false)
666         Вызывает InRandSeedPayload->RandomStream.Initialize(FMath::RoundToInt(SeedValue))
668       Иначе
670         Если (InRandSeedInfo.RandomSeeds.Num() > 0)
672           Объявляет — int32 Index = FMath::Min<int32>((InRandSeedInfo.RandomSeeds.Num() - 1), FMath::TruncToInt(SeedValue));
673           Вызывает InRandSeedPayload->RandomStream.Initialize(InRandSeedInfo.RandomSeeds[Index])
674           Возвращает 0
676         Иначе
678           Возвращает 0xffffffff
681       Возвращает 0
686   Если (InRandSeedInfo.RandomSeeds.Num() > 0)
688     Объявляет — int32 Index = 0;
690     Если (InRandSeedInfo.bRandomlySelectSeedArray)
692       Записывает в Index значение Owner->Component.GetRandomStream().RandHelper(InRandSeedInfo.RandomSeeds.Num())
695     Вызывает InRandSeedPayload->RandomStream.Initialize(InRandSeedInfo.RandomSeeds[Index])
696     Возвращает 0
698   Иначе
698     Если (FApp::bUseFixedSeed)
700       Вызывает InRandSeedPayload->RandomStream.Initialize(GetFName())
701       Возвращает 0
704 Возвращает 0xffffffff
```

<a id="sym-1342305"></a>

## UParticleModule::SetRandomSeedEntry

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 708 · function

```
bool UParticleModule::SetRandomSeedEntry(int32 InIndex,int32 InRandomSeed)
```

AST · строки 708–722

```
710 Объявляет — FParticleRandomSeedInfo* SeedInfo = GetRandomSeedInfo();
711 Если (SeedInfo != NULL)
713   Если (SeedInfo->RandomSeeds.Num() <= InIndex)
715     Вызывает SeedInfo->RandomSeeds.AddZeroed(InIndex - SeedInfo->RandomSeeds.Num() + 1)
718   Записывает в SeedInfo->RandomSeeds[InIndex] значение InRandomSeed
719   Возвращает true
721 Возвращает false
```

<a id="sym-1342306"></a>

## UParticleModule::IsUsedInGPUEmitter

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 724 · function

```
bool UParticleModule::IsUsedInGPUEmitter() const
```

AST · строки 724–779

```
726 Объявляет — UParticleSystem* Sys = Cast<UParticleSystem>(GetOuter());
728 Если ( Sys )
730   Цикл — for( int32 EmitterIdx=0 ; EmitterIdx < Sys->Emitters.Num() ; ++EmitterIdx )
732     Объявляет — UParticleEmitter* Emitter = Sys->Emitters[EmitterIdx];
733     Если ( Emitter && Emitter->LODLevels.Num() )
736       Объявляет — bool bUsedInThisEmitter = false;
737       Цикл — for( int32 LodIdx=0 ; LodIdx < Emitter->LODLevels.Num() && !bUsedInThisEmitter ; ++LodIdx )
739         Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LodIdx];
740         Если ( LODLevel )
742           Если ( LODLevel->RequiredModule == this )
744             Записывает в bUsedInThisEmitter значение true
746           Иначе
748             Цикл — for( int32 ModuleIdx=0 ; ModuleIdx < LODLevel->Modules.Num() && !bUsedInThisEmitter ; ++ModuleIdx )
750               Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIdx];
751               Если ( Module == this )
753                 Записывает в bUsedInThisEmitter значение true
761       Если ( bUsedInThisEmitter )
764         Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[0];
765         Если ( LODLevel )
767           Объявляет — UParticleModule* TypeDataModule = LODLevel->TypeDataModule;
768           Если ( TypeDataModule && TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()) )
770             Возвращает true
778 Возвращает false
```

<a id="sym-1342307"></a>

## UParticleModule::GetRandomStream

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 781 · function

```
FRandomStream & UParticleModule::GetRandomStream(const FContext & Context)
```

Границы Ctags · строки 781–786

```
783 Объявляет — FParticleRandomSeedInstancePayload* Payload = Context.Owner.GetModuleRandomSeedInstanceData(this);
784 Объявляет — FRandomStream& RandomStream = (Payload != nullptr) ? Payload->RandomStream : Context.Owner.Component.GetRandomStream();
785 Возвращает RandomStream
```

<a id="sym-1342308"></a>

## UParticleModule::SetTransactionFlag

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 789 · function

```
void UParticleModule::SetTransactionFlag()
```

AST · строки 789–843

```
791 Вызывает SetFlags( RF_Transactional )
793 Цикл — for( TFieldIterator<FProperty> It(GetClass()); It; ++It )
795   Объявляет — FProperty* Property = *It;
797   Если ( FStructProperty* StructProp = CastField<FStructProperty>(Property) )
799     Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty( StructProp, reinterpret_cast<uint8*>(this) );
800     Если ( Distribution )
802       Вызывает Distribution->SetFlags( RF_Transactional )
805   Иначе
805     Если ( FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(Property) )
807       Если ( (ObjectPropertyBase->PropertyClass == UDistributionFloat::StaticClass() || ObjectPropertyBase->PropertyClass == UDistributionVector::StaticClass()) )
811         Если (UObject* Distribution = ObjectPropertyBase->GetObjectPropertyValue( ObjectPropertyBase->ContainerPtrToValuePtr<void>(this) ))
813           Вызывает Distribution->SetFlags( RF_Transactional )
815         Иначе
817           Вызывает ensure(ObjectPropertyBase->HasAllPropertyFlags(CPF_Deprecated))
821     Иначе
821       Если ( FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property) )
823         Если ( FStructProperty* InnerStructProp = CastField<FStructProperty>(ArrayProp->Inner) )
825           Объявляет — FScriptArrayHelper ArrayHelper( ArrayProp, Property->ContainerPtrToValuePtr<void>(this) );
826           Цикл — for( int32 Idx = 0; Idx < ArrayHelper.Num(); ++Idx )
828             Цикл — for( FProperty* ArrayProperty = InnerStructProp->Struct->PropertyLink; ArrayProperty; ArrayProperty = ArrayProperty->PropertyLinkNext )
830               Если ( FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProperty) )
832                 Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty( ArrayStructProp, ArrayHelper.GetRawPtr( Idx ) );
833                 Если ( Distribution )
835                   Вызывает Distribution->SetFlags( RF_Transactional )
```

<a id="sym-1342309"></a>

## FArchiveFixDistributionRefs::FArchiveFixDistributionRefs

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 854 · function

```
FArchiveFixDistributionRefs::FArchiveFixDistributionRefs(UObject * Src)
```

AST · строки 854–866

```
855 Инициализирует — : Outer(Src)
858 Записывает в ArIsObjectReferenceCollector значение true
860 Записывает в ArIgnoreArchetypeRef значение true
861 Записывает в ArIgnoreOuterRef значение true
862 Записывает в ArIgnoreClassRef значение true
863 Записывает в ArIsModifyingWeakAndStrongReferences значение true
865 Вызывает Src->Serialize( *this )
```

<a id="sym-1342310"></a>

## FArchiveFixDistributionRefs::GetArchiveName

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 867 · function

```
FString FArchiveFixDistributionRefs::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveFindDistributionRefs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–867

```
867 Возвращает TEXT("FArchiveFindDistributionRefs")
```

<a id="sym-1342311"></a>

## FArchiveFixDistributionRefs::operator <<

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 874 · function

```
FArchive & FArchiveFixDistributionRefs::operator <<(class UObject * & Obj)
```

Границы Ctags · строки 874–896

```
876 Если (Obj && Obj->IsA<UDistribution>())
878   Если (Obj->GetOuter() != Outer )
880     Вызывает UE_LOGF(LogParticles, Verbose, "Bad Module Distribution %ls not in %ls (resave asset will fix this)", *GetFullNameSafe(Obj), *GetFullNameSafe(Outer))
881     Объявляет — UObject *New = (UObject*)FindObjectWithOuter(Outer, Obj->GetClass(), Obj->GetFName());
882     Если (New)
884       Вызывает UE_LOGF(LogParticles, Verbose, "      Replacing with Found %ls", *GetFullNameSafe(New))
886     Иначе
888       Записывает в New значение NewObject<UObject>(Outer, Obj->GetClass(), Obj->GetFName(), RF_NoFlags, Obj)
889       Вызывает UE_LOGF(LogParticles, Verbose, "      Replacing with New %ls", *GetFullNameSafe(New))
891     Записывает в Obj значение New
893   Вызывает Obj->ConditionalPostLoad()
895 Возвращает *this
```

<a id="sym-1342312"></a>

## UParticleModule::PostLoadSubobjects

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 900 · function

```
void UParticleModule::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 900–906

```
902 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
904 Объявляет — FArchiveFixDistributionRefs ArFind(this);
```

<a id="sym-1342313"></a>

## UParticleModule::GetDistributionsRestrictedOnGPU

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 908 · function

```
void UParticleModule::GetDistributionsRestrictedOnGPU(TArray<FString> & OutRestrictedDistributions)
```

AST · строки 908–912

```
910 Вызывает OutRestrictedDistributions.Add(TEXT("DistributionFloatParticleParameter"))
911 Вызывает OutRestrictedDistributions.Add(TEXT("DistributionVectorParticleParameter"))
```

<a id="sym-1342314"></a>

## UParticleModule::IsDistributionAllowedOnGPU

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 914 · function

```
bool UParticleModule::IsDistributionAllowedOnGPU(const UDistribution * Distribution)
```

AST · строки 914–917

```
916 Возвращает !Distribution || !( Distribution->IsA(UDistributionFloatParticleParameter::StaticClass()) || Distribution->IsA(UDistributionVectorParticleParameter::StaticClass()) )
```

<a id="sym-1342315"></a>

## UParticleModule::GetDistributionNotAllowedOnGPUText

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 919 · function

```
FText UParticleModule::GetDistributionNotAllowedOnGPUText(const FString & ModuleName,const FString & PropertyName)
```

AST · строки 919–923

```
921 Объявляет — static FText DistNotAllowedOnGPUFormat = NSLOCTEXT("ParticleModules", "DistNotAllowedOnGPUFormat", "Distribution {0} in {1} is using a distribution that is not supported on GPU emitters.");
922 Возвращает FText::Format(DistNotAllowedOnGPUFormat, FText::FromString(PropertyName), FText::FromString(ModuleName))
```

<a id="sym-1342316"></a>

## UParticleModuleSourceMovement::UParticleModuleSourceMovement

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 931 · function

```
UParticleModuleSourceMovement::UParticleModuleSourceMovement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 931–935

```
932 Инициализирует — : Super(ObjectInitializer)
934 Записывает в bFinalUpdateModule значение true
```

<a id="sym-1342317"></a>

## UParticleModuleSourceMovement::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 937 · function

```
void UParticleModuleSourceMovement::InitializeDefaults()
```

AST · строки 937–945

```
939 Если (!SourceMovementScale.IsCreated())
941   Объявляет — UDistributionVectorConstant* DistributionSourceMovementScale = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionSourceMovementScale"));
942   Записывает в DistributionSourceMovementScale->Constant значение FVector(1.0f, 1.0f, 1.0f)
943   Записывает в SourceMovementScale.Distribution значение DistributionSourceMovementScale
```

<a id="sym-1342318"></a>

## UParticleModuleSourceMovement::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 947 · function

```
void UParticleModuleSourceMovement::PostInitProperties()
```

AST · строки 947–954

```
949 Вызывает Super::PostInitProperties()
950 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
952   Вызывает InitializeDefaults()
```

<a id="sym-1342319"></a>

## UParticleModuleSourceMovement::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 957 · function

```
void UParticleModuleSourceMovement::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 957–961

```
959 Вызывает InitializeDefaults()
960 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342320"></a>

## UParticleModuleSourceMovement::FinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 964 · function

```
void UParticleModuleSourceMovement::FinalUpdate(const FUpdateContext & Context)
```

AST · строки 964–981

```
966 Вызывает Super::FinalUpdate(Context)
969 Объявляет — FVector FrameDiff = Context.GetTransform().GetLocation() - Context.Owner.Component.GetOldPosition();
970 Операция — BEGIN_UPDATE_LOOP
973 Если (Particle.RelativeTime > (2.0f * DeltaTime * Particle.OneOverMaxLifetime))
975   Объявляет — FVector Scale = SourceMovementScale.GetValue(Particle.RelativeTime, Context.GetDistributionData());
976   Обновляет Particle.Location операцией += с (Scale * FrameDiff)
979 Операция — END_UPDATE_LOOP
```

<a id="sym-1342321"></a>

## UParticleModuleSourceMovement::CanTickInAnyThread

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 983 · function

```
bool UParticleModuleSourceMovement::CanTickInAnyThread()
```

Возвращает результат SourceMovementScale.OkForParallel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает SourceMovementScale.OkForParallel()
```

<a id="sym-1342322"></a>

## UParticleModuleOrientationBase::UParticleModuleOrientationBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 991 · function

```
UParticleModuleOrientationBase::UParticleModuleOrientationBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 991–994

```
992 Инициализирует — : Super(ObjectInitializer)
993 Пустое тело функции.
```

<a id="sym-1342323"></a>

## UParticleModuleOrientationAxisLock::UParticleModuleOrientationAxisLock

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 999 · function

```
UParticleModuleOrientationAxisLock::UParticleModuleOrientationAxisLock(const FObjectInitializer & ObjectInitializer)
```

AST · строки 999–1004

```
1000 Инициализирует — : Super(ObjectInitializer)
1002 Записывает в bSpawnModule значение true
1003 Записывает в bUpdateModule значение true
```

<a id="sym-1342324"></a>

## UParticleModuleOrientationAxisLock::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1008 · function

```
void UParticleModuleOrientationAxisLock::Spawn(const FSpawnContext & Context)
```

AST · строки 1008–1010

```
1009 Пустое тело функции.
```

<a id="sym-1342325"></a>

## UParticleModuleOrientationAxisLock::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1012 · function

```
void UParticleModuleOrientationAxisLock::Update(const FUpdateContext & Context)
```

AST · строки 1012–1014

```
1013 Пустое тело функции.
```

<a id="sym-1342326"></a>

## UParticleModuleOrientationAxisLock::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1017 · function

```
void UParticleModuleOrientationAxisLock::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1017–1043

```
1019 Объявляет — UObject* OuterObj = GetOuter();
1020 Вызывает check(OuterObj)
1021 Объявляет — UParticleLODLevel* LODLevel = Cast<UParticleLODLevel>(OuterObj);
1022 Если (LODLevel)
1025   Вызывает UE_LOGF(LogParticles, Warning, "UParticleModuleOrientationAxisLock has an incorrect outer... run FixupEmitters on package %ls", *(OuterObj->GetOutermost()->GetPathName()))
1027   Записывает в OuterObj значение LODLevel->GetOuter()
1028   Объявляет — UParticleEmitter* Emitter = Cast<UParticleEmitter>(OuterObj);
1029   Вызывает check(Emitter)
1030   Записывает в OuterObj значение Emitter->GetOuter()
1032 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(OuterObj);
1034 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1035 Если (PropertyThatChanged)
1037   Если (PropertyThatChanged->GetFName() == FName("LockAxisFlags"))
1039     Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
1042 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342327"></a>

## UParticleModuleOrientationAxisLock::SetLockAxis

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1046 · function

```
void UParticleModuleOrientationAxisLock::SetLockAxis(EParticleAxisLock eLockFlags)
```

Выполняет присваивание LockAxisFlags из eLockFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1046–1049

```
1048 Записывает в LockAxisFlags значение eLockFlags
```

<a id="sym-1342328"></a>

## UParticleModuleRequired::UParticleModuleRequired

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1054 · function

```
UParticleModuleRequired::UParticleModuleRequired(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1054–1079

```
1055 Инициализирует — : Super(ObjectInitializer)
1057 Записывает в ScreenAlignment значение PSA_Square
1058 Записывает в bSpawnModule значение true
1059 Записывает в bUpdateModule значение true
1060 Записывает в EmitterDuration значение 1.0f
1061 Записывает в EmitterDurationLow значение 0.0f
1062 Записывает в bEmitterDurationUseRange значение false
1063 Записывает в EmitterDelay значение 0.0f
1064 Записывает в EmitterDelayLow значение 0.0f
1065 Записывает в bEmitterDelayUseRange значение false
1066 Записывает в EmitterLoops значение 0
1067 Записывает в SubImages_Horizontal значение 1
1068 Записывает в SubImages_Vertical значение 1
1069 Записывает в bUseMaxDrawCount значение true
1070 Записывает в MaxDrawCount значение 500
1071 Записывает в LODDuplicate значение true
1072 Записывает в NormalsSphereCenter значение FVector(0.0f, 0.0f, 100.0f)
1073 Записывает в NormalsCylinderDirection значение FVector(0.0f, 0.0f, 1.0f)
1074 Записывает в bUseLegacyEmitterTime значение true
1075 Записывает в bSupportLargeWorldCoordinates значение true
1076 Записывает в UVFlippingMode значение EParticleUVFlipMode::None
1077 Записывает в BoundingMode значение BVC_EightVertices
1078 Записывает в AlphaThreshold значение 0.1f
```

<a id="sym-1342329"></a>

## UParticleModuleRequired::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1081 · function

```
void UParticleModuleRequired::InitializeDefaults()
```

AST · строки 1081–1087

```
1083 Если (!SpawnRate.IsCreated())
1085   Записывает в SpawnRate.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("RequiredDistributionSpawnRate"))
```

<a id="sym-1342330"></a>

## UParticleModuleRequired::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1089 · function

```
void UParticleModuleRequired::PostInitProperties()
```

AST · строки 1089–1102

```
1091 Вызывает Super::PostInitProperties()
1093 Если (!HasAnyFlags(RF_ClassDefaultObject))
1095   Записывает в BoundingGeometryBuffer значение new FSubUVBoundingGeometryBuffer(&DerivedData.BoundingGeometry)
1098 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1100   Вызывает InitializeDefaults()
```

<a id="sym-1342331"></a>

## UParticleModuleRequired::Serialize

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1104 · function

```
void UParticleModuleRequired::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1104–1129

```
1106 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
1108 Вызывает Super::Serialize(Record)
1110 Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
1111 Если (UnderlyingArchive.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::MovedParticleCutoutsToRequiredModule)
1113   Объявляет — bool bCooked = UnderlyingArchive.IsCooking();
1117   Операция — Record << SA_VALUE(TEXT("bCooked"), bCooked)
1119   Если (FPlatformProperties::RequiresCookedData() && !bCooked && UnderlyingArchive.IsLoading())
1121     Вызывает UE_LOGF(LogParticles, Fatal, "This platform requires cooked packages, and this SubUV animation does not contain cooked data %ls.", *GetName())
1124   Если (bCooked)
1126     Вызывает DerivedData.Serialize(Record.EnterField(TEXT("DerivedData")))
```

<a id="sym-1342332"></a>

## UParticleModuleRequired::PreEditChange

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1132 · function

```
void UParticleModuleRequired::PreEditChange(FProperty * PropertyThatChanged)
```

AST · строки 1132–1138

```
1134 Вызывает Super::PreEditChange(PropertyThatChanged)
1137 Вызывает FlushRenderingCommands()
```

<a id="sym-1342333"></a>

## UParticleModuleRequired::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1140 · function

```
void UParticleModuleRequired::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1140–1179

```
1142 Вызывает InitializeDefaults()
1144 Записывает в SubImages_Horizontal значение FMath::Max(SubImages_Horizontal, 1)
1145 Записывает в SubImages_Vertical значение FMath::Max(SubImages_Vertical, 1)
1147 Вызывает BeginReleaseResource(BoundingGeometryBuffer)
1150 Вызывает FlushRenderingCommands()
1152 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1153 Если (PropertyThatChanged)
1155   Если (PropertyThatChanged->GetFName() == FName("MaxDrawCount"))
1157     Если (MaxDrawCount >= 0)
1159       Записывает в bUseMaxDrawCount значение true
1161     Иначе
1163       Записывает в bUseMaxDrawCount значение false
1166   Иначе
1166     Если (AlphaThreshold > 0 && PropertyThatChanged->GetFName() == FName("Material"))
1168       Вызывает GetDefaultCutout()
1172 Если (CutoutTexture)
1174   Вызывает CacheDerivedData()
1175   Вызывает InitBoundingGeometryBuffer()
1178 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342334"></a>

## UParticleModuleRequired::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1181 · function

```
bool UParticleModuleRequired::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 1181–1205

```
1183 Объявляет — bool bValid = true;
1185 Если (LODLevel && LODLevel->TypeDataModule)
1187   Если ( LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
1189     Если (InterpolationMethod == PSUVIM_Random || InterpolationMethod == PSUVIM_Random_Blend)
1191       Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "RandomSubUVForGPUEmitter", "Random SubUV interpolation is not supported with GPU particles.").ToString()
1192       Записывает в bValid значение false
1195   Иначе
1195     Если (UParticleModuleTypeDataMesh* MeshTypeData = Cast<UParticleModuleTypeDataMesh>(LODLevel->TypeDataModule))
1197       Если (NamedMaterialOverrides.Num() > 0 && MeshTypeData->bOverrideMaterial)
1199         Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "NamedMaterialOverriedsAndOverrideMaterialError", "Cannot use Named Material Overrides when using OverrideMaterial in the mesh type data module.").ToString()
1204 Возвращает bValid
```

<a id="sym-1342335"></a>

## UParticleModuleRequired::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1208 · function

```
void UParticleModuleRequired::PostLoad()
```

AST · строки 1208–1225

```
1210 Вызывает Super::PostLoad()
1212 Записывает в SubImages_Horizontal значение FMath::Max(SubImages_Horizontal, 1)
1213 Записывает в SubImages_Vertical значение FMath::Max(SubImages_Vertical, 1)
1215 Если (!FPlatformProperties::RequiresCookedData())
1217   Если (CutoutTexture)
1219     Вызывает CutoutTexture->ConditionalPostLoad()
1220     Вызывает CacheDerivedData()
1224 Вызывает InitBoundingGeometryBuffer()
```

<a id="sym-1342336"></a>

## UParticleModuleRequired::BeginDestroy

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1227 · function

```
void UParticleModuleRequired::BeginDestroy()
```

AST · строки 1227–1236

```
1229 Вызывает Super::BeginDestroy()
1231 Если (BoundingGeometryBuffer)
1233   Вызывает BeginReleaseResource(BoundingGeometryBuffer)
1234   Вызывает ReleaseFence.BeginFence()
```

<a id="sym-1342337"></a>

## UParticleModuleRequired::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1238 · function

```
bool UParticleModuleRequired::IsReadyForFinishDestroy()
```

AST · строки 1238–1243

```
1240 Объявляет — bool bReady = Super::IsReadyForFinishDestroy();
1242 Возвращает bReady && ReleaseFence.IsFenceComplete()
```

<a id="sym-1342338"></a>

## UParticleModuleRequired::FinishDestroy

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1245 · function

```
void UParticleModuleRequired::FinishDestroy()
```

AST · строки 1245–1250

```
1247 Операция — delete BoundingGeometryBuffer
1249 Вызывает Super::FinishDestroy()
```

<a id="sym-1342339"></a>

## UParticleModuleRequired::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1252 · function

```
void UParticleModuleRequired::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1252–1256

```
1254 Вызывает Super::SetToSensibleDefaults(Owner)
1255 Записывает в bUseLegacyEmitterTime значение false
```

<a id="sym-1342340"></a>

## UParticleModuleRequired::GenerateLODModuleValues

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1258 · function

```
bool UParticleModuleRequired::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

AST · строки 1258–1289

```
1261 Объявляет — UParticleModuleRequired* RequiredSource = Cast<UParticleModuleRequired>(SourceModule);
1262 Если (!RequiredSource)
1264   Возвращает false
1267 Объявляет — bool bResult = true;
1269 Записывает в Material значение RequiredSource->Material
1270 Записывает в ScreenAlignment значение RequiredSource->ScreenAlignment
1288 Возвращает bResult
```

<a id="sym-1342341"></a>

## UParticleModuleRequired::CacheDerivedData

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1291 · function

```
void UParticleModuleRequired::CacheDerivedData()
```

AST с фрагментами · строки 1291–1316

```
1293 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1294   Объявляет — const FString KeyString = FSubUVDerivedData::GetDDCKeyString(CutoutTexture->Source.GetId(), SubImages_Horizontal, SubImages_Vertical, (int32)BoundingMode, AlphaThreshold, (int32)OpacitySourceMode);
1295   Объявляет — TArray<uint8> Data;
1297   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = SubUVAnimationCookStats::UsageStats.TimeSyncWork())
1297   Операция — ;
1298   Если (GetDerivedDataCacheRef().GetSynchronous(*KeyString, Data, GetPathName()))
1300     Вызывает COOK_STAT(Timer.AddHit(Data.Num()))
1301     Вызывает DerivedData.BoundingGeometry.Empty(Data.Num() / sizeof(FVector2f))
1302     Вызывает DerivedData.BoundingGeometry.AddUninitialized(Data.Num() / sizeof(FVector2f))
1303     Вызывает FPlatformMemory::Memcpy(DerivedData.BoundingGeometry.GetData(), Data.GetData(), Data.Num() * Data.GetTypeSize())
1305   Иначе
1307     Вызывает DerivedData.Build(CutoutTexture, SubImages_Horizontal, SubImages_Vertical, BoundingMode, AlphaThreshold, OpacitySourceMode)
1309     Вызывает Data.Empty(DerivedData.BoundingGeometry.Num() * sizeof(FVector2f))
1310     Вызывает Data.AddUninitialized(DerivedData.BoundingGeometry.Num() * sizeof(FVector2f))
1311     Вызывает FPlatformMemory::Memcpy(Data.GetData(), DerivedData.BoundingGeometry.GetData(), DerivedData.BoundingGeometry.Num() * DerivedData.BoundingGeometry.GetTypeSize())
1312     Вызывает GetDerivedDataCacheRef().Put(*KeyString, Data, GetPathName())
1313     Вызывает COOK_STAT(Timer.AddMiss(Data.Num()))
```

<a id="sym-1342342"></a>

## UParticleModuleRequired::ShouldUseVelocityForMotionBlur

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1318 · function

```
bool UParticleModuleRequired::ShouldUseVelocityForMotionBlur() const
```

AST · строки 1318–1325

```
1320 Если ( bOverrideUseVelocityForMotionBlur )
1322   Возвращает bUseVelocityForMotionBlur
1324 Возвращает CVarFxCascadeUseVelocityForMotionBlur.GetValueOnAnyThread()
```

<a id="sym-1342343"></a>

## UParticleModuleRequired::InitBoundingGeometryBuffer

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1327 · function

```
void UParticleModuleRequired::InitBoundingGeometryBuffer()
```

AST · строки 1327–1334

```
1330 Если (BoundingGeometryBuffer->Vertices->Num())
1332   Вызывает BeginInitResource(BoundingGeometryBuffer)
```

<a id="sym-1342344"></a>

## UParticleModuleRequired::GetDefaultCutout

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1336 · function

```
void UParticleModuleRequired::GetDefaultCutout()
```

AST · строки 1336–1361

```
1338 Ветка препроцессора — #if WITH_EDITOR
1339   Если (Material && GetDefault<URendererSettings>()->bDefaultParticleCutouts)
1342     Объявляет — TArray<UTexture*> OpacityMaskTextures;
1343     Вызывает Material->GetTexturesInPropertyChain(MP_OpacityMask, OpacityMaskTextures, nullptr, nullptr)
1345     Если (OpacityMaskTextures.Num())
1347       Записывает в CutoutTexture значение (UTexture2D*)OpacityMaskTextures[0]
1349     Иначе
1351       Объявляет — TArray<UTexture*> OpacityTextures;
1352       Вызывает Material->GetTexturesInPropertyChain(MP_Opacity, OpacityTextures, nullptr, nullptr)
1354       Если (OpacityTextures.Num())
1356         Записывает в CutoutTexture значение (UTexture2D*)OpacityTextures[0]
```

<a id="sym-1342345"></a>

## UParticleModuleRotationBase::UParticleModuleRotationBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1366 · function

```
UParticleModuleRotationBase::UParticleModuleRotationBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1366–1369

```
1367 Инициализирует — : Super(ObjectInitializer)
1368 Пустое тело функции.
```

<a id="sym-1342346"></a>

## UParticleModuleMeshRotation::UParticleModuleMeshRotation

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1374 · function

```
UParticleModuleMeshRotation::UParticleModuleMeshRotation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1374–1379

```
1375 Инициализирует — : Super(ObjectInitializer)
1377 Записывает в bSpawnModule значение true
1378 Записывает в bInheritParent значение false
```

<a id="sym-1342347"></a>

## UParticleModuleMeshRotation::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1381 · function

```
void UParticleModuleMeshRotation::InitializeDefaults()
```

AST · строки 1381–1390

```
1383 Если (!StartRotation.IsCreated())
1385   Объявляет — UDistributionVectorUniform* DistributionStartRotation = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionStartRotation"));
1386   Записывает в DistributionStartRotation->Min значение FVector(0.0f, 0.0f, 0.0f)
1387   Записывает в DistributionStartRotation->Max значение FVector(1.0f, 1.0f, 1.0f)
1388   Записывает в StartRotation.Distribution значение DistributionStartRotation
```

<a id="sym-1342348"></a>

## UParticleModuleMeshRotation::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1393 · function

```
void UParticleModuleMeshRotation::PostInitProperties()
```

AST · строки 1393–1400

```
1395 Вызывает Super::PostInitProperties()
1396 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1398   Вызывает InitializeDefaults()
```

<a id="sym-1342349"></a>

## UParticleModuleMeshRotation::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1403 · function

```
void UParticleModuleMeshRotation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1403–1407

```
1405 Вызывает InitializeDefaults()
1406 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342350"></a>

## UParticleModuleMeshRotation::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1410 · function

```
void UParticleModuleMeshRotation::Spawn(const FSpawnContext & Context)
```

AST · строки 1410–1413

```
1412 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342351"></a>

## UParticleModuleMeshRotation::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1416 · function

```
void UParticleModuleMeshRotation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 1416–1442

```
1418 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1420 Операция — SPAWN_INIT
1422 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1423 Если (MeshRotationOffset)
1425   Объявляет — FVector Rotation = StartRotation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
1426   Если (bInheritParent)
1428     Объявляет — FRotator Rotator = Owner->Component.GetComponentRotation();
1429     Объявляет — FVector ParentAffectedRotation = Rotator.Euler();
1430     Обновляет Rotation.X операцией += с ParentAffectedRotation.X / 360.0f
1431     Обновляет Rotation.Y операцией += с ParentAffectedRotation.Y / 360.0f
1432     Обновляет Rotation.Z операцией += с ParentAffectedRotation.Z / 360.0f
1434   Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1438   Записывает в PayloadData->InitRotation значение FVector3f(Rotation) * 360.0f
1439   Обновляет PayloadData->Rotation операцией += с PayloadData->InitRotation
```

<a id="sym-1342352"></a>

## UParticleModuleMeshRotation_Seeded::UParticleModuleMeshRotation_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1447 · function

```
UParticleModuleMeshRotation_Seeded::UParticleModuleMeshRotation_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1447–1453

```
1448 Инициализирует — : Super(ObjectInitializer)
1450 Записывает в bSpawnModule значение true
1451 Записывает в bSupportsRandomSeed значение true
1452 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342353"></a>

## UParticleModuleMeshRotation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1455 · function

```
void UParticleModuleMeshRotation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1455–1462

```
1457 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1459   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1460   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342354"></a>

## UParticleModuleRotationRateBase::UParticleModuleRotationRateBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1467 · function

```
UParticleModuleRotationRateBase::UParticleModuleRotationRateBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1467–1470

```
1468 Инициализирует — : Super(ObjectInitializer)
1469 Пустое тело функции.
```

<a id="sym-1342355"></a>

## UParticleModuleMeshRotationRate::UParticleModuleMeshRotationRate

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1475 · function

```
UParticleModuleMeshRotationRate::UParticleModuleMeshRotationRate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1475–1480

```
1476 Инициализирует — : Super(ObjectInitializer)
1478 Записывает в bSpawnModule значение true
1479 Записывает в bUpdateModule значение true
```

<a id="sym-1342356"></a>

## UParticleModuleMeshRotationRate::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1482 · function

```
void UParticleModuleMeshRotationRate::InitializeDefaults()
```

AST · строки 1482–1491

```
1484 Если (!StartRotationRate.IsCreated())
1486   Объявляет — UDistributionVectorUniform* DistributionStartRotationRate = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionStartRotationRate"));
1487   Записывает в DistributionStartRotationRate->Min значение FVector(0.0f, 0.0f, 0.0f)
1488   Записывает в DistributionStartRotationRate->Max значение FVector(360.0f, 360.0f, 360.0f)
1489   Записывает в StartRotationRate.Distribution значение DistributionStartRotationRate
```

<a id="sym-1342357"></a>

## UParticleModuleMeshRotationRate::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1493 · function

```
void UParticleModuleMeshRotationRate::PostInitProperties()
```

AST · строки 1493–1500

```
1495 Вызывает Super::PostInitProperties()
1496 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1498   Вызывает InitializeDefaults()
```

<a id="sym-1342358"></a>

## UParticleModuleMeshRotationRate::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1503 · function

```
void UParticleModuleMeshRotationRate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1503–1507

```
1505 Вызывает InitializeDefaults()
1506 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342359"></a>

## UParticleModuleMeshRotationRate::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1510 · function

```
void UParticleModuleMeshRotationRate::Spawn(const FSpawnContext & Context)
```

AST · строки 1510–1513

```
1512 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342360"></a>

## UParticleModuleMeshRotationRate::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1515 · function

```
void UParticleModuleMeshRotationRate::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 1515–1535

```
1517 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1519 Операция — SPAWN_INIT
1521 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1522 Если (MeshRotationOffset)
1524   Объявляет — FVector StartRate = StartRotationRate.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
1525   Объявляет — FVector3f StartValue;
1526   Записывает в StartValue.X значение StartRate.X * 360.0f
1527   Записывает в StartValue.Y значение StartRate.Y * 360.0f
1528   Записывает в StartValue.Z значение StartRate.Z * 360.0f
1530   Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1531   Обновляет PayloadData->RotationRateBase операцией += с StartValue
1532   Обновляет PayloadData->RotationRate операцией += с StartValue
```

<a id="sym-1342361"></a>

## UParticleModuleMeshRotationRate::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1537 · function

```
void UParticleModuleMeshRotationRate::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1537–1546

```
1539 Объявляет — UDistributionVectorUniform* StartRotationRateDist = Cast<UDistributionVectorUniform>(StartRotationRate.Distribution);
1540 Если (StartRotationRateDist)
1542   Записывает в StartRotationRateDist->Min значение FVector::ZeroVector
1543   Записывает в StartRotationRateDist->Max значение FVector(1.0f,1.0f,1.0f)
1544   Записывает в StartRotationRateDist->bIsDirty значение true
```

<a id="sym-1342362"></a>

## UParticleModuleMeshRotationRate_Seeded::UParticleModuleMeshRotationRate_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1551 · function

```
UParticleModuleMeshRotationRate_Seeded::UParticleModuleMeshRotationRate_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1551–1557

```
1552 Инициализирует — : Super(ObjectInitializer)
1554 Записывает в bSpawnModule значение true
1555 Записывает в bSupportsRandomSeed значение true
1556 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342363"></a>

## UParticleModuleMeshRotationRate_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1559 · function

```
void UParticleModuleMeshRotationRate_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1559–1566

```
1561 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1563   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1564   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342364"></a>

## UParticleModuleMeshRotationRateMultiplyLife::UParticleModuleMeshRotationRateMultiplyLife

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1571 · function

```
UParticleModuleMeshRotationRateMultiplyLife::UParticleModuleMeshRotationRateMultiplyLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1571–1576

```
1572 Инициализирует — : Super(ObjectInitializer)
1574 Записывает в bSpawnModule значение true
1575 Записывает в bUpdateModule значение true
```

<a id="sym-1342365"></a>

## UParticleModuleMeshRotationRateMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1577 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::InitializeDefaults()
```

AST · строки 1577–1583

```
1579 Если (!LifeMultiplier.IsCreated())
1581   Записывает в LifeMultiplier.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionLifeMultiplier"))
```

<a id="sym-1342366"></a>

## UParticleModuleMeshRotationRateMultiplyLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1585 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::PostInitProperties()
```

AST · строки 1585–1592

```
1587 Вызывает Super::PostInitProperties()
1588 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1590   Вызывает InitializeDefaults()
```

<a id="sym-1342367"></a>

## UParticleModuleMeshRotationRateMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1595 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1595–1599

```
1597 Вызывает InitializeDefaults()
1598 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342368"></a>

## UParticleModuleMeshRotationRateMultiplyLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1603 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::Spawn(const FSpawnContext & Context)
```

AST · строки 1603–1617

```
1605 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1607 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1608 Если (MeshRotationOffset)
1610   Операция — SPAWN_INIT
1612   Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1613   Объявляет — FVector3f RateScale(LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData()));
1614   Обновляет PayloadData->RotationRate операцией *= с RateScale
```

<a id="sym-1342369"></a>

## UParticleModuleMeshRotationRateMultiplyLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1619 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::Update(const FUpdateContext & Context)
```

AST · строки 1619–1633

```
1621 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1622 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1623 Если (MeshRotationOffset)
1625   Операция — BEGIN_UPDATE_LOOP
1627   Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1628   Объявляет — FVector3f RateScale(LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData()));
1629   Обновляет PayloadData->RotationRate операцией *= с RateScale
1631   Операция — END_UPDATE_LOOP
```

<a id="sym-1342370"></a>

## UParticleModuleMeshRotationRateMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1635 · function

```
void UParticleModuleMeshRotationRateMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1635–1644

```
1637 Объявляет — UDistributionVectorUniform* LifeMultiplierDist = Cast<UDistributionVectorUniform>(LifeMultiplier.Distribution);
1638 Если (LifeMultiplierDist)
1640   Записывает в LifeMultiplierDist->Min значение FVector::ZeroVector
1641   Записывает в LifeMultiplierDist->Max значение FVector(1.0f,1.0f,1.0f)
1642   Записывает в LifeMultiplierDist->bIsDirty значение true
```

<a id="sym-1342371"></a>

## UParticleModuleMeshRotationRateOverLife::UParticleModuleMeshRotationRateOverLife

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1649 · function

```
UParticleModuleMeshRotationRateOverLife::UParticleModuleMeshRotationRateOverLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1649–1654

```
1650 Инициализирует — : Super(ObjectInitializer)
1652 Записывает в bSpawnModule значение true
1653 Записывает в bUpdateModule значение true
```

<a id="sym-1342372"></a>

## UParticleModuleMeshRotationRateOverLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1656 · function

```
void UParticleModuleMeshRotationRateOverLife::InitializeDefaults()
```

AST · строки 1656–1662

```
1658 Если (!RotRate.IsCreated())
1660   Записывает в RotRate.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionRotRate"))
```

<a id="sym-1342373"></a>

## UParticleModuleMeshRotationRateOverLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1664 · function

```
void UParticleModuleMeshRotationRateOverLife::PostInitProperties()
```

AST · строки 1664–1671

```
1666 Вызывает Super::PostInitProperties()
1667 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1669   Вызывает InitializeDefaults()
```

<a id="sym-1342374"></a>

## UParticleModuleMeshRotationRateOverLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1674 · function

```
void UParticleModuleMeshRotationRateOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1674–1678

```
1676 Вызывает InitializeDefaults()
1677 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342375"></a>

## UParticleModuleMeshRotationRateOverLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1681 · function

```
void UParticleModuleMeshRotationRateOverLife::Spawn(const FSpawnContext & Context)
```

AST · строки 1681–1705

```
1683 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1684 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1685 Если (MeshRotationOffset)
1687   Операция — SPAWN_INIT
1689   Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1690   Объявляет — FVector3f RateValue(RotRate.GetValue(Particle.RelativeTime, Context.GetDistributionData()));
1691   Записывает в RateValue.X значение RateValue.X * 360.0f
1692   Записывает в RateValue.Y значение RateValue.Y * 360.0f
1693   Записывает в RateValue.Z значение RateValue.Z * 360.0f
1695   Если (bScaleRotRate == false)
1697     Обновляет PayloadData->RotationRate операцией += с RateValue
1699   Иначе
1701     Обновляет PayloadData->RotationRate операцией *= с RateValue
```

<a id="sym-1342376"></a>

## UParticleModuleMeshRotationRateOverLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1707 · function

```
void UParticleModuleMeshRotationRateOverLife::Update(const FUpdateContext & Context)
```

AST · строки 1707–1742

```
1709 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1710 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1711 Если (MeshRotationOffset)
1713   Объявляет — FMeshRotationPayloadData* PayloadData;
1714   Объявляет — FVector RateValue;
1715   Если (bScaleRotRate == false)
1717     Операция — BEGIN_UPDATE_LOOP
1719     Записывает в PayloadData значение (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset)
1720     Записывает в RateValue значение RotRate.GetValue(Particle.RelativeTime, Context.GetDistributionData())
1721     Записывает в RateValue.X значение RateValue.X * 360.0f
1722     Записывает в RateValue.Y значение RateValue.Y * 360.0f
1723     Записывает в RateValue.Z значение RateValue.Z * 360.0f
1724     Обновляет PayloadData->RotationRate операцией += с FVector3f(RateValue)
1726     Операция — END_UPDATE_LOOP
1728   Иначе
1730     Операция — BEGIN_UPDATE_LOOP
1732     Записывает в PayloadData значение (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset)
1733     Записывает в RateValue значение RotRate.GetValue(Particle.RelativeTime, Context.GetDistributionData())
1734     Записывает в RateValue.X значение RateValue.X * 360.0f
1735     Записывает в RateValue.Y значение RateValue.Y * 360.0f
1736     Записывает в RateValue.Z значение RateValue.Z * 360.0f
1737     Обновляет PayloadData->RotationRate операцией *= с FVector3f(RateValue)
1739     Операция — END_UPDATE_LOOP
```

<a id="sym-1342377"></a>

## UParticleModuleMeshRotationRateOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1744 · function

```
void UParticleModuleMeshRotationRateOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1744–1753

```
1746 Объявляет — UDistributionVectorConstantCurve* RotRateDist = Cast<UDistributionVectorConstantCurve>(RotRate.Distribution);
1747 Если (RotRateDist)
1749   Вызывает RotRateDist->ConstantCurve.AddPoint(0.0f, FVector::ZeroVector)
1750   Вызывает RotRateDist->ConstantCurve.AddPoint(1.0f, FVector(1.0f, 1.0f, 1.0f))
1751   Записывает в RotRateDist->bIsDirty значение true
```

<a id="sym-1342378"></a>

## UParticleModuleRotation::UParticleModuleRotation

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1758 · function

```
UParticleModuleRotation::UParticleModuleRotation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1758–1762

```
1759 Инициализирует — : Super(ObjectInitializer)
1761 Записывает в bSpawnModule значение true
```

<a id="sym-1342379"></a>

## UParticleModuleRotation::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1764 · function

```
void UParticleModuleRotation::InitializeDefaults()
```

AST · строки 1764–1773

```
1766 Если (!StartRotation.IsCreated())
1768   Объявляет — UDistributionFloatUniform* DistributionStartRotation = NewObject<UDistributionFloatUniform>(this, TEXT("DistributionStartRotation"));
1769   Записывает в DistributionStartRotation->Min значение 0.0f
1770   Записывает в DistributionStartRotation->Max значение 1.0f
1771   Записывает в StartRotation.Distribution значение DistributionStartRotation
```

<a id="sym-1342380"></a>

## UParticleModuleRotation::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1775 · function

```
void UParticleModuleRotation::PostInitProperties()
```

AST · строки 1775–1782

```
1777 Вызывает Super::PostInitProperties()
1778 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1780   Вызывает InitializeDefaults()
```

<a id="sym-1342381"></a>

## UParticleModuleRotation::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1785 · function

```
void UParticleModuleRotation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1785–1789

```
1787 Вызывает InitializeDefaults()
1788 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342382"></a>

## UParticleModuleRotation::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1792 · function

```
void UParticleModuleRotation::Spawn(const FSpawnContext & Context)
```

AST · строки 1792–1795

```
1794 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342383"></a>

## UParticleModuleRotation::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1797 · function

```
void UParticleModuleRotation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 1797–1805

```
1799 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1801 Операция — SPAWN_INIT
1803 Обновляет Particle.Rotation операцией += с (UE_PI/180.f) * 360.0f * StartRotation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream)
```

<a id="sym-1342384"></a>

## UParticleModuleRotation_Seeded::UParticleModuleRotation_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1810 · function

```
UParticleModuleRotation_Seeded::UParticleModuleRotation_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1810–1816

```
1811 Инициализирует — : Super(ObjectInitializer)
1813 Записывает в bSpawnModule значение true
1814 Записывает в bSupportsRandomSeed значение true
1815 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342385"></a>

## UParticleModuleRotation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1818 · function

```
void UParticleModuleRotation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1818–1825

```
1820 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1822   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1823   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342386"></a>

## UParticleModuleRotationRate::UParticleModuleRotationRate

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1830 · function

```
UParticleModuleRotationRate::UParticleModuleRotationRate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1830–1834

```
1831 Инициализирует — : Super(ObjectInitializer)
1833 Записывает в bSpawnModule значение true
```

<a id="sym-1342387"></a>

## UParticleModuleRotationRate::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1836 · function

```
void UParticleModuleRotationRate::InitializeDefaults()
```

AST · строки 1836–1842

```
1838 Если (!StartRotationRate.IsCreated())
1840   Записывает в StartRotationRate.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStartRotationRate"))
```

<a id="sym-1342388"></a>

## UParticleModuleRotationRate::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1844 · function

```
void UParticleModuleRotationRate::PostInitProperties()
```

AST · строки 1844–1851

```
1846 Вызывает Super::PostInitProperties()
1847 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1849   Вызывает InitializeDefaults()
```

<a id="sym-1342389"></a>

## UParticleModuleRotationRate::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1853 · function

```
void UParticleModuleRotationRate::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 1853–1863

```
1855 Объявляет — float MinRate;
1856 Объявляет — float MaxRate;
1859 Вызывает StartRotationRate.GetValue()
1860 Вызывает StartRotationRate.GetOutRange( MinRate, MaxRate )
1861 Записывает в EmitterInfo.MaxRotationRate значение MaxRate
1862 Вызывает EmitterInfo.SpawnModules.Add(this)
```

<a id="sym-1342390"></a>

## UParticleModuleRotationRate::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1866 · function

```
void UParticleModuleRotationRate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1866–1870

```
1868 Вызывает InitializeDefaults()
1869 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342391"></a>

## UParticleModuleRotationRate::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1873 · function

```
void UParticleModuleRotationRate::Spawn(const FSpawnContext & Context)
```

AST · строки 1873–1876

```
1875 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342392"></a>

## UParticleModuleRotationRate::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1878 · function

```
void UParticleModuleRotationRate::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 1878–1888

```
1880 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1882 Операция — SPAWN_INIT
1884 Объявляет — float StartRotRate = (UE_PI/180.f) * 360.0f * StartRotationRate.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
1885 Обновляет Particle.RotationRate операцией += с StartRotRate
1886 Обновляет Particle.BaseRotationRate операцией += с StartRotRate
```

<a id="sym-1342393"></a>

## UParticleModuleRotationRate::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1890 · function

```
void UParticleModuleRotationRate::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1890–1900

```
1892 Записывает в StartRotationRate.Distribution значение NewObject<UDistributionFloatUniform>(this)
1893 Объявляет — UDistributionFloatUniform* StartRotationRateDist = Cast<UDistributionFloatUniform>(StartRotationRate.Distribution);
1894 Если (StartRotationRateDist)
1896   Записывает в StartRotationRateDist->Min значение 0.0f
1897   Записывает в StartRotationRateDist->Max значение 1.0f
1898   Записывает в StartRotationRateDist->bIsDirty значение true
```

<a id="sym-1342394"></a>

## UParticleModuleRotationRate_Seeded::UParticleModuleRotationRate_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1905 · function

```
UParticleModuleRotationRate_Seeded::UParticleModuleRotationRate_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1905–1911

```
1906 Инициализирует — : Super(ObjectInitializer)
1908 Записывает в bSpawnModule значение true
1909 Записывает в bSupportsRandomSeed значение true
1910 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342395"></a>

## UParticleModuleRotationRate_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1913 · function

```
void UParticleModuleRotationRate_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1913–1920

```
1915 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1917   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1918   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342396"></a>

## UParticleModuleRotationOverLifetime::UParticleModuleRotationOverLifetime

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1925 · function

```
UParticleModuleRotationOverLifetime::UParticleModuleRotationOverLifetime(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1925–1931

```
1926 Инициализирует — : Super(ObjectInitializer)
1928 Записывает в bSpawnModule значение false
1929 Записывает в bUpdateModule значение true
1930 Записывает в Scale значение true
```

<a id="sym-1342397"></a>

## UParticleModuleRotationOverLifetime::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1933 · function

```
void UParticleModuleRotationOverLifetime::InitializeDefaults()
```

AST · строки 1933–1939

```
1935 Если (!RotationOverLife.IsCreated())
1937   Записывает в RotationOverLife.Distribution значение NewObject<UDistributionFloatConstantCurve>(this, TEXT("DistributionRotOverLife"))
```

<a id="sym-1342398"></a>

## UParticleModuleRotationOverLifetime::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1941 · function

```
void UParticleModuleRotationOverLifetime::PostInitProperties()
```

AST · строки 1941–1948

```
1943 Вызывает Super::PostInitProperties()
1944 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1946   Записывает в RotationOverLife.Distribution значение NewObject<UDistributionFloatConstantCurve>(this, TEXT("DistributionRotOverLife"))
```

<a id="sym-1342399"></a>

## UParticleModuleRotationOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1951 · function

```
void UParticleModuleRotationOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1951–1955

```
1953 Вызывает InitializeDefaults()
1954 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342400"></a>

## UParticleModuleRotationOverLifetime::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1958 · function

```
void UParticleModuleRotationOverLifetime::Update(const FUpdateContext & Context)
```

AST · строки 1958–1981

```
1960 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1961 Если (Scale)
1963   Операция — BEGIN_UPDATE_LOOP
1965   Объявляет — float Rotation = RotationOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
1967   Записывает в Particle.Rotation значение (Particle.Rotation * (Rotation * (UE_PI/180.f) * 360.0f))
1969   Операция — END_UPDATE_LOOP
1971 Иначе
1973   Операция — BEGIN_UPDATE_LOOP
1975   Объявляет — float Rotation = RotationOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
1977   Записывает в Particle.Rotation значение (Particle.Rotation + (Rotation * (UE_PI/180.f) * 360.0f))
1979   Операция — END_UPDATE_LOOP
```

<a id="sym-1342401"></a>

## UParticleModuleSubUVBase::UParticleModuleSubUVBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1986 · function

```
UParticleModuleSubUVBase::UParticleModuleSubUVBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1986–1989

```
1987 Инициализирует — : Super(ObjectInitializer)
1988 Пустое тело функции.
```

<a id="sym-1342402"></a>

## UParticleModuleSubUV::UParticleModuleSubUV

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 1994 · function

```
UParticleModuleSubUV::UParticleModuleSubUV(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1994–1999

```
1995 Инициализирует — : Super(ObjectInitializer)
1997 Записывает в bSpawnModule значение true
1998 Записывает в bUpdateModule значение true
```

<a id="sym-1342403"></a>

## UParticleModuleSubUV::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2001 · function

```
void UParticleModuleSubUV::InitializeDefaults()
```

AST · строки 2001–2007

```
2003 Если (!SubImageIndex.IsCreated())
2005   Записывает в SubImageIndex.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionSubImage"))
```

<a id="sym-1342404"></a>

## UParticleModuleSubUV::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2009 · function

```
void UParticleModuleSubUV::PostLoad()
```

AST · строки 2009–2017

```
2011 Вызывает Super::PostLoad()
2013 Если (Animation)
2015   Вызывает Animation->ConditionalPostLoad()
```

<a id="sym-1342405"></a>

## UParticleModuleSubUV::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2019 · function

```
bool UParticleModuleSubUV::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2019–2022

```
2021 Возвращает false
```

<a id="sym-1342406"></a>

## UParticleModuleSubUV::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2024 · function

```
void UParticleModuleSubUV::PostInitProperties()
```

AST · строки 2024–2031

```
2026 Вызывает Super::PostInitProperties()
2027 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2029   Записывает в SubImageIndex.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionSubImage"))
```

<a id="sym-1342407"></a>

## UParticleModuleSubUV::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2033 · function

```
void UParticleModuleSubUV::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 2033–2041

```
2035 Вызывает check( EmitterInfo.RequiredModule )
2036 Объявляет — EParticleSubUVInterpMethod InterpMethod = (EParticleSubUVInterpMethod)EmitterInfo.RequiredModule->InterpolationMethod;
2037 Если ( InterpMethod == PSUVIM_Linear || InterpMethod == PSUVIM_Linear_Blend )
2039   Вызывает EmitterInfo.SubImageIndex.Initialize( SubImageIndex.Distribution )
```

<a id="sym-1342408"></a>

## UParticleModuleSubUV::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2044 · function

```
void UParticleModuleSubUV::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2044–2048

```
2046 Вызывает InitializeDefaults()
2047 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342409"></a>

## UParticleModuleSubUV::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2050 · function

```
bool UParticleModuleSubUV::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 2050–2088

```
2052 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
2054   Если (!IsDistributionAllowedOnGPU(SubImageIndex.Distribution))
2056     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "SubImageIndex" ).ToString()
2057     Возвращает false
2061 Если (Animation && Animation->SubUVTexture)
2063   Объявляет — bool bFoundTexture = false;
2065   Если (LODLevel->RequiredModule->Material)
2067     Объявляет — TArray<UTexture*> UsedTextures;
2068     Вызывает LODLevel->RequiredModule->Material->GetUsedTextures(UsedTextures, TOptional<EMaterialQualityLevel::Type>(), GetMaxShaderPlatformChecked())
2070     Цикл — for (int32 TextureIndex = 0; TextureIndex < UsedTextures.Num(); TextureIndex++)
2072       Если (UsedTextures[TextureIndex] == Animation->SubUVTexture)
2074         Записывает в bFoundTexture значение true
2075         Выходит из ближайшего цикла или switch — break;
2080   Если (!bFoundTexture)
2082     Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "SubUVAnimationMismatch", "SubUV module has an Animation set whose texture doesn't match what the material is using.  Particles may not appear or have visible clipping.").ToString()
2083     Возвращает false
2087 Возвращает true
```

<a id="sym-1342410"></a>

## UParticleModuleSubUV::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2091 · function

```
void UParticleModuleSubUV::Spawn(const FSpawnContext & Context)
```

AST · строки 2091–2119

```
2093 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2095 Вызывает check(Owner->SpriteTemplate)
2097 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2098 Вызывает check(LODLevel)
2100 Объявляет — EParticleSubUVInterpMethod InterpMethod = (EParticleSubUVInterpMethod)(LODLevel->RequiredModule->InterpolationMethod);
2101 Объявляет — const int32 PayloadOffset = Owner->SubUVDataOffset;
2102 Если ((InterpMethod == PSUVIM_None) || (PayloadOffset == 0))
2104   Завершает вызов без значения
2107 Если (!LODLevel->TypeDataModule || LODLevel->TypeDataModule->SupportsSubUV())
2109   Операция — SPAWN_INIT
2111   Объявляет — int32 TempOffset = CurrentOffset;
2112   Записывает в CurrentOffset значение PayloadOffset
2113   Вызывает PARTICLE_ELEMENT(FFullSubUVPayload, SubUVPayload)
2114   Записывает в CurrentOffset значение TempOffset
2116   Записывает в SubUVPayload.ImageIndex значение DetermineImageIndex(Context, Context.Offset, &Particle, InterpMethod, SubUVPayload, Context.SpawnTime)
```

<a id="sym-1342411"></a>

## UParticleModuleSubUV::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2121 · function

```
void UParticleModuleSubUV::Update(const FUpdateContext & Context)
```

AST · строки 2121–2162

```
2123 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2124 Вызывает check(Owner->SpriteTemplate)
2126 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2128 Объявляет — EParticleSubUVInterpMethod InterpMethod = (EParticleSubUVInterpMethod)(LODLevel->RequiredModule->InterpolationMethod);
2130 Объявляет — const int32 PayloadOffset = Owner->SubUVDataOffset;
2131 Если ((InterpMethod == PSUVIM_None) || (PayloadOffset == 0))
2133   Завершает вызов без значения
2137 Если ((InterpMethod == PSUVIM_Random) || (InterpMethod == PSUVIM_Random_Blend))
2139   Если (LODLevel->RequiredModule->RandomImageChanges == 0)
2142     Завершает вызов без значения
2146 Если (!LODLevel->TypeDataModule || LODLevel->TypeDataModule->SupportsSubUV())
2148   Операция — BEGIN_UPDATE_LOOP
2149   Если (Particle.RelativeTime > 1.0f)
2151     Операция — CONTINUE_UPDATE_LOOP
2154   Объявляет — int32 TempOffset = CurrentOffset;
2155   Записывает в CurrentOffset значение PayloadOffset
2156   Вызывает PARTICLE_ELEMENT(FFullSubUVPayload, SubUVPayload)
2157   Записывает в CurrentOffset значение TempOffset
2159   Записывает в SubUVPayload.ImageIndex значение DetermineImageIndex(Context, Offset, &Particle, InterpMethod, SubUVPayload, DeltaTime)
2160   Операция — END_UPDATE_LOOP
```

<a id="sym-1342412"></a>

## UParticleModuleSubUV::DetermineImageIndex

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2164 · function

```
float UParticleModuleSubUV::DetermineImageIndex(const FContext & Context,int32 Offset,FBaseParticle * Particle,EParticleSubUVInterpMethod InterpMethod,FFullSubUVPayload & SubUVPayload,float DeltaTime)
```

AST с фрагментами · строки 2164–2217

```
2167 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2169 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2170 Вызывает check(LODLevel)
2172 Операция — USubUVAnimation* RESTRICT SubUVAnimation = Owner->SpriteTemplate->SubUVAnimation
2174 Объявляет — const int32 TotalSubImages = SubUVAnimation ? SubUVAnimation->SubImages_Horizontal * SubUVAnimation->SubImages_Vertical : LODLevel->RequiredModule->SubImages_Horizontal * LODLevel->RequiredModule->SubImages_Vertical;
2178 Объявляет — float ImageIndex = SubUVPayload.ImageIndex;
2180 Если ((InterpMethod == PSUVIM_Linear) || (InterpMethod == PSUVIM_Linear_Blend))
2182   Если (bUseRealTime == false)
2184     Записывает в ImageIndex значение SubImageIndex.GetValue(Particle->RelativeTime, Context.GetDistributionData())
2186   Иначе
2188     Записывает в ImageIndex значение SubImageIndex.GetValue(Particle->RelativeTime / Owner->Component.GetWorldEffectiveTimeDilation(), Context.GetDistributionData())
2191   Если (InterpMethod == PSUVIM_Linear)
2193     Записывает в ImageIndex значение FMath::TruncToFloat(ImageIndex)
2196 Иначе
2196   Если ((InterpMethod == PSUVIM_Random) || (InterpMethod == PSUVIM_Random_Blend))
2198     Если ((LODLevel->RequiredModule->RandomImageTime == 0.0f) || ((Particle->RelativeTime - SubUVPayload.RandomImageTime) > LODLevel->RequiredModule->RandomImageTime) || (SubUVPayload.RandomImageTime == 0.0f))
2202       Записывает в ImageIndex значение GetRandomStream(Context).RandHelper(TotalSubImages)
2203       Записывает в SubUVPayload.RandomImageTime значение Particle->RelativeTime
2206     Если (InterpMethod == PSUVIM_Random)
2208       Записывает в ImageIndex значение FMath::TruncToFloat(ImageIndex)
2211   Иначе
2213     Записывает в ImageIndex значение 0
2216 Возвращает ImageIndex
```

<a id="sym-1342413"></a>

## UParticleModuleSubUV::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2219 · function

```
void UParticleModuleSubUV::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 2219–2233

```
2221 Записывает в SubImageIndex.Distribution значение NewObject<UDistributionFloatConstantCurve>(this)
2222 Объявляет — UDistributionFloatConstantCurve* SubImageIndexDist = Cast<UDistributionFloatConstantCurve>(SubImageIndex.Distribution);
2223 Если (SubImageIndexDist)
2226   Цикл — for (int32 Key = 0; Key < 2; Key++)
2228     Объявляет — int32 KeyIndex = SubImageIndexDist->CreateNewKey(Key * 1.0f);
2229     Вызывает SubImageIndexDist->SetKeyOut(0, KeyIndex, 0.0f)
2231   Записывает в SubImageIndexDist->bIsDirty значение true
```

<a id="sym-1342414"></a>

## UParticleModuleSubUVMovie::UParticleModuleSubUVMovie

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2238 · function

```
UParticleModuleSubUVMovie::UParticleModuleSubUVMovie(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2238–2245

```
2239 Инициализирует — : Super(ObjectInitializer)
2241 Записывает в bSpawnModule значение true
2242 Записывает в bUpdateModule значение true
2244 Записывает в StartingFrame значение 1
```

<a id="sym-1342415"></a>

## UParticleModuleSubUVMovie::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2247 · function

```
void UParticleModuleSubUVMovie::InitializeDefaults()
```

AST · строки 2247–2255

```
2249 Если (!FrameRate.IsCreated())
2251   Объявляет — UDistributionFloatConstant* DistributionFrameRate = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionFrameRate"));
2252   Записывает в DistributionFrameRate->Constant значение 30.0f
2253   Записывает в FrameRate.Distribution значение DistributionFrameRate
```

<a id="sym-1342416"></a>

## UParticleModuleSubUVMovie::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2257 · function

```
void UParticleModuleSubUVMovie::PostInitProperties()
```

AST · строки 2257–2264

```
2259 Вызывает Super::PostInitProperties()
2260 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2262   Вызывает InitializeDefaults()
```

<a id="sym-1342417"></a>

## UParticleModuleSubUVMovie::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2267 · function

```
void UParticleModuleSubUVMovie::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2267–2271

```
2269 Вызывает InitializeDefaults()
2270 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342418"></a>

## UParticleModuleSubUVMovie::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2284 · function

```
void UParticleModuleSubUVMovie::Spawn(const FSpawnContext & Context)
```

AST с фрагментами · строки 2284–2343

```
2286 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2287 Вызывает check(Owner->SpriteTemplate)
2289 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2290 Вызывает check(LODLevel)
2292 Объявляет — int32 SubUVDataOffset = Owner->SubUVDataOffset;
2293 Объявляет — EParticleSubUVInterpMethod InterpMethod = (EParticleSubUVInterpMethod)(LODLevel->RequiredModule->InterpolationMethod);
2294 Если ((InterpMethod == PSUVIM_None) || (SubUVDataOffset == 0))
2296   Завершает вызов без значения
2300 Если ((InterpMethod != PSUVIM_Linear) && (InterpMethod != PSUVIM_Linear_Blend))
2302   Возвращает UParticleModuleSubUV::Spawn(Context)
2305 Если (!LODLevel->TypeDataModule || LODLevel->TypeDataModule->SupportsSubUV())
2307   Операция — USubUVAnimation* RESTRICT SubUVAnimation = Owner->SpriteTemplate->SubUVAnimation
2309   Объявляет — int32 TotalSubImages = SubUVAnimation ? SubUVAnimation->SubImages_Horizontal * SubUVAnimation->SubImages_Vertical : LODLevel->RequiredModule->SubImages_Horizontal * LODLevel->RequiredModule->SubImages_Vertical;
2313   Если (TotalSubImages == 0)
2315     Записывает в TotalSubImages значение 1
2318   Операция — SPAWN_INIT
2320   Объявляет — int32 TempOffset = CurrentOffset;
2321   Записывает в CurrentOffset значение SubUVDataOffset
2322   Вызывает PARTICLE_ELEMENT(FFullSubUVPayload, SubUVPayload)
2323   Записывает в CurrentOffset значение TempOffset
2325   Объявляет — const float UserSetFrameRate = FrameRate.GetValue(bUseEmitterTime ? Owner->EmitterTime : Particle.RelativeTime, Context.GetDistributionData());
2326   Вызывает PARTICLE_ELEMENT(FSubUVMovieParticlePayload, MoviePayload)
2327   Записывает в MoviePayload.Time значение 0.0f
2328   Если (StartingFrame > 1)
2331     Записывает в MoviePayload.Time значение FMath::Clamp<float>(StartingFrame, 0, TotalSubImages-1)
2333   Иначе
2333     Если (StartingFrame == 0)
2335       Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
2336       Записывает в MoviePayload.Time значение FMath::TruncToFloat(RandomStream.FRand() * (TotalSubImages-1))
2340   Записывает в SubUVPayload.ImageIndex значение MoviePayload.Time * UserSetFrameRate
```

<a id="sym-1342419"></a>

## UParticleModuleSubUVMovie::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2346 · function

```
uint32 UParticleModuleSubUVMovie::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FSubUVMovieParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2346–2349

```
2348 Возвращает sizeof(FSubUVMovieParticlePayload)
```

<a id="sym-1342420"></a>

## UParticleModuleSubUVMovie::DetermineImageIndex

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2352 · function

```
float UParticleModuleSubUVMovie::DetermineImageIndex(const FContext & Context,int32 Offset,FBaseParticle * Particle,EParticleSubUVInterpMethod InterpMethod,FFullSubUVPayload & SubUVPayload,float DeltaTime)
```

AST · строки 2352–2373

```
2355 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2356 Объявляет — FSubUVMovieParticlePayload& MoviePayload = *((FSubUVMovieParticlePayload*)((uint8*)Particle + Offset));
2357 Объявляет — float UserSetFrameRate = FrameRate.GetValue(bUseEmitterTime ? Owner->EmitterTime : Particle->RelativeTime, Context.GetDistributionData());
2358 Если (bUseRealTime == false)
2360   Обновляет MoviePayload.Time операцией += с DeltaTime
2362 Иначе
2364   Обновляет MoviePayload.Time операцией += с DeltaTime / Owner->Component.GetWorldEffectiveTimeDilation()
2367 Объявляет — float ImageIndex = MoviePayload.Time * UserSetFrameRate;
2368 Если (InterpMethod != PSUVIM_Linear_Blend)
2370   Записывает в ImageIndex значение FMath::TruncToFloat(ImageIndex)
2372 Возвращает ImageIndex
```

<a id="sym-1342421"></a>

## UParticleModuleSubUVMovie::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2376 · function

```
void UParticleModuleSubUVMovie::SetToSensibleDefaults(UParticleEmitter * Owner)
```

Передаёт управление UParticleModuleSubUV::SetToSensibleDefaults с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 2376–2379

```
2378 Вызывает UParticleModuleSubUV::SetToSensibleDefaults(Owner)
```

<a id="sym-1342422"></a>

## UParticleModuleSubUVMovie::GetCurveObjects

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2381 · function

```
void UParticleModuleSubUVMovie::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

AST · строки 2381–2400

```
2383 Вызывает UParticleModule::GetCurveObjects(OutCurves)
2385 Объявляет — int32 RemoveIdx = -1;
2386 Цикл — for (int32 CurveIdx = 0; CurveIdx < OutCurves.Num(); CurveIdx++)
2388   Объявляет — FParticleCurvePair& Curve = OutCurves[CurveIdx];
2389   Если (Curve.CurveName == TEXT("SubImageIndex"))
2391     Записывает в RemoveIdx значение CurveIdx
2392     Выходит из ближайшего цикла или switch — break;
2396 Если (RemoveIdx != -1)
2398   Вызывает OutCurves.RemoveAt(RemoveIdx)
```

<a id="sym-1342423"></a>

## UParticleModuleRotationRateMultiplyLife::UParticleModuleRotationRateMultiplyLife

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2405 · function

```
UParticleModuleRotationRateMultiplyLife::UParticleModuleRotationRateMultiplyLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2405–2410

```
2406 Инициализирует — : Super(ObjectInitializer)
2408 Записывает в bSpawnModule значение true
2409 Записывает в bUpdateModule значение true
```

<a id="sym-1342424"></a>

## UParticleModuleRotationRateMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2412 · function

```
void UParticleModuleRotationRateMultiplyLife::InitializeDefaults()
```

AST · строки 2412–2418

```
2414 Если (!LifeMultiplier.IsCreated())
2416   Записывает в LifeMultiplier.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionLifeMultiplier"))
```

<a id="sym-1342425"></a>

## UParticleModuleRotationRateMultiplyLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2420 · function

```
void UParticleModuleRotationRateMultiplyLife::PostInitProperties()
```

AST · строки 2420–2427

```
2422 Вызывает Super::PostInitProperties()
2423 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2425   Вызывает InitializeDefaults()
```

<a id="sym-1342426"></a>

## UParticleModuleRotationRateMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2430 · function

```
void UParticleModuleRotationRateMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2430–2434

```
2432 Вызывает InitializeDefaults()
2433 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342427"></a>

## UParticleModuleRotationRateMultiplyLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2437 · function

```
void UParticleModuleRotationRateMultiplyLife::Spawn(const FSpawnContext & Context)
```

AST · строки 2437–2443

```
2439 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2440 Операция — SPAWN_INIT
2441 Объявляет — float RateScale = LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2442 Обновляет Particle.RotationRate операцией *= с RateScale
```

<a id="sym-1342428"></a>

## UParticleModuleRotationRateMultiplyLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2445 · function

```
void UParticleModuleRotationRateMultiplyLife::Update(const FUpdateContext & Context)
```

AST · строки 2445–2452

```
2447 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2448 Операция — BEGIN_UPDATE_LOOP
2449 Объявляет — float RateScale = LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2450 Обновляет Particle.RotationRate операцией *= с RateScale
2451 Операция — END_UPDATE_LOOP
```

<a id="sym-1342429"></a>

## UParticleModuleRotationRateMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2454 · function

```
void UParticleModuleRotationRateMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 2454–2468

```
2456 Записывает в LifeMultiplier.Distribution значение NewObject<UDistributionFloatConstantCurve>(this)
2457 Объявляет — UDistributionFloatConstantCurve* LifeMultiplierDist = Cast<UDistributionFloatConstantCurve>(LifeMultiplier.Distribution);
2458 Если (LifeMultiplierDist)
2461   Цикл — for (int32 Key = 0; Key < 2; Key++)
2463     Объявляет — int32 KeyIndex = LifeMultiplierDist->CreateNewKey(Key * 1.0f);
2464     Вызывает LifeMultiplierDist->SetKeyOut(0, KeyIndex, 1.0f)
2466   Записывает в LifeMultiplierDist->bIsDirty значение true
```

<a id="sym-1342430"></a>

## UParticleModuleAccelerationBase::UParticleModuleAccelerationBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2473 · function

```
UParticleModuleAccelerationBase::UParticleModuleAccelerationBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2473–2476

```
2474 Инициализирует — : Super(ObjectInitializer)
2475 Пустое тело функции.
```

<a id="sym-1342431"></a>

## UParticleModuleAccelerationBase::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2478 · function

```
void UParticleModuleAccelerationBase::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 2478–2482

```
2480 Записывает в bAlwaysInWorldSpace значение true
2481 Вызывает UParticleModule::SetToSensibleDefaults(Owner)
```

<a id="sym-1342432"></a>

## UParticleModuleAccelerationConstant::UParticleModuleAccelerationConstant

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2487 · function

```
UParticleModuleAccelerationConstant::UParticleModuleAccelerationConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2487–2492

```
2488 Инициализирует — : Super(ObjectInitializer)
2490 Записывает в bSpawnModule значение true
2491 Записывает в bUpdateModule значение true
```

<a id="sym-1342433"></a>

## UParticleModuleAccelerationConstant::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2494 · function

```
void UParticleModuleAccelerationConstant::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Выполняет присваивание EmitterInfo.ConstantAcceleration из Acceleration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2494–2497

```
2496 Записывает в EmitterInfo.ConstantAcceleration значение Acceleration
```

<a id="sym-1342434"></a>

## UParticleModuleAccelerationConstant::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2499 · function

```
void UParticleModuleAccelerationConstant::Spawn(const FSpawnContext & Context)
```

AST · строки 2499–2521

```
2501 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2502 Операция — SPAWN_INIT
2503 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2504 Вызывает check(LODLevel)
2505 Если (bAlwaysInWorldSpace && LODLevel->RequiredModule->bUseLocalSpace)
2507   Объявляет — FVector3f LocalAcceleration(Context.GetTransform().InverseTransformVector(Acceleration));
2508   Обновляет Particle.Velocity операцией += с LocalAcceleration * Context.SpawnTime
2509   Обновляет Particle.BaseVelocity операцией += с LocalAcceleration * Context.SpawnTime
2511 Иначе
2513   Объявляет — FVector3f LocalAcceleration(Acceleration);
2514   Если (LODLevel->RequiredModule->bUseLocalSpace)
2516     Записывает в LocalAcceleration значение FVector4f(Owner->EmitterToSimulation.TransformVector((FVector)LocalAcceleration))
2518   Обновляет Particle.Velocity операцией += с LocalAcceleration * Context.SpawnTime
2519   Обновляет Particle.BaseVelocity операцией += с LocalAcceleration * Context.SpawnTime
```

<a id="sym-1342435"></a>

## UParticleModuleAccelerationConstant::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2523 · function

```
void UParticleModuleAccelerationConstant::Update(const FUpdateContext & Context)
```

AST · строки 2523–2564

```
2525 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2526 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
2529   Завершает вызов без значения
2531 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2532 Вызывает check(LODLevel)
2533 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
2534 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2535 Если (bAlwaysInWorldSpace && LODLevel->RequiredModule->bUseLocalSpace)
2537   Объявляет — FTransform Mat = Context.GetTransform();
2538   Объявляет — FVector3f LocalAcceleration(Mat.InverseTransformVector(Acceleration));
2539   Операция — BEGIN_UPDATE_LOOP
2541   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
2542   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2543   Обновляет Particle.Velocity операцией += с LocalAcceleration * DeltaTime
2544   Обновляет Particle.BaseVelocity операцией += с LocalAcceleration * DeltaTime
2546   Операция — END_UPDATE_LOOP
2548 Иначе
2550   Объявляет — FVector3f LocalAcceleration(Acceleration);
2551   Если (LODLevel->RequiredModule->bUseLocalSpace)
2553     Записывает в LocalAcceleration значение FVector4f(Owner->EmitterToSimulation.TransformVector((FVector)LocalAcceleration))
2555   Операция — BEGIN_UPDATE_LOOP
2557   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
2558   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2559   Обновляет Particle.Velocity операцией += с LocalAcceleration * DeltaTime
2560   Обновляет Particle.BaseVelocity операцией += с LocalAcceleration * DeltaTime
2562   Операция — END_UPDATE_LOOP
```

<a id="sym-1342436"></a>

## UParticleModuleAccelerationDrag::UParticleModuleAccelerationDrag

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2570 · function

```
UParticleModuleAccelerationDrag::UParticleModuleAccelerationDrag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2570–2575

```
2571 Инициализирует — : Super(ObjectInitializer)
2573 Записывает в bSpawnModule значение false
2574 Записывает в bUpdateModule значение true
```

<a id="sym-1342437"></a>

## UParticleModuleAccelerationDrag::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2577 · function

```
void UParticleModuleAccelerationDrag::InitializeDefaults()
```

AST · строки 2577–2585

```
2579 Если (!DragCoefficientRaw.IsCreated())
2581   Объявляет — UDistributionFloatConstant* DistributionDragCoefficient = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionDragCoefficient"));
2582   Записывает в DistributionDragCoefficient->Constant значение 1.0f
2583   Записывает в DragCoefficientRaw.Distribution значение DistributionDragCoefficient
```

<a id="sym-1342438"></a>

## UParticleModuleAccelerationDrag::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2587 · function

```
void UParticleModuleAccelerationDrag::PostInitProperties()
```

AST · строки 2587–2594

```
2589 Вызывает Super::PostInitProperties()
2590 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2592   Вызывает InitializeDefaults()
```

<a id="sym-1342439"></a>

## UParticleModuleAccelerationDrag::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2596 · function

```
void UParticleModuleAccelerationDrag::PostLoad()
```

AST · строки 2596–2607

```
2598 Вызывает Super::PostLoad()
2599 Ветка препроцессора — #if WITH_EDITOR
2600   Если (DragCoefficient_DEPRECATED)
2602     Записывает в DragCoefficientRaw.Distribution значение DragCoefficient_DEPRECATED
2603     Вызывает DragCoefficientRaw.Initialize()
2605   Записывает в DragCoefficient_DEPRECATED значение nullptr
```

<a id="sym-1342440"></a>

## UParticleModuleAccelerationDrag::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2609 · function

```
void UParticleModuleAccelerationDrag::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Передаёт управление EmitterInfo.DragCoefficient.Initialize с аргументами DragCoefficientRaw.Distribution. Сам вызов записан как отдельная инструкция.

AST · строки 2609–2612

```
2611 Вызывает EmitterInfo.DragCoefficient.Initialize(DragCoefficientRaw.Distribution)
```

<a id="sym-1342441"></a>

## UParticleModuleAccelerationDrag::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2615 · function

```
void UParticleModuleAccelerationDrag::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2615–2619

```
2617 Вызывает InitializeDefaults()
2618 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342442"></a>

## UParticleModuleAccelerationDrag::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2621 · function

```
bool UParticleModuleAccelerationDrag::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 2621–2633

```
2623 Если (DragCoefficientRaw.Distribution && LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
2625   Если (!IsDistributionAllowedOnGPU(DragCoefficientRaw.Distribution))
2627     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "DragCoefficient" ).ToString()
2628     Возвращает false
2632 Возвращает true
```

<a id="sym-1342443"></a>

## UParticleModuleAccelerationDrag::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2636 · function

```
void UParticleModuleAccelerationDrag::Update(const FUpdateContext & Context)
```

AST · строки 2636–2646

```
2638 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2639 Операция — BEGIN_UPDATE_LOOP
2641 Объявляет — FVector3f Drag = Particle.Velocity * -DragCoefficientRaw.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2642 Обновляет Particle.Velocity операцией += с Drag * DeltaTime
2643 Обновляет Particle.BaseVelocity операцией += с Drag * DeltaTime
2645 Операция — END_UPDATE_LOOP
```

<a id="sym-1342444"></a>

## UParticleModuleAccelerationDragScaleOverLife::UParticleModuleAccelerationDragScaleOverLife

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2651 · function

```
UParticleModuleAccelerationDragScaleOverLife::UParticleModuleAccelerationDragScaleOverLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2651–2654

```
2652 Инициализирует — : Super(ObjectInitializer)
2653 Пустое тело функции.
```

<a id="sym-1342445"></a>

## UParticleModuleAccelerationDragScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2656 · function

```
void UParticleModuleAccelerationDragScaleOverLife::InitializeDefaults()
```

AST · строки 2656–2664

```
2658 Если (!DragScaleRaw.IsCreated())
2660   Объявляет — UDistributionFloatConstant* DistributionDragScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionDragScale"));
2661   Записывает в DistributionDragScale->Constant значение 1.0f
2662   Записывает в DragScaleRaw.Distribution значение DistributionDragScale
```

<a id="sym-1342446"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2666 · function

```
void UParticleModuleAccelerationDragScaleOverLife::PostInitProperties()
```

AST · строки 2666–2673

```
2668 Вызывает Super::PostInitProperties()
2669 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2671   Вызывает InitializeDefaults()
```

<a id="sym-1342447"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2675 · function

```
void UParticleModuleAccelerationDragScaleOverLife::PostLoad()
```

AST · строки 2675–2686

```
2677 Вызывает Super::PostLoad()
2678 Ветка препроцессора — #if WITH_EDITOR
2679   Если (DragScale_DEPRECATED)
2681     Записывает в DragScaleRaw.Distribution значение DragScale_DEPRECATED
2682     Вызывает DragScaleRaw.Initialize()
2684   Записывает в DragScale_DEPRECATED значение nullptr
```

<a id="sym-1342448"></a>

## UParticleModuleAccelerationDragScaleOverLife::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2688 · function

```
void UParticleModuleAccelerationDragScaleOverLife::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Передаёт управление EmitterInfo.DragScale.ScaleByDistribution с аргументами DragScaleRaw.Distribution. Сам вызов записан как отдельная инструкция.

AST · строки 2688–2691

```
2690 Вызывает EmitterInfo.DragScale.ScaleByDistribution(DragScaleRaw.Distribution)
```

<a id="sym-1342449"></a>

## UParticleModuleAccelerationDragScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2694 · function

```
void UParticleModuleAccelerationDragScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2694–2698

```
2696 Вызывает InitializeDefaults()
2697 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342450"></a>

## UParticleModuleAccelerationDragScaleOverLife::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2700 · function

```
bool UParticleModuleAccelerationDragScaleOverLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 2700–2712

```
2702 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
2704   Если (!IsDistributionAllowedOnGPU(DragScaleRaw.Distribution))
2706     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "DragScale" ).ToString()
2707     Возвращает false
2711 Возвращает true
```

<a id="sym-1342451"></a>

## UParticleModuleAttractorPointGravity::UParticleModuleAttractorPointGravity

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2719 · function

```
UParticleModuleAttractorPointGravity::UParticleModuleAttractorPointGravity(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2719–2723

```
2720 Инициализирует — : Super(ObjectInitializer)
2722 Записывает в bSupported3DDrawMode значение true
```

<a id="sym-1342452"></a>

## UParticleModuleAttractorPointGravity::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2725 · function

```
void UParticleModuleAttractorPointGravity::InitializeDefaults()
```

AST · строки 2725–2733

```
2727 Если (!StrengthRaw.IsCreated())
2729   Объявляет — UDistributionFloatConstant* DistributionStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"));
2730   Записывает в DistributionStrength->Constant значение 1.0f
2731   Записывает в StrengthRaw.Distribution значение DistributionStrength
```

<a id="sym-1342453"></a>

## UParticleModuleAttractorPointGravity::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2735 · function

```
void UParticleModuleAttractorPointGravity::PostInitProperties()
```

AST · строки 2735–2742

```
2737 Вызывает Super::PostInitProperties()
2738 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2740   Вызывает InitializeDefaults()
```

<a id="sym-1342454"></a>

## UParticleModuleAttractorPointGravity::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2744 · function

```
void UParticleModuleAttractorPointGravity::PostLoad()
```

AST · строки 2744–2755

```
2746 Вызывает Super::PostLoad()
2747 Ветка препроцессора — #if WITH_EDITOR
2748   Если (Strength_DEPRECATED)
2750     Записывает в StrengthRaw.Distribution значение Strength_DEPRECATED
2751     Вызывает StrengthRaw.Initialize()
2753   Записывает в Strength_DEPRECATED значение nullptr
```

<a id="sym-1342455"></a>

## UParticleModuleAttractorPointGravity::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2757 · function

```
void UParticleModuleAttractorPointGravity::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 2757–2762

```
2759 Записывает в EmitterInfo.PointAttractorPosition значение Position
2760 Записывает в EmitterInfo.PointAttractorRadius значение Radius
2761 Вызывает EmitterInfo.PointAttractorStrength.Initialize(StrengthRaw.Distribution)
```

<a id="sym-1342456"></a>

## UParticleModuleAttractorPointGravity::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2765 · function

```
void UParticleModuleAttractorPointGravity::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2765–2769

```
2767 Вызывает InitializeDefaults()
2768 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342457"></a>

## UParticleModuleAttractorPointGravity::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2772 · function

```
void UParticleModuleAttractorPointGravity::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 2772–2785

```
2774 Ветка препроцессора — #if WITH_EDITOR
2775   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
2778   Вызывает DrawWireStar(PDI,Position, 10.0f, ModuleEditorColor, SDPG_World)
2781   Вызывает DrawCircle(PDI,Position, FVector(1,0,0), FVector(0,1,0), ModuleEditorColor, Radius, 32, SDPG_World)
2782   Вызывает DrawCircle(PDI,Position, FVector(1,0,0), FVector(0,0,1), ModuleEditorColor, Radius, 32, SDPG_World)
2783   Вызывает DrawCircle(PDI,Position, FVector(0,1,0), FVector(0,0,1), ModuleEditorColor, Radius, 32, SDPG_World)
```

<a id="sym-1342458"></a>

## UParticleModuleAcceleration::UParticleModuleAcceleration

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2790 · function

```
UParticleModuleAcceleration::UParticleModuleAcceleration(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2790–2795

```
2791 Инициализирует — : Super(ObjectInitializer)
2793 Записывает в bSpawnModule значение true
2794 Записывает в bUpdateModule значение true
```

<a id="sym-1342459"></a>

## UParticleModuleAcceleration::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2797 · function

```
void UParticleModuleAcceleration::InitializeDefaults()
```

AST · строки 2797–2803

```
2799 Если (!Acceleration.IsCreated())
2801   Записывает в Acceleration.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionAcceleration"))
```

<a id="sym-1342460"></a>

## UParticleModuleAcceleration::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2805 · function

```
void UParticleModuleAcceleration::PostInitProperties()
```

AST · строки 2805–2812

```
2807 Вызывает Super::PostInitProperties()
2808 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2810   Вызывает InitializeDefaults()
```

<a id="sym-1342461"></a>

## UParticleModuleAcceleration::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2814 · function

```
void UParticleModuleAcceleration::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 2814–2817

```
2816 Записывает в EmitterInfo.ConstantAcceleration значение Acceleration.GetValue()
```

<a id="sym-1342462"></a>

## UParticleModuleAcceleration::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2820 · function

```
void UParticleModuleAcceleration::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2820–2824

```
2822 Вызывает InitializeDefaults()
2823 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342463"></a>

## UParticleModuleAcceleration::FContext::GetTransform

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2827 · function

```
const FTransform & UParticleModuleAcceleration::FContext::GetTransform() const
```

Возвращает результат Owner.Component.GetComponentTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2827–2830

```
2829 Возвращает Owner.Component.GetComponentTransform()
```

<a id="sym-1342464"></a>

## UParticleModuleAcceleration::FContext::GetDistributionData

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2832 · function

```
UObject * UParticleModuleAcceleration::FContext::GetDistributionData() const
```

Возвращает результат Owner.Component.GetDistributionData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2832–2835

```
2834 Возвращает Owner.Component.GetDistributionData()
```

<a id="sym-1342465"></a>

## UParticleModuleAcceleration::FContext::GetTemplateName

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2837 · function

```
FString UParticleModuleAcceleration::FContext::GetTemplateName() const
```

Границы Ctags · строки 2837–2842

```
2840 Возвращает GetNameSafe(Owner.Component.GetTemplate())
```

<a id="sym-1342466"></a>

## UParticleModuleAcceleration::FContext::GetInstanceName

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2844 · function

```
FString UParticleModuleAcceleration::FContext::GetInstanceName() const
```

Возвращает результат Owner.Component.GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2844–2847

```
2846 Возвращает Owner.Component.GetPathName()
```

<a id="sym-1342467"></a>

## UParticleModuleAcceleration::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2849 · function

```
void UParticleModuleAcceleration::Spawn(const FSpawnContext & Context)
```

AST · строки 2849–2877

```
2851 Объявляет — FParticleEmitterInstance& Owner = Context.Owner;
2852 Операция — SPAWN_INIT
2853 Вызывает PARTICLE_ELEMENT(FVector3f, UsedAcceleration)
2854 Записывает в UsedAcceleration значение FVector3f(Acceleration.GetValue(Owner.EmitterTime, Context.GetDistributionData()))
2855 Если (bApplyOwnerScale == true)
2857   Объявляет — FVector3f Scale(Context.GetTransform().GetScale3D());
2858   Обновляет UsedAcceleration операцией *= с Scale
2860 Объявляет — UParticleLODLevel* LODLevel = Owner.SpriteTemplate->GetCurrentLODLevel(&Owner);
2861 Вызывает check(LODLevel)
2862 Если (bAlwaysInWorldSpace && LODLevel->RequiredModule->bUseLocalSpace)
2864   Объявляет — FVector3f TempUsedAcceleration = (FVector3f)Context.GetTransform().InverseTransformVector(FVector(UsedAcceleration));
2865   Обновляет Particle.Velocity операцией += с TempUsedAcceleration * Context.SpawnTime
2866   Обновляет Particle.BaseVelocity операцией += с TempUsedAcceleration * Context.SpawnTime
2868 Иначе
2870   Если (LODLevel->RequiredModule->bUseLocalSpace)
2872     Записывает в UsedAcceleration значение (FVector4f)Owner.EmitterToSimulation.TransformVector(FVector(UsedAcceleration))
2874   Обновляет Particle.Velocity операцией += с UsedAcceleration * Context.SpawnTime
2875   Обновляет Particle.BaseVelocity операцией += с UsedAcceleration * Context.SpawnTime
```

<a id="sym-1342468"></a>

## UParticleModuleAcceleration::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2879 · function

```
void UParticleModuleAcceleration::Update(const FUpdateContext & Context)
```

AST · строки 2879–2917

```
2881 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2882 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
2885   Завершает вызов без значения
2887 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2888 Вызывает check(LODLevel)
2889 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
2890 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2891 Если (bAlwaysInWorldSpace && LODLevel->RequiredModule->bUseLocalSpace)
2893   Объявляет — FTransform Mat = Context.GetTransform();
2894   Операция — BEGIN_UPDATE_LOOP
2896   Объявляет — FVector3f& UsedAcceleration = *((FVector3f*)(ParticleBase + CurrentOffset));
2897   Объявляет — FVector3f TransformedUsedAcceleration = (FVector3f)Mat.InverseTransformVector((FVector)UsedAcceleration);
2898   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
2899   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2900   Обновляет Particle.Velocity операцией += с TransformedUsedAcceleration * DeltaTime
2901   Обновляет Particle.BaseVelocity операцией += с TransformedUsedAcceleration * DeltaTime
2903   Операция — END_UPDATE_LOOP
2905 Иначе
2907   Операция — BEGIN_UPDATE_LOOP
2909   Объявляет — FVector3f& UsedAcceleration = *((FVector3f*)(ParticleBase + CurrentOffset));
2910   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
2911   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
2912   Обновляет Particle.Velocity операцией += с UsedAcceleration * DeltaTime
2913   Обновляет Particle.BaseVelocity операцией += с UsedAcceleration * DeltaTime
2915   Операция — END_UPDATE_LOOP
```

<a id="sym-1342469"></a>

## UParticleModuleAcceleration::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2919 · function

```
uint32 UParticleModuleAcceleration::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FVector3f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2919–2923

```
2922 Возвращает sizeof(FVector3f)
```

<a id="sym-1342470"></a>

## UParticleModuleAcceleration::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2926 · function

```
bool UParticleModuleAcceleration::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 2926–2938

```
2928 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
2930   Если (!IsDistributionAllowedOnGPU(Acceleration.Distribution))
2932     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "Acceleration" ).ToString()
2933     Возвращает false
2937 Возвращает true
```

<a id="sym-1342471"></a>

## UParticleModuleAccelerationOverLifetime::UParticleModuleAccelerationOverLifetime

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2945 · function

```
UParticleModuleAccelerationOverLifetime::UParticleModuleAccelerationOverLifetime(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2945–2950

```
2946 Инициализирует — : Super(ObjectInitializer)
2948 Записывает в bSpawnModule значение false
2949 Записывает в bUpdateModule значение true
```

<a id="sym-1342472"></a>

## UParticleModuleAccelerationOverLifetime::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2952 · function

```
void UParticleModuleAccelerationOverLifetime::InitializeDefaults()
```

AST · строки 2952–2958

```
2954 Если (!AccelOverLife.IsCreated())
2956   Записывает в AccelOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionAccelOverLife"))
```

<a id="sym-1342473"></a>

## UParticleModuleAccelerationOverLifetime::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2960 · function

```
void UParticleModuleAccelerationOverLifetime::PostInitProperties()
```

AST · строки 2960–2967

```
2962 Вызывает Super::PostInitProperties()
2963 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2965   Вызывает InitializeDefaults()
```

<a id="sym-1342474"></a>

## UParticleModuleAccelerationOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2970 · function

```
void UParticleModuleAccelerationOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2970–2974

```
2972 Вызывает InitializeDefaults()
2973 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342475"></a>

## UParticleModuleAccelerationOverLifetime::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 2977 · function

```
void UParticleModuleAccelerationOverLifetime::Update(const FUpdateContext & Context)
```

AST · строки 2977–3002

```
2979 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2980 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
2981 Вызывает check(LODLevel)
2982 Если (bAlwaysInWorldSpace && LODLevel->RequiredModule->bUseLocalSpace)
2984   Объявляет — FTransform Mat = Context.GetTransform();
2985   Операция — BEGIN_UPDATE_LOOP
2987   Объявляет — FVector Accel = AccelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2988   Записывает в Accel значение Mat.InverseTransformVector(Accel)
2989   Обновляет Particle.Velocity операцией += с (FVector3f)Accel * DeltaTime
2990   Обновляет Particle.BaseVelocity операцией += с (FVector3f)Accel * DeltaTime
2991   Операция — END_UPDATE_LOOP
2993 Иначе
2995   Операция — BEGIN_UPDATE_LOOP
2997   Объявляет — FVector Accel = AccelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2998   Обновляет Particle.Velocity операцией += с (FVector3f)Accel * DeltaTime
2999   Обновляет Particle.BaseVelocity операцией += с (FVector3f)Accel * DeltaTime
3000   Операция — END_UPDATE_LOOP
```

<a id="sym-1342476"></a>

## UParticleModuleLightBase::UParticleModuleLightBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3008 · function

```
UParticleModuleLightBase::UParticleModuleLightBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3008–3011

```
3009 Инициализирует — : Super(ObjectInitializer)
3010 Пустое тело функции.
```

<a id="sym-1342477"></a>

## UParticleModuleLight::UParticleModuleLight

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3013 · function

```
UParticleModuleLight::UParticleModuleLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3013–3025

```
3014 Инициализирует — : Super(ObjectInitializer)
3016 Записывает в bSpawnModule значение true
3017 Записывает в bUpdateModule значение true
3018 Записывает в bCurvesAsColor значение true
3019 Записывает в bUseInverseSquaredFalloff значение true
3020 Записывает в SpawnFraction значение 1
3021 Записывает в bSupported3DDrawMode значение true
3022 Записывает в b3DDrawMode значение true
3024 Записывает в VolumetricScatteringIntensity значение 0.0f
```

<a id="sym-1342478"></a>

## UParticleModuleLight::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3027 · function

```
void UParticleModuleLight::InitializeDefaults()
```

AST · строки 3027–3053

```
3029 Если (!ColorScaleOverLife.IsCreated())
3031   Записывает в ColorScaleOverLife.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionColorScaleOverLife"))
3034 Если (!BrightnessOverLife.IsCreated())
3036   Записывает в BrightnessOverLife.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionBrightnessOverLife"))
3039 Если (!RadiusScale.IsCreated())
3041   Записывает в RadiusScale.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionRadiusScale"))
3044 Если (!LightExponent.IsCreated())
3046   Записывает в LightExponent.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionLightExponent"))
3049 Если (!bHighQualityLights)
3051   Записывает в bShadowCastingLights значение false
```

<a id="sym-1342479"></a>

## UParticleModuleLight::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3055 · function

```
void UParticleModuleLight::PostInitProperties()
```

AST · строки 3055–3063

```
3057 Вызывает Super::PostInitProperties()
3059 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
3061   Вызывает InitializeDefaults()
```

<a id="sym-1342480"></a>

## UParticleModuleLight::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3066 · function

```
void UParticleModuleLight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3066–3070

```
3068 Вызывает InitializeDefaults()
3069 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342481"></a>

## UParticleModuleLight::CanTickInAnyThread

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3073 · function

```
bool UParticleModuleLight::CanTickInAnyThread()
```

AST · строки 3073–3076

```
3075 Возвращает !bHighQualityLights && BrightnessOverLife.OkForParallel() && ColorScaleOverLife.OkForParallel() && RadiusScale.OkForParallel() && LightExponent.OkForParallel()
```

<a id="sym-1342482"></a>

## UParticleModuleLight::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3092 · function

```
void UParticleModuleLight::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 3092–3117

```
3094 Объявляет — int32 ParticleLightQuality = CVarParticleLightQuality.GetValueOnAnyThread();
3095 Если (ParticleLightQuality > 0)
3097   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3098   Операция — SPAWN_INIT
3099   Вызывает PARTICLE_ELEMENT(FLightParticlePayload, LightData)
3100   Объявляет — const float Brightness = BrightnessOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData(), InRandomStream);
3101   Записывает в LightData.ColorScale значение (FVector3f)ColorScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData(), 0, InRandomStream) * Brightness
3102   Записывает в LightData.RadiusScale значение RadiusScale.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream)
3104   Записывает в LightData.LightExponent значение bUseInverseSquaredFalloff ? 0 : LightExponent.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream)
3105   Записывает в LightData.InverseExposureBlend значение bOverrideInverseExposureBlend ? InverseExposureBlend : CVarParticleDefaultLightInverseExposureBlend.GetValueOnAnyThread()
3106   Объявляет — const float RandomNumber = InRandomStream->GetFraction();
3107   Записывает в LightData.bValid значение RandomNumber < SpawnFraction
3108   Записывает в LightData.bAffectsTranslucency значение bAffectsTranslucency
3109   Записывает в LightData.bHighQuality значение bHighQualityLights
3110   Записывает в LightData.LightId значение 0
3112   Если (bHighQualityLights && ParticleLightQuality > 1 && LightData.bValid)
3114     Записывает в LightData.LightId значение SpawnHQLight(LightData, Particle, Owner)
```

<a id="sym-1342483"></a>

## UParticleModuleLight::SpawnHQLight

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3119 · function

```
uint64 UParticleModuleLight::SpawnHQLight(const FLightParticlePayload & Payload,const FBaseParticle & Particle,FParticleEmitterInstance * Owner)
```

AST · строки 3119–3169

```
3121 Объявляет — uint64 LightId = 0;
3122 Если (!Owner)
3124   Возвращает 0
3126 Объявляет — UParticleSystemComponent* ParticleSystem = Owner->Component.AsComponent();
3127 Если (!ParticleSystem)
3129   Возвращает 0
3131 Объявляет — AActor* HQLightContainer = ParticleSystem->GetOwner();
3132 Если (!HQLightContainer || HQLightContainer->IsPendingKillPending())
3134   Возвращает 0
3138 Объявляет — UPointLightComponent* PointLightComponent = NewObject<UPointLightComponent>(HQLightContainer, NAME_None, RF_Transient);
3139 Если (PointLightComponent)
3141   Записывает в LightId значение (uint64)PointLightComponent
3143   Объявляет — USceneComponent* RootComponent = HQLightContainer->GetRootComponent();
3144   Объявляет — USceneComponent* AttachParent = ParticleSystem->GetAttachParent();
3145   Если (AttachParent)
3147     Вызывает PointLightComponent->SetupAttachment(AttachParent, ParticleSystem->GetAttachSocketName())
3149   Иначе
3149     Если (RootComponent)
3151       Вызывает PointLightComponent->SetupAttachment(RootComponent)
3153   Записывает в PointLightComponent->CreationMethod значение ParticleSystem->CreationMethod
3154   Записывает в PointLightComponent->LightingChannels значение LightingChannels
3155   Записывает в PointLightComponent->bUseInverseSquaredFalloff значение bUseInverseSquaredFalloff
3156   Записывает в PointLightComponent->bAffectTranslucentLighting значение bAffectsTranslucency
3157   Записывает в PointLightComponent->VolumetricScatteringIntensity значение VolumetricScatteringIntensity
3158   Вызывает PointLightComponent->SetCastShadows(bShadowCastingLights)
3160   Вызывает PointLightComponent->RegisterComponent()
3161   Вызывает Owner->HighQualityLights.Add(PointLightComponent)
3163   Объявляет — int32 ScreenAlignment;
3164   Объявляет — FVector ComponentScale;
3165   Вызывает Owner->GetScreenAlignmentAndScale(ScreenAlignment, ComponentScale)
3166   Вызывает UpdateHQLight(PointLightComponent, Payload, Particle, ScreenAlignment, ComponentScale, Owner->UseLocalSpace(), nullptr, false)
3168 Возвращает LightId
```

<a id="sym-1342484"></a>

## UParticleModuleLight::UpdateHQLight

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3171 · function

```
void UParticleModuleLight::UpdateHQLight(UPointLightComponent * PointLightComponent,const FLightParticlePayload & Payload,const FBaseParticle & Particle,int32 ScreenAlignment,FVector ComponentScale,bool bLocalSpace,FSceneInterface * OwnerScene,bool bDoRTUpdate)
```

AST · строки 3171–3226

```
3173 Если (bLocalSpace)
3175   Вызывает PointLightComponent->SetRelativeLocation(Particle.Location)
3177 Иначе
3179   Вызывает PointLightComponent->SetWorldLocation(Particle.Location)
3182 Объявляет — FLinearColor DesiredFinalColor = FLinearColor(FVector3f(Particle.Color) * Particle.Color.A * Payload.ColorScale);
3183 Если (bUseInverseSquaredFalloff)
3186   Вызывает ensure(PointLightComponent->IntensityUnits == ELightUnits::Unitless)
3190   Объявляет — static const float ShaderUnitConversion = UPointLightComponent::GetUnitsConversionFactor(ELightUnits::Candelas, ELightUnits::Unitless) / (100.f * 100.f);
3191   Обновляет DesiredFinalColor операцией *= с ShaderUnitConversion
3196 Объявляет — FVector3f AdjustedColor(DesiredFinalColor.R, DesiredFinalColor.G, DesiredFinalColor.B);
3197 Объявляет — float Intensity = AdjustedColor.Size();
3198 Вызывает AdjustedColor.Normalize()
3201 Объявляет — FVector2D Size;
3202 Записывает в Size.X значение FMath::Abs(Particle.Size.X * ComponentScale.X)
3203 Записывает в Size.Y значение FMath::Abs(Particle.Size.Y * ComponentScale.Y)
3204 Если (ScreenAlignment == PSA_Square || ScreenAlignment == PSA_FacingCameraPosition || ScreenAlignment == PSA_FacingCameraDistanceBlend)
3206   Записывает в Size.Y значение Size.X
3208 Объявляет — float Radius = Payload.RadiusScale * (Size.X + Size.X) * 0.5f;
3211 Объявляет — FColor NormalizedColor;
3212 Записывает в NormalizedColor.R значение (uint8)FMath::Min(AdjustedColor.X * 255.0f, 255.0f)
3213 Записывает в NormalizedColor.G значение (uint8)FMath::Min(AdjustedColor.Y * 255.0f, 255.0f)
3214 Записывает в NormalizedColor.B значение (uint8)FMath::Min(AdjustedColor.Z * 255.0f, 255.0f)
3215 Вызывает PointLightComponent->SetIntensity(Intensity)
3216 Вызывает PointLightComponent->SetLightColor(NormalizedColor)
3217 Вызывает PointLightComponent->SetAttenuationRadius(Radius)
3218 Вызывает PointLightComponent->SetLightFalloffExponent(Payload.LightExponent)
3219 Вызывает PointLightComponent->SetInverseExposureBlend(Payload.InverseExposureBlend)
3221 Если (OwnerScene && bDoRTUpdate)
3223   Вызывает OwnerScene->UpdateLightTransform(PointLightComponent)
3224   Вызывает OwnerScene->UpdateLightColorAndBrightness(PointLightComponent)
```

<a id="sym-1342485"></a>

## UParticleModuleLight::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3228 · function

```
void UParticleModuleLight::Spawn(const FSpawnContext & Context)
```

AST · строки 3228–3231

```
3230 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342486"></a>

## UParticleModuleLight::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3233 · function

```
void UParticleModuleLight::Update(const FUpdateContext & Context)
```

AST · строки 3233–3286

```
3235 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3236 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
3239   Завершает вызов без значения
3242 Объявляет — FSceneInterface* OwnerScene = Owner->Component.GetScene();
3242 Операция — ;
3244 Объявляет — TSet<uint64> ActiveLights;
3245 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
3246 Вызывает check(LODLevel)
3247 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
3248 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
3249 Объявляет — const bool bUseLocalSpace = Owner->UseLocalSpace();
3250 Объявляет — int32 ScreenAlignment;
3251 Объявляет — FVector ComponentScale;
3252 Вызывает Owner->GetScreenAlignmentAndScale(ScreenAlignment, ComponentScale)
3254 Операция — BEGIN_UPDATE_LOOP
3256 Вызывает PARTICLE_ELEMENT(FLightParticlePayload, Data)
3257 Объявляет — const float Brightness = BrightnessOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
3258 Записывает в Data.ColorScale значение (FVector3f)ColorScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * Brightness
3260 Если (bHighQualityLights && (Data.LightId != 0))
3262   Вызывает ActiveLights.Add(Data.LightId)
3265   Объявляет — UPointLightComponent* PointLightComponent = (UPointLightComponent*)Data.LightId;
3266   Вызывает UpdateHQLight(PointLightComponent, Data, Particle, ScreenAlignment, ComponentScale, bUseLocalSpace, OwnerScene, true)
3269 Операция — END_UPDATE_LOOP
3272 Если (bHighQualityLights)
3274   Цикл — for (int32 i = 0; i < Owner->HighQualityLights.Num(); ++i)
3276     Объявляет — UPointLightComponent* PointLightComponent = Owner->HighQualityLights[i];
3277     Если (PointLightComponent && !ActiveLights.Contains((uint64)PointLightComponent))
3279       Вызывает PointLightComponent->Modify()
3280       Вызывает PointLightComponent->DestroyComponent(false)
3281       Вызывает Owner->HighQualityLights.RemoveAtSwap(i)
3282       Операция — --i
```

<a id="sym-1342487"></a>

## UParticleModuleLight::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3288 · function

```
uint32 UParticleModuleLight::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FLightParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3288–3291

```
3290 Возвращает sizeof(FLightParticlePayload)
```

<a id="sym-1342488"></a>

## UParticleModuleLight::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3293 · function

```
void UParticleModuleLight::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 3293–3323

```
3295 Объявляет — UDistributionVectorConstant* ColorScaleDist = Cast<UDistributionVectorConstant>(ColorScaleOverLife.Distribution);
3296 Если (ColorScaleDist)
3298   Записывает в ColorScaleDist->Constant значение FVector(1, 1, 1)
3299   Записывает в ColorScaleDist->bIsDirty значение true
3302 Объявляет — UDistributionFloatConstant* BrightnessDist = Cast<UDistributionFloatConstant>(BrightnessOverLife.Distribution);
3303 Если (BrightnessDist)
3305   Записывает в BrightnessDist->Constant значение 32.0f
3306   Записывает в BrightnessDist->bIsDirty значение true
3310 Объявляет — UDistributionFloatConstant* RadiusScaleDist = Cast<UDistributionFloatConstant>(RadiusScale.Distribution);
3311 Если (RadiusScaleDist)
3313   Записывает в RadiusScaleDist->Constant значение 15.0f
3314   Записывает в RadiusScaleDist->bIsDirty значение true
3317 Объявляет — UDistributionFloatConstant* LightExponentDist = Cast<UDistributionFloatConstant>(LightExponent.Distribution);
3318 Если (LightExponentDist)
3320   Записывает в LightExponentDist->Constant значение 16.0f
3321   Записывает в LightExponentDist->bIsDirty значение true
```

<a id="sym-1342489"></a>

## UParticleModuleLight::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3325 · function

```
void UParticleModuleLight::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 3325–3368

```
3327 Ветка препроцессора — #if WITH_EDITOR
3328   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3329   Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
3332     Завершает вызов без значения
3335   Если (bPreviewLightRadius)
3337     Вызывает check(IsInGameThread())
3338     Объявляет — int32 Offset = 0;
3339     Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
3340     Объявляет — const bool bLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
3341     Объявляет — const FVector Scale = Context.GetTransform().GetScale3D();
3342     Объявляет — const FMatrix LocalToWorld = Owner->EmitterToSimulation * Owner->SimulationToWorld;
3343     Вызывает check(LODLevel)
3345     Объявляет — const uint8* ParticleData = Owner->ParticleData;
3346     Объявляет — const uint16* ParticleIndices = Owner->ParticleIndices;
3348     Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
3350     Цикл — for (int32 i = 0; i < Owner->ActiveParticles; i++)
3352       Вызывает DECLARE_PARTICLE_CONST(Particle, ParticleData + Owner->ParticleStride * ParticleIndices[i])
3354       Объявляет — const FLightParticlePayload* LightPayload = (const FLightParticlePayload*)(((const uint8*)&Particle) + Owner->LightDataOffset);
3356       Если (LightPayload->bValid)
3358         Объявляет — const FVector LightPosition = bLocalSpace ? FVector(LocalToWorld.TransformPosition(Particle.Location)) : FVector(Particle.Location);
3359         Объявляет — const FVector Size = Scale * (FVector)Particle.Size;
3360         Объявляет — const float LightRadius = LightPayload->RadiusScale * (Size.X + Size.Y) / 2.0f;
3362         Вызывает DrawWireSphere(PDI, LightPosition, FColor::White, LightRadius, 18, SDPG_World)
```

<a id="sym-1342490"></a>

## UParticleModuleLight_Seeded::UParticleModuleLight_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3370 · function

```
UParticleModuleLight_Seeded::UParticleModuleLight_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3370–3376

```
3371 Инициализирует — : Super(ObjectInitializer)
3373 Записывает в bSpawnModule значение true
3374 Записывает в bSupportsRandomSeed значение true
3375 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342491"></a>

## UParticleModuleLight_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3378 · function

```
void UParticleModuleLight_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 3378–3385

```
3380 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
3382   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
3383   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342492"></a>

## UParticleModuleTypeDataBase::UParticleModuleTypeDataBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3390 · function

```
UParticleModuleTypeDataBase::UParticleModuleTypeDataBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3390–3395

```
3391 Инициализирует — : Super(ObjectInitializer)
3393 Записывает в bSpawnModule значение false
3394 Записывает в bUpdateModule значение false
```

<a id="sym-1342493"></a>

## UParticleModuleTypeDataBase::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3397 · function

```
FParticleEmitterInstance * UParticleModuleTypeDataBase::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 3397–3400

```
3399 Возвращает NULL
```

<a id="sym-1342494"></a>

## UParticleModuleTypeDataMesh::GetCurrentDetailMode

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3412 · function

```
int32 UParticleModuleTypeDataMesh::GetCurrentDetailMode()
```

AST · строки 3412–3415

```
3414 Возвращает GetCachedScalabilityCVars().DetailMode
```

<a id="sym-1342495"></a>

## UParticleModuleTypeDataMesh::GetMeshParticleMotionBlurMinDetailMode

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3417 · function

```
int32 UParticleModuleTypeDataMesh::GetMeshParticleMotionBlurMinDetailMode()
```

Возвращает результат CVarMinDetailModeForMeshParticleMotionBlur.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3417–3420

```
3419 Возвращает CVarMinDetailModeForMeshParticleMotionBlur.GetValueOnAnyThread()
```

<a id="sym-1342496"></a>

## UParticleModuleTypeDataMesh::UParticleModuleTypeDataMesh

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3422 · function

```
UParticleModuleTypeDataMesh::UParticleModuleTypeDataMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3422–3434

```
3423 Инициализирует — : Super(ObjectInitializer)
3425 Записывает в CastShadows значение false
3426 Записывает в DoCollisions значение false
3427 Записывает в MeshAlignment значение PSMA_MeshFaceCameraWithRoll
3428 Записывает в AxisLockOption значение EPAL_NONE
3429 Записывает в CameraFacingUpAxisOption_DEPRECATED значение CameraFacing_NoneUP
3430 Записывает в CameraFacingOption значение XAxisFacing_NoUp
3431 Записывает в bCollisionsConsiderPartilceSize значение true
3432 Записывает в bUseStaticMeshLODs значение true
3433 Записывает в LODSizeScale значение 1.0f
```

<a id="sym-1342497"></a>

## UParticleModuleTypeDataMesh::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3436 · function

```
FParticleEmitterInstance * UParticleModuleTypeDataMesh::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 3436–3454

```
3438 Вызывает SetToSensibleDefaults(InEmitterParent)
3439 Объявляет — FParticleEmitterInstance* Instance = new FParticleMeshEmitterInstance(InComponent);
3440 Вызывает check(Instance)
3442 Вызывает Instance->InitParameters(InEmitterParent)
3444 Вызывает CreateDistribution()
3446 Ветка препроцессора — #if WITH_EDITOR
3447   Если (GIsEditor && (Mesh != nullptr))
3449     Вызывает Mesh->GetOnMeshChanged().AddUObject(this, &UParticleModuleTypeDataMesh::OnMeshChanged)
3453 Возвращает Instance
```

<a id="sym-1342498"></a>

## UParticleModuleTypeDataMesh::GetVertexFactoryType

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3456 · function

```
const FVertexFactoryType * UParticleModuleTypeDataMesh::GetVertexFactoryType() const
```

Применяет унарный оператор & к FMeshParticleVertexFactory::StaticType и возвращает результат.

AST · строки 3456–3459

```
3458 Возвращает &FMeshParticleVertexFactory::StaticType
```

<a id="sym-1342499"></a>

## InitMeshParticleVertexFactoryComponents

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3461 · prototype

```
void InitMeshParticleVertexFactoryComponents(FMeshParticleVertexFactory * InVertexFactory,const FStaticMeshLODResources & LODResources,FMeshParticleVertexFactory::FDataType & Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1342500"></a>

## UParticleModuleTypeDataMesh::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3463 · function

```
void UParticleModuleTypeDataMesh::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

AST · строки 3463–3485

```
3465 Если (Mesh != nullptr)
3467   Объявляет — FStaticMeshRenderData* RenderData = Mesh->GetRenderData();
3469   Объявляет — int32 MeshLODIdx = Mesh->GetMinLODIdx();
3470   Если (RenderData->LODResources.IsValidIndex(MeshLODIdx))
3472     Объявляет — bool bUsesDynamicParameter = (Emitter->DynamicParameterDataOffset > 0);
3473     Объявляет — int32 DynamicVertexStride = sizeof(FMeshParticleInstanceVertex);
3474     Объявляет — int32 DynamicParameterVertexStride = bUsesDynamicParameter ? sizeof(FMeshParticleInstanceVertexDynamicParameter) : 0;
3476     Объявляет — FVertexDeclarationElementList Elements;
3477     Объявляет — FMeshParticleVertexFactory::FDataType Data;
3478     Вызывает InitMeshParticleVertexFactoryComponents(nullptr, RenderData->LODResources[MeshLODIdx], Data)
3479     Вызывает FMeshParticleVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, DynamicVertexStride, DynamicParameterVertexStride, Data, Elements)
3480     Объявляет — const FVertexFactoryType* VFType = &FMeshParticleVertexFactory::StaticType;
3481     Записывает в OutParams.PrimitiveType значение GetPrimitiveType()
3482     Вызывает OutParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(VFType, Elements))
```

<a id="sym-1342501"></a>

## UParticleModuleTypeDataMesh::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3487 · function

```
void UParticleModuleTypeDataMesh::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 3487–3493

```
3489 Если ((Mesh == NULL) && GIsEditor )
3491   Записывает в Mesh значение (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(),NULL,TEXT("/Engine/EngineMeshes/ParticleCube.ParticleCube"),NULL,LOAD_None,NULL)
```

<a id="sym-1342502"></a>

## UParticleModuleTypeDataMesh::Serialize

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3495 · function

```
void UParticleModuleTypeDataMesh::Serialize(FArchive & Ar)
```

AST · строки 3495–3511

```
3497 Вызывает Super::Serialize(Ar)
3498 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_MESH_EMITTER_INITIAL_ORIENTATION_DISTRIBUTION)
3500   Объявляет — FVector oldOrient(0.0f, 0.0f, 0.0f);
3501   Вызывает CreateDistribution()
3502   Объявляет — UDistributionVectorUniform* RPYDistribution = Cast<UDistributionVectorUniform>(RollPitchYawRange.Distribution);
3503   Записывает в RPYDistribution->Min значение oldOrient
3504   Записывает в RPYDistribution->Max значение oldOrient
3505   Записывает в RPYDistribution->bIsDirty значение true
3507 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_MESH_PARTICLE_COLLISIONS_CONSIDER_PARTICLE_SIZE)
3509   Записывает в bCollisionsConsiderPartilceSize значение false
```

<a id="sym-1342503"></a>

## UParticleModuleTypeDataMesh::CreateDistribution

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3513 · function

```
void UParticleModuleTypeDataMesh::CreateDistribution()
```

AST · строки 3513–3519

```
3515 Если (!RollPitchYawRange.IsCreated())
3517   Записывает в RollPitchYawRange.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionRollPitchYaw"))
```

<a id="sym-1342504"></a>

## UParticleModuleTypeDataMesh::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3522 · function

```
void UParticleModuleTypeDataMesh::PostLoad()
```

AST · строки 3522–3536

```
3524 Вызывает Super::PostLoad()
3526 Если (Mesh != nullptr)
3528   Вызывает Mesh->ConditionalPostLoad()
3529   Ветка препроцессора — #if WITH_EDITOR
3530     Если ( GIsEditor )
3532       Вызывает Mesh->GetOnMeshChanged().AddUObject(this, &UParticleModuleTypeDataMesh::OnMeshChanged)
```

<a id="sym-1342505"></a>

## UParticleModuleTypeDataMesh::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3538 · function

```
bool UParticleModuleTypeDataMesh::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3538–3541

```
3540 Возвращает false
```

<a id="sym-1342506"></a>

## UParticleModuleTypeDataMesh::OnMeshChanged

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3544 · function

```
void UParticleModuleTypeDataMesh::OnMeshChanged()
```

AST · строки 3544–3565

```
3546 Объявляет — UObject* OuterObj = GetOuter();
3547 Вызывает check(OuterObj)
3548 Объявляет — UParticleLODLevel* LODLevel = Cast<UParticleLODLevel>(OuterObj);
3549 Если (LODLevel)
3552   Вызывает UE_LOGF(LogParticles, Warning, "UParticleModuleTypeDataMesh has an incorrect outer... run FixupEmitters on package %ls", *(OuterObj->GetOutermost()->GetPathName()))
3554   Записывает в OuterObj значение LODLevel->GetOuter()
3555   Объявляет — UParticleEmitter* Emitter = Cast<UParticleEmitter>(OuterObj);
3556   Вызывает check(Emitter)
3557   Записывает в OuterObj значение Emitter->GetOuter()
3560 Объявляет — FProperty* MeshProperty = FindFProperty<FProperty>(UParticleModuleTypeDataMesh::StaticClass(), FName("Mesh"));
3561 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MeshProperty);
3563 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(OuterObj);
3564 Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342507"></a>

## UParticleModuleTypeDataMesh::PreEditChange

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3567 · function

```
void UParticleModuleTypeDataMesh::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 3567–3577

```
3569 Вызывает Super::PreEditChange(PropertyThatWillChange)
3570 Если ( (PropertyThatWillChange != nullptr) && (PropertyThatWillChange->GetFName() == FName("Mesh")) )
3572   Если ( GIsEditor && (Mesh != nullptr) )
3574     Вызывает Mesh->GetOnMeshChanged().RemoveAll(this)
```

<a id="sym-1342508"></a>

## UParticleModuleTypeDataMesh::BeginDestroy

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3579 · function

```
void UParticleModuleTypeDataMesh::BeginDestroy()
```

AST · строки 3579–3586

```
3581 Вызывает Super::BeginDestroy()
3582 Если (GIsEditor && (Mesh != nullptr))
3584   Вызывает Mesh->GetOnMeshChanged().RemoveAll(this)
```

<a id="sym-1342509"></a>

## UParticleModuleTypeDataMesh::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3588 · function

```
void UParticleModuleTypeDataMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3588–3603

```
3590 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
3591 Если (PropertyThatChanged)
3593   Если (PropertyThatChanged->GetFName() == FName("Mesh"))
3595     Вызывает OnMeshChanged()
3597   Если (GIsEditor && (Mesh != nullptr))
3599     Вызывает Mesh->GetOnMeshChanged().AddUObject(this, &UParticleModuleTypeDataMesh::OnMeshChanged)
3602 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342510"></a>

## UParticleModuleKillBase::UParticleModuleKillBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3606 · function

```
UParticleModuleKillBase::UParticleModuleKillBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3606–3609

```
3607 Инициализирует — : Super(ObjectInitializer)
3608 Пустое тело функции.
```

<a id="sym-1342511"></a>

## UParticleModuleKillBox::UParticleModuleKillBox

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3614 · function

```
UParticleModuleKillBox::UParticleModuleKillBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3614–3620

```
3615 Инициализирует — : Super(ObjectInitializer)
3617 Записывает в bUpdateModule значение true
3618 Записывает в bSupported3DDrawMode значение true
3619 Записывает в bAxisAlignedAndFixedSize значение true
```

<a id="sym-1342512"></a>

## UParticleModuleKillBox::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3622 · function

```
void UParticleModuleKillBox::InitializeDefaults()
```

AST · строки 3622–3633

```
3624 Если (!LowerLeftCorner.IsCreated())
3626   Записывает в LowerLeftCorner.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionLowerLeftCorner"))
3629 Если (!UpperRightCorner.IsCreated())
3631   Записывает в UpperRightCorner.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionUpperRightCorner"))
```

<a id="sym-1342513"></a>

## UParticleModuleKillBox::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3635 · function

```
void UParticleModuleKillBox::PostInitProperties()
```

AST · строки 3635–3642

```
3637 Вызывает Super::PostInitProperties()
3638 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
3640   Вызывает InitializeDefaults()
```

<a id="sym-1342514"></a>

## UParticleModuleKillBox::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3645 · function

```
void UParticleModuleKillBox::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3645–3649

```
3647 Вызывает InitializeDefaults()
3648 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342515"></a>

## UParticleModuleKillBox::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3658 · function

```
void UParticleModuleKillBox::Update(const FUpdateContext & Context)
```

AST · строки 3658–3701

```
3660 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3661 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
3663 Объявляет — FVector LL = LowerLeftCorner.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3664 Объявляет — FVector UR = UpperRightCorner.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3665 Объявляет — FVector CheckLL = LL.ComponentMin(UR);
3666 Объявляет — FVector CheckUR = UR.ComponentMax(LL);
3667 Если (bAbsolute == false)
3669   Обновляет CheckLL операцией += с Context.GetTransform().GetLocation()
3670   Обновляет CheckUR операцией += с Context.GetTransform().GetLocation()
3672 Объявляет — FBox CheckBox = FBox(CheckLL, CheckUR);
3674 Операция — BEGIN_UPDATE_LOOP
3676 Объявляет — FVector Position = Particle.Location + Owner->PositionOffsetThisTick;
3678 Если (LODLevel->RequiredModule->bUseLocalSpace)
3680   Записывает в Position значение Context.GetTransform().TransformVector(Position)
3682 Иначе
3682   Если ((bAxisAlignedAndFixedSize == false) && (bAbsolute == false))
3684     Записывает в Position значение Context.GetTransform().InverseTransformPosition(Position) + Context.GetTransform().GetLocation()
3688 Объявляет — bool bIsInside = CheckBox.IsInside(Position);
3694 Если (bKillInside == bIsInside)
3697   Вызывает Owner->KillParticle(i)
3700 Операция — END_UPDATE_LOOP
```

<a id="sym-1342516"></a>

## UParticleModuleKillBox::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3703 · function

```
void UParticleModuleKillBox::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 3703–3764

```
3705 Ветка препроцессора — #if WITH_EDITOR
3706   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3707   Объявляет — FVector CheckLL = LowerLeftCorner.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3708   Объявляет — FVector CheckUR = UpperRightCorner.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3710   Объявляет — TArray<FVector> KillboxVerts;
3711   Если (bAxisAlignedAndFixedSize == false)
3713     Вызывает KillboxVerts.AddUninitialized(8)
3714     Вызывает KillboxVerts[0].Set(CheckLL.X, CheckLL.Y, CheckLL.Z)
3715     Вызывает KillboxVerts[1].Set(CheckLL.X, CheckUR.Y, CheckLL.Z)
3716     Вызывает KillboxVerts[2].Set(CheckUR.X, CheckUR.Y, CheckLL.Z)
3717     Вызывает KillboxVerts[3].Set(CheckUR.X, CheckLL.Y, CheckLL.Z)
3718     Вызывает KillboxVerts[4].Set(CheckLL.X, CheckLL.Y, CheckUR.Z)
3719     Вызывает KillboxVerts[5].Set(CheckLL.X, CheckUR.Y, CheckUR.Z)
3720     Вызывает KillboxVerts[6].Set(CheckUR.X, CheckUR.Y, CheckUR.Z)
3721     Вызывает KillboxVerts[7].Set(CheckUR.X, CheckLL.Y, CheckUR.Z)
3724   Если (bAbsolute == false)
3726     Если (bAxisAlignedAndFixedSize == false)
3728       Цикл — for (int32 i = 0; i < 8; ++i)
3730         Записывает в KillboxVerts[i] значение Context.GetTransform().TransformPosition(KillboxVerts[i])
3733     Иначе
3735       Обновляет CheckLL операцией += с Context.GetTransform().GetLocation()
3736       Обновляет CheckUR операцией += с Context.GetTransform().GetLocation()
3740   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
3742   Если (bAxisAlignedAndFixedSize == false)
3744     Вызывает PDI->DrawLine(KillboxVerts[0], KillboxVerts[1], ModuleEditorColor, SDPG_World)
3745     Вызывает PDI->DrawLine(KillboxVerts[1], KillboxVerts[2], ModuleEditorColor, SDPG_World)
3746     Вызывает PDI->DrawLine(KillboxVerts[2], KillboxVerts[3], ModuleEditorColor, SDPG_World)
3747     Вызывает PDI->DrawLine(KillboxVerts[3], KillboxVerts[0], ModuleEditorColor, SDPG_World)
3748     Вызывает PDI->DrawLine(KillboxVerts[4], KillboxVerts[5], ModuleEditorColor, SDPG_World)
3749     Вызывает PDI->DrawLine(KillboxVerts[5], KillboxVerts[6], ModuleEditorColor, SDPG_World)
3750     Вызывает PDI->DrawLine(KillboxVerts[6], KillboxVerts[7], ModuleEditorColor, SDPG_World)
3751     Вызывает PDI->DrawLine(KillboxVerts[7], KillboxVerts[4], ModuleEditorColor, SDPG_World)
3752     Вызывает PDI->DrawLine(KillboxVerts[0], KillboxVerts[4], ModuleEditorColor, SDPG_World)
3753     Вызывает PDI->DrawLine(KillboxVerts[1], KillboxVerts[5], ModuleEditorColor, SDPG_World)
3754     Вызывает PDI->DrawLine(KillboxVerts[2], KillboxVerts[6], ModuleEditorColor, SDPG_World)
3755     Вызывает PDI->DrawLine(KillboxVerts[3], KillboxVerts[7], ModuleEditorColor, SDPG_World)
3757   Иначе
3759     Объявляет — FBox CheckBox = FBox(CheckLL, CheckUR);
3761     Вызывает DrawWireBox(PDI, CheckBox, ModuleEditorColor, SDPG_World)
```

<a id="sym-1342517"></a>

## UParticleModuleKillHeight::UParticleModuleKillHeight

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3769 · function

```
UParticleModuleKillHeight::UParticleModuleKillHeight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3769–3774

```
3770 Инициализирует — : Super(ObjectInitializer)
3772 Записывает в bUpdateModule значение true
3773 Записывает в bSupported3DDrawMode значение true
```

<a id="sym-1342518"></a>

## UParticleModuleKillHeight::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3776 · function

```
void UParticleModuleKillHeight::InitializeDefaults()
```

AST · строки 3776–3782

```
3778 Если (!Height.IsCreated())
3780   Записывает в Height.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionHeight"))
```

<a id="sym-1342519"></a>

## UParticleModuleKillHeight::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3784 · function

```
void UParticleModuleKillHeight::PostInitProperties()
```

AST · строки 3784–3791

```
3786 Вызывает Super::PostInitProperties()
3787 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
3789   Вызывает InitializeDefaults()
```

<a id="sym-1342520"></a>

## UParticleModuleKillHeight::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3794 · function

```
void UParticleModuleKillHeight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3794–3798

```
3796 Вызывает InitializeDefaults()
3797 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342521"></a>

## UParticleModuleKillHeight::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3805 · function

```
void UParticleModuleKillHeight::Update(const FUpdateContext & Context)
```

AST · строки 3805–3843

```
3807 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3808 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
3810 Объявляет — float CheckHeight = Height.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3811 Если (bApplyPSysScale == true)
3813   Объявляет — FVector OwnerScale = Context.GetTransform().GetScale3D();
3814   Обновляет CheckHeight операцией *= с OwnerScale.Z
3817 Если (bAbsolute == false)
3819   Обновляет CheckHeight операцией += с Context.GetTransform().GetLocation().Z
3822 Операция — BEGIN_UPDATE_LOOP
3824 Объявляет — FVector Position = Particle.Location;
3826 Если (LODLevel->RequiredModule->bUseLocalSpace)
3828   Записывает в Position значение Context.GetTransform().TransformVector(Position)
3831 Если ((bFloor == true) && (Position.Z < CheckHeight))
3834   Вызывает Owner->KillParticle(i)
3836 Иначе
3836   Если ((bFloor == false) && (Position.Z > CheckHeight))
3839     Вызывает Owner->KillParticle(i)
3842 Операция — END_UPDATE_LOOP
```

<a id="sym-1342522"></a>

## UParticleModuleKillHeight::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3845 · function

```
void UParticleModuleKillHeight::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 3845–3880

```
3847 Ветка препроцессора — #if WITH_EDITOR
3848   Объявляет — FVector OwnerPosition(0.0f);
3849   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3851   Записывает в OwnerPosition значение Context.GetTransform().GetLocation()
3853   Объявляет — float CheckHeight = Height.GetValue(Owner->EmitterTime, Context.GetDistributionData());
3854   Объявляет — float ScaleValue = 1.0f;
3855   Если (bApplyPSysScale == true)
3857     Объявляет — FVector OwnerScale = Context.GetTransform().GetScale3D();
3858     Записывает в ScaleValue значение OwnerScale.Z
3860   Обновляет CheckHeight операцией *= с ScaleValue
3861   Если (bAbsolute == false)
3863     Обновляет CheckHeight операцией += с OwnerPosition.Z
3866   Объявляет — float Offset = 100.0f * ScaleValue;
3867   Объявляет — FVector Pt1 = FVector(OwnerPosition.X - Offset, OwnerPosition.Y - Offset, CheckHeight);
3868   Объявляет — FVector Pt2 = FVector(OwnerPosition.X + Offset, OwnerPosition.Y - Offset, CheckHeight);
3869   Объявляет — FVector Pt3 = FVector(OwnerPosition.X - Offset, OwnerPosition.Y + Offset, CheckHeight);
3870   Объявляет — FVector Pt4 = FVector(OwnerPosition.X + Offset, OwnerPosition.Y + Offset, CheckHeight);
3872   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
3874   Вызывает PDI->DrawLine(Pt1, Pt2, ModuleEditorColor, SDPG_World)
3875   Вызывает PDI->DrawLine(Pt1, Pt3, ModuleEditorColor, SDPG_World)
3876   Вызывает PDI->DrawLine(Pt2, Pt4, ModuleEditorColor, SDPG_World)
3877   Вызывает PDI->DrawLine(Pt3, Pt4, ModuleEditorColor, SDPG_World)
```

<a id="sym-1342523"></a>

## UParticleModuleLifetimeBase::UParticleModuleLifetimeBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3888 · function

```
UParticleModuleLifetimeBase::UParticleModuleLifetimeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3888–3891

```
3889 Инициализирует — : Super(ObjectInitializer)
3890 Пустое тело функции.
```

<a id="sym-1342524"></a>

## UParticleModuleLifetime::UParticleModuleLifetime

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3896 · function

```
UParticleModuleLifetime::UParticleModuleLifetime(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3896–3900

```
3897 Инициализирует — : Super(ObjectInitializer)
3899 Записывает в bSpawnModule значение true
```

<a id="sym-1342525"></a>

## UParticleModuleLifetime::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3902 · function

```
void UParticleModuleLifetime::InitializeDefaults()
```

AST · строки 3902–3908

```
3904 Если (!Lifetime.IsCreated())
3906   Записывает в Lifetime.Distribution значение NewObject<UDistributionFloatUniform>(this, TEXT("DistributionLifetime"))
```

<a id="sym-1342526"></a>

## UParticleModuleLifetime::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3910 · function

```
void UParticleModuleLifetime::PostInitProperties()
```

AST · строки 3910–3917

```
3912 Вызывает Super::PostInitProperties()
3913 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
3915   Вызывает InitializeDefaults()
```

<a id="sym-1342527"></a>

## UParticleModuleLifetime::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3919 · function

```
void UParticleModuleLifetime::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 3919–3929

```
3921 Объявляет — float MinLifetime;
3922 Объявляет — float MaxLifetime;
3925 Вызывает Lifetime.GetValue()
3926 Вызывает Lifetime.GetOutRange( MinLifetime, MaxLifetime )
3927 Записывает в EmitterInfo.MaxLifetime значение MaxLifetime
3928 Вызывает EmitterInfo.SpawnModules.Add( this )
```

<a id="sym-1342528"></a>

## UParticleModuleLifetime::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3931 · function

```
void UParticleModuleLifetime::Spawn(const FSpawnContext & Context)
```

AST · строки 3931–3934

```
3933 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342529"></a>

## UParticleModuleLifetime::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3936 · function

```
void UParticleModuleLifetime::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 3936–3956

```
3938 Операция — SPAWN_INIT
3940 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
3942 Объявляет — float MaxLifetime = Lifetime.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
3943 Если (Particle.OneOverMaxLifetime > 0.f)
3946   Записывает в Particle.OneOverMaxLifetime значение 1.f / (MaxLifetime + 1.f / Particle.OneOverMaxLifetime)
3948 Иначе
3951   Записывает в Particle.OneOverMaxLifetime значение MaxLifetime > 0.f ? 1.f / MaxLifetime : 0.f
3954 Записывает в Particle.RelativeTime значение Particle.RelativeTime > 1.0f ? Particle.RelativeTime : Context.SpawnTime * Particle.OneOverMaxLifetime
```

<a id="sym-1342530"></a>

## UParticleModuleLifetime::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3958 · function

```
void UParticleModuleLifetime::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 3958–3967

```
3960 Объявляет — UDistributionFloatUniform* LifetimeDist = Cast<UDistributionFloatUniform>(Lifetime.Distribution);
3961 Если (LifetimeDist)
3963   Записывает в LifetimeDist->Min значение 1.0f
3964   Записывает в LifetimeDist->Max значение 1.0f
3965   Записывает в LifetimeDist->bIsDirty значение true
```

<a id="sym-1342531"></a>

## UParticleModuleLifetime::GetMaxLifetime

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3969 · function

```
float UParticleModuleLifetime::GetMaxLifetime()
```

AST · строки 3969–3975

```
3972 Объявляет — float Min, Max;
3973 Вызывает Lifetime.GetOutRange(Min, Max)
3974 Возвращает Max
```

<a id="sym-1342532"></a>

## UParticleModuleLifetime::GetLifetimeValue

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3977 · function

```
float UParticleModuleLifetime::GetLifetimeValue(const FContext & Context,float InTime,UObject * Data)
```

Возвращает результат Lifetime.GetValue с аргументами InTime, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3977–3980

```
3979 Возвращает Lifetime.GetValue(InTime, Data)
```

<a id="sym-1342533"></a>

## UParticleModuleLifetime::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3983 · function

```
void UParticleModuleLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3983–3987

```
3985 Вызывает InitializeDefaults()
3986 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342534"></a>

## UParticleModuleLifetime_Seeded::UParticleModuleLifetime_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 3993 · function

```
UParticleModuleLifetime_Seeded::UParticleModuleLifetime_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3993–3999

```
3994 Инициализирует — : Super(ObjectInitializer)
3996 Записывает в bSpawnModule значение true
3997 Записывает в bSupportsRandomSeed значение true
3998 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342535"></a>

## UParticleModuleLifetime_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4001 · function

```
void UParticleModuleLifetime_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 4001–4008

```
4003 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
4005   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
4006   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342536"></a>

## UParticleModuleLifetime_Seeded::GetLifetimeValue

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4010 · function

```
float UParticleModuleLifetime_Seeded::GetLifetimeValue(const FContext & Context,float InTime,UObject * Data)
```

AST · строки 4010–4013

```
4012 Возвращает Lifetime.GetValue(InTime, Data, &GetRandomStream(Context))
```

<a id="sym-1342537"></a>

## UParticleModuleAttractorBase::UParticleModuleAttractorBase

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4018 · function

```
UParticleModuleAttractorBase::UParticleModuleAttractorBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4018–4021

```
4019 Инициализирует — : Super(ObjectInitializer)
4020 Пустое тело функции.
```

<a id="sym-1342538"></a>

## UParticleModuleAttractorLine::UParticleModuleAttractorLine

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4026 · function

```
UParticleModuleAttractorLine::UParticleModuleAttractorLine(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4026–4031

```
4027 Инициализирует — : Super(ObjectInitializer)
4029 Записывает в bUpdateModule значение true
4030 Записывает в bSupported3DDrawMode значение true
```

<a id="sym-1342539"></a>

## UParticleModuleAttractorLine::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4033 · function

```
void UParticleModuleAttractorLine::InitializeDefaults()
```

AST · строки 4033–4044

```
4035 Если (!Strength.IsCreated())
4037   Записывает в Strength.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"))
4040 Если (!Range.IsCreated())
4042   Записывает в Range.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionRange"))
```

<a id="sym-1342540"></a>

## UParticleModuleAttractorLine::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4046 · function

```
void UParticleModuleAttractorLine::PostInitProperties()
```

AST · строки 4046–4053

```
4048 Вызывает Super::PostInitProperties()
4049 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
4051   Вызывает InitializeDefaults()
```

<a id="sym-1342541"></a>

## UParticleModuleAttractorLine::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4056 · function

```
void UParticleModuleAttractorLine::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4056–4060

```
4058 Вызывает InitializeDefaults()
4059 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342542"></a>

## UParticleModuleAttractorLine::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4063 · function

```
void UParticleModuleAttractorLine::Update(const FUpdateContext & Context)
```

AST · строки 4063–4133

```
4065 Объявляет — FVector Line = EndPoint1 - EndPoint0;
4068 Если (Line.SizeSquared() == 0.0f)
4070   Записывает в Line значение FVector(UE_SMALL_NUMBER, UE_SMALL_NUMBER, UE_SMALL_NUMBER)
4073 Объявляет — FVector LineNorm = Line;
4074 Вызывает LineNorm.Normalize()
4076 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4078 Операция — BEGIN_UPDATE_LOOP
4080 Объявляет — FVector AdjustedLocation = Particle.Location - Context.GetTransform().GetLocation();
4081 Объявляет — FVector EP02Particle = AdjustedLocation - EndPoint0;
4083 Объявляет — FVector ProjectedParticle = Line * (Line | EP02Particle) / (Line | Line);
4086 Объявляет — float VRatioX = 0.0f;
4087 Объявляет — float VRatioY = 0.0f;
4088 Объявляет — float VRatioZ = 0.0f;
4090 Если (Line.X)
4091   Записывает в VRatioX значение (ProjectedParticle.X - EndPoint0.X) / Line.X
4092 Если (Line.Y)
4093   Записывает в VRatioY значение (ProjectedParticle.Y - EndPoint0.Y) / Line.Y
4094 Если (Line.Z)
4095   Записывает в VRatioZ значение (ProjectedParticle.Z - EndPoint0.Z) / Line.Z
4097 Объявляет — bool bProcess = false;
4098 Объявляет — float fRatio = 0.0f;
4100 Если (VRatioX || VRatioY || VRatioZ)
4103   Если (VRatioX)
4104     Записывает в fRatio значение VRatioX
4105   Иначе
4106     Если (VRatioY)
4107       Записывает в fRatio значение VRatioY
4108     Иначе
4109       Если (VRatioZ)
4110         Записывает в fRatio значение VRatioZ
4113 Если ((fRatio >= 0.0f) && (fRatio <= 1.0f))
4114   Записывает в bProcess значение true
4116 Если (bProcess)
4119   Объявляет — float AttractorRange = Range.GetValue(fRatio, Context.GetDistributionData());
4120   Объявляет — FVector LineToPoint = AdjustedLocation - ProjectedParticle;
4121   Объявляет — float Distance = LineToPoint.Size();
4123   Если ((AttractorRange > 0) && (Distance <= AttractorRange))
4126     Объявляет — float AttractorStrength = Strength.GetValue((AttractorRange - Distance) / AttractorRange, Context.GetDistributionData());
4127     Объявляет — FVector Direction = LineToPoint^Line;
4129     Обновляет Particle.Velocity операцией += с (FVector3f)Direction * AttractorStrength * DeltaTime
4132 Операция — END_UPDATE_LOOP
```

<a id="sym-1342543"></a>

## UParticleModuleAttractorLine::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4135 · function

```
void UParticleModuleAttractorLine::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 4135–4158

```
4137 Ветка препроцессора — #if WITH_EDITOR
4138   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
4140   Вызывает PDI->DrawLine(EndPoint0, EndPoint1, ModuleEditorColor, SDPG_World)
4142   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4144   Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetLODLevel(0);
4145   Вызывает check(LODLevel)
4146   Объявляет — float CurrRatio = Owner->EmitterTime / LODLevel->RequiredModule->EmitterDuration;
4147   Объявляет — float LineRange = Range.GetValue(CurrRatio, Context.GetDistributionData());
4150   Объявляет — FVector LinePos = EndPoint0 + CurrRatio * (EndPoint1 - EndPoint0);
4153   Вызывает DrawWireStar(PDI,LinePos, 10.0f, ModuleEditorColor, SDPG_World)
4156   Вызывает DrawCircle(PDI,LinePos, FVector(1,0,0), FVector(0,1,0), ModuleEditorColor, LineRange, 32, SDPG_World)
```

<a id="sym-1342544"></a>

## UParticleModuleAttractorParticle::UParticleModuleAttractorParticle

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4163 · function

```
UParticleModuleAttractorParticle::UParticleModuleAttractorParticle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4163–4185

```
4164 Инициализирует — : Super(ObjectInitializer)
4167 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
4175 Объявляет — static FConstructorStatics ConstructorStatics;
4177 Записывает в bSpawnModule значение true
4178 Записывает в bUpdateModule значение true
4179 Записывает в bStrengthByDistance значение true
4180 Записывает в bAffectBaseVelocity значение false
4181 Записывает в SelectionMethod значение EAPSM_Random
4182 Записывает в bRenewSource значение false
4183 Записывает в LastSelIndex значение 0
4184 Записывает в EmitterName значение ConstructorStatics.NAME_None
```

<a id="sym-1342545"></a>

## UParticleModuleAttractorParticle::UParticleModuleAttractorParticle::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4170 · function

```
UParticleModuleAttractorParticle::UParticleModuleAttractorParticle::FConstructorStatics::FConstructorStatics()
```

AST · строки 4170–4173

```
4171 Инициализирует — : NAME_None(TEXT("None"))
4172 Пустое тело функции.
```

<a id="sym-1342546"></a>

## UParticleModuleAttractorParticle::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4187 · function

```
void UParticleModuleAttractorParticle::InitializeDefaults()
```

AST · строки 4187–4198

```
4189 Если (!Range.IsCreated())
4191   Записывает в Range.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionRange"))
4194 Если (!Strength.IsCreated())
4196   Записывает в Strength.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"))
```

<a id="sym-1342547"></a>

## UParticleModuleAttractorParticle::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4200 · function

```
void UParticleModuleAttractorParticle::PostInitProperties()
```

AST · строки 4200–4207

```
4202 Вызывает Super::PostInitProperties()
4203 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
4205   Вызывает InitializeDefaults()
```

<a id="sym-1342548"></a>

## UParticleModuleAttractorParticle::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4210 · function

```
void UParticleModuleAttractorParticle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4210–4214

```
4212 Вызывает InitializeDefaults()
4213 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342549"></a>

## UParticleModuleAttractorParticle::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4217 · function

```
void UParticleModuleAttractorParticle::Spawn(const FSpawnContext & Context)
```

AST с фрагментами · строки 4217–4284

```
4219 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4224 Объявляет — FParticleEmitterInstance* AttractorEmitterInst = NULL;
4225 Если (EmitterName != NAME_None)
4227   Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Owner->Component.GetEmitterInstances();
4228   Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
4230     Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
4231     Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == EmitterName))
4233       Записывает в AttractorEmitterInst значение pkEmitInst
4234       Выходит из ближайшего цикла или switch — break;
4239 Если (AttractorEmitterInst == NULL)
4242   Завершает вызов без значения
4245 Операция — SPAWN_INIT { PARTICLE_ELEMENT(FAttractorParticlePayload, Data)
4249 Объявляет — FBaseParticle* Source = AttractorEmitterInst->GetParticle(LastSelIndex);
4250 Если (Source == NULL)
4252   Выбор ветви — switch (SelectionMethod)
4254     Ветка EAPSM_Random
4255       Записывает в LastSelIndex значение GetRandomStream(Context).RandHelper(AttractorEmitterInst->ActiveParticles)
4256       Записывает в Data.SourceIndex значение LastSelIndex
4257       Выходит из ближайшего цикла или switch — break;
4258     Ветка EAPSM_Sequential
4260       Цикл — for (int32 ui = 0; ui < AttractorEmitterInst->ActiveParticles; ui++)
4262         Записывает в Source значение AttractorEmitterInst->GetParticle(ui)
4263         Если (Source)
4265           Записывает в LastSelIndex значение ui
4266           Записывает в Data.SourceIndex значение LastSelIndex
4267           Выходит из ближайшего цикла или switch — break;
4271       Выходит из ближайшего цикла или switch — break;
4273   Записывает в Data.SourcePointer значение (uint32)(PTRINT)Source
4274   Если (Source)
4276     Записывает в Data.SourceVelocity значение Source->Velocity
4279 Иначе
4281   Записывает в Data.SourceIndex значение LastSelIndex++
```

<a id="sym-1342550"></a>

## UParticleModuleAttractorParticle::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4287 · function

```
void UParticleModuleAttractorParticle::Update(const FUpdateContext & Context)
```

AST · строки 4287–4405

```
4289 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4294 Объявляет — FParticleEmitterInstance* AttractorEmitterInst = NULL;
4295 Если (EmitterName != NAME_None)
4297   Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Owner->Component.GetEmitterInstances();
4298   Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
4300     Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
4301     Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == EmitterName))
4303       Записывает в AttractorEmitterInst значение pkEmitInst
4304       Выходит из ближайшего цикла или switch — break;
4309 Если (AttractorEmitterInst == NULL)
4312   Завершает вызов без значения
4315 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
4316 Вызывает check(LODLevel)
4317 Объявляет — UParticleLODLevel* SrcLODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(AttractorEmitterInst);
4318 Вызывает check(SrcLODLevel)
4320 Объявляет — bool bUseLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
4321 Объявляет — bool bSrcUseLocalSpace = SrcLODLevel->RequiredModule->bUseLocalSpace;
4323 Операция — BEGIN_UPDATE_LOOP
4326 Вызывает PARTICLE_ELEMENT(FAttractorParticlePayload, Data)
4328 Если (Data.SourceIndex == 0xffffffff)
4330   Ветка препроцессора — #if 1
4331     Если (bInheritSourceVel)
4333       Обновляет Particle.Velocity операцией += с Data.SourceVelocity
4336   Операция — CONTINUE_UPDATE_LOOP
4339 Объявляет — FBaseParticle* Source = AttractorEmitterInst->GetParticle(Data.SourceIndex);
4340 Если (!Source)
4342   Операция — CONTINUE_UPDATE_LOOP
4345 Если ((Data.SourcePointer != 0) && (Source != (FBaseParticle*)(PTRINT)(Data.SourcePointer)) && (bRenewSource == false))
4349   Записывает в Data.SourceIndex значение 0xffffffff
4350   Записывает в Data.SourcePointer значение 0
4351   Ветка препроцессора — #if 0
4352     Если (bInheritSourceVel)
4354       Обновляет Particle.Velocity операцией += с Data.SourceVelocity
4355       Обновляет Particle.BaseVelocity операцией += с Data.SourceVelocity
4358   Операция — CONTINUE_UPDATE_LOOP
4361 Объявляет — float AttractorRange = Range.GetValue(Source->RelativeTime, Context.GetDistributionData());
4362 Объявляет — FVector SrcLocation = Source->Location;
4363 Объявляет — FVector ParticleLocation = Particle.Location;
4364 Если (bUseLocalSpace != bSrcUseLocalSpace)
4366   Если (bSrcUseLocalSpace)
4368     Записывает в SrcLocation значение Context.GetTransform().TransformVector(SrcLocation)
4370   Если (bUseLocalSpace)
4372     Записывает в ParticleLocation значение Context.GetTransform().TransformVector(Particle.Location)
4376 Объявляет — FVector Dir = SrcLocation - ParticleLocation;
4377 Объявляет — float Distance = Dir.Size();
4378 Если (Distance <= AttractorRange)
4381   Объявляет — float AttractorStrength = 0.0f;
4383   Если (bStrengthByDistance)
4386     Записывает в AttractorStrength значение Strength.GetValue((AttractorRange - Distance) / AttractorRange)
4388   Иначе
4391     Записывает в AttractorStrength значение Strength.GetValue(Source->RelativeTime, Context.GetDistributionData())
4395   Вызывает Dir.Normalize()
4396   Обновляет Particle.Velocity операцией += с (FVector3f)Dir * AttractorStrength * DeltaTime
4397   Записывает в Data.SourceVelocity значение Source->Velocity
4398   Если (bAffectBaseVelocity)
4400     Обновляет Particle.BaseVelocity операцией += с (FVector3f)Dir * AttractorStrength * DeltaTime
4404 Операция — END_UPDATE_LOOP
```

<a id="sym-1342551"></a>

## UParticleModuleAttractorParticle::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4408 · function

```
uint32 UParticleModuleAttractorParticle::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FAttractorParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4408–4411

```
4410 Возвращает sizeof(FAttractorParticlePayload)
```

<a id="sym-1342552"></a>

## UParticleModuleAttractorPoint::UParticleModuleAttractorPoint

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4416 · function

```
UParticleModuleAttractorPoint::UParticleModuleAttractorPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4416–4434

```
4417 Инициализирует — : Super(ObjectInitializer)
4419 Записывает в bUpdateModule значение true
4422 Записывает в StrengthByDistance значение true
4423 Записывает в bAffectBaseVelocity значение false
4424 Записывает в bOverrideVelocity значение false
4425 Записывает в bSupported3DDrawMode значение true
4427 Записывает в Positive_X значение true
4428 Записывает в Positive_Y значение true
4429 Записывает в Positive_Z значение true
4431 Записывает в Negative_X значение true
4432 Записывает в Negative_Y значение true
4433 Записывает в Negative_Z значение true
```

<a id="sym-1342553"></a>

## UParticleModuleAttractorPoint::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4436 · function

```
void UParticleModuleAttractorPoint::InitializeDefaults()
```

AST · строки 4436–4452

```
4438 Если (!Position.IsCreated())
4440   Записывает в Position.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionPosition"))
4443 Если (!Range.IsCreated())
4445   Записывает в Range.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionRange"))
4448 Если (!Strength.IsCreated())
4450   Записывает в Strength.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"))
```

<a id="sym-1342554"></a>

## UParticleModuleAttractorPoint::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4454 · function

```
void UParticleModuleAttractorPoint::PostInitProperties()
```

AST · строки 4454–4461

```
4456 Вызывает Super::PostInitProperties()
4457 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
4459   Вызывает InitializeDefaults()
```

<a id="sym-1342555"></a>

## UParticleModuleAttractorPoint::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4464 · function

```
void UParticleModuleAttractorPoint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4464–4468

```
4466 Вызывает InitializeDefaults()
4467 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342556"></a>

## UParticleModuleAttractorPoint::Update

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4471 · function

```
void UParticleModuleAttractorPoint::Update(const FUpdateContext & Context)
```

AST · строки 4471–4547

```
4473 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4476 Объявляет — FVector AttractorPosition = Position.GetValue(Owner->EmitterTime, Context.GetDistributionData());
4477 Объявляет — float AttractorRange = Range.GetValue(Owner->EmitterTime, Context.GetDistributionData());
4479 Объявляет — FVector Scale = FVector(1.0f, 1.0f, 1.0f);
4481 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
4482 Вызывает check(LODLevel)
4483 Вызывает check(LODLevel->RequiredModule)
4484 Если ( (LODLevel->RequiredModule->bUseLocalSpace == false) && ( bUseWorldSpacePosition == false ) )
4487   Записывает в AttractorPosition значение Context.GetTransform().TransformPosition(AttractorPosition)
4489   Обновляет Scale операцией *= с Context.GetTransform().GetScale3D()
4491 Объявляет — float ScaleSize = Scale.Size();
4493 Обновляет AttractorRange операцией *= с ScaleSize
4495 Объявляет — FVector MinNormalizedDir(Negative_X ? -1.0f : 0.0f, Negative_Y ? -1.0f : 0.0f, Negative_Z ? -1.0f : 0.0f);
4496 Объявляет — FVector MaxNormalizedDir(Positive_X ? +1.0f : 0.0f, Positive_Y ? +1.0f : 0.0f, Positive_Z ? +1.0f : 0.0f);
4498 Операция — BEGIN_UPDATE_LOOP
4500 Объявляет — FVector Dir = AttractorPosition - Particle.Location;
4501 Объявляет — float Distance = Dir.Size();
4502 Если (Distance <= AttractorRange)
4505   Объявляет — float AttractorStrength = 0.0f;
4507   Если (StrengthByDistance)
4510     Если (AttractorRange == 0.0f)
4512       Записывает в AttractorStrength значение 0.0f
4514     Иначе
4516       Записывает в AttractorStrength значение Strength.GetValue((AttractorRange - Distance) / AttractorRange, Context.GetDistributionData())
4519   Иначе
4522     Записывает в AttractorStrength значение Strength.GetValue(Owner->EmitterTime, Context.GetDistributionData())
4524   Если ( (LODLevel->RequiredModule->bUseLocalSpace == false) && ( bUseWorldSpacePosition == false ) )
4526     Обновляет AttractorStrength операцией *= с ScaleSize
4529   Вызывает Dir.Normalize()
4532   Если (AttractorStrength < 0.0f)
4534     Записывает в Dir значение -Dir
4535     Записывает в AttractorStrength значение -AttractorStrength
4539   Записывает в Dir значение ClampVector(Dir,MinNormalizedDir,MaxNormalizedDir)
4540   Обновляет Particle.Velocity операцией += с (FVector3f)Dir * AttractorStrength * DeltaTime
4541   Если (bAffectBaseVelocity)
4543     Обновляет Particle.BaseVelocity операцией += с (FVector3f)Dir * AttractorStrength * DeltaTime
4546 Операция — END_UPDATE_LOOP
```

<a id="sym-1342557"></a>

## UParticleModuleAttractorPoint::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4549 · function

```
void UParticleModuleAttractorPoint::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 4549–4603

```
4551 Ветка препроцессора — #if WITH_EDITOR
4552   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
4553   Объявляет — FVector PointPos = Position.GetValue(Owner->EmitterTime, Context.GetDistributionData());
4555   Объявляет — float PointRange = Range.GetValue(Owner->EmitterTime, Context.GetDistributionData());
4557   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
4560   Вызывает DrawWireStar(PDI,PointPos, 10.0f, ModuleEditorColor, SDPG_World)
4563   Вызывает DrawCircle(PDI,PointPos, FVector(1,0,0), FVector(0,1,0), ModuleEditorColor, PointRange, 32, SDPG_World)
4564   Вызывает DrawCircle(PDI,PointPos, FVector(1,0,0), FVector(0,0,1), ModuleEditorColor, PointRange, 32, SDPG_World)
4565   Вызывает DrawCircle(PDI,PointPos, FVector(0,1,0), FVector(0,0,1), ModuleEditorColor, PointRange, 32, SDPG_World)
4568   Объявляет — int32 NumKeys = Position.Distribution->GetNumKeys();
4569   Объявляет — int32 NumSubCurves = Position.Distribution->GetNumSubCurves();
4571   Объявляет — FVector InitialPosition;
4572   Объявляет — FVector SamplePosition[2];
4574   Цикл — for (int32 i = 0; i < NumKeys; i++)
4576     Объявляет — float X = Position.Distribution->GetKeyOut(0, i);
4577     Объявляет — float Y = Position.Distribution->GetKeyOut(1, i);
4578     Объявляет — float Z = Position.Distribution->GetKeyOut(2, i);
4580     Если (i == 0)
4582       Записывает в InitialPosition.X значение X
4583       Записывает в InitialPosition.Y значение Y
4584       Записывает в InitialPosition.Z значение Z
4585       Записывает в SamplePosition[1].X значение X
4586       Записывает в SamplePosition[1].Y значение Y
4587       Записывает в SamplePosition[1].Z значение Z
4589     Иначе
4591       Записывает в SamplePosition[0].X значение SamplePosition[1].X
4592       Записывает в SamplePosition[0].Y значение SamplePosition[1].Y
4593       Записывает в SamplePosition[0].Z значение SamplePosition[1].Z
4594       Записывает в SamplePosition[1].X значение X
4595       Записывает в SamplePosition[1].Y значение Y
4596       Записывает в SamplePosition[1].Z значение Z
4599       Вызывает PDI->DrawLine(SamplePosition[0], SamplePosition[1], ModuleEditorColor, SDPG_World)
```

<a id="sym-1342558"></a>

## UDistributionFloatParticleParameter::UDistributionFloatParticleParameter

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4608 · function

```
UDistributionFloatParticleParameter::UDistributionFloatParticleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4608–4611

```
4609 Инициализирует — : Super(ObjectInitializer)
4610 Пустое тело функции.
```

<a id="sym-1342559"></a>

## UDistributionVectorParticleParameter::UDistributionVectorParticleParameter

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4613 · function

```
UDistributionVectorParticleParameter::UDistributionVectorParticleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4613–4616

```
4614 Инициализирует — : Super(ObjectInitializer)
4615 Пустое тело функции.
```

<a id="sym-1342560"></a>

## UDistributionFloatParticleParameter::GetParamValue

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4618 · function

```
bool UDistributionFloatParticleParameter::GetParamValue(UObject * Data,FName ParamName,float & OutFloat) const
```

AST · строки 4618–4629

```
4620 Объявляет — bool bFoundParam = false;
4622 Объявляет — UParticleSystemComponent* ParticleComp = Cast<UParticleSystemComponent>(Data);
4623 Если (ParticleComp)
4625   Записывает в bFoundParam значение ParticleComp->GetFloatParameter(ParameterName, OutFloat)
4628 Возвращает bFoundParam
```

<a id="sym-1342561"></a>

## UDistributionVectorParticleParameter::GetParamValue

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4631 · function

```
bool UDistributionVectorParticleParameter::GetParamValue(UObject * Data,FName ParamName,FVector & OutVector) const
```

AST · строки 4631–4641

```
4633 Объявляет — bool bFoundParam = false;
4635 Объявляет — UParticleSystemComponent* ParticleComp = Cast<UParticleSystemComponent>(Data);
4636 Если (ParticleComp)
4638   Записывает в bFoundParam значение ParticleComp->GetAnyVectorParameter(ParameterName, OutVector)
4640 Возвращает bFoundParam
```

<a id="sym-1342562"></a>

## UParticleModuleTypeDataGpu::UParticleModuleTypeDataGpu

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4646 · function

```
UParticleModuleTypeDataGpu::UParticleModuleTypeDataGpu(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4646–4650

```
4647 Инициализирует — : Super(ObjectInitializer) , bClearExistingParticlesOnInit(false)
4649 Пустое тело функции.
```

<a id="sym-1342563"></a>

## UParticleModuleTypeDataGpu::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4652 · function

```
void UParticleModuleTypeDataGpu::PostLoad()
```

AST · строки 4652–4663

```
4654 Вызывает Super::PostLoad()
4657 Если (GetLinkerUEVersion() < VER_UE4_OPTIONALLY_CLEAR_GPU_EMITTERS_ON_INIT)
4661   Записывает в bClearExistingParticlesOnInit значение true
```

<a id="sym-1342564"></a>

## UParticleModuleTypeDataGpu::BeginDestroy

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4665 · function

```
void UParticleModuleTypeDataGpu::BeginDestroy()
```

AST · строки 4665–4673

```
4667 Если (FGPUSpriteResources* Resources = EmitterInfo.Resources)
4669   Записывает в EmitterInfo.Resources значение nullptr
4670   Вызывает BeginReleaseGPUSpriteResources(Resources)
4672 Вызывает Super::BeginDestroy()
```

<a id="sym-1342565"></a>

## UParticleModuleTypeDataGpu::Build

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 4675 · function

```
void UParticleModuleTypeDataGpu::Build(FParticleEmitterBuildInfo & EmitterBuildInfo)
```

AST · строки 4675–5001

```
4677 Ветка препроцессора — #if WITH_EDITOR
4678   Если (!GetOutermost()->bIsCookedForEditor)
4680     Объявляет — FVector4Distribution Curve;
4681     Объявляет — FComposableFloatDistribution ZeroDistribution;
4682     Объявляет — FComposableFloatDistribution OneDistribution;
4683     Объявляет — FVectorDistribution VectorDistribution;
4684     Объявляет — FVector MinValue,MaxValue;
4685     Вызывает ZeroDistribution.InitializeWithConstant(0.0f)
4686     Вызывает OneDistribution.InitializeWithConstant(1.0f)
4689     Записывает в EmitterInfo.RequiredModule значение EmitterBuildInfo.RequiredModule
4690     Записывает в EmitterInfo.SpawnModule значение EmitterBuildInfo.SpawnModule
4691     Записывает в EmitterInfo.SpawnPerUnitModule значение EmitterBuildInfo.SpawnPerUnitModule
4692     Записывает в EmitterInfo.SpawnModules значение EmitterBuildInfo.SpawnModules
4695     Записывает в EmitterInfo.InvMaxSize.X значение EmitterBuildInfo.MaxSize.X > UE_KINDA_SMALL_NUMBER ? (1.0f / EmitterBuildInfo.MaxSize.X) : 1.0f
4696     Записывает в EmitterInfo.InvMaxSize.Y значение EmitterBuildInfo.MaxSize.Y > UE_KINDA_SMALL_NUMBER ? (1.0f / EmitterBuildInfo.MaxSize.Y) : 1.0f
4699     Объявляет — const float RotationRateScale = EmitterBuildInfo.MaxRotationRate * EmitterBuildInfo.MaxLifetime;
4702     Записывает в EmitterInfo.InvRotationRateScale значение (RotationRateScale > UE_KINDA_SMALL_NUMBER || RotationRateScale < -UE_KINDA_SMALL_NUMBER) ? 1.0f / RotationRateScale : 1.0f
4706     Вызывает EmitterBuildInfo.SizeScale.ScaleByConstantVector( FVector( EmitterBuildInfo.MaxSize.X, EmitterBuildInfo.MaxSize.Y, 0.0f ) )
4709     Вызывает EmitterBuildInfo.ColorScale.Resample(0.0f, 1.0f)
4710     Вызывает EmitterBuildInfo.AlphaScale.Resample(0.0f, 1.0f)
4711     Вызывает FComposableDistribution::BuildVector4( Curve, EmitterBuildInfo.ColorScale, EmitterBuildInfo.AlphaScale )
4715     Вызывает FComposableDistribution::QuantizeVector4( ResourceData.QuantizedColorSamples, ResourceData.ColorScale, ResourceData.ColorBias, Curve )
4722     Вызывает EmitterBuildInfo.SizeScale.Resample(0.0f, 1.0f)
4723     Вызывает EmitterBuildInfo.SubImageIndex.Resample(0.0f, 1.0f)
4724     Вызывает FComposableDistribution::BuildVector4( Curve, EmitterBuildInfo.SizeScale, EmitterBuildInfo.SubImageIndex, ZeroDistribution )
4729     Вызывает FComposableDistribution::QuantizeVector4( ResourceData.QuantizedMiscSamples, ResourceData.MiscScale, ResourceData.MiscBias, Curve )
4736     Объявляет — bool bBounceOnCollision = EmitterBuildInfo.CollisionResponse == EParticleCollisionResponse::Bounce;
4737     Объявляет — FComposableFloatDistribution NormalizedResilience( bBounceOnCollision ? EmitterBuildInfo.Resilience : ZeroDistribution );
4740     Вызывает NormalizedResilience.Normalize(&ResourceData.ResilienceScale, &ResourceData.ResilienceBias)
4741     Вызывает FComposableDistribution::BuildFloat(EmitterInfo.Resilience, NormalizedResilience)
4744     Вызывает EmitterBuildInfo.VectorFieldScaleOverLife.Resample(0.0f, 1.0f)
4745     Вызывает EmitterBuildInfo.DragScale.Resample(0.0f, 1.0f)
4746     Вызывает EmitterBuildInfo.ResilienceScaleOverLife.Resample(0.0f, 1.0f)
4747     Вызывает FComposableDistribution::BuildVector4( Curve, EmitterBuildInfo.DragScale, EmitterBuildInfo.VectorFieldScaleOverLife, EmitterBuildInfo.ResilienceScaleOverLife, OneDistribution )
4753     Вызывает FComposableDistribution::QuantizeVector4( ResourceData.QuantizedSimulationAttrSamples, ResourceData.SimulationAttrCurveScale, ResourceData.SimulationAttrCurveBias, Curve )
4760     Если (bBounceOnCollision)
4762       Записывает в ResourceData.OneMinusFriction значение 1.0f - EmitterBuildInfo.Friction
4763       Записывает в ResourceData.CollisionRandomSpread значение EmitterBuildInfo.CollisionRandomSpread
4764       Записывает в ResourceData.CollisionRandomDistribution значение EmitterBuildInfo.CollisionRandomDistribution
4766     Иначе
4768       Записывает в ResourceData.OneMinusFriction значение 0.0f
4769       Записывает в ResourceData.CollisionRandomSpread значение 0.0f
4770       Записывает в ResourceData.CollisionRandomDistribution значение 1.0f
4774     Если (EmitterBuildInfo.CollisionResponse == EParticleCollisionResponse::Kill)
4777       Записывает в ResourceData.CollisionTimeBias значение 1.1f
4779     Иначе
4781       Записывает в ResourceData.CollisionTimeBias значение 0.0f
4787     Записывает в ResourceData.CollisionRadiusScale значение EmitterBuildInfo.CollisionRadiusScale * 0.5f
4788     Записывает в ResourceData.CollisionRadiusBias значение EmitterBuildInfo.CollisionRadiusBias
4791     Объявляет — EParticleSubUVInterpMethod InterpMethod = EmitterBuildInfo.RequiredModule->InterpolationMethod;
4792     Если ( InterpMethod == PSUVIM_Linear || InterpMethod == PSUVIM_Linear_Blend )
4794       Записывает в ResourceData.SubImageSize.X значение EmitterBuildInfo.RequiredModule->SubImages_Horizontal
4795       Записывает в ResourceData.SubImageSize.Y значение EmitterBuildInfo.RequiredModule->SubImages_Vertical
4796       Записывает в ResourceData.SubImageSize.Z значение 1.0f / ResourceData.SubImageSize.X
4797       Записывает в ResourceData.SubImageSize.W значение 1.0f / ResourceData.SubImageSize.Y
4799     Иначе
4801       Записывает в ResourceData.SubImageSize значение FVector4( 1.0f, 1.0f, 1.0f, 1.0f )
4805     Записывает в ResourceData.SizeBySpeed.X значение FMath::Max<float>(EmitterBuildInfo.SizeScaleBySpeed.X, 0.0f)
4806     Записывает в ResourceData.SizeBySpeed.Y значение FMath::Max<float>(EmitterBuildInfo.SizeScaleBySpeed.Y, 0.0f)
4807     Записывает в ResourceData.SizeBySpeed.Z значение FMath::Max<float>(EmitterBuildInfo.MaxSizeScaleBySpeed.X, 0.0f)
4808     Записывает в ResourceData.SizeBySpeed.W значение FMath::Max<float>(EmitterBuildInfo.MaxSizeScaleBySpeed.Y, 0.0f)
4812     Объявляет — float RadiusSq = EmitterBuildInfo.PointAttractorRadius * EmitterBuildInfo.PointAttractorRadius;
4814     Вызывает EmitterBuildInfo.PointAttractorStrength.ScaleByConstant(RadiusSq)
4815     Вызывает FComposableDistribution::BuildFloat( EmitterInfo.PointAttractorStrength, EmitterBuildInfo.PointAttractorStrength )
4818     Записывает в EmitterInfo.PointAttractorPosition значение EmitterBuildInfo.PointAttractorPosition
4819     Записывает в EmitterInfo.PointAttractorRadiusSq значение RadiusSq
4823     Записывает в ResourceData.ConstantAcceleration значение EmitterBuildInfo.ConstantAcceleration
4824     Записывает в EmitterInfo.ConstantAcceleration значение EmitterBuildInfo.ConstantAcceleration
4827     Вызывает FComposableDistribution::BuildVector(VectorDistribution, EmitterBuildInfo.OrbitOffset)
4828     Вызывает VectorDistribution.GetRange(&MinValue, &MaxValue)
4831     Обновляет MinValue операцией *= с 0.5f
4832     Обновляет MaxValue операцией *= с 0.5f
4835     Записывает в ResourceData.OrbitOffsetBase значение MinValue
4836     Записывает в ResourceData.OrbitOffsetRange значение MaxValue - MinValue
4839     Вызывает FComposableDistribution::BuildVector(VectorDistribution, EmitterBuildInfo.OrbitRotationRate)
4840     Вызывает VectorDistribution.GetRange(&MinValue, &MaxValue)
4843     Обновляет MinValue операцией *= с (2.0f * UE_PI)
4844     Обновляет MaxValue операцией *= с (2.0f * UE_PI)
4845     Обновляет MinValue.Z операцией *= с -1.0f
4846     Обновляет MaxValue.Z операцией *= с -1.0f
4849     Записывает в ResourceData.OrbitFrequencyBase значение MinValue
4850     Записывает в ResourceData.OrbitFrequencyRange значение MaxValue - MinValue
4853     Вызывает FComposableDistribution::BuildVector(VectorDistribution, EmitterBuildInfo.OrbitInitialRotation)
4854     Вызывает VectorDistribution.GetRange(&MinValue, &MaxValue)
4857     Обновляет MinValue операцией *= с (2.0f * UE_PI)
4858     Обновляет MaxValue операцией *= с (2.0f * UE_PI)
4859     Обновляет MinValue.Z операцией *= с -1.0f
4860     Обновляет MaxValue.Z операцией *= с -1.0f
4863     Записывает в ResourceData.OrbitPhaseBase значение MinValue
4864     Записывает в ResourceData.OrbitPhaseRange значение MaxValue - MinValue
4867     Объявляет — const float OrbitX = (ResourceData.OrbitFrequencyBase.X != 0.0f || ResourceData.OrbitFrequencyRange.X != 0.0f || ResourceData.OrbitPhaseBase.X != 0.0f || ResourceData.OrbitPhaseRange.X != 0.0f) ? 1.0f : 0.0f;
4868     Объявляет — const float OrbitY = (ResourceData.OrbitFrequencyBase.Y != 0.0f || ResourceData.OrbitFrequencyRange.Y != 0.0f || ResourceData.OrbitPhaseBase.Y != 0.0f || ResourceData.OrbitPhaseRange.Y != 0.0f) ? 1.0f : 0.0f;
4869     Объявляет — const float OrbitZ = (ResourceData.OrbitFrequencyBase.Z != 0.0f || ResourceData.OrbitFrequencyRange.Z != 0.0f || ResourceData.OrbitPhaseBase.Z != 0.0f || ResourceData.OrbitPhaseRange.Z != 0.0f) ? 1.0f : 0.0f;
4872     Если (OrbitX != 0.0f)
4874       Обновляет ResourceData.OrbitPhaseBase.X операцией += с (0.5f * UE_PI)
4877     Если (OrbitZ != 0.0f)
4879       Обновляет ResourceData.OrbitPhaseBase.Z операцией += с (0.5f * UE_PI)
4883     Записывает в EmitterInfo.OrbitOffsetBase.X значение 2.0f * ResourceData.OrbitOffsetBase.X * (OrbitY * FMath::Cos(ResourceData.OrbitPhaseBase.Y) + OrbitZ * FMath::Sin(ResourceData.OrbitPhaseBase.Z))
4884     Записывает в EmitterInfo.OrbitOffsetBase.Y значение 2.0f * ResourceData.OrbitOffsetBase.Y * (OrbitZ * FMath::Cos(ResourceData.OrbitPhaseBase.Z) + OrbitX * FMath::Sin(ResourceData.OrbitPhaseBase.X))
4885     Записывает в EmitterInfo.OrbitOffsetBase.Z значение 2.0f * ResourceData.OrbitOffsetBase.Z * (OrbitX * FMath::Cos(ResourceData.OrbitPhaseBase.X) + OrbitY * FMath::Sin(ResourceData.OrbitPhaseBase.Y))
4886     Записывает в EmitterInfo.OrbitOffsetRange.X значение -EmitterInfo.OrbitOffsetBase.X + 2.0f * (ResourceData.OrbitOffsetBase.X + ResourceData.OrbitOffsetRange.X) * (OrbitY * FMath::Cos(ResourceData.OrbitPhaseBase.Y + ResourceData.OrbitPhaseRange.Y) + OrbitZ * FMath::Sin(ResourceData.OrbitPhaseBase.Z + ResourceData.OrbitPhaseRange.Z))
4888     Записывает в EmitterInfo.OrbitOffsetRange.Y значение -EmitterInfo.OrbitOffsetBase.Y + 2.0f * (ResourceData.OrbitOffsetBase.Y + ResourceData.OrbitOffsetRange.Y) * (OrbitZ * FMath::Cos(ResourceData.OrbitPhaseBase.Z + ResourceData.OrbitPhaseRange.Z) + OrbitX * FMath::Sin(ResourceData.OrbitPhaseBase.X + ResourceData.OrbitPhaseRange.X))
4890     Записывает в EmitterInfo.OrbitOffsetRange.Z значение -EmitterInfo.OrbitOffsetBase.Z + 2.0f * (ResourceData.OrbitOffsetBase.Z + ResourceData.OrbitOffsetRange.Z) * (OrbitX * FMath::Cos(ResourceData.OrbitPhaseBase.X + ResourceData.OrbitPhaseRange.X) + OrbitY * FMath::Sin(ResourceData.OrbitPhaseBase.Y + ResourceData.OrbitPhaseRange.Y))
4894     Записывает в EmitterInfo.LocalVectorField.Field значение EmitterBuildInfo.LocalVectorField
4895     Записывает в EmitterInfo.LocalVectorField.Transform значение EmitterBuildInfo.LocalVectorFieldTransform
4896     Записывает в EmitterInfo.LocalVectorField.MinInitialRotation значение FRotator::MakeFromEuler( EmitterBuildInfo.LocalVectorFieldMinInitialRotation * 360.0f )
4898     Записывает в EmitterInfo.LocalVectorField.MaxInitialRotation значение FRotator::MakeFromEuler( EmitterBuildInfo.LocalVectorFieldMaxInitialRotation * 360.0f )
4900     Записывает в EmitterInfo.LocalVectorField.RotationRate значение FRotator::MakeFromEuler( EmitterBuildInfo.LocalVectorFieldRotationRate * 360.0f )
4902     Записывает в EmitterInfo.LocalVectorField.Intensity значение EmitterBuildInfo.LocalVectorFieldIntensity
4903     Записывает в EmitterInfo.LocalVectorField.Tightness значение EmitterBuildInfo.LocalVectorFieldTightness
4904     Записывает в EmitterInfo.LocalVectorField.bIgnoreComponentTransform значение EmitterBuildInfo.bLocalVectorFieldIgnoreComponentTransform
4905     Записывает в EmitterInfo.LocalVectorField.bTileX значение EmitterBuildInfo.bLocalVectorFieldTileX
4906     Записывает в EmitterInfo.LocalVectorField.bTileY значение EmitterBuildInfo.bLocalVectorFieldTileY
4907     Записывает в EmitterInfo.LocalVectorField.bTileZ значение EmitterBuildInfo.bLocalVectorFieldTileZ
4908     Записывает в EmitterInfo.LocalVectorField.bUseFixDT значение EmitterBuildInfo.bLocalVectorFieldUseFixDT
4911     Объявляет — FComposableFloatDistribution NormalizedVectorFieldScale(EmitterBuildInfo.VectorFieldScale);
4912     Вызывает NormalizedVectorFieldScale.Normalize(&ResourceData.PerParticleVectorFieldScale, &ResourceData.PerParticleVectorFieldBias)
4913     Вызывает FComposableDistribution::BuildFloat(EmitterInfo.VectorFieldScale, NormalizedVectorFieldScale)
4915     Если (EmitterBuildInfo.RequiredModule->bUseLocalSpace)
4917       Записывает в ResourceData.GlobalVectorFieldScale значение 0.0f
4918       Записывает в ResourceData.GlobalVectorFieldTightness значение -1
4920     Иначе
4922       Записывает в ResourceData.GlobalVectorFieldScale значение EmitterBuildInfo.GlobalVectorFieldScale
4923       Записывает в ResourceData.GlobalVectorFieldTightness значение EmitterBuildInfo.GlobalVectorFieldTightness
4927     Объявляет — FComposableFloatDistribution NormalizedDragCoefficient(EmitterBuildInfo.DragCoefficient);
4928     Вызывает NormalizedDragCoefficient.Normalize(&ResourceData.DragCoefficientScale, &ResourceData.DragCoefficientBias)
4929     Вызывает FComposableDistribution::BuildFloat(EmitterInfo.DragCoefficient, NormalizedDragCoefficient)
4932     Записывает в ResourceData.RotationRateScale значение RotationRateScale
4935     Записывает в ResourceData.CameraMotionBlurAmount значение this->CameraMotionBlurAmount
4938     Записывает в EmitterInfo.MaxLifetime значение 0.0f
4939     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < EmitterInfo.SpawnModules.Num(); ++ModuleIndex)
4941       Объявляет — UParticleModuleLifetimeBase* LifetimeModule = Cast<UParticleModuleLifetimeBase>(EmitterInfo.SpawnModules[ModuleIndex]);
4942       Если (LifetimeModule)
4944         Обновляет EmitterInfo.MaxLifetime операцией += с LifetimeModule->GetMaxLifetime()
4949     Записывает в EmitterInfo.MaxParticleCount значение FMath::Max<int32>( 1, EmitterBuildInfo.EstimatedMaxActiveParticleCount )
4951     Записывает в EmitterInfo.bUseVelocityForMotionBlur значение EmitterBuildInfo.RequiredModule->ShouldUseVelocityForMotionBlur()
4952     Записывает в ResourceData.bUseVelocityForMotionBlur значение EmitterBuildInfo.RequiredModule->ShouldUseVelocityForMotionBlur()
4955     Записывает в EmitterInfo.ScreenAlignment значение EmitterBuildInfo.RequiredModule->ScreenAlignment
4956     Записывает в ResourceData.ScreenAlignment значение EmitterBuildInfo.RequiredModule->ScreenAlignment
4958     Записывает в EmitterInfo.bRemoveHMDRoll значение EmitterBuildInfo.RequiredModule->bRemoveHMDRoll
4959     Записывает в EmitterInfo.MinFacingCameraBlendDistance значение EmitterBuildInfo.RequiredModule->MinFacingCameraBlendDistance
4960     Записывает в EmitterInfo.MaxFacingCameraBlendDistance значение EmitterBuildInfo.RequiredModule->MaxFacingCameraBlendDistance
4962     Записывает в ResourceData.bRemoveHMDRoll значение EmitterBuildInfo.RequiredModule->bRemoveHMDRoll
4963     Записывает в ResourceData.MinFacingCameraBlendDistance значение EmitterBuildInfo.RequiredModule->MinFacingCameraBlendDistance
4964     Записывает в ResourceData.MaxFacingCameraBlendDistance значение EmitterBuildInfo.RequiredModule->MaxFacingCameraBlendDistance
4967     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < EmitterInfo.SpawnModules.Num(); ++ModuleIndex)
4969       Объявляет — UParticleModuleOrientationAxisLock* AxisLockModule = Cast<UParticleModuleOrientationAxisLock>(EmitterInfo.SpawnModules[ModuleIndex]);
4970       Если (AxisLockModule)
4972         Записывает в EmitterInfo.LockAxisFlag значение AxisLockModule->LockAxisFlags
4973         Записывает в ResourceData.LockAxisFlag значение AxisLockModule->LockAxisFlags
4974         Выходит из ближайшего цикла или switch — break;
4978     Записывает в ResourceData.PivotOffset значение EmitterBuildInfo.PivotOffset
4981     Записывает в EmitterInfo.DynamicColor значение EmitterBuildInfo.DynamicColor
4982     Записывает в EmitterInfo.DynamicAlpha значение EmitterBuildInfo.DynamicAlpha
4983     Записывает в EmitterInfo.DynamicColorScale значение EmitterBuildInfo.DynamicColorScale
4984     Записывает в EmitterInfo.DynamicAlphaScale значение EmitterBuildInfo.DynamicAlphaScale
4987     Записывает в EmitterInfo.bEnableCollision значение EmitterBuildInfo.bEnableCollision
4988     Записывает в EmitterInfo.CollisionMode значение (EParticleCollisionMode::Type)EmitterBuildInfo.CollisionMode
4993 Если ( EmitterInfo.Resources )
4995   Вызывает BeginUpdateGPUSpriteResources( EmitterInfo.Resources, ResourceData )
4997 Иначе
4999   Записывает в EmitterInfo.Resources значение BeginCreateGPUSpriteResources( ResourceData )
```

<a id="sym-1342566"></a>

## UParticleModuleTypeDataGpu::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5003 · function

```
FParticleEmitterInstance * UParticleModuleTypeDataGpu::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 5003–5019

```
5005 Вызывает UE_LOGF(LogParticles,Verbose, "Create GPU Sprite Emitter @ %fs %ls", InComponent.GetWorldTimeSeconds(), InComponent.GetTemplate() != NULL ? *InComponent.GetTemplate()->GetName() : TEXT("NULL"))
5009 Объявляет — FParticleEmitterInstance* Instance = NULL;
5010 Если (InComponent.GetScene() && RHISupportsGPUParticles())
5012   Вызывает LLM_SCOPE(ELLMTag::Particles)
5014   Вызывает check(InComponent.GetFXSystem())
5015   Записывает в Instance значение InComponent.GetFXSystem()->CreateGPUSpriteEmitterInstance(InComponent, EmitterInfo )
5016   Вызывает Instance->InitParameters( InEmitterParent )
5018 Возвращает Instance
```

<a id="sym-1342567"></a>

## UParticleModuleTypeDataGpu::GetVertexFactoryType

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5021 · function

```
const FVertexFactoryType * UParticleModuleTypeDataGpu::GetVertexFactoryType() const
```

Применяет унарный оператор & к FGPUSpriteVertexFactory::StaticType и возвращает результат.

AST · строки 5021–5024

```
5023 Возвращает &FGPUSpriteVertexFactory::StaticType
```

<a id="sym-1342568"></a>

## UParticleModuleTypeDataGpu::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5026 · function

```
void UParticleModuleTypeDataGpu::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

AST · строки 5026–5030

```
5028 Вызывает OutParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(GetVertexFactoryType()))
5029 Записывает в OutParams.PrimitiveType значение GetPrimitiveType()
```

<a id="sym-1342569"></a>

## UParticleModulePivotOffset::UParticleModulePivotOffset

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5036 · function

```
UParticleModulePivotOffset::UParticleModulePivotOffset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5036–5041

```
5037 Инициализирует — : Super(ObjectInitializer)
5039 Записывает в bSpawnModule значение false
5040 Записывает в bUpdateModule значение false
```

<a id="sym-1342570"></a>

## UParticleModulePivotOffset::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5043 · function

```
void UParticleModulePivotOffset::InitializeDefaults()
```

AST · строки 5043–5046

```
5045 Записывает в PivotOffset значение FVector2D(0.0f,0.0f)
```

<a id="sym-1342571"></a>

## UParticleModulePivotOffset::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5048 · function

```
void UParticleModulePivotOffset::PostInitProperties()
```

AST · строки 5048–5055

```
5050 Вызывает Super::PostInitProperties()
5051 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
5053   Вызывает InitializeDefaults()
```

<a id="sym-1342572"></a>

## UParticleModulePivotOffset::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5057 · function

```
void UParticleModulePivotOffset::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 5057–5060

```
5059 Записывает в EmitterInfo.PivotOffset значение PivotOffset - FVector2D(0.5f,0.5f)
```

<a id="sym-1342573"></a>

## UParticleModulePivotOffset::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules.cpp, строка 5063 · function

```
bool UParticleModulePivotOffset::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 5063–5071

```
5065 Если ( !LODLevel->TypeDataModule || LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()) )
5067   Возвращает true
5070 Возвращает false
```

<a id="sym-1342574"></a>

## UParticleModuleCameraBase::UParticleModuleCameraBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 19 · function

```
UParticleModuleCameraBase::UParticleModuleCameraBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-1342575"></a>

## UParticleModuleCameraOffset::UParticleModuleCameraOffset

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 31 · function

```
UParticleModuleCameraOffset::UParticleModuleCameraOffset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–38

```
32 Инициализирует — : Super(ObjectInitializer)
34 Записывает в bSpawnModule значение true
35 Записывает в bUpdateModule значение true
36 Записывает в bSpawnTimeOnly значение false
37 Записывает в UpdateMethod значение EPCOUM_DirectSet
```

<a id="sym-1342576"></a>

## UParticleModuleCameraOffset::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 40 · function

```
void UParticleModuleCameraOffset::InitializeDefaults()
```

AST · строки 40–48

```
42 Если (!CameraOffset.IsCreated())
44   Объявляет — UDistributionFloatConstant* DistributionCameraOffset = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionCameraOffset"));
45   Записывает в DistributionCameraOffset->Constant значение 1.0f
46   Записывает в CameraOffset.Distribution значение DistributionCameraOffset
```

<a id="sym-1342577"></a>

## UParticleModuleCameraOffset::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 50 · function

```
void UParticleModuleCameraOffset::PostInitProperties()
```

AST · строки 50–57

```
52 Вызывает Super::PostInitProperties()
53 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
55   Вызывает InitializeDefaults()
```

<a id="sym-1342578"></a>

## UParticleModuleCameraOffset::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 60 · function

```
void UParticleModuleCameraOffset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 60–64

```
62 Вызывает InitializeDefaults()
63 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342579"></a>

## UParticleModuleCameraOffset::CanTickInAnyThread

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 67 · function

```
bool UParticleModuleCameraOffset::CanTickInAnyThread()
```

Возвращает результат CameraOffset.OkForParallel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает CameraOffset.OkForParallel()
```

<a id="sym-1342580"></a>

## UParticleModuleCameraOffset::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 73 · function

```
void UParticleModuleCameraOffset::Spawn(const FSpawnContext & Context)
```

AST · строки 73–106

```
75 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
77 Объявляет — float ScaleFactor = 1.0f;
79 Если (Owner)
81   Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
82   Если (LODLevel && LODLevel->RequiredModule->bUseLocalSpace == false)
84     Записывает в ScaleFactor значение Owner->Component.GetAsyncComponentToWorld().GetMaximumAxisScale()
87 Операция — SPAWN_INIT
89 Записывает в CurrentOffset значение Owner ? ((Owner->CameraPayloadOffset != 0) ? Owner->CameraPayloadOffset : Context.Offset) : Context.Offset
90 Вызывает PARTICLE_ELEMENT(FCameraOffsetParticlePayload, CameraPayload)
91 Объявляет — float CameraOffsetValue = CameraOffset.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * ScaleFactor;
92 Если (UpdateMethod == EPCOUM_DirectSet)
94   Записывает в CameraPayload.BaseOffset значение CameraOffsetValue
95   Записывает в CameraPayload.Offset значение CameraOffsetValue
97 Иначе
97   Если (UpdateMethod == EPCOUM_Additive)
99     Обновляет CameraPayload.Offset операцией += с CameraOffsetValue
101   Иначе
103     Обновляет CameraPayload.Offset операцией *= с CameraOffsetValue
```

<a id="sym-1342581"></a>

## UParticleModuleCameraOffset::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 108 · function

```
void UParticleModuleCameraOffset::Update(const FUpdateContext & Context)
```

AST · строки 108–133

```
110 Если (bSpawnTimeOnly == false)
112   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
113   Операция — BEGIN_UPDATE_LOOP
115   Записывает в CurrentOffset значение Owner ? ((Owner->CameraPayloadOffset != 0) ? Owner->CameraPayloadOffset : Offset) : Offset
116   Вызывает PARTICLE_ELEMENT(FCameraOffsetParticlePayload, CameraPayload)
117   Объявляет — float CameraOffsetValue = CameraOffset.GetValue(Particle.RelativeTime, Context.GetDistributionData());
118   Если (UpdateMethod == EPCOUM_Additive)
120     Обновляет CameraPayload.Offset операцией += с CameraOffsetValue
122   Иначе
122     Если (UpdateMethod == EPCOUM_Scalar)
124       Обновляет CameraPayload.Offset операцией *= с CameraOffsetValue
126     Иначе
128       Записывает в CameraPayload.Offset значение CameraOffsetValue
131   Операция — END_UPDATE_LOOP
```

<a id="sym-1342582"></a>

## UParticleModuleCameraOffset::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Camera.cpp, строка 135 · function

```
uint32 UParticleModuleCameraOffset::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FCameraOffsetParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает sizeof(FCameraOffsetParticlePayload)
```

<a id="sym-1342583"></a>

## UParticleModuleCollisionBase::UParticleModuleCollisionBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 37 · function

```
UParticleModuleCollisionBase::UParticleModuleCollisionBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-1342584"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_ParticleCollisionTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
-----------------------------------------------------------------------------
FParticlesStatGroup
-----------------------------------------------------------------------------
```

<a id="sym-1342585"></a>

## UParticleModuleCollision::UParticleModuleCollision

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 54 · function

```
UParticleModuleCollision::UParticleModuleCollision(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–70

```
55 Инициализирует — : Super(ObjectInitializer)
57 Записывает в bSpawnModule значение true
58 Записывает в bUpdateModule значение true
59 Записывает в CollisionCompletionOption значение EPCC_Kill
60 Записывает в bApplyPhysics значение false
61 Записывает в DirScalar значение 3.5f
62 Записывает в VerticalFudgeFactor значение 0.1f
63 Записывает в LODDuplicate значение false
64 Записывает в bPawnsDoNotDecrementCount значение true
65 Записывает в bCollideOnlyIfVisible значение true
66 Записывает в MaxCollisionDistance значение 1000.0f
67 Записывает в bIgnoreSourceActor значение true
68 Записывает в bIgnoreTriggerVolumes значение true
69 Вызывает CollisionTypes.Add(UEngineTypes::ConvertToObjectType(ECC_WorldStatic))
```

<a id="sym-1342586"></a>

## UParticleModuleCollision::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 72 · function

```
void UParticleModuleCollision::InitializeDefaults()
```

AST · строки 72–106

```
74 Если (!DampingFactor.IsCreated())
76   Записывает в DampingFactor.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionDampingFactor"))
79 Если (!DampingFactorRotation.IsCreated())
81   Объявляет — UDistributionVectorConstant* DistributionDampingFactorRotation = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionDampingFactorRotation"));
82   Записывает в DistributionDampingFactorRotation->Constant значение FVector(1.0f, 1.0f, 1.0f)
83   Записывает в DampingFactorRotation.Distribution значение DistributionDampingFactorRotation
86 Если (!MaxCollisions.IsCreated())
88   Записывает в MaxCollisions.Distribution значение NewObject<UDistributionFloatUniform>(this, TEXT("DistributionMaxCollisions"))
91 Если (!ParticleMass.IsCreated())
93   Объявляет — UDistributionFloatConstant* DistributionParticleMass = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParticleMass"));
94   Записывает в DistributionParticleMass->Constant значение 0.1f
95   Записывает в ParticleMass.Distribution значение DistributionParticleMass
98 Если (!DelayAmount.IsCreated())
100   Объявляет — UDistributionFloatConstant* DistributionDelayAmount = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionDelayAmount"));
101   Записывает в DistributionDelayAmount->Constant значение 0.0f
102   Записывает в DelayAmount.Distribution значение DistributionDelayAmount
105 Записывает в ObjectParams значение FCollisionObjectQueryParams(CollisionTypes)
```

<a id="sym-1342587"></a>

## UParticleModuleCollision::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 108 · function

```
void UParticleModuleCollision::PostInitProperties()
```

AST · строки 108–115

```
110 Вызывает Super::PostInitProperties()
111 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
113   Вызывает InitializeDefaults()
```

<a id="sym-1342588"></a>

## UParticleModuleCollision::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 117 · function

```
void UParticleModuleCollision::PostLoad()
```

AST · строки 117–122

```
119 Вызывает Super::PostLoad()
121 Записывает в ObjectParams значение FCollisionObjectQueryParams(CollisionTypes)
```

<a id="sym-1342589"></a>

## UParticleModuleCollision::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 125 · function

```
void UParticleModuleCollision::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 125–129

```
127 Вызывает InitializeDefaults()
128 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342590"></a>

## UParticleModuleCollision::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 132 · function

```
uint32 UParticleModuleCollision::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FParticleCollisionPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает sizeof(FParticleCollisionPayload)
```

<a id="sym-1342591"></a>

## UParticleModuleCollision::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 138 · function

```
uint32 UParticleModuleCollision::RequiredBytesPerInstance()
```

Возвращает результат sizeof с аргументами FParticleCollisionInstancePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает sizeof(FParticleCollisionInstancePayload)
```

<a id="sym-1342592"></a>

## UParticleModuleCollision::PrepPerInstanceBlock

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 144 · function

```
uint32 UParticleModuleCollision::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

AST · строки 144–149

```
146 Объявляет — FParticleCollisionInstancePayload* CollisionInstPayload = (FParticleCollisionInstancePayload*)(InstData);
147 Записывает в CollisionInstPayload->CurrentLODBoundsCheckCount значение 0
148 Возвращает 0
```

<a id="sym-1342593"></a>

## UParticleModuleCollision::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 151 · function

```
void UParticleModuleCollision::Spawn(const FSpawnContext & Context)
```

AST · строки 151–170

```
153 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleCollisionTime)
155 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
157 Операция — SPAWN_INIT
159 Вызывает PARTICLE_ELEMENT(FParticleCollisionPayload, CollisionPayload)
160 Записывает в CollisionPayload.UsedDampingFactor значение (FVector3f)DampingFactor.GetValue(Owner->EmitterTime, Context.GetDistributionData())
161 Записывает в CollisionPayload.UsedDampingFactorRotation значение (FVector3f)DampingFactorRotation.GetValue(Owner->EmitterTime, Context.GetDistributionData())
162 Записывает в CollisionPayload.UsedCollisions значение FMath::RoundToInt(MaxCollisions.GetValue(Owner->EmitterTime, Context.GetDistributionData()))
163 Записывает в CollisionPayload.Delay значение DelayAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
164 Если (CollisionPayload.Delay > Context.SpawnTime)
166   Обновляет Particle.Flags операцией |= с STATE_Particle_DelayCollisions
167   Обновляет Particle.Flags операцией &= с ~STATE_Particle_CollisionHasOccurred
```

<a id="sym-1342594"></a>

## UParticleModuleCollision::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 180 · function

```
void UParticleModuleCollision::Update(const FUpdateContext & Context)
```

AST · строки 180–551

```
182 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleCollisionTime)
183 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
184 Объявляет — UParticleSystemComponent* Component = Owner->Component.AsComponent();
185 Объявляет — UWorld* World = Component->GetWorld();
186 Если (Owner->ActiveParticles == 0)
188   Завершает вызов без значения
192 Объявляет — AActor* Actor = Component->GetOwner();
194 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
195 Вызывает check(LODLevel)
197 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
198 Объявляет — const bool bMeshRotationActive = Owner->IsMeshRotationActive();
200 Объявляет — const FTransform& OwnerTM = Component->GetAsyncComponentToWorld();
201 Объявляет — const FVector ParentScale = OwnerTM.GetScale3D();
203 Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
204 Если (LODLevel->EventGenerator)
206   Записывает в EventPayload значение (FParticleEventInstancePayload*)(Owner->GetModuleInstanceData(LODLevel->EventGenerator))
207   Если (EventPayload && (EventPayload->bCollisionEventsPresent == false) && (EventPayload->bDeathEventsPresent == false))
211     Записывает в EventPayload значение NULL
215 Объявляет — FParticleCollisionInstancePayload* CollisionInstPayload = (FParticleCollisionInstancePayload*)(Owner->GetModuleInstanceData(this));
217 Объявляет — const TArray<FVector>& PlayerLocations = Component->GetPlayerLocations();
218 Объявляет — TArray<float> PlayerLODDistanceFactor = Component->GetPlayerLODDistanceFactor();
219 Объявляет — const int32 PlayerCount = PlayerLocations.Num();
221 Если (World->IsGameWorld())
223   Объявляет — bool bIgnoreAllCollision = false;
227   Если (bCollideOnlyIfVisible && ((World->TimeSeconds - Component->GetLastRenderTime()) > GParticleCollisionIgnoreInvisibleTime))
230     Записывает в bIgnoreAllCollision значение true
232   Иначе
235     Если (MaxCollisionDistance < UE_OLD_WORLD_MAX)
238       Если (Owner->ActiveParticles > 7)
240         Если (CollisionInstPayload->CurrentLODBoundsCheckCount == 0)
242           Объявляет — FBox BoundingBox;
243           Вызывает BoundingBox.Init()
244           Если (Component->Template && Component->Template->bUseFixedRelativeBoundingBox)
246             Записывает в BoundingBox значение Component->Template->FixedRelativeBoundingBox.TransformBy(OwnerTM)
248           Иначе
251             Записывает в BoundingBox значение Component->GetAsyncBounds().GetBox()
255           Записывает в bIgnoreAllCollision значение true
258           Объявляет — bool bCloseEnough = false;
259           Цикл — for (int32 PlyrIdx = 0; PlyrIdx < PlayerCount; PlyrIdx++)
263             Объявляет — float InvDistanceFactor = 1.0f / PlayerLODDistanceFactor[PlyrIdx];
264             Объявляет — FBox CheckBounds = BoundingBox;
265             Объявляет — FBox::FReal BoxExpansionValue = MaxCollisionDistance * InvDistanceFactor;
266             Обновляет BoxExpansionValue операцией += с BoxExpansionValue * 0.075f
268             Записывает в CheckBounds значение CheckBounds.ExpandBy(BoxExpansionValue)
269             Если (CheckBounds.IsInside(PlayerLocations[PlyrIdx]))
272               Записывает в bCloseEnough значение true
273               Выходит из ближайшего цикла или switch — break;
276           Если (bCloseEnough == true)
278             Записывает в bIgnoreAllCollision значение false
281         Операция — CollisionInstPayload->CurrentLODBoundsCheckCount++
283         Если (CollisionInstPayload->CurrentLODBoundsCheckCount > 30)
285           Записывает в CollisionInstPayload->CurrentLODBoundsCheckCount значение 0
291   Если (bIgnoreAllCollision == true)
296     Операция — BEGIN_UPDATE_LOOP
298     Обновляет Particle.Flags операцией |= с STATE_Particle_IgnoreCollisions
300     Операция — END_UPDATE_LOOP
301     Завершает вызов без значения
306   Цикл — for (int32 SquareIdx = 0; SquareIdx < PlayerLocations.Num(); SquareIdx++)
308     Обновляет PlayerLODDistanceFactor[SquareIdx] операцией *= с PlayerLODDistanceFactor[SquareIdx]
312 Объявляет — FVector::FReal SquaredMaxCollisionDistance = FMath::Square<FVector::FReal>(MaxCollisionDistance);
313 Операция — BEGIN_UPDATE_LOOP
315 Если ((Particle.Flags & STATE_Particle_CollisionIgnoreCheck) != 0)
317   Операция — CONTINUE_UPDATE_LOOP
320 Вызывает PARTICLE_ELEMENT(FParticleCollisionPayload, CollisionPayload)
321 Если ((Particle.Flags & STATE_Particle_DelayCollisions) != 0)
323   Если (CollisionPayload.Delay > Particle.RelativeTime)
325     Операция — CONTINUE_UPDATE_LOOP
327   Обновляет Particle.Flags операцией &= с ~STATE_Particle_DelayCollisions
330 Объявляет — FVector Location;
331 Объявляет — FVector OldLocation;
334 Записывает в Location значение Particle.Location + (FVector)Particle.Velocity * Context.DeltaTime
335 Если (LODLevel->RequiredModule->bUseLocalSpace)
338   Записывает в Location значение OwnerTM.TransformPosition(Location)
339   Записывает в OldLocation значение OwnerTM.TransformPosition(Particle.OldLocation)
341 Иначе
343   Записывает в OldLocation значение Particle.OldLocation
345 Объявляет — FVector Direction = (Location - OldLocation).GetSafeNormal();
348 Объявляет — FVector Size = (FVector)Particle.Size * ParentScale;
349 Объявляет — FVector Extent(0.0f);
352 Объявляет — UParticleModuleTypeDataMesh* MeshType = Cast<UParticleModuleTypeDataMesh>(LODLevel->TypeDataModule);
353 Если (MeshType && MeshType->Mesh)
355   Записывает в Extent значение MeshType->Mesh->GetBounds().BoxExtent
356   Записывает в Extent значение MeshType->bCollisionsConsiderPartilceSize ? Extent * Size : Extent
359 Объявляет — FHitResult Hit;
361 Записывает в Hit.Normal.X значение 0.0f
362 Записывает в Hit.Normal.Y значение 0.0f
363 Записывает в Hit.Normal.Z значение 0.0f
365 Объявляет — FVector End = Location + Direction * Size / DirScalar;
367 Если ((World->IsGameWorld() == true) && (MaxCollisionDistance < UE_OLD_WORLD_MAX))
370   Объявляет — bool bCloseEnough = false;
371   Цикл — for (int32 CheckIdx = 0; CheckIdx < PlayerCount; CheckIdx++)
373     Объявляет — float CheckValue = (PlayerLocations[CheckIdx] - End).SizeSquared() * PlayerLODDistanceFactor[CheckIdx];
374     Если (CheckValue < SquaredMaxCollisionDistance)
376       Записывает в bCloseEnough значение true
377       Выходит из ближайшего цикла или switch — break;
380   Если (bCloseEnough == false)
382     Обновляет Particle.Flags операцией |= с STATE_Particle_IgnoreCollisions
383     Операция — CONTINUE_UPDATE_LOOP
387 Объявляет — AActor* IgnoreActor = bIgnoreSourceActor ? Actor : NULL;
389 Если (PerformCollisionCheck(Owner, &Particle, Hit, IgnoreActor, End, OldLocation, Extent))
391   Объявляет — bool bDecrementMaxCount = true;
392   Объявляет — bool bIgnoreCollision = false;
393   Если (Hit.HitObjectHandle.IsValid())
395     Записывает в bDecrementMaxCount значение !bPawnsDoNotDecrementCount || !Hit.HitObjectHandle.DoesRepresentClass(APawn::StaticClass())
396     Записывает в bIgnoreCollision значение bIgnoreTriggerVolumes && Hit.HitObjectHandle.DoesRepresentClass(ATriggerBase::StaticClass())
400   Если (bIgnoreCollision == false)
402     Если (bDecrementMaxCount && (bOnlyVerticalNormalsDecrementCount == true))
404       Если ((Hit.Normal.IsNearlyZero() == false) && (FMath::Abs(Hit.Normal.Z) + VerticalFudgeFactor) < 1.0f)
407         Записывает в bDecrementMaxCount значение false
411     Если (bDecrementMaxCount)
413       Операция — CollisionPayload.UsedCollisions--
416     Если (CollisionPayload.UsedCollisions > 0)
418       Если (LODLevel->RequiredModule->bUseLocalSpace)
421         Объявляет — FVector OldVelocity = OwnerTM.TransformVector((FVector)Particle.Velocity);
422         Объявляет — FVector BaseVelocity = OwnerTM.TransformVector((FVector)Particle.BaseVelocity);
423         Записывает в BaseVelocity значение BaseVelocity.MirrorByVector(Hit.Normal) * (FVector)CollisionPayload.UsedDampingFactor
425         Записывает в Particle.BaseVelocity значение (FVector3f)OwnerTM.InverseTransformVector(BaseVelocity)
426         Записывает в Particle.BaseRotationRate значение Particle.BaseRotationRate * CollisionPayload.UsedDampingFactorRotation.X
427         Если (bMeshRotationActive && MeshRotationOffset > 0)
429           Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
430           Обновляет PayloadData->RotationRateBase операцией *= с CollisionPayload.UsedDampingFactorRotation
434         Объявляет — FVector NewVelocity = Direction.MirrorByVector(Hit.Normal) * (Location - OldLocation).Size() * (FVector)CollisionPayload.UsedDampingFactor;
435         Записывает в Particle.Velocity значение FVector3f::ZeroVector
438         Объявляет — FVector NewLocation = Location + NewVelocity * (1.f - Hit.Time);
439         Записывает в Particle.Location значение OwnerTM.InverseTransformPosition(NewLocation)
441         Если (bApplyPhysics)
443           Вызывает check(IsInGameThread())
444           Объявляет — UPrimitiveComponent* PrimitiveComponent = Hit.Component.Get();
445           Если (PrimitiveComponent && PrimitiveComponent->IsAnySimulatingPhysics())
447             Объявляет — FVector vImpulse;
448             Записывает в vImpulse значение -(NewVelocity - OldVelocity) * ParticleMass.GetValue(Particle.RelativeTime, Context.GetDistributionData())
449             Вызывает PrimitiveComponent->AddImpulseAtLocation(vImpulse, Hit.Location, Hit.BoneName)
453       Иначе
455         Объявляет — FVector vOldVelocity(Particle.Velocity);
458         Записывает в Particle.BaseVelocity значение Particle.BaseVelocity.MirrorByVector((FVector3f)Hit.Normal) * CollisionPayload.UsedDampingFactor
459         Записывает в Particle.BaseRotationRate значение Particle.BaseRotationRate * CollisionPayload.UsedDampingFactorRotation.X
460         Если (bMeshRotationActive && MeshRotationOffset > 0)
462           Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
463           Обновляет PayloadData->RotationRateBase операцией *= с CollisionPayload.UsedDampingFactorRotation
467         Объявляет — FVector vNewVelocity = Direction.MirrorByVector(Hit.Normal) * (Location - OldLocation).Size() * (FVector)CollisionPayload.UsedDampingFactor;
468         Записывает в Particle.Velocity значение FVector3f::ZeroVector
469         Обновляет Particle.Location операцией += с vNewVelocity * (1.f - Hit.Time)
471         Если (bApplyPhysics)
473           Вызывает check(IsInGameThread())
474           Объявляет — UPrimitiveComponent* PrimitiveComponent = Hit.Component.Get();
475           Если (PrimitiveComponent && PrimitiveComponent->IsAnySimulatingPhysics())
477             Объявляет — FVector vImpulse;
478             Записывает в vImpulse значение -(vNewVelocity - vOldVelocity) * ParticleMass.GetValue(Particle.RelativeTime, Context.GetDistributionData())
479             Вызывает PrimitiveComponent->AddImpulseAtLocation(vImpulse, Hit.Location, Hit.BoneName)
484       Если (EventPayload && (EventPayload->bCollisionEventsPresent == true))
486         Вызывает LODLevel->EventGenerator->HandleParticleCollision(Owner, EventPayload, &CollisionPayload, &Hit, &Particle, Direction)
489     Иначе
491       Если (LODLevel->RequiredModule->bUseLocalSpace == true)
493         Записывает в Size значение OwnerTM.TransformVector(Size)
495       Записывает в Particle.Location значение Hit.Location
496       Если (LODLevel->RequiredModule->bUseLocalSpace == true)
500         Записывает в Particle.Location значение OwnerTM.InverseTransformPosition(Particle.Location)
502       Выбор ветви — switch (CollisionCompletionOption)
504         Ветка EPCC_Kill
506           Если (EventPayload && (EventPayload->bDeathEventsPresent == true))
508             Вызывает LODLevel->EventGenerator->HandleParticleKilled(Owner, EventPayload, &Particle)
510           Операция — KILL_CURRENT_PARTICLE
512           Выходит из ближайшего цикла или switch — break;
513         Ветка EPCC_Freeze
515           Обновляет Particle.Flags операцией |= с STATE_Particle_Freeze
517           Выходит из ближайшего цикла или switch — break;
518         Ветка EPCC_HaltCollisions
520           Обновляет Particle.Flags операцией |= с STATE_Particle_IgnoreCollisions
522           Выходит из ближайшего цикла или switch — break;
523         Ветка EPCC_FreezeTranslation
525           Обновляет Particle.Flags операцией |= с STATE_Particle_FreezeTranslation
527           Выходит из ближайшего цикла или switch — break;
528         Ветка EPCC_FreezeRotation
530           Обновляет Particle.Flags операцией |= с STATE_Particle_FreezeRotation
532           Выходит из ближайшего цикла или switch — break;
533         Ветка EPCC_FreezeMovement
535           Обновляет Particle.Flags операцией |= с STATE_Particle_FreezeRotation
536           Обновляет Particle.Flags операцией |= с STATE_Particle_FreezeTranslation
538           Выходит из ближайшего цикла или switch — break;
541       Если (EventPayload && (EventPayload->bCollisionEventsPresent == true))
543         Вызывает LODLevel->EventGenerator->HandleParticleCollision(Owner, EventPayload, &CollisionPayload, &Hit, &Particle, Direction)
546     Обновляет Particle.Flags операцией |= с STATE_Particle_CollisionHasOccurred
550 Операция — END_UPDATE_LOOP
```

<a id="sym-1342595"></a>

## UParticleModuleCollision::CanTickInAnyThread

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 553 · function

```
bool UParticleModuleCollision::CanTickInAnyThread()
```

Возвращает результат применения оператора ! к bApplyPhysics.

AST · строки 553–556

```
555 Возвращает !bApplyPhysics
```

<a id="sym-1342596"></a>

## UParticleModuleCollision::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 558 · function

```
void UParticleModuleCollision::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 558–567

```
560 Объявляет — UDistributionFloatUniform* MaxCollDist = Cast<UDistributionFloatUniform>(MaxCollisions.Distribution);
561 Если (MaxCollDist)
563   Записывает в MaxCollDist->Min значение 1.0f
564   Записывает в MaxCollDist->Max значение 1.0f
565   Записывает в MaxCollDist->bIsDirty значение true
```

<a id="sym-1342597"></a>

## UParticleModuleCollision::GenerateLODModuleValues

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 569 · function

```
bool UParticleModuleCollision::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 569–574

```
573 Возвращает true
```

<a id="sym-1342598"></a>

## UParticleModuleCollision::PerformCollisionCheck

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 577 · function

```
bool UParticleModuleCollision::PerformCollisionCheck(FParticleEmitterInstance * Owner,FBaseParticle * InParticle,FHitResult & Hit,AActor * SourceActor,const FVector & End,const FVector & Start,const FVector & Extent)
```

AST · строки 577–583

```
580 Объявляет — UParticleSystemComponent* Component = Owner->Component.AsComponent();
581 Вызывает check(Component)
582 Возвращает Component->ParticleLineCheck(Hit, SourceActor, End, Start, Extent, ObjectParams)
```

<a id="sym-1342599"></a>

## UParticleModuleCollisionGPU::UParticleModuleCollisionGPU

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 589 · function

```
UParticleModuleCollisionGPU::UParticleModuleCollisionGPU(const FObjectInitializer & ObjectInitializer)
```

AST · строки 589–600

```
590 Инициализирует — : Super(ObjectInitializer) , Friction(0.0f) , RandomSpread(0.0f) , RandomDistribution(2.0f) , RadiusScale(1.0f) , RadiusBias(0.0f) , Response(EParticleCollisionResponse::Bounce)
598 Записывает в bSpawnModule значение false
599 Записывает в bUpdateModule значение false
```

<a id="sym-1342600"></a>

## UParticleModuleCollisionGPU::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 602 · function

```
void UParticleModuleCollisionGPU::InitializeDefaults()
```

AST · строки 602–617

```
604 Если (!Resilience.IsCreated())
606   Объявляет — UDistributionFloatConstant* ResilienceDistribution = NewObject<UDistributionFloatConstant>(this, TEXT("ResilienceDistribution"));
607   Записывает в ResilienceDistribution->Constant значение 0.5f
608   Записывает в Resilience.Distribution значение ResilienceDistribution
611 Если (!ResilienceScaleOverLife.IsCreated())
613   Объявляет — UDistributionFloatConstant* ResilienceScaleOverLifeDistribution = NewObject<UDistributionFloatConstant>(this, TEXT("ResilienceScaleOverLifeDistribution"));
614   Записывает в ResilienceScaleOverLifeDistribution->Constant значение 1.0f
615   Записывает в ResilienceScaleOverLife.Distribution значение ResilienceScaleOverLifeDistribution
```

<a id="sym-1342601"></a>

## UParticleModuleCollisionGPU::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 619 · function

```
void UParticleModuleCollisionGPU::PostInitProperties()
```

AST · строки 619–626

```
621 Вызывает Super::PostInitProperties()
622 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
624   Вызывает InitializeDefaults()
```

<a id="sym-1342602"></a>

## UParticleModuleCollisionGPU::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 629 · function

```
void UParticleModuleCollisionGPU::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 629–633

```
631 Вызывает InitializeDefaults()
632 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342603"></a>

## UParticleModuleCollisionGPU::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 636 · function

```
void UParticleModuleCollisionGPU::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 636–649

```
638 Объявляет — UDistributionFloatConstant* ResilienceDistribution = Cast<UDistributionFloatConstant>(Resilience.Distribution);
639 Если (ResilienceDistribution)
641   Записывает в ResilienceDistribution->Constant значение 0.75f
644 Объявляет — UDistributionFloatConstant* ResilienceScaleOverLifeDistribution = Cast<UDistributionFloatConstant>(ResilienceScaleOverLife.Distribution);
645 Если (ResilienceScaleOverLifeDistribution)
647   Записывает в ResilienceScaleOverLifeDistribution->Constant значение 1.0f
```

<a id="sym-1342604"></a>

## UParticleModuleCollisionGPU::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 651 · function

```
void UParticleModuleCollisionGPU::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 651–663

```
653 Записывает в EmitterInfo.bEnableCollision значение true
654 Записывает в EmitterInfo.CollisionMode значение CollisionMode
655 Записывает в EmitterInfo.CollisionResponse значение Response
656 Записывает в EmitterInfo.CollisionRadiusScale значение RadiusScale
657 Записывает в EmitterInfo.CollisionRadiusBias значение RadiusBias
658 Записывает в EmitterInfo.CollisionRandomSpread значение RandomSpread
659 Записывает в EmitterInfo.CollisionRandomDistribution значение RandomDistribution
660 Записывает в EmitterInfo.Friction значение Friction
661 Вызывает EmitterInfo.Resilience.Initialize(Resilience.Distribution)
662 Вызывает EmitterInfo.ResilienceScaleOverLife.Initialize(ResilienceScaleOverLife.Distribution)
```

<a id="sym-1342605"></a>

## UParticleModuleCollisionGPU::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Collision.cpp, строка 666 · function

```
bool UParticleModuleCollisionGPU::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 666–714

```
668 Вызывает check(LODLevel)
670 Объявляет — UMaterialInterface* Material = NULL;
671 Если (LODLevel->RequiredModule)
673   Записывает в Material значение LODLevel->RequiredModule->Material
675 Если (Material == NULL)
677   Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
679 Вызывает check(Material)
681 Объявляет — bool bIsOpaqueOrMasked = true;
682 Объявляет — UWorld* World = GetWorld();
683 Объявляет — const FMaterialResource* MaterialResource = Material->GetMaterialResource(World ? GetFeatureLevelShaderPlatform_Checked(World->GetFeatureLevel()) : GMaxRHIShaderPlatform);
684 Если (MaterialResource)
686   Записывает в bIsOpaqueOrMasked значение IsOpaqueOrMaskedBlendMode(*MaterialResource)
689 Если (CollisionMode == EParticleCollisionMode::SceneDepth && bIsOpaqueOrMasked)
691   Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "CollisionOnOpaqueEmitter", "Scene depth collision cannot be used on emitters with an opaque material.").ToString()
692   Возвращает false
695 Если (CollisionMode == EParticleCollisionMode::DistanceField)
697   Если (DoesProjectSupportDistanceFields())
699     Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "CollisionWithoutDistanceField", "Distance Field collision requires the 'Generate Mesh Distance Fields' Renderer project setting to be enabled.").ToString()
700     Возвращает false
704 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
706   Если (!IsDistributionAllowedOnGPU(ResilienceScaleOverLife.Distribution))
708     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "ResilienceScaleOverLife" ).ToString()
709     Возвращает false
713 Возвращает true
```

<a id="sym-1342606"></a>

## UParticleModuleColorBase::UParticleModuleColorBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 30 · function

```
UParticleModuleColorBase::UParticleModuleColorBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–33

```
31 Инициализирует — : Super(ObjectInitializer)
32 Пустое тело функции.
```

<a id="sym-1342607"></a>

## UParticleModuleColor::UParticleModuleColor

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 43 · function

```
UParticleModuleColor::UParticleModuleColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–50

```
44 Инициализирует — : Super(ObjectInitializer)
46 Записывает в bSpawnModule значение true
47 Записывает в bUpdateModule значение false
48 Записывает в bCurvesAsColor значение true
49 Записывает в bClampAlpha значение true
```

<a id="sym-1342608"></a>

## UParticleModuleColor::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 52 · function

```
void UParticleModuleColor::InitializeDefaults()
```

AST · строки 52–65

```
54 Если (!StartColor.IsCreated())
56   Записывает в StartColor.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionStartColor"))
59 Если (!StartAlpha.IsCreated())
61   Объявляет — UDistributionFloatConstant* DistributionStartAlpha = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStartAlpha"));
62   Записывает в DistributionStartAlpha->Constant значение 1.0f
63   Записывает в StartAlpha.Distribution значение DistributionStartAlpha
```

<a id="sym-1342609"></a>

## UParticleModuleColor::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 67 · function

```
void UParticleModuleColor::PostInitProperties()
```

AST · строки 67–74

```
69 Вызывает Super::PostInitProperties()
70 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
72   Вызывает InitializeDefaults()
```

<a id="sym-1342610"></a>

## UParticleModuleColor::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 76 · function

```
void UParticleModuleColor::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 76–88

```
78 Объявляет — FVector InitialColor;
79 Объявляет — float InitialAlpha;
82 Объявляет — FRandomStream RandomStream(GetTypeHash(GetName()));
83 Записывает в InitialColor значение StartColor.GetValue(0.0f, nullptr, 0, &RandomStream)
84 Записывает в InitialAlpha значение StartAlpha.GetValue(0.0f, nullptr, &RandomStream)
86 Вызывает EmitterInfo.ColorScale.InitializeWithConstant( InitialColor )
87 Вызывает EmitterInfo.AlphaScale.InitializeWithConstant( InitialAlpha )
```

<a id="sym-1342611"></a>

## UParticleModuleColor::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 91 · function

```
void UParticleModuleColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 91–118

```
93 Вызывает InitializeDefaults()
95 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
96 Если (PropertyThatChanged)
98   Если (PropertyThatChanged->GetFName() == FName("bClampAlpha"))
100     Объявляет — UObject* OuterObj = GetOuter();
101     Вызывает check(OuterObj)
102     Объявляет — UParticleLODLevel* LODLevel = Cast<UParticleLODLevel>(OuterObj);
103     Если (LODLevel)
106       Вызывает UE_LOGF(LogParticles, Warning, "UParticleModuleColor has an incorrect outer... run FixupEmitters on package %ls", *(OuterObj->GetOutermost()->GetPathName()))
108       Записывает в OuterObj значение LODLevel->GetOuter()
109       Объявляет — UParticleEmitter* Emitter = Cast<UParticleEmitter>(OuterObj);
110       Вызывает check(Emitter)
111       Записывает в OuterObj значение Emitter->GetOuter()
113     Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(OuterObj);
114     Вызывает PartSys->UpdateColorModuleClampAlpha(this)
117 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342612"></a>

## UParticleModuleColor::AddModuleCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 121 · function

```
bool UParticleModuleColor::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 121–153

```
123 Объявляет — bool bNewCurve = false;
124 Ветка препроцессора — #if WITH_EDITORONLY_DATA
126   Цикл — for (TFieldIterator<FStructProperty> It(GetClass()); It; ++It)
129     Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(*It, (uint8*)this);
130     Если (Distribution)
132       Объявляет — FCurveEdEntry* Curve = NULL;
133       Если (Distribution->IsA(UDistributionFloat::StaticClass()))
135         Если (bClampAlpha == true)
137           Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true, true, 0.0f, 1.0f)
139         Иначе
141           Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true)
144       Иначе
146         Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true)
148       Вызывает OutCurveEntries.Add( Curve )
152 Возвращает bNewCurve
```

<a id="sym-1342613"></a>

## UParticleModuleColor::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 155 · function

```
void UParticleModuleColor::Spawn(const FSpawnContext & Context)
```

AST · строки 155–158

```
157 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342614"></a>

## UParticleModuleColor::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 161 · function

```
void UParticleModuleColor::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 161–172

```
163 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
165 Операция — SPAWN_INIT
167 Объявляет — FVector3f ColorVec = (FVector3f)StartColor.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
168 Объявляет — float Alpha = StartAlpha.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
169 Вызывает Particle_SetColorFromVector(ColorVec, Alpha, Particle.Color)
170 Записывает в Particle.BaseColor значение Particle.Color
```

<a id="sym-1342615"></a>

## UParticleModuleColor::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 174 · function

```
void UParticleModuleColor::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 174–183

```
176 Объявляет — UDistributionVectorConstant* StartColorDist = Cast<UDistributionVectorConstant>(StartColor.Distribution);
177 Если (StartColorDist)
179   Записывает в StartColorDist->Constant значение FVector(1.0f,1.0f,1.0f)
180   Записывает в StartColorDist->bIsDirty значение true
```

<a id="sym-1342616"></a>

## UParticleModuleColor_Seeded::UParticleModuleColor_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 188 · function

```
UParticleModuleColor_Seeded::UParticleModuleColor_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–194

```
189 Инициализирует — : Super(ObjectInitializer)
191 Записывает в bSpawnModule значение true
192 Записывает в bSupportsRandomSeed значение true
193 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342617"></a>

## UParticleModuleColor_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 196 · function

```
void UParticleModuleColor_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 196–203

```
198 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
200   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
201   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342618"></a>

## UParticleModuleColorOverLife::UParticleModuleColorOverLife

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 208 · function

```
UParticleModuleColorOverLife::UParticleModuleColorOverLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 208–215

```
209 Инициализирует — : Super(ObjectInitializer)
211 Записывает в bSpawnModule значение true
212 Записывает в bUpdateModule значение true
213 Записывает в bCurvesAsColor значение true
214 Записывает в bClampAlpha значение true
```

<a id="sym-1342619"></a>

## UParticleModuleColorOverLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 217 · function

```
void UParticleModuleColorOverLife::InitializeDefaults()
```

AST · строки 217–230

```
219 Если (!ColorOverLife.IsCreated())
221   Записывает в ColorOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionColorOverLife"))
224 Если (!AlphaOverLife.IsCreated())
226   Объявляет — UDistributionFloatConstant* DistributionAlphaOverLife = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionAlphaOverLife"));
227   Записывает в DistributionAlphaOverLife->Constant значение 1.0f
228   Записывает в AlphaOverLife.Distribution значение DistributionAlphaOverLife
```

<a id="sym-1342620"></a>

## UParticleModuleColorOverLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 232 · function

```
void UParticleModuleColorOverLife::PostInitProperties()
```

AST · строки 232–243

```
234 Вызывает Super::PostInitProperties()
235 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
237   Записывает в ColorOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionColorOverLife"))
239   Объявляет — UDistributionFloatConstant* DistributionAlphaOverLife = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionAlphaOverLife"));
240   Записывает в DistributionAlphaOverLife->Constant значение 1.0f
241   Записывает в AlphaOverLife.Distribution значение DistributionAlphaOverLife
```

<a id="sym-1342621"></a>

## UParticleModuleColorOverLife::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 245 · function

```
void UParticleModuleColorOverLife::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 245–283

```
247 Объявляет — bool ScaleColor = true;
248 Объявляет — bool ScaleAlpha = true;
249 Если (IsUsedInGPUEmitter())
251   Если ( ColorOverLife.Distribution->IsA( UDistributionVectorParticleParameter::StaticClass() ) )
253     Записывает в EmitterInfo.DynamicColor значение ColorOverLife
254     Ветка препроцессора — #if WITH_EDITOR
255       Записывает в EmitterInfo.DynamicColor.Distribution->bIsDirty значение true
256       Вызывает EmitterInfo.DynamicColor.Initialize()
258     Записывает в ScaleColor значение false
259     Вызывает EmitterInfo.ColorScale.InitializeWithConstant( FVector(1.0f, 1.0f, 1.0f) )
262   Если ( AlphaOverLife.Distribution->IsA( UDistributionFloatParticleParameter::StaticClass() ) )
264     Записывает в EmitterInfo.DynamicAlpha значение AlphaOverLife
265     Ветка препроцессора — #if WITH_EDITOR
266       Записывает в EmitterInfo.DynamicAlpha.Distribution->bIsDirty значение true
267       Вызывает EmitterInfo.DynamicAlpha.Initialize()
269     Записывает в ScaleAlpha значение false
270     Вызывает EmitterInfo.AlphaScale.InitializeWithConstant(1.0f)
274 Если ( ScaleColor )
276   Вызывает EmitterInfo.ColorScale.Initialize( ColorOverLife.Distribution )
279 Если ( ScaleAlpha )
281   Вызывает EmitterInfo.AlphaScale.Initialize( AlphaOverLife.Distribution )
```

<a id="sym-1342622"></a>

## UParticleModuleColorOverLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 286 · function

```
void UParticleModuleColorOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 286–314

```
288 Вызывает InitializeDefaults()
290 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
291 Если (PropertyThatChanged)
293   Если (PropertyThatChanged->GetFName() == FName("bClampAlpha"))
295     Объявляет — UObject* OuterObj = GetOuter();
296     Вызывает check(OuterObj)
297     Объявляет — UParticleLODLevel* LODLevel = Cast<UParticleLODLevel>(OuterObj);
298     Если (LODLevel)
301       Вызывает UE_LOGF(LogParticles, Warning, "UParticleModuleColorOverLife has an incorrect outer... run FixupEmitters on package %ls", *(OuterObj->GetOutermost()->GetPathName()))
303       Записывает в OuterObj значение LODLevel->GetOuter()
304       Объявляет — UParticleEmitter* Emitter = Cast<UParticleEmitter>(OuterObj);
305       Вызывает check(Emitter)
306       Записывает в OuterObj значение Emitter->GetOuter()
308     Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(OuterObj);
310     Вызывает PartSys->UpdateColorModuleClampAlpha(this)
313 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342623"></a>

## UParticleModuleColorOverLife::AddModuleCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 317 · function

```
bool UParticleModuleColorOverLife::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 317–351

```
319 Объявляет — bool bNewCurve = false;
320 Ветка препроцессора — #if WITH_EDITORONLY_DATA
322   Цикл — for (TFieldIterator<FStructProperty> It(GetClass()); It; ++It)
325     Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(*It, (uint8*)this);
326     Если (Distribution)
328       Объявляет — FCurveEdEntry* Curve = NULL;
329       Если (Distribution->IsA(UDistributionFloat::StaticClass()))
332         Если (bClampAlpha == true)
334           Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true, true, 0.0f, 1.0f)
336         Иначе
338           Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true)
341       Иначе
344         Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distribution, It->GetName(), ModuleEditorColor, &Curve, true, true)
346       Вызывает OutCurveEntries.Add( Curve )
350 Возвращает bNewCurve
```

<a id="sym-1342624"></a>

## UParticleModuleColorOverLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 353 · function

```
void UParticleModuleColorOverLife::Spawn(const FSpawnContext & Context)
```

AST · строки 353–368

```
355 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
357 Операция — SPAWN_INIT
358 Объявляет — FVector ColorVec = ColorOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
359 Объявляет — float fAlpha = AlphaOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData());
360 Записывает в Particle.Color.R значение UE_REAL_TO_FLOAT(ColorVec.X)
361 Записывает в Particle.BaseColor.R значение UE_REAL_TO_FLOAT(ColorVec.X)
362 Записывает в Particle.Color.G значение UE_REAL_TO_FLOAT(ColorVec.Y)
363 Записывает в Particle.BaseColor.G значение UE_REAL_TO_FLOAT(ColorVec.Y)
364 Записывает в Particle.Color.B значение UE_REAL_TO_FLOAT(ColorVec.Z)
365 Записывает в Particle.BaseColor.B значение UE_REAL_TO_FLOAT(ColorVec.Z)
366 Записывает в Particle.Color.A значение fAlpha
367 Записывает в Particle.BaseColor.A значение fAlpha
```

<a id="sym-1342625"></a>

## UParticleModuleColorOverLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 370 · function

```
void UParticleModuleColorOverLife::Update(const FUpdateContext & Context)
```

AST · строки 370–411

```
372 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
373 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
376   Завершает вызов без значения
378 Объявляет — const FRawDistribution* FastColorOverLife = ColorOverLife.GetFastRawDistribution();
379 Объявляет — const FRawDistribution* FastAlphaOverLife = AlphaOverLife.GetFastRawDistribution();
380 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
381 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
382 Если ( FastColorOverLife && FastAlphaOverLife )
385   Операция — BEGIN_UPDATE_LOOP
387   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
388   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
389   Вызывает FastColorOverLife->GetValue3None(Particle.RelativeTime, &Particle.Color.R)
390   Вызывает FastAlphaOverLife->GetValue1None(Particle.RelativeTime, &Particle.Color.A)
392   Операция — END_UPDATE_LOOP
394 Иначе
396   Объявляет — FVector ColorVec;
397   Объявляет — float fAlpha;
398   Операция — BEGIN_UPDATE_LOOP
400   Записывает в ColorVec значение ColorOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
401   Записывает в fAlpha значение AlphaOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
402   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
403   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
404   Записывает в Particle.Color.R значение UE_REAL_TO_FLOAT(ColorVec.X)
405   Записывает в Particle.Color.G значение UE_REAL_TO_FLOAT(ColorVec.Y)
406   Записывает в Particle.Color.B значение UE_REAL_TO_FLOAT(ColorVec.Z)
407   Записывает в Particle.Color.A значение fAlpha
409   Операция — END_UPDATE_LOOP
```

<a id="sym-1342626"></a>

## UParticleModuleColorOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 413 · function

```
void UParticleModuleColorOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 413–457

```
415 Записывает в ColorOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this)
416 Объявляет — UDistributionVectorConstantCurve* ColorOverLifeDist = Cast<UDistributionVectorConstantCurve>(ColorOverLife.Distribution);
417 Если (ColorOverLifeDist)
420   Цикл — for (int32 Key = 0; Key < 2; Key++)
422     Объявляет — int32 KeyIndex = ColorOverLifeDist->CreateNewKey(Key * 1.0f);
423     Цикл — for (int32 SubIndex = 0; SubIndex < 3; SubIndex++)
425       Если (Key == 0)
427         Вызывает ColorOverLifeDist->SetKeyOut(SubIndex, KeyIndex, 1.0f)
429       Иначе
431         Вызывает ColorOverLifeDist->SetKeyOut(SubIndex, KeyIndex, 0.0f)
435   Записывает в ColorOverLifeDist->bIsDirty значение true
438 Записывает в AlphaOverLife.Distribution значение NewObject<UDistributionFloatConstantCurve>(this)
439 Объявляет — UDistributionFloatConstantCurve* AlphaOverLifeDist = Cast<UDistributionFloatConstantCurve>(AlphaOverLife.Distribution);
440 Если (AlphaOverLifeDist)
443   Цикл — for (int32 Key = 0; Key < 2; Key++)
445     Объявляет — int32 KeyIndex = AlphaOverLifeDist->CreateNewKey(Key * 1.0f);
446     Если (Key == 0)
448       Вызывает AlphaOverLifeDist->SetKeyOut(0, KeyIndex, 1.0f)
450     Иначе
452       Вызывает AlphaOverLifeDist->SetKeyOut(0, KeyIndex, 0.0f)
455   Записывает в AlphaOverLifeDist->bIsDirty значение true
```

<a id="sym-1342627"></a>

## UParticleModuleColorScaleOverLife::UParticleModuleColorScaleOverLife

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 462 · function

```
UParticleModuleColorScaleOverLife::UParticleModuleColorScaleOverLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 462–468

```
463 Инициализирует — : Super(ObjectInitializer)
465 Записывает в bSpawnModule значение true
466 Записывает в bUpdateModule значение true
467 Записывает в bCurvesAsColor значение true
```

<a id="sym-1342628"></a>

## UParticleModuleColorScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 470 · function

```
void UParticleModuleColorScaleOverLife::InitializeDefaults()
```

AST · строки 470–483

```
472 Если (!ColorScaleOverLife.IsCreated())
474   Записывает в ColorScaleOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionColorScaleOverLife"))
477 Если (!AlphaScaleOverLife.IsCreated())
479   Объявляет — UDistributionFloatConstant* DistributionAlphaScaleOverLife = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionAlphaScaleOverLife"));
480   Записывает в DistributionAlphaScaleOverLife->Constant значение 1.0f
481   Записывает в AlphaScaleOverLife.Distribution значение DistributionAlphaScaleOverLife
```

<a id="sym-1342629"></a>

## UParticleModuleColorScaleOverLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 485 · function

```
void UParticleModuleColorScaleOverLife::PostInitProperties()
```

AST · строки 485–492

```
487 Вызывает Super::PostInitProperties()
488 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
490   Вызывает InitializeDefaults()
```

<a id="sym-1342630"></a>

## UParticleModuleColorScaleOverLife::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 494 · function

```
void UParticleModuleColorScaleOverLife::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 494–531

```
496 Объявляет — bool ScaleColor = true;
497 Объявляет — bool ScaleAlpha = true;
499 Если (IsUsedInGPUEmitter())
501   Если ( ColorScaleOverLife.Distribution->IsA( UDistributionVectorParticleParameter::StaticClass() ) )
503     Записывает в EmitterInfo.DynamicColorScale значение ColorScaleOverLife
504     Ветка препроцессора — #if WITH_EDITOR
505       Записывает в EmitterInfo.DynamicColorScale.Distribution->bIsDirty значение true
506       Вызывает EmitterInfo.DynamicColorScale.Initialize()
508     Записывает в ScaleColor значение false
511   Если ( AlphaScaleOverLife.Distribution->IsA( UDistributionFloatParticleParameter::StaticClass() ) )
513     Записывает в EmitterInfo.DynamicAlphaScale значение AlphaScaleOverLife
514     Ветка препроцессора — #if WITH_EDITOR
515       Записывает в EmitterInfo.DynamicAlphaScale.Distribution->bIsDirty значение true
516       Вызывает EmitterInfo.DynamicAlphaScale.Initialize()
518     Записывает в ScaleAlpha значение false
522 Если ( ScaleColor )
524   Вызывает EmitterInfo.ColorScale.ScaleByVectorDistribution( ColorScaleOverLife.Distribution )
527 Если ( ScaleAlpha )
529   Вызывает EmitterInfo.AlphaScale.ScaleByDistribution( AlphaScaleOverLife.Distribution )
```

<a id="sym-1342631"></a>

## UParticleModuleColorScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 534 · function

```
void UParticleModuleColorScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 534–538

```
536 Вызывает InitializeDefaults()
537 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342632"></a>

## UParticleModuleColorScaleOverLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 541 · function

```
void UParticleModuleColorScaleOverLife::Spawn(const FSpawnContext & Context)
```

AST · строки 541–564

```
543 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
545 Операция — SPAWN_INIT
546 Объявляет — FVector ColorVec;
547 Объявляет — float fAlpha;
549 Если (bEmitterTime)
551   Записывает в ColorVec значение ColorScaleOverLife.GetValue(Owner->EmitterTime, Context.GetDistributionData())
552   Записывает в fAlpha значение AlphaScaleOverLife.GetValue(Owner->EmitterTime, Context.GetDistributionData())
554 Иначе
556   Записывает в ColorVec значение ColorScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
557   Записывает в fAlpha значение AlphaScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
560 Обновляет Particle.Color.R операцией *= с UE_REAL_TO_FLOAT(ColorVec.X)
561 Обновляет Particle.Color.G операцией *= с UE_REAL_TO_FLOAT(ColorVec.Y)
562 Обновляет Particle.Color.B операцией *= с UE_REAL_TO_FLOAT(ColorVec.Z)
563 Обновляет Particle.Color.A операцией *= с fAlpha
```

<a id="sym-1342633"></a>

## UParticleModuleColorScaleOverLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 566 · function

```
void UParticleModuleColorScaleOverLife::Update(const FUpdateContext & Context)
```

AST · строки 566–628

```
568 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
569 Объявляет — const FRawDistribution* FastColorScaleOverLife = ColorScaleOverLife.GetFastRawDistribution();
570 Объявляет — const FRawDistribution* FastAlphaScaleOverLife = AlphaScaleOverLife.GetFastRawDistribution();
571 Объявляет — FVector3f ColorVec;
572 Объявляет — float fAlpha;
573 Если ( FastColorScaleOverLife && FastAlphaScaleOverLife )
576   Если (bEmitterTime)
578     Операция — BEGIN_UPDATE_LOOP
580     Вызывает FastColorScaleOverLife->GetValue3None(Owner->EmitterTime, &ColorVec.X)
581     Вызывает FastAlphaScaleOverLife->GetValue1None(Owner->EmitterTime, &fAlpha)
582     Обновляет Particle.Color.R операцией *= с ColorVec.X
583     Обновляет Particle.Color.G операцией *= с ColorVec.Y
584     Обновляет Particle.Color.B операцией *= с ColorVec.Z
585     Обновляет Particle.Color.A операцией *= с fAlpha
587     Операция — END_UPDATE_LOOP
589   Иначе
591     Операция — BEGIN_UPDATE_LOOP
593     Вызывает FastColorScaleOverLife->GetValue3None(Particle.RelativeTime, &ColorVec.X)
594     Вызывает FastAlphaScaleOverLife->GetValue1None(Particle.RelativeTime, &fAlpha)
595     Обновляет Particle.Color.R операцией *= с ColorVec.X
596     Обновляет Particle.Color.G операцией *= с ColorVec.Y
597     Обновляет Particle.Color.B операцией *= с ColorVec.Z
598     Обновляет Particle.Color.A операцией *= с fAlpha
600     Операция — END_UPDATE_LOOP
603 Иначе
605   Если (bEmitterTime)
607     Операция — BEGIN_UPDATE_LOOP
608     Записывает в ColorVec значение FVector3f(ColorScaleOverLife.GetValue(Owner->EmitterTime, Context.GetDistributionData()))
609     Записывает в fAlpha значение AlphaScaleOverLife.GetValue(Owner->EmitterTime, Context.GetDistributionData())
610     Обновляет Particle.Color.R операцией *= с ColorVec.X
611     Обновляет Particle.Color.G операцией *= с ColorVec.Y
612     Обновляет Particle.Color.B операцией *= с ColorVec.Z
613     Обновляет Particle.Color.A операцией *= с fAlpha
614     Операция — END_UPDATE_LOOP
616   Иначе
618     Операция — BEGIN_UPDATE_LOOP
619     Записывает в ColorVec значение FVector3f(ColorScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()))
620     Записывает в fAlpha значение AlphaScaleOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
621     Обновляет Particle.Color.R операцией *= с ColorVec.X
622     Обновляет Particle.Color.G операцией *= с ColorVec.Y
623     Обновляет Particle.Color.B операцией *= с ColorVec.Z
624     Обновляет Particle.Color.A операцией *= с fAlpha
625     Операция — END_UPDATE_LOOP
```

<a id="sym-1342634"></a>

## UParticleModuleColorScaleOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 630 · function

```
void UParticleModuleColorScaleOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 630–647

```
632 Записывает в ColorScaleOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this)
633 Объявляет — UDistributionVectorConstantCurve* ColorScaleOverLifeDist = Cast<UDistributionVectorConstantCurve>(ColorScaleOverLife.Distribution);
634 Если (ColorScaleOverLifeDist)
637   Цикл — for (int32 Key = 0; Key < 2; Key++)
639     Объявляет — int32 KeyIndex = ColorScaleOverLifeDist->CreateNewKey(Key * 1.0f);
640     Цикл — for (int32 SubIndex = 0; SubIndex < 3; SubIndex++)
642       Вызывает ColorScaleOverLifeDist->SetKeyOut(SubIndex, KeyIndex, 1.0f)
645   Записывает в ColorScaleOverLifeDist->bIsDirty значение true
```

<a id="sym-1342635"></a>

## UParticleModuleColorScaleOverLife::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 650 · function

```
int32 UParticleModuleColorScaleOverLife::GetNumberOfCustomMenuOptions() const
```

AST · строки 650–653

```
652 Возвращает 1
```

<a id="sym-1342636"></a>

## UParticleModuleColorScaleOverLife::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 655 · function

```
bool UParticleModuleColorScaleOverLife::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

AST · строки 655–663

```
657 Если (InEntryIndex == 0)
659   Записывает в OutDisplayString значение NSLOCTEXT("UnrealEd", "Module_ColorScaleOverLife_SetupParticleParam", "Set up particle parameter").ToString()
660   Возвращает true
662 Возвращает false
```

<a id="sym-1342637"></a>

## UParticleModuleColorScaleOverLife::PerformCustomMenuEntry

Source/Runtime/Engine/Private/Particles/ParticleModules_Color.cpp, строка 665 · function

```
bool UParticleModuleColorScaleOverLife::PerformCustomMenuEntry(int32 InEntryIndex)
```

AST · строки 665–697

```
667 Если (GIsEditor == true)
669   Если (InEntryIndex == 0)
671     Вызывает UE_LOGF(LogParticles, Log, "Setup color scale over life for particle param!")
672     Записывает в ColorScaleOverLife.Distribution значение NewObject<UDistributionVectorParticleParameter>(this)
673     Объявляет — UDistributionVectorParticleParameter* ColorDist = Cast<UDistributionVectorParticleParameter>(ColorScaleOverLife.Distribution);
674     Если (ColorDist)
676       Записывает в ColorDist->ParameterName значение FName("InstanceColorScaleOverLife")
677       Записывает в ColorDist->ParamModes[0] значение DPM_Direct
678       Записывает в ColorDist->ParamModes[1] значение DPM_Direct
679       Записывает в ColorDist->ParamModes[2] значение DPM_Direct
680       Записывает в ColorDist->Constant значение FVector(1.0f)
681       Записывает в ColorDist->bIsDirty значение true
684     Записывает в AlphaScaleOverLife.Distribution значение NewObject<UDistributionFloatParticleParameter>(this)
685     Объявляет — UDistributionFloatParticleParameter* AlphaDist = Cast<UDistributionFloatParticleParameter>(AlphaScaleOverLife.Distribution);
686     Если (AlphaDist)
688       Записывает в AlphaDist->ParameterName значение FName("InstanceAlphaScaleOverLife")
689       Записывает в AlphaDist->ParamMode значение DPM_Direct
690       Записывает в AlphaDist->Constant значение 1.0f
691       Записывает в AlphaDist->bIsDirty значение true
694   Возвращает true
696 Возвращает false
```

<a id="sym-1342638"></a>

## UParticleModuleEventSendToGame::UParticleModuleEventSendToGame

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 31 · function

```
UParticleModuleEventSendToGame::UParticleModuleEventSendToGame(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–34

```
32 Инициализирует — : Super(ObjectInitializer)
33 Пустое тело функции.
```

<a id="sym-1342639"></a>

## UParticleModuleEventBase::UParticleModuleEventBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 39 · function

```
UParticleModuleEventBase::UParticleModuleEventBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–42

```
40 Инициализирует — : Super(ObjectInitializer)
41 Пустое тело функции.
```

<a id="sym-1342640"></a>

## UParticleModuleEventGenerator::UParticleModuleEventGenerator

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 47 · function

```
UParticleModuleEventGenerator::UParticleModuleEventGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–52

```
48 Инициализирует — : Super(ObjectInitializer)
50 Записывает в bSpawnModule значение true
51 Записывает в bUpdateModule значение true
```

<a id="sym-1342641"></a>

## UParticleModuleEventGenerator::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 54 · function

```
void UParticleModuleEventGenerator::Spawn(const FSpawnContext & Context)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1342642"></a>

## UParticleModuleEventGenerator::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 58 · function

```
void UParticleModuleEventGenerator::Update(const FUpdateContext & Context)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1342643"></a>

## UParticleModuleEventGenerator::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 62 · function

```
uint32 UParticleModuleEventGenerator::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

AST · строки 62–65

```
64 Возвращает 0
```

<a id="sym-1342644"></a>

## UParticleModuleEventGenerator::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 67 · function

```
uint32 UParticleModuleEventGenerator::RequiredBytesPerInstance()
```

Возвращает результат sizeof с аргументами FParticleEventInstancePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает sizeof(FParticleEventInstancePayload)
```

<a id="sym-1342645"></a>

## UParticleModuleEventGenerator::PrepPerInstanceBlock

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 72 · function

```
uint32 UParticleModuleEventGenerator::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

AST · строки 72–91

```
74 Объявляет — FParticleEventInstancePayload* Payload = (FParticleEventInstancePayload*)InstData;
75 Если (Payload)
77   Цикл — for (int32 EventGenIndex = 0; EventGenIndex < Events.Num(); EventGenIndex++)
79     Выбор ветви — switch (Events[EventGenIndex].Type)
81       Ветка EPET_Spawn
81         Записывает в Payload->bSpawnEventsPresent значение true
81         Выходит из ближайшего цикла или switch — break;
82       Ветка EPET_Death
82         Записывает в Payload->bDeathEventsPresent значение true
82         Выходит из ближайшего цикла или switch — break;
83       Ветка EPET_Collision
83         Записывает в Payload->bCollisionEventsPresent значение true
83         Выходит из ближайшего цикла или switch — break;
84       Ветка EPET_Burst
84         Записывает в Payload->bBurstEventsPresent значение true
84         Выходит из ближайшего цикла или switch — break;
87   Возвращает 0
90 Возвращает 0xffffffff
```

<a id="sym-1342646"></a>

## UParticleModuleEventGenerator::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 94 · function

```
void UParticleModuleEventGenerator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 94–113

```
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
97 Объявляет — UObject* OuterObj = GetOuter();
98 Вызывает check(OuterObj)
99 Объявляет — UParticleLODLevel* LODLevel = Cast<UParticleLODLevel>(OuterObj);
100 Если (LODLevel)
103   Записывает в OuterObj значение LODLevel->GetOuter()
104   Объявляет — UParticleEmitter* Emitter = Cast<UParticleEmitter>(OuterObj);
105   Вызывает check(Emitter)
106   Записывает в OuterObj значение Emitter->GetOuter()
108 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(OuterObj);
109 Если (PartSys)
111   Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342647"></a>

## UParticleModuleEventGenerator::HandleParticleSpawned

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 116 · function

```
bool UParticleModuleEventGenerator::HandleParticleSpawned(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FBaseParticle * NewParticle)
```

AST · строки 116–144

```
119 Вызывает check(Owner && EventPayload && NewParticle)
121 Операция — EventPayload->SpawnTrackingCount++
123 Объявляет — bool bProcessed = false;
124 Цикл — for (int32 EventIndex = 0; EventIndex < Events.Num(); EventIndex++)
126   Объявляет — FParticleEvent_GenerateInfo& EventGenInfo = Events[EventIndex];
127   Если (EventGenInfo.Type == EPET_Spawn)
129     Если (EventGenInfo.Frequency == 0 || (EventPayload->SpawnTrackingCount % EventGenInfo.Frequency) == 0)
131       Объявляет — FVector ParticleLocation = EventGenInfo.bUseOrbitOffset ? Owner->GetParticleLocationWithOrbitOffset(NewParticle) : FVector(NewParticle->Location);
133       Вызывает Owner->Component.ReportEventSpawn(EventGenInfo.CustomName, Owner->EmitterTime, ParticleLocation, FVector(NewParticle->Velocity), EventGenInfo.ParticleModuleEventsToSendToGame)
135       Записывает в bProcessed значение true
136       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
137         Операция — Owner->EventCount++
143 Возвращает bProcessed
```

<a id="sym-1342648"></a>

## UParticleModuleEventGenerator::HandleParticleKilled

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 146 · function

```
bool UParticleModuleEventGenerator::HandleParticleKilled(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FBaseParticle * DeadParticle)
```

AST · строки 146–175

```
149 Вызывает check(Owner && EventPayload && DeadParticle)
151 Операция — EventPayload->DeathTrackingCount++
153 Объявляет — bool bProcessed = false;
154 Цикл — for (int32 EventIndex = 0; EventIndex < Events.Num(); EventIndex++)
156   Объявляет — FParticleEvent_GenerateInfo& EventGenInfo = Events[EventIndex];
157   Если (EventGenInfo.Type == EPET_Death)
159     Если (EventGenInfo.Frequency == 0 || (EventPayload->DeathTrackingCount % EventGenInfo.Frequency) == 0)
161       Объявляет — FVector ParticleLocation = EventGenInfo.bUseOrbitOffset ? Owner->GetParticleLocationWithOrbitOffset(DeadParticle) : FVector(DeadParticle->Location);
163       Вызывает Owner->Component.ReportEventDeath(EventGenInfo.CustomName, Owner->EmitterTime, ParticleLocation, (FVector)DeadParticle->Velocity, EventGenInfo.ParticleModuleEventsToSendToGame, DeadParticle->RelativeTime)
166       Записывает в bProcessed значение true
167       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
168         Операция — Owner->EventCount++
174 Возвращает bProcessed
```

<a id="sym-1342649"></a>

## UParticleModuleEventGenerator::HandleParticleCollision

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 177 · function

```
bool UParticleModuleEventGenerator::HandleParticleCollision(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,FParticleCollisionPayload * CollidePayload,FHitResult * Hit,FBaseParticle * CollideParticle,FVector & CollideDirection)
```

AST · строки 177–231

```
181 Вызывает check(Owner && EventPayload && CollideParticle)
183 Операция — EventPayload->CollisionTrackingCount++
185 Объявляет — bool bProcessed = false;
186 Цикл — for (int32 EventIndex = 0; EventIndex < Events.Num(); EventIndex++)
188   Объявляет — FParticleEvent_GenerateInfo& EventGenInfo = Events[EventIndex];
189   Если (EventGenInfo.Type == EPET_Collision)
191     Если (EventGenInfo.FirstTimeOnly == true)
193       Если ((CollideParticle->Flags & STATE_Particle_CollisionHasOccurred) != 0)
195         Переходит к следующей итерации — continue;
198     Иначе
199       Если (EventGenInfo.LastTimeOnly == true)
201         Если (CollidePayload->UsedCollisions != 0)
203           Переходит к следующей итерации — continue;
207     Если (EventGenInfo.Frequency == 0 || (EventPayload->CollisionTrackingCount % EventGenInfo.Frequency) == 0)
209       Вызывает Owner->Component.ReportEventCollision( EventGenInfo.CustomName, Owner->EmitterTime, Hit->Location, CollideDirection, (FVector)CollideParticle->Velocity, EventGenInfo.ParticleModuleEventsToSendToGame, CollideParticle->RelativeTime, Hit->Normal, Hit->Time, Hit->Item, Hit->BoneName, Hit->PhysMaterial.Get())
222       Записывает в bProcessed значение true
223       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
224         Операция — Owner->EventCount++
230 Возвращает bProcessed
```

<a id="sym-1342650"></a>

## UParticleModuleEventGenerator::HandleParticleBurst

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 233 · function

```
bool UParticleModuleEventGenerator::HandleParticleBurst(FParticleEmitterInstance * Owner,FParticleEventInstancePayload * EventPayload,const int32 ParticleCount)
```

AST · строки 233–259

```
236 Вызывает check(Owner && EventPayload)
238 Операция — ++EventPayload->BurstTrackingCount
240 Объявляет — bool bProcessed = false;
241 Цикл — for (int32 EventIndex = 0; EventIndex < Events.Num(); ++EventIndex)
243   Объявляет — FParticleEvent_GenerateInfo& EventGenInfo = Events[EventIndex];
244   Если (EventGenInfo.Type == EPET_Burst)
246     Если (EventGenInfo.Frequency == 0 || (EventPayload->BurstTrackingCount % EventGenInfo.Frequency) == 0)
248       Вызывает Owner->Component.ReportEventBurst(EventGenInfo.CustomName, Owner->EmitterTime, ParticleCount, Owner->Location, EventGenInfo.ParticleModuleEventsToSendToGame)
250       Записывает в bProcessed значение true
251       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
252         Операция — Owner->EventCount++
258 Возвращает bProcessed
```

<a id="sym-1342651"></a>

## UParticleModuleEventReceiverBase::UParticleModuleEventReceiverBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 264 · function

```
UParticleModuleEventReceiverBase::UParticleModuleEventReceiverBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 264–267

```
265 Инициализирует — : Super(ObjectInitializer)
266 Пустое тело функции.
```

<a id="sym-1342652"></a>

## UParticleModuleEventReceiverKillParticles::UParticleModuleEventReceiverKillParticles

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 272 · function

```
UParticleModuleEventReceiverKillParticles::UParticleModuleEventReceiverKillParticles(const FObjectInitializer & ObjectInitializer)
```

AST · строки 272–277

```
273 Инициализирует — : Super(ObjectInitializer)
275 Записывает в bSpawnModule значение true
276 Записывает в bUpdateModule значение true
```

<a id="sym-1342653"></a>

## UParticleModuleEventReceiverKillParticles::ProcessParticleEvent

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 279 · function

```
bool UParticleModuleEventReceiverKillParticles::ProcessParticleEvent(FParticleEmitterInstance * Owner,FParticleEventData & InEvent,float DeltaTime)
```

AST · строки 279–293

```
281 Если ((InEvent.EventName == EventName) && ((EventGeneratorType == EPET_Any) || (EventGeneratorType == InEvent.Type)))
283   Вызывает Owner->KillParticlesForced(true)
284   Если (bStopSpawning == true)
286     Вызывает Owner->SetHaltSpawning(true)
287     Вызывает Owner->SetHaltSpawningExternal(true)
289   Возвращает true
292 Возвращает false
```

<a id="sym-1342654"></a>

## UParticleModuleEventReceiverSpawn::UParticleModuleEventReceiverSpawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 298 · function

```
UParticleModuleEventReceiverSpawn::UParticleModuleEventReceiverSpawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 298–303

```
299 Инициализирует — : Super(ObjectInitializer)
301 Записывает в bSpawnModule значение true
302 Записывает в bUpdateModule значение true
```

<a id="sym-1342655"></a>

## UParticleModuleEventReceiverSpawn::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 305 · function

```
void UParticleModuleEventReceiverSpawn::InitializeDefaults()
```

AST · строки 305–320

```
307 Если (!SpawnCount.IsCreated())
309   Объявляет — UDistributionFloatConstant* RequiredDistributionSpawnCount = NewObject<UDistributionFloatConstant>(this, TEXT("RequiredDistributionSpawnCount"));
310   Записывает в RequiredDistributionSpawnCount->Constant значение 0.0f
311   Записывает в SpawnCount.Distribution значение RequiredDistributionSpawnCount
314 Если (!InheritVelocityScale.IsCreated())
316   Объявляет — UDistributionVectorConstant* RequiredDistributionInheritVelocityScale = NewObject<UDistributionVectorConstant>(this, TEXT("RequiredDistributionInheritVelocityScale"));
317   Записывает в RequiredDistributionInheritVelocityScale->Constant значение FVector(1.0f, 1.0f, 1.0f)
318   Записывает в InheritVelocityScale.Distribution значение RequiredDistributionInheritVelocityScale
```

<a id="sym-1342656"></a>

## UParticleModuleEventReceiverSpawn::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 322 · function

```
void UParticleModuleEventReceiverSpawn::PostInitProperties()
```

AST · строки 322–329

```
324 Вызывает Super::PostInitProperties()
325 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
327   Вызывает InitializeDefaults()
```

<a id="sym-1342657"></a>

## UParticleModuleEventReceiverSpawn::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 332 · function

```
void UParticleModuleEventReceiverSpawn::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 332–336

```
334 Вызывает InitializeDefaults()
335 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342658"></a>

## UParticleModuleEventReceiverSpawn::ProcessParticleEvent

Source/Runtime/Engine/Private/Particles/ParticleModules_Event.cpp, строка 339 · function

```
bool UParticleModuleEventReceiverSpawn::ProcessParticleEvent(FParticleEmitterInstance * Owner,FParticleEventData & InEvent,float DeltaTime)
```

AST · строки 339–390

```
341 Если ((InEvent.EventName == EventName) && ((EventGeneratorType == EPET_Any) || (EventGeneratorType == InEvent.Type)))
343   Объявляет — int32 Count = 0;
345   Выбор ветви — switch (InEvent.Type)
347     Ветка EPET_Spawn
348     Ветка EPET_Burst
349       Записывает в Count значение FMath::RoundToInt(SpawnCount.GetValue(InEvent.EmitterTime))
350       Выходит из ближайшего цикла или switch — break;
351     Ветка EPET_Death
353       Объявляет — FParticleEventDeathData* DeathData = (FParticleEventDeathData*)(&InEvent);
354       Записывает в Count значение FMath::RoundToInt(SpawnCount.GetValue(bUseParticleTime ? DeathData->ParticleTime : InEvent.EmitterTime))
356       Выходит из ближайшего цикла или switch — break;
357     Ветка EPET_Collision
359       Объявляет — FParticleEventCollideData* CollideData = (FParticleEventCollideData*)(&InEvent);
360       Объявляет — UPhysicalMaterial* PhysMat = CollideData->PhysMat;
361       Объявляет — bool bPhysMatIsAllowed = !PhysMat || (PhysicalMaterials.Num() == 0 || PhysicalMaterials.Contains(PhysMat) == !bBanPhysicalMaterials);
363       Если (bPhysMatIsAllowed)
365         Записывает в Count значение FMath::RoundToInt(SpawnCount.GetValue(bUseParticleTime ? CollideData->ParticleTime : InEvent.EmitterTime))
368       Выходит из ближайшего цикла или switch — break;
369     Ветка EPET_Blueprint
371       Объявляет — FParticleEventKismetData* KismetData = (FParticleEventKismetData*)(&InEvent);
372       Записывает в Count значение FMath::RoundToInt(SpawnCount.GetValue(InEvent.EmitterTime))
374       Выходит из ближайшего цикла или switch — break;
377   Если (Count > 0)
379     Объявляет — FVector SpawnLocation = bUsePSysLocation ? Owner->Location : InEvent.Location;
380     Объявляет — FVector Velocity = bInheritVelocity ? (InEvent.Velocity * InheritVelocityScale.GetValue(InEvent.EmitterTime)) : FVector::ZeroVector;
383     Вызывает Owner->ForceSpawn(DeltaTime, 0, Count, SpawnLocation, Velocity)
386   Возвращает true
389 Возвращает false
```

<a id="sym-1342659"></a>

## UParticleModuleLocationBase::UParticleModuleLocationBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 48 · function

```
UParticleModuleLocationBase::UParticleModuleLocationBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–51

```
49 Инициализирует — : Super(ObjectInitializer)
50 Пустое тело функции.
```

<a id="sym-1342660"></a>

## UParticleModuleLocation::UParticleModuleLocation

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 62 · function

```
UParticleModuleLocation::UParticleModuleLocation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–68

```
63 Инициализирует — : Super(ObjectInitializer)
65 Записывает в bSpawnModule значение true
66 Записывает в bSupported3DDrawMode значение true
67 Записывает в DistributeOverNPoints значение 0.0f
```

<a id="sym-1342661"></a>

## UParticleModuleLocation::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 70 · function

```
void UParticleModuleLocation::InitializeDefaults()
```

AST · строки 70–76

```
72 Если (!StartLocation.IsCreated())
74   Записывает в StartLocation.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionStartLocation"))
```

<a id="sym-1342662"></a>

## UParticleModuleLocation::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 78 · function

```
void UParticleModuleLocation::PostInitProperties()
```

AST · строки 78–85

```
80 Вызывает Super::PostInitProperties()
81 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
83   Вызывает InitializeDefaults()
```

<a id="sym-1342663"></a>

## UParticleModuleLocation::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 88 · function

```
void UParticleModuleLocation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–92

```
90 Вызывает InitializeDefaults()
91 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342664"></a>

## UParticleModuleLocation::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 95 · function

```
void UParticleModuleLocation::Spawn(const FSpawnContext & Context)
```

AST · строки 95–98

```
97 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342665"></a>

## UParticleModuleLocation::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 100 · function

```
void UParticleModuleLocation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 100–133

```
102 Операция — SPAWN_INIT
103 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
104 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
105 Вызывает check(LODLevel)
106 Объявляет — FVector LocationOffset;
109 Если ((DistributeOverNPoints != 0.0f) && (DistributeOverNPoints != 1.f))
111   Объявляет — float RandomNum = InRandomStream->FRand() * FMath::Fractional(Owner->EmitterTime);
113   Если (RandomNum > DistributeThreshold)
115     Записывает в LocationOffset значение StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream)
117   Иначе
119     Объявляет — FVector Min, Max;
120     Вызывает StartLocation.GetRange(Min, Max)
121     Объявляет — FVector Lerped = FMath::Lerp(Min, Max, FMath::TruncToFloat((InRandomStream->FRand() * (DistributeOverNPoints - 1.0f)) + 0.5f)/(DistributeOverNPoints - 1.0f));
122     Вызывает LocationOffset.Set(Lerped.X, Lerped.Y, Lerped.Z)
125 Иначе
127   Записывает в LocationOffset значение StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream)
130 Записывает в LocationOffset значение Owner->EmitterToSimulation.TransformVector(LocationOffset)
131 Обновляет Particle.Location операцией += с LocationOffset
132 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342666"></a>

## UParticleModuleLocation::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 135 · function

```
void UParticleModuleLocation::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 135–185

```
137 Ветка препроцессора — #if WITH_EDITOR
138   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
139   Вызывает check(Owner)
141   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
144   Объявляет — FVector Position(0.0f);
146   Объявляет — FMatrix LocalToWorld = Owner->EmitterToSimulation * Owner->SimulationToWorld;
148   Если (StartLocation.Distribution)
151     Если (StartLocation.Distribution->IsA(UDistributionVectorUniform::StaticClass()))
154       Объявляет — UDistributionVectorUniform* Uniform = CastChecked<UDistributionVectorUniform>(StartLocation.Distribution);
156       Записывает в Position значение (Uniform->GetMaxValue() + Uniform->GetMinValue()) / 2.0f
158       Объявляет — FVector MinValue = Uniform->GetMinValue();
159       Объявляет — FVector MaxValue = Uniform->GetMaxValue();
160       Объявляет — FVector Extent = (MaxValue - MinValue) / 2.0f;
161       Объявляет — FVector Offset = (MaxValue + MinValue) / 2.0f;
163       Записывает в Offset значение LocalToWorld.TransformVector(Offset)
164       Вызывает DrawOrientedWireBox(PDI, LocalToWorld.GetOrigin() + Offset, LocalToWorld.GetScaledAxis( EAxis::X ), LocalToWorld.GetScaledAxis( EAxis::Y ), LocalToWorld.GetScaledAxis( EAxis::Z ), Extent, ModuleEditorColor, SDPG_World)
168     Иначе
168       Если (StartLocation.Distribution->IsA(UDistributionVectorConstantCurve::StaticClass()))
171         Объявляет — UDistributionVectorConstantCurve* Curve = CastChecked<UDistributionVectorConstantCurve>(StartLocation.Distribution);
174         Записывает в Position значение StartLocation.GetValue(0.0f, Context.GetDistributionData())
176       Иначе
176         Если (StartLocation.Distribution->IsA(UDistributionVectorConstant::StaticClass()))
178           Записывает в Position значение StartLocation.GetValue(0.0f, Context.GetDistributionData())
182   Записывает в Position значение LocalToWorld.TransformPosition(Position)
183   Вызывает DrawWireStar(PDI, Position, 10.0f, ModuleEditorColor, SDPG_World)
```

<a id="sym-1342667"></a>

## UParticleModuleLocation_Seeded::UParticleModuleLocation_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 190 · function

```
UParticleModuleLocation_Seeded::UParticleModuleLocation_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 190–196

```
191 Инициализирует — : Super(ObjectInitializer)
193 Записывает в bSpawnModule значение true
194 Записывает в bSupportsRandomSeed значение true
195 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342668"></a>

## UParticleModuleLocation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 198 · function

```
void UParticleModuleLocation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 198–205

```
200 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
202   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
203   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342669"></a>

## UParticleModuleLocationWorldOffset::UParticleModuleLocationWorldOffset

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 210 · function

```
UParticleModuleLocationWorldOffset::UParticleModuleLocationWorldOffset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 210–213

```
211 Инициализирует — : Super(ObjectInitializer)
212 Пустое тело функции.
```

<a id="sym-1342670"></a>

## UParticleModuleLocationWorldOffset::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 215 · function

```
void UParticleModuleLocationWorldOffset::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 215–234

```
217 Операция — SPAWN_INIT
218 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
219 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
220 Вызывает check(LODLevel)
221 Если (LODLevel->RequiredModule->bUseLocalSpace == false)
224   Обновляет Particle.Location операцией += с StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream)
226 Иначе
229   Объявляет — FMatrix InvMat = Context.GetTransform().ToMatrixWithScale().InverseFast();
230   Объявляет — FVector StartLoc = StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
231   Обновляет Particle.Location операцией += с InvMat.TransformVector(StartLoc)
233 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342671"></a>

## UParticleModuleLocationWorldOffset_Seeded::UParticleModuleLocationWorldOffset_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 239 · function

```
UParticleModuleLocationWorldOffset_Seeded::UParticleModuleLocationWorldOffset_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 239–245

```
240 Инициализирует — : Super(ObjectInitializer)
242 Записывает в bSpawnModule значение true
243 Записывает в bSupportsRandomSeed значение true
244 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342672"></a>

## UParticleModuleLocationWorldOffset_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 247 · function

```
void UParticleModuleLocationWorldOffset_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 247–254

```
249 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
251   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
252   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342673"></a>

## UParticleModuleLocationDirect::UParticleModuleLocationDirect

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 259 · function

```
UParticleModuleLocationDirect::UParticleModuleLocationDirect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 259–264

```
260 Инициализирует — : Super(ObjectInitializer)
262 Записывает в bSpawnModule значение true
263 Записывает в bUpdateModule значение true
```

<a id="sym-1342674"></a>

## UParticleModuleLocationDirect::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 266 · function

```
void UParticleModuleLocationDirect::InitializeDefaults()
```

AST · строки 266–288

```
268 Если (!Location.IsCreated())
270   Записывает в Location.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionLocation"))
273 Если (!LocationOffset.IsCreated())
275   Объявляет — UDistributionVectorConstant* DistributionLocationOffset = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionLocationOffset"));
276   Записывает в DistributionLocationOffset->Constant значение FVector(0.0f, 0.0f, 0.0f)
277   Записывает в LocationOffset.Distribution значение DistributionLocationOffset
280 Если (!Direction.IsCreated())
282   Объявляет — UDistributionVectorConstant* DistributionScaleFactor = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionScaleFactor"));
283   Записывает в DistributionScaleFactor->Constant значение FVector(1.0f, 1.0f, 1.0f)
284   Записывает в ScaleFactor.Distribution значение DistributionScaleFactor
286   Записывает в Direction.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionDirection"))
```

<a id="sym-1342675"></a>

## UParticleModuleLocationDirect::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 290 · function

```
void UParticleModuleLocationDirect::PostInitProperties()
```

AST · строки 290–297

```
292 Вызывает Super::PostInitProperties()
293 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
295   Вызывает InitializeDefaults()
```

<a id="sym-1342676"></a>

## UParticleModuleLocationDirect::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 300 · function

```
void UParticleModuleLocationDirect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 300–304

```
302 Вызывает InitializeDefaults()
303 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342677"></a>

## UParticleModuleLocationDirect::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 307 · function

```
void UParticleModuleLocationDirect::Spawn(const FSpawnContext & Context)
```

AST · строки 307–328

```
309 Операция — SPAWN_INIT
310 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
311 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
312 Вызывает check(LODLevel)
313 Если (LODLevel->RequiredModule->bUseLocalSpace)
315   Записывает в Particle.Location значение Location.GetValue(Particle.RelativeTime, Context.GetDistributionData())
317 Иначе
319   Объявляет — FVector StartLoc = Location.GetValue(Particle.RelativeTime, Context.GetDistributionData());
320   Записывает в StartLoc значение Context.GetTransform().TransformPosition(StartLoc)
321   Записывает в Particle.Location значение StartLoc
324 Вызывает PARTICLE_ELEMENT(FVector, LocOffset)
325 Записывает в LocOffset значение LocationOffset.GetValue(Owner->EmitterTime, Context.GetDistributionData())
326 Обновляет Particle.Location операцией += с LocOffset
327 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342678"></a>

## UParticleModuleLocationDirect::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 330 · function

```
void UParticleModuleLocationDirect::Update(const FUpdateContext & Context)
```

AST · строки 330–364

```
332 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
333 Объявляет — const FTransform& OwnerTM = Owner->Component.GetAsyncComponentToWorld();
334 Операция — BEGIN_UPDATE_LOOP
336 Объявляет — FVector NewLoc;
337 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
338 Вызывает check(LODLevel)
339 Если (LODLevel->RequiredModule->bUseLocalSpace)
341   Записывает в NewLoc значение Location.GetValue(Particle.RelativeTime, Context.GetDistributionData())
343 Иначе
345   Объявляет — FVector Loc = Location.GetValue(Particle.RelativeTime, Context.GetDistributionData());
346   Записывает в Loc значение OwnerTM.TransformPosition(Loc)
347   Записывает в NewLoc значение Loc
350 Объявляет — FVector Scale = ScaleFactor.GetValue(Particle.RelativeTime, Context.GetDistributionData());
352 Вызывает PARTICLE_ELEMENT(FVector, LocOffset)
353 Обновляет NewLoc операцией += с LocOffset
355 Объявляет — FVector Diff = (NewLoc - Particle.Location);
356 Объявляет — FVector ScaleDiffA = Diff * Scale.X;
357 Объявляет — FVector ScaleDiffB = Diff * (1.0f - Scale.X);
358 Объявляет — float InvDeltaTime = (DeltaTime > 0.0f) ? 1.0f / DeltaTime : 0.0f;
359 Записывает в Particle.Velocity значение (FVector3f)ScaleDiffA * InvDeltaTime
360 Обновляет Particle.Location операцией += с ScaleDiffB
361 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
363 Операция — END_UPDATE_LOOP
```

<a id="sym-1342679"></a>

## UParticleModuleLocationDirect::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 366 · function

```
uint32 UParticleModuleLocationDirect::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает sizeof(FVector)
```

<a id="sym-1342680"></a>

## UParticleModuleLocationEmitter::UParticleModuleLocationEmitter

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 374 · function

```
UParticleModuleLocationEmitter::UParticleModuleLocationEmitter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 374–395

```
375 Инициализирует — : Super(ObjectInitializer)
378 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
386 Объявляет — static FConstructorStatics ConstructorStatics;
388 Записывает в bSpawnModule значение true
389 Записывает в SelectionMethod значение ELESM_Random
390 Записывает в EmitterName значение ConstructorStatics.NAME_None
391 Записывает в InheritSourceVelocity значение false
392 Записывает в InheritSourceVelocityScale значение 1.0f
393 Записывает в bInheritSourceRotation значение false
394 Записывает в InheritSourceRotationScale значение 1.0f
```

<a id="sym-1342681"></a>

## UParticleModuleLocationEmitter::UParticleModuleLocationEmitter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 381 · function

```
UParticleModuleLocationEmitter::UParticleModuleLocationEmitter::FConstructorStatics::FConstructorStatics()
```

AST · строки 381–384

```
382 Инициализирует — : NAME_None(TEXT("None"))
383 Пустое тело функции.
```

<a id="sym-1342682"></a>

## UParticleModuleLocationEmitter::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 397 · function

```
void UParticleModuleLocationEmitter::Spawn(const FSpawnContext & Context)
```

AST · строки 397–533

```
399 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
404 Объявляет — FParticleEmitterInstance* LocationEmitterInst = NULL;
405 Если (EmitterName != NAME_None)
407   Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Owner->Component.GetEmitterInstances();
408   Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
410     Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
411     Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == EmitterName))
413       Записывает в LocationEmitterInst значение pkEmitInst
414       Выходит из ближайшего цикла или switch — break;
419 Если (LocationEmitterInst == NULL)
422   Завершает вызов без значения
425 Вызывает check(LocationEmitterInst->CurrentLODLevel)
426 Вызывает check(LocationEmitterInst->CurrentLODLevel->RequiredModule)
427 Вызывает check(Owner->CurrentLODLevel)
428 Вызывает check(Owner->CurrentLODLevel->RequiredModule)
429 Объявляет — bool bSourceIsInLocalSpace = LocationEmitterInst->CurrentLODLevel->RequiredModule->bUseLocalSpace;
430 Объявляет — bool bInLocalSpace = Owner->CurrentLODLevel->RequiredModule->bUseLocalSpace;
432 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
434 Операция — SPAWN_INIT
436 Объявляет — int32 Index = 0;
438 Выбор ветви — switch (SelectionMethod)
440   Ветка ELESM_Random
442     Записывает в Index значение RandomStream.RandHelper(LocationEmitterInst->ActiveParticles)
444     Выходит из ближайшего цикла или switch — break;
445   Ветка ELESM_Sequential
447     Объявляет — FLocationEmitterInstancePayload* Payload = (FLocationEmitterInstancePayload*)(Owner->GetModuleInstanceData(this));
449     Если (Payload != NULL)
451       Записывает в Index значение ++(Payload->LastSelectedIndex)
452       Если (Index >= LocationEmitterInst->ActiveParticles)
454         Записывает в Index значение 0
455         Записывает в Payload->LastSelectedIndex значение Index
458     Иначе
464     Выходит из ближайшего цикла или switch — break;
468 Объявляет — FBaseParticle* pkParticle = LocationEmitterInst->GetParticle(Index);
469 Если (pkParticle)
471   Если ((pkParticle->RelativeTime == 0.0f) && (pkParticle->Location == FVector::ZeroVector))
473     Если (bInLocalSpace == false)
475       Записывает в Particle.Location значение LocationEmitterInst->Component.GetComponentTransform().GetLocation()
477     Иначе
479       Записывает в Particle.Location значение FVector::ZeroVector
482   Иначе
484     Если (bSourceIsInLocalSpace == bInLocalSpace)
487       Записывает в Particle.Location значение pkParticle->Location
489     Иначе
489       Если ((bSourceIsInLocalSpace == true) && (bInLocalSpace == false))
492         Записывает в Particle.Location значение LocationEmitterInst->Component.GetComponentTransform().TransformPosition(pkParticle->Location)
494       Иначе
497         Записывает в Particle.Location значение LocationEmitterInst->Component.GetComponentTransform().InverseTransformPosition(pkParticle->Location)
500   Если (InheritSourceVelocity)
502     Обновляет Particle.BaseVelocity операцией += с pkParticle->Velocity * InheritSourceVelocityScale
503     Обновляет Particle.Velocity операцией += с pkParticle->Velocity * InheritSourceVelocityScale
506   Если (bInheritSourceRotation)
510     Обновляет Particle.Rotation операцией += с pkParticle->Rotation * InheritSourceRotationScale
515     Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
516     Объявляет — const int32 SrcMeshRotationOffset = LocationEmitterInst->GetMeshRotationOffset();
517     Если (MeshRotationOffset && SrcMeshRotationOffset)
519       Объявляет — FMeshRotationPayloadData* DestPayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
520       Объявляет — FMeshRotationPayloadData* SrcPayloadData = (FMeshRotationPayloadData*)((uint8*)pkParticle + SrcMeshRotationOffset);
522       Вызывает ensure(DestPayloadData != nullptr && SrcPayloadData != nullptr)
524       Обновляет DestPayloadData->Rotation операцией += с SrcPayloadData->Rotation
525       Обновляет DestPayloadData->InitialOrientation операцией += с SrcPayloadData->InitialOrientation
530 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
531 Вызывает ensureMsgf(!Particle.Velocity.ContainsNaN(), TEXT("NaN in Particle Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
532 Вызывает ensureMsgf(!Particle.BaseVelocity.ContainsNaN(), TEXT("NaN in Particle Base Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342683"></a>

## UParticleModuleLocationEmitter::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 535 · function

```
uint32 UParticleModuleLocationEmitter::RequiredBytesPerInstance()
```

Возвращает результат sizeof с аргументами FLocationEmitterInstancePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает sizeof(FLocationEmitterInstancePayload)
```

<a id="sym-1342684"></a>

## UParticleModuleLocationEmitterDirect::UParticleModuleLocationEmitterDirect

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 543 · function

```
UParticleModuleLocationEmitterDirect::UParticleModuleLocationEmitterDirect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 543–560

```
544 Инициализирует — : Super(ObjectInitializer)
547 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
555 Объявляет — static FConstructorStatics ConstructorStatics;
557 Записывает в bSpawnModule значение true
558 Записывает в bUpdateModule значение true
559 Записывает в EmitterName значение ConstructorStatics.NAME_None
```

<a id="sym-1342685"></a>

## UParticleModuleLocationEmitterDirect::UParticleModuleLocationEmitterDirect::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 550 · function

```
UParticleModuleLocationEmitterDirect::UParticleModuleLocationEmitterDirect::FConstructorStatics::FConstructorStatics()
```

AST · строки 550–553

```
551 Инициализирует — : NAME_None(TEXT("None"))
552 Пустое тело функции.
```

<a id="sym-1342686"></a>

## UParticleModuleLocationEmitterDirect::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 562 · function

```
void UParticleModuleLocationEmitterDirect::Spawn(const FSpawnContext & Context)
```

AST · строки 562–604

```
564 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
569 Объявляет — FParticleEmitterInstance* LocationEmitterInst = NULL;
570 Если (EmitterName != NAME_None)
572   Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Owner->Component.GetEmitterInstances();
573   Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
575     Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
576     Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == EmitterName))
578       Записывает в LocationEmitterInst значение pkEmitInst
579       Выходит из ближайшего цикла или switch — break;
584 Если (LocationEmitterInst == NULL)
587   Завершает вызов без значения
590 Операция — SPAWN_INIT
591 Объявляет — int32 Index = Owner->ActiveParticles;
594 Объявляет — FBaseParticle* pkParticle = LocationEmitterInst->GetParticle(Index);
595 Если (pkParticle)
597   Записывает в Particle.Location значение pkParticle->Location
598   Записывает в Particle.OldLocation значение pkParticle->OldLocation
599   Записывает в Particle.Velocity значение pkParticle->Velocity
600   Записывает в Particle.RelativeTime значение pkParticle->RelativeTime
601   Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
602   Вызывает ensureMsgf(!Particle.Velocity.ContainsNaN(), TEXT("NaN in Particle Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342687"></a>

## UParticleModuleLocationEmitterDirect::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 606 · function

```
void UParticleModuleLocationEmitterDirect::Update(const FUpdateContext & Context)
```

AST · строки 606–649

```
608 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
613 Объявляет — FParticleEmitterInstance* LocationEmitterInst = NULL;
614 Если (EmitterName != NAME_None)
616   Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Owner->Component.GetEmitterInstances();
617   Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
619     Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
620     Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == EmitterName))
622       Записывает в LocationEmitterInst значение pkEmitInst
623       Выходит из ближайшего цикла или switch — break;
628 Если (LocationEmitterInst == NULL)
631   Завершает вызов без значения
634 Операция — BEGIN_UPDATE_LOOP
637 Объявляет — FBaseParticle* pkParticle = LocationEmitterInst->GetParticle(i);
638 Если (pkParticle)
640   Записывает в Particle.Location значение pkParticle->Location
641   Записывает в Particle.OldLocation значение pkParticle->OldLocation
642   Записывает в Particle.Velocity значение pkParticle->Velocity
643   Записывает в Particle.RelativeTime значение pkParticle->RelativeTime
644   Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
645   Вызывает ensureMsgf(!Particle.Velocity.ContainsNaN(), TEXT("NaN in Particle Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
648 Операция — END_UPDATE_LOOP
```

<a id="sym-1342688"></a>

## UParticleModuleLocationPrimitiveBase::UParticleModuleLocationPrimitiveBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 654 · function

```
UParticleModuleLocationPrimitiveBase::UParticleModuleLocationPrimitiveBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 654–666

```
655 Инициализирует — : Super(ObjectInitializer)
657 Записывает в bSpawnModule значение true
658 Записывает в Positive_X значение true
659 Записывает в Positive_Y значение true
660 Записывает в Positive_Z значение true
661 Записывает в Negative_X значение true
662 Записывает в Negative_Y значение true
663 Записывает в Negative_Z значение true
664 Записывает в SurfaceOnly значение false
665 Записывает в Velocity значение false
```

<a id="sym-1342689"></a>

## UParticleModuleLocationPrimitiveBase::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 668 · function

```
void UParticleModuleLocationPrimitiveBase::InitializeDefaults()
```

AST · строки 668–683

```
670 Если (!VelocityScale.IsCreated())
672   Объявляет — UDistributionFloatConstant* DistributionVelocityScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionVelocityScale"));
673   Записывает в DistributionVelocityScale->Constant значение 1.0f
674   Записывает в VelocityScale.Distribution значение DistributionVelocityScale
677 Если (!StartLocation.IsCreated())
679   Объявляет — UDistributionVectorConstant* DistributionStartLocation = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionStartLocation"));
680   Записывает в DistributionStartLocation->Constant значение FVector(0.0f, 0.0f, 0.0f)
681   Записывает в StartLocation.Distribution значение DistributionStartLocation
```

<a id="sym-1342690"></a>

## UParticleModuleLocationPrimitiveBase::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 685 · function

```
void UParticleModuleLocationPrimitiveBase::PostInitProperties()
```

AST · строки 685–692

```
687 Вызывает Super::PostInitProperties()
688 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
690   Вызывает InitializeDefaults()
```

<a id="sym-1342691"></a>

## UParticleModuleLocationPrimitiveBase::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 695 · function

```
void UParticleModuleLocationPrimitiveBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 695–699

```
697 Вызывает InitializeDefaults()
698 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342692"></a>

## UParticleModuleLocationPrimitiveBase::DetermineUnitDirection

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 702 · function

```
void UParticleModuleLocationPrimitiveBase::DetermineUnitDirection(FParticleEmitterInstance * Owner,FVector & vUnitDir,struct FRandomStream * InRandomStream)
```

AST · строки 702–762

```
704 Объявляет — FVector vRand;
707 Записывает в vRand.X значение InRandomStream->GetFraction()
708 Записывает в vRand.Y значение InRandomStream->GetFraction()
709 Записывает в vRand.Z значение InRandomStream->GetFraction()
712 Если (Positive_X && Negative_X)
714   Записывает в vUnitDir.X значение vRand.X * 2 - 1
716 Иначе
716   Если (Positive_X)
718     Записывает в vUnitDir.X значение vRand.X
720   Иначе
720     Если (Negative_X)
722       Записывает в vUnitDir.X значение -vRand.X
724     Иначе
726       Записывает в vUnitDir.X значение 0.0f
729 Если (Positive_Y && Negative_Y)
731   Записывает в vUnitDir.Y значение vRand.Y * 2 - 1
733 Иначе
733   Если (Positive_Y)
735     Записывает в vUnitDir.Y значение vRand.Y
737   Иначе
737     Если (Negative_Y)
739       Записывает в vUnitDir.Y значение -vRand.Y
741     Иначе
743       Записывает в vUnitDir.Y значение 0.0f
746 Если (Positive_Z && Negative_Z)
748   Записывает в vUnitDir.Z значение vRand.Z * 2 - 1
750 Иначе
750   Если (Positive_Z)
752     Записывает в vUnitDir.Z значение vRand.Z
754   Иначе
754     Если (Negative_Z)
756       Записывает в vUnitDir.Z значение -vRand.Z
758     Иначе
760       Записывает в vUnitDir.Z значение 0.0f
```

<a id="sym-1342693"></a>

## UParticleModuleLocationPrimitiveTriangle::UParticleModuleLocationPrimitiveTriangle

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 767 · function

```
UParticleModuleLocationPrimitiveTriangle::UParticleModuleLocationPrimitiveTriangle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 767–773

```
768 Инициализирует — : Super(ObjectInitializer)
771 Записывает в bSupported3DDrawMode значение true
772 Записывает в bSpawnModule значение true
```

<a id="sym-1342694"></a>

## UParticleModuleLocationPrimitiveTriangle::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 775 · function

```
void UParticleModuleLocationPrimitiveTriangle::InitializeDefaults()
```

AST · строки 775–804

```
777 Если (!StartOffset.IsCreated())
779   Объявляет — UDistributionVectorConstant* DistributionOffset = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionOffset"));
780   Записывает в DistributionOffset->Constant значение FVector::ZeroVector
781   Записывает в StartOffset.Distribution значение DistributionOffset
784 Если (!Height.IsCreated())
786   Объявляет — UDistributionFloatConstant* DistributionHeight = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionHeight"));
787   Записывает в DistributionHeight->Constant значение 50.0f
788   Записывает в Height.Distribution значение DistributionHeight
791 Если (!Angle.IsCreated())
793   Объявляет — UDistributionFloatConstant* DistributionAngle = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionAngle"));
794   Записывает в DistributionAngle->Constant значение 90.0f
795   Записывает в Angle.Distribution значение DistributionAngle
798 Если (!Thickness.IsCreated())
800   Объявляет — UDistributionFloatConstant* DistributionThickness = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionThickness"));
801   Записывает в DistributionThickness->Constant значение 0.0f
802   Записывает в Thickness.Distribution значение DistributionThickness
```

<a id="sym-1342695"></a>

## UParticleModuleLocationPrimitiveTriangle::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 806 · function

```
void UParticleModuleLocationPrimitiveTriangle::PostInitProperties()
```

AST · строки 806–813

```
808 Вызывает Super::PostInitProperties()
809 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
811   Вызывает InitializeDefaults()
```

<a id="sym-1342696"></a>

## UParticleModuleLocationPrimitiveTriangle::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 816 · function

```
void UParticleModuleLocationPrimitiveTriangle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 816–820

```
818 Вызывает InitializeDefaults()
819 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342697"></a>

## UParticleModuleLocationPrimitiveTriangle::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 823 · function

```
void UParticleModuleLocationPrimitiveTriangle::Spawn(const FSpawnContext & Context)
```

AST · строки 823–826

```
825 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342698"></a>

## UParticleModuleLocationPrimitiveTriangle::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 828 · function

```
void UParticleModuleLocationPrimitiveTriangle::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 828–865

```
830 Операция — SPAWN_INIT
831 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
832 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
833 Вызывает check(LODLevel)
835 Объявляет — FVector TriOffset = StartOffset.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
836 Объявляет — float TriHeight = Height.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
837 Объявляет — float TriAngle = Angle.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
838 Объявляет — float TriThickness = Thickness.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
839 Объявляет — float BaseLength = TriHeight * FMath::Tan(0.5f * TriAngle * UE_PI / 180.0f);
841 Объявляет — FVector Corners[3];
842 Записывает в Corners[0] значение TriOffset + FVector(+TriHeight * 0.5f, 0.0f, 0.0f)
843 Записывает в Corners[1] значение TriOffset + FVector(-TriHeight * 0.5f, +BaseLength, 0.0f)
844 Записывает в Corners[2] значение TriOffset + FVector(-TriHeight * 0.5f, -BaseLength, 0.0f)
846 Объявляет — float BarycentricCoords[3] = {0};
847 Объявляет — float ZPos = 0.0f;
849 Записывает в BarycentricCoords[0] значение InRandomStream->GetFraction()
850 Записывает в BarycentricCoords[1] значение InRandomStream->GetFraction()
851 Записывает в BarycentricCoords[2] значение InRandomStream->GetFraction()
852 Записывает в ZPos значение InRandomStream->GetFraction()
854 Объявляет — FVector LocationOffset = FVector::ZeroVector;
855 Объявляет — float Sum = FMath::Max<float>(UE_KINDA_SMALL_NUMBER, BarycentricCoords[0] + BarycentricCoords[1] + BarycentricCoords[2]);
856 Цикл — for (int32 i = 0; i < 3; i++)
858   Обновляет LocationOffset операцией += с (BarycentricCoords[i] / Sum) * Corners[i]
860 Записывает в LocationOffset.Z значение ZPos * TriThickness - 0.5f * TriThickness
861 Записывает в LocationOffset значение Owner->EmitterToSimulation.TransformVector(LocationOffset)
863 Обновляет Particle.Location операцией += с LocationOffset
864 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342699"></a>

## UParticleModuleLocationPrimitiveTriangle::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 867 · function

```
void UParticleModuleLocationPrimitiveTriangle::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 867–925

```
869 Ветка препроцессора — #if WITH_EDITOR
870   Объявляет — FMatrix LocalToWorld = FMatrix::Identity;
871   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
872   Если (Owner != NULL)
874     Записывает в LocalToWorld значение Owner->EmitterToSimulation * Owner->SimulationToWorld
877   Если (StartOffset.Distribution && Height.Distribution && Angle.Distribution && Thickness.Distribution)
879     Объявляет — FVector TriOffset = StartOffset.GetValue(0.0f, NULL, 0, NULL);
880     Объявляет — float TriHeight = Height.GetValue(0.0f, NULL, NULL);
881     Объявляет — float TriAngle = Angle.GetValue(0.0f, NULL, NULL);
882     Объявляет — float TriThickness = Thickness.GetValue(0.0f, NULL, NULL);
883     Объявляет — float BaseLength = TriHeight * FMath::Tan(0.5f * TriAngle * UE_PI / 180.0f);
885     Объявляет — FVector Corners[3];
886     Записывает в Corners[0] значение TriOffset + FVector(+TriHeight * 0.5f, 0.0f, 0.0f)
887     Записывает в Corners[1] значение TriOffset + FVector(-TriHeight * 0.5f, +BaseLength, 0.0f)
888     Записывает в Corners[2] значение TriOffset + FVector(-TriHeight * 0.5f, -BaseLength, 0.0f)
890     Цикл — for (int32 i = 0; i < 3; ++i)
892       Записывает в Corners[i] значение LocalToWorld.TransformPosition(Corners[i])
894     Объявляет — FVector ThicknessDir(0.0f, 0.0f, 0.5f * TriThickness);
895     Записывает в ThicknessDir значение LocalToWorld.TransformVector(ThicknessDir)
897     Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
899     Объявляет — FVector CenterPos = Corners[0] / 3.0f + Corners[1] / 3.0f + Corners[2] / 3.0f;
900     Вызывает DrawWireStar(PDI, CenterPos, 10.0f, ModuleEditorColor, SDPG_World)
902     Цикл — for (int32 i = 0; i < 3; ++i)
904       Вызывает PDI->DrawLine( Corners[i] + ThicknessDir, Corners[(i+1)%3] + ThicknessDir, ModuleEditorColor, SDPG_World )
910       Вызывает PDI->DrawLine( Corners[i] - ThicknessDir, Corners[(i+1)%3] - ThicknessDir, ModuleEditorColor, SDPG_World )
916       Вызывает PDI->DrawLine( Corners[i] + ThicknessDir, Corners[i] - ThicknessDir, ModuleEditorColor, SDPG_World )
```

<a id="sym-1342700"></a>

## UParticleModuleLocationPrimitiveCylinder::UParticleModuleLocationPrimitiveCylinder

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 930 · function

```
UParticleModuleLocationPrimitiveCylinder::UParticleModuleLocationPrimitiveCylinder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 930–936

```
931 Инициализирует — : Super(ObjectInitializer)
933 Записывает в RadialVelocity значение true
934 Записывает в bSupported3DDrawMode значение true
935 Записывает в HeightAxis значение PMLPC_HEIGHTAXIS_Z
```

<a id="sym-1342701"></a>

## UParticleModuleLocationPrimitiveCylinder::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 938 · function

```
void UParticleModuleLocationPrimitiveCylinder::InitializeDefaults()
```

AST · строки 938–953

```
940 Если (!StartRadius.IsCreated())
942   Объявляет — UDistributionFloatConstant* DistributionStartRadius = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStartRadius"));
943   Записывает в DistributionStartRadius->Constant значение 50.0f
944   Записывает в StartRadius.Distribution значение DistributionStartRadius
947 Если (!StartHeight.IsCreated())
949   Объявляет — UDistributionFloatConstant* DistributionStartHeight = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStartHeight"));
950   Записывает в DistributionStartHeight->Constant значение 50.0f
951   Записывает в StartHeight.Distribution значение DistributionStartHeight
```

<a id="sym-1342702"></a>

## UParticleModuleLocationPrimitiveCylinder::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 955 · function

```
void UParticleModuleLocationPrimitiveCylinder::PostInitProperties()
```

AST · строки 955–962

```
957 Вызывает Super::PostInitProperties()
958 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
960   Вызывает InitializeDefaults()
```

<a id="sym-1342703"></a>

## UParticleModuleLocationPrimitiveCylinder::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 965 · function

```
void UParticleModuleLocationPrimitiveCylinder::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 965–969

```
967 Вызывает InitializeDefaults()
968 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342704"></a>

## UParticleModuleLocationPrimitiveCylinder::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 972 · function

```
void UParticleModuleLocationPrimitiveCylinder::Spawn(const FSpawnContext & Context)
```

AST · строки 972–975

```
974 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342705"></a>

## UParticleModuleLocationPrimitiveCylinder::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 977 · function

```
void UParticleModuleLocationPrimitiveCylinder::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 977–1111

```
979 Операция — SPAWN_INIT
981 Объявляет — int32 RadialIndex0 = 0;
982 Объявляет — int32 RadialIndex1 = 1;
983 Объявляет — int32 HeightIndex = 2;
985 Выбор ветви — switch (HeightAxis)
987   Ветка PMLPC_HEIGHTAXIS_X
988     Записывает в RadialIndex0 значение 1
989     Записывает в RadialIndex1 значение 2
990     Записывает в HeightIndex значение 0
991     Выходит из ближайшего цикла или switch — break;
992   Ветка PMLPC_HEIGHTAXIS_Y
993     Записывает в RadialIndex0 значение 0
994     Записывает в RadialIndex1 значение 2
995     Записывает в HeightIndex значение 1
996     Выходит из ближайшего цикла или switch — break;
997   Ветка PMLPC_HEIGHTAXIS_Z
998     Выходит из ближайшего цикла или switch — break;
1001 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1004 Объявляет — FVector vStartLoc = StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
1006 Объявляет — FVector vOffset(0.0f);
1007 Объявляет — float fStartRadius = StartRadius.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
1008 Объявляет — float fStartHeight = StartHeight.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream) / 2.0f;
1012 Объявляет — FVector vUnitDir = FVector::ZeroVector;
1014 Объявляет — bool bFoundValidValue = false;
1015 Объявляет — int32 NumberOfAttempts = 0;
1016 Объявляет — float RadiusSquared = fStartRadius * fStartRadius;
1017 Цикл с условием — while (!bFoundValidValue)
1019   Объявляет — FVector vUnitDirTemp;
1020   Вызывает DetermineUnitDirection(Owner, vUnitDirTemp, InRandomStream)
1021   Записывает в vUnitDir[RadialIndex0] значение vUnitDirTemp[RadialIndex0]
1022   Записывает в vUnitDir[RadialIndex1] значение vUnitDirTemp[RadialIndex1]
1023   Записывает в vUnitDir[HeightIndex] значение vUnitDirTemp[HeightIndex]
1025   Объявляет — FVector2D CheckVal(vUnitDir[RadialIndex0] * fStartRadius, vUnitDir[RadialIndex1] * fStartRadius);
1026   Если (CheckVal.SizeSquared() <= RadiusSquared)
1028     Записывает в bFoundValidValue значение true
1030   Иначе
1030     Если (NumberOfAttempts >= 50)
1034       Записывает в bFoundValidValue значение true
1036   Операция — NumberOfAttempts++
1039 Объявляет — FVector vNormalizedDir = vUnitDir;
1040 Вызывает vNormalizedDir.Normalize()
1042 Объявляет — FVector2D vUnitDir2D(vUnitDir[RadialIndex0], vUnitDir[RadialIndex1]);
1043 Объявляет — FVector2D vNormalizedDir2D = vUnitDir2D.GetSafeNormal();
1047 Записывает в vOffset[HeightIndex] значение vUnitDir[HeightIndex] * fStartHeight
1049 Записывает в vNormalizedDir[RadialIndex0] значение vNormalizedDir2D.X
1050 Записывает в vNormalizedDir[RadialIndex1] значение vNormalizedDir2D.Y
1052 Если (SurfaceOnly)
1055   Если (FMath::IsNearlyZero(FMath::Abs(vOffset[HeightIndex]) - fStartHeight))
1058     Записывает в vOffset[RadialIndex0] значение vUnitDir[RadialIndex0] * fStartRadius
1059     Записывает в vOffset[RadialIndex1] значение vUnitDir[RadialIndex1] * fStartRadius
1061   Иначе
1064     Записывает в vOffset[RadialIndex0] значение vNormalizedDir[RadialIndex0] * fStartRadius
1065     Записывает в vOffset[RadialIndex1] значение vNormalizedDir[RadialIndex1] * fStartRadius
1068 Иначе
1070   Записывает в vOffset[RadialIndex0] значение vUnitDir[RadialIndex0] * fStartRadius
1071   Записывает в vOffset[RadialIndex1] значение vUnitDir[RadialIndex1] * fStartRadius
1075 Объявляет — FVector vMax;
1077 Записывает в vMax[RadialIndex0] значение FMath::Abs(vNormalizedDir[RadialIndex0]) * fStartRadius
1078 Записывает в vMax[RadialIndex1] значение FMath::Abs(vNormalizedDir[RadialIndex1]) * fStartRadius
1079 Записывает в vMax[HeightIndex] значение fStartHeight
1081 Записывает в vOffset[RadialIndex0] значение FMath::Clamp<float>(vOffset[RadialIndex0], -vMax[RadialIndex0], vMax[RadialIndex0])
1082 Записывает в vOffset[RadialIndex1] значение FMath::Clamp<float>(vOffset[RadialIndex1], -vMax[RadialIndex1], vMax[RadialIndex1])
1083 Записывает в vOffset[HeightIndex] значение FMath::Clamp<float>(vOffset[HeightIndex], -vMax[HeightIndex], vMax[HeightIndex])
1086 Обновляет vOffset[RadialIndex0] операцией += с vStartLoc[RadialIndex0]
1087 Обновляет vOffset[RadialIndex1] операцией += с vStartLoc[RadialIndex1]
1088 Обновляет vOffset[HeightIndex] операцией += с vStartLoc[HeightIndex]
1090 Обновляет Particle.Location операцией += с Owner->EmitterToSimulation.TransformVector(vOffset)
1092 Если (Velocity)
1094   Объявляет — FVector vVelocity;
1095   Записывает в vVelocity[RadialIndex0] значение vOffset[RadialIndex0] - vStartLoc[RadialIndex0]
1096   Записывает в vVelocity[RadialIndex1] значение vOffset[RadialIndex1] - vStartLoc[RadialIndex1]
1097   Записывает в vVelocity[HeightIndex] значение vOffset[HeightIndex] - vStartLoc[HeightIndex]
1099   Если (RadialVelocity)
1101     Записывает в vVelocity[HeightIndex] значение 0.0f
1103   Обновляет vVelocity операцией *= с VelocityScale.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream)
1104   Записывает в vVelocity значение Owner->EmitterToSimulation.TransformVector(vVelocity)
1106   Обновляет Particle.Velocity операцией += с (FVector3f)vVelocity
1107   Обновляет Particle.BaseVelocity операцией += с (FVector3f)vVelocity
1109 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
1110 Вызывает ensureMsgf(!Particle.Velocity.ContainsNaN(), TEXT("NaN in Particle Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342706"></a>

## UParticleModuleLocationPrimitiveCylinder::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1113 · function

```
void UParticleModuleLocationPrimitiveCylinder::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 1113–1207

```
1115 Ветка препроцессора — #if WITH_EDITOR
1117   Объявляет — FVector Position = FVector::ZeroVector;
1118   Объявляет — FVector OwnerScale = FVector(1.0f);
1119   Объявляет — FMatrix LocalToWorld = FMatrix::Identity;
1120   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1121   Если (Owner != NULL)
1123     Записывает в LocalToWorld значение Owner->EmitterToSimulation * Owner->SimulationToWorld
1124     Записывает в OwnerScale значение LocalToWorld.GetScaleVector()
1127   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
1129   Записывает в Position значение LocalToWorld.TransformPosition(Position)
1130   Вызывает DrawWireStar(PDI, Position, 10.0f, ModuleEditorColor, SDPG_World)
1132   Если (StartLocation.Distribution)
1134     Если (StartLocation.Distribution->IsA(UDistributionVectorConstant::StaticClass()))
1136       Объявляет — UDistributionVectorConstant* pkConstant = CastChecked<UDistributionVectorConstant>(StartLocation.Distribution);
1137       Записывает в Position значение pkConstant->Constant
1139     Иначе
1140       Если (StartLocation.Distribution->IsA(UDistributionVectorUniform::StaticClass()))
1143         Объявляет — UDistributionVectorUniform* pkUniform = CastChecked<UDistributionVectorUniform>(StartLocation.Distribution);
1144         Записывает в Position значение (pkUniform->GetMaxValue() + pkUniform->GetMinValue()) / 2.0f
1146       Иначе
1147         Если (StartLocation.Distribution->IsA(UDistributionVectorConstantCurve::StaticClass()))
1150           Объявляет — UDistributionVectorConstantCurve* pkCurve = CastChecked<UDistributionVectorConstantCurve>(StartLocation.Distribution);
1152           Если (Owner != NULL)
1155             Записывает в Position значение StartLocation.GetValue(0.0f, Context.GetDistributionData())
1161   Записывает в Position значение LocalToWorld.TransformPosition(Position)
1162   Вызывает DrawWireStar(PDI,Position, 10.0f, ModuleEditorColor, SDPG_World)
1164   Объявляет — float fStartRadius = 1.0f;
1165   Объявляет — float fStartHeight = 1.0f;
1166   Если (Owner)
1168     Записывает в fStartRadius значение StartRadius.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1169     Записывает в fStartHeight значение StartHeight.GetValue(Owner->EmitterTime, Context.GetDistributionData()) / 2.0f
1172   Объявляет — FVector TransformedAxis[3];
1173   Объявляет — FVector Axis[3];
1175   Записывает в TransformedAxis[0] значение LocalToWorld.TransformVector(FVector(1.0f, 0.0f, 0.0f)).GetSafeNormal()
1176   Записывает в TransformedAxis[1] значение LocalToWorld.TransformVector(FVector(0.0f, 1.0f, 0.0f)).GetSafeNormal()
1177   Записывает в TransformedAxis[2] значение LocalToWorld.TransformVector(FVector(0.0f, 0.0f, 1.0f)).GetSafeNormal()
1179   Выбор ветви — switch (HeightAxis)
1181     Ветка PMLPC_HEIGHTAXIS_X
1182       Записывает в Axis[0] значение TransformedAxis[1]
1183       Записывает в Axis[1] значение TransformedAxis[2]
1184       Записывает в Axis[2] значение TransformedAxis[0]
1185       Обновляет fStartHeight операцией *= с OwnerScale.X
1186       Обновляет fStartRadius операцией *= с FMath::Max<float>(OwnerScale.Y, OwnerScale.Z)
1187       Выходит из ближайшего цикла или switch — break;
1188     Ветка PMLPC_HEIGHTAXIS_Y
1189       Записывает в Axis[0] значение TransformedAxis[0]
1190       Записывает в Axis[1] значение TransformedAxis[2]
1191       Записывает в Axis[2] значение TransformedAxis[1]
1192       Обновляет fStartHeight операцией *= с OwnerScale.Y
1193       Обновляет fStartRadius операцией *= с FMath::Max<float>(OwnerScale.X, OwnerScale.Z)
1194       Выходит из ближайшего цикла или switch — break;
1195     Ветка PMLPC_HEIGHTAXIS_Z
1196       Записывает в Axis[0] значение TransformedAxis[0]
1197       Записывает в Axis[1] значение TransformedAxis[1]
1198       Записывает в Axis[2] значение TransformedAxis[2]
1199       Обновляет fStartHeight операцией *= с OwnerScale.Z
1200       Обновляет fStartRadius операцией *= с FMath::Max<float>(OwnerScale.X, OwnerScale.Y)
1201       Выходит из ближайшего цикла или switch — break;
1204   Вызывает DrawWireCylinder(PDI,Position, Axis[0], Axis[1], Axis[2], ModuleEditorColor, fStartRadius, fStartHeight, 16, SDPG_World)
```

<a id="sym-1342707"></a>

## UParticleModuleLocationPrimitiveCylinder_Seeded::UParticleModuleLocationPrimitiveCylinder_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1212 · function

```
UParticleModuleLocationPrimitiveCylinder_Seeded::UParticleModuleLocationPrimitiveCylinder_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1212–1218

```
1213 Инициализирует — : Super(ObjectInitializer)
1215 Записывает в bSpawnModule значение true
1216 Записывает в bSupportsRandomSeed значение true
1217 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342708"></a>

## UParticleModuleLocationPrimitiveCylinder_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1220 · function

```
void UParticleModuleLocationPrimitiveCylinder_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1220–1227

```
1222 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1224   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1225   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342709"></a>

## UParticleModuleLocationPrimitiveSphere::UParticleModuleLocationPrimitiveSphere

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1232 · function

```
UParticleModuleLocationPrimitiveSphere::UParticleModuleLocationPrimitiveSphere(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1232–1237

```
1233 Инициализирует — : Super(ObjectInitializer)
1236 Записывает в bSupported3DDrawMode значение true
```

<a id="sym-1342710"></a>

## UParticleModuleLocationPrimitiveSphere::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1239 · function

```
void UParticleModuleLocationPrimitiveSphere::InitializeDefaults()
```

AST · строки 1239–1247

```
1241 Если (!StartRadius.IsCreated())
1243   Объявляет — UDistributionFloatConstant* DistributionStartRadius = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStartRadius"));
1244   Записывает в DistributionStartRadius->Constant значение 50.0f
1245   Записывает в StartRadius.Distribution значение DistributionStartRadius
```

<a id="sym-1342711"></a>

## UParticleModuleLocationPrimitiveSphere::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1249 · function

```
void UParticleModuleLocationPrimitiveSphere::PostInitProperties()
```

AST · строки 1249–1256

```
1251 Вызывает Super::PostInitProperties()
1252 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1254   Вызывает InitializeDefaults()
```

<a id="sym-1342712"></a>

## UParticleModuleLocationPrimitiveSphere::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1259 · function

```
void UParticleModuleLocationPrimitiveSphere::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1259–1263

```
1261 Вызывает InitializeDefaults()
1262 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342713"></a>

## UParticleModuleLocationPrimitiveSphere::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1266 · function

```
void UParticleModuleLocationPrimitiveSphere::Spawn(const FSpawnContext & Context)
```

AST · строки 1266–1269

```
1268 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342714"></a>

## UParticleModuleLocationPrimitiveSphere::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1271 · function

```
void UParticleModuleLocationPrimitiveSphere::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 1271–1341

```
1273 Операция — SPAWN_INIT
1274 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1277 Объявляет — FVector vStartLoc = StartLocation.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
1280 Объявляет — FVector vUnitDir;
1281 Вызывает DetermineUnitDirection(Owner, vUnitDir, InRandomStream)
1283 Объявляет — FVector vNormalizedDir = vUnitDir;
1284 Вызывает vNormalizedDir.Normalize()
1287 Если (SurfaceOnly)
1289   Вызывает vUnitDir.Normalize()
1293 Объявляет — float fStartRadius = StartRadius.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
1294 Объявляет — FVector vStartRadius = FVector(fStartRadius);
1295 Объявляет — FVector vOffset = vUnitDir * vStartRadius;
1298 Объявляет — FVector vMax;
1300 Записывает в vMax.X значение FMath::Abs(vNormalizedDir.X) * fStartRadius
1301 Записывает в vMax.Y значение FMath::Abs(vNormalizedDir.Y) * fStartRadius
1302 Записывает в vMax.Z значение FMath::Abs(vNormalizedDir.Z) * fStartRadius
1304 Если (Positive_X || Negative_X)
1306   Записывает в vOffset.X значение FMath::Clamp<float>(vOffset.X, -vMax.X, vMax.X)
1308 Иначе
1310   Записывает в vOffset.X значение 0.0f
1312 Если (Positive_Y || Negative_Y)
1314   Записывает в vOffset.Y значение FMath::Clamp<float>(vOffset.Y, -vMax.Y, vMax.Y)
1316 Иначе
1318   Записывает в vOffset.Y значение 0.0f
1320 Если (Positive_Z || Negative_Z)
1322   Записывает в vOffset.Z значение FMath::Clamp<float>(vOffset.Z, -vMax.Z, vMax.Z)
1324 Иначе
1326   Записывает в vOffset.Z значение 0.0f
1329 Обновляет vOffset операцией += с vStartLoc
1330 Обновляет Particle.Location операцией += с Owner->EmitterToSimulation.TransformVector(vOffset)
1332 Если (Velocity)
1334   Объявляет — FVector vVelocity = (vOffset - vStartLoc) * VelocityScale.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
1335   Записывает в vVelocity значение Owner->EmitterToSimulation.TransformVector(vVelocity)
1336   Обновляет Particle.Velocity операцией += с (FVector3f)vVelocity
1337   Обновляет Particle.BaseVelocity операцией += с (FVector3f)vVelocity
1339 Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
1340 Вызывает ensureMsgf(!Particle.Velocity.ContainsNaN(), TEXT("NaN in Particle Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
```

<a id="sym-1342715"></a>

## UParticleModuleLocationPrimitiveSphere::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1343 · function

```
void UParticleModuleLocationPrimitiveSphere::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 1343–1405

```
1345 Ветка препроцессора — #if WITH_EDITOR
1348   Объявляет — FParticleEmitterInstance& Owner = Context.Owner;
1349   Объявляет — FVector Position = Owner.SimulationToWorld.TransformPosition(Owner.EmitterToSimulation.GetOrigin());
1351   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
1353   Вызывает DrawWireStar(PDI, Position, 10.0f, ModuleEditorColor, SDPG_World)
1355   Если (StartLocation.Distribution)
1357     Если (StartLocation.Distribution->IsA(UDistributionVectorConstant::StaticClass()))
1359       Объявляет — UDistributionVectorConstant* pkConstant = CastChecked<UDistributionVectorConstant>(StartLocation.Distribution);
1360       Записывает в Position значение pkConstant->Constant
1362     Иначе
1363       Если (StartLocation.Distribution->IsA(UDistributionVectorUniform::StaticClass()))
1366         Объявляет — UDistributionVectorUniform* pkUniform = CastChecked<UDistributionVectorUniform>(StartLocation.Distribution);
1367         Записывает в Position значение (pkUniform->GetMaxValue() + pkUniform->GetMinValue()) / 2.0f
1369       Иначе
1370         Если (StartLocation.Distribution->IsA(UDistributionVectorConstantCurve::StaticClass()))
1373           Объявляет — UDistributionVectorConstantCurve* pkCurve = CastChecked<UDistributionVectorConstantCurve>(StartLocation.Distribution);
1377           Записывает в Position значение StartLocation.GetValue(0.0f, Context.GetDistributionData())
1383   Записывает в Position значение Owner.EmitterToSimulation.TransformPosition(Position)
1384   Записывает в Position значение Owner.SimulationToWorld.TransformPosition(Position)
1388   Вызывает DrawWireStar(PDI,Position, 10.0f, ModuleEditorColor, SDPG_World)
1390   Объявляет — float fRadius = 1.0f;
1391   Объявляет — int32 iNumSides = 32;
1392   Объявляет — FVector vAxis[3];
1395   Записывает в fRadius значение StartRadius.GetValue(Owner.EmitterTime, Context.GetDistributionData())
1396   Записывает в vAxis[0] значение Owner.SimulationToWorld.TransformVector(Owner.EmitterToSimulation.GetScaledAxis( EAxis::X ))
1397   Записывает в vAxis[1] значение Owner.SimulationToWorld.TransformVector(Owner.EmitterToSimulation.GetScaledAxis( EAxis::Y ))
1398   Записывает в vAxis[2] значение Owner.SimulationToWorld.TransformVector(Owner.EmitterToSimulation.GetScaledAxis( EAxis::Z ))
1401   Вызывает DrawCircle(PDI,Position, vAxis[0], vAxis[1], ModuleEditorColor, fRadius, iNumSides, SDPG_World)
1402   Вызывает DrawCircle(PDI,Position, vAxis[0], vAxis[2], ModuleEditorColor, fRadius, iNumSides, SDPG_World)
1403   Вызывает DrawCircle(PDI,Position, vAxis[1], vAxis[2], ModuleEditorColor, fRadius, iNumSides, SDPG_World)
```

<a id="sym-1342716"></a>

## UParticleModuleLocationPrimitiveSphere_Seeded::UParticleModuleLocationPrimitiveSphere_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1410 · function

```
UParticleModuleLocationPrimitiveSphere_Seeded::UParticleModuleLocationPrimitiveSphere_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1410–1416

```
1411 Инициализирует — : Super(ObjectInitializer)
1413 Записывает в bSpawnModule значение true
1414 Записывает в bSupportsRandomSeed значение true
1415 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342717"></a>

## UParticleModuleLocationPrimitiveSphere_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1418 · function

```
void UParticleModuleLocationPrimitiveSphere_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 1418–1425

```
1420 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
1422   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
1423   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342718"></a>

## UParticleModuleLocationBoneSocket::UParticleModuleLocationBoneSocket

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1430 · function

```
UParticleModuleLocationBoneSocket::UParticleModuleLocationBoneSocket(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1430–1455

```
1431 Инициализирует — : Super(ObjectInitializer)
1434 Операция — struct FConstructorStatics { FName NAME_BoneSocketActor; FConstructorStatics() : NAME_BoneSocketActor(TEXT("BoneSocketActor")) { } }
1442 Объявляет — static FConstructorStatics ConstructorStatics;
1444 Записывает в bSpawnModule значение true
1445 Записывает в bUpdateModule значение true
1446 Записывает в bFinalUpdateModule значение true
1447 Записывает в bUpdateForGPUEmitter значение true
1448 Записывает в bSupported3DDrawMode значение true
1449 Записывает в SourceType значение BONESOCKETSOURCE_Sockets
1450 Записывает в SkelMeshActorParamName значение ConstructorStatics.NAME_BoneSocketActor
1451 Записывает в bOrientMeshEmitters значение true
1452 Записывает в SourceIndexMode значение EBoneSocketSourceIndexMode::Direct
1453 Записывает в NumPreSelectedIndices значение 10
1454 Записывает в InheritVelocityScale значение 1.0f
```

<a id="sym-1342719"></a>

## UParticleModuleLocationBoneSocket::UParticleModuleLocationBoneSocket::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1437 · function

```
UParticleModuleLocationBoneSocket::UParticleModuleLocationBoneSocket::FConstructorStatics::FConstructorStatics()
```

AST · строки 1437–1440

```
1438 Инициализирует — : NAME_BoneSocketActor(TEXT("BoneSocketActor"))
1439 Пустое тело функции.
```

<a id="sym-1342720"></a>

## UParticleModuleLocationBoneSocket::SelectNextSpawnIndex

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1457 · function

```
int32 UParticleModuleLocationBoneSocket::SelectNextSpawnIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,FRandomStream & InRandomStream)
```

AST · строки 1457–1491

```
1459 Вызывает check(InstancePayload && SourceComponent)
1461 Объявляет — int32 SourceIndex = -1;
1462 Объявляет — int32 MaxIndex = GetMaxSourceIndex(InstancePayload, SourceComponent);
1465 Если (SelectionMethod == BONESOCKETSEL_Sequential || SourceIndexMode == EBoneSocketSourceIndexMode::PreSelectedIndices)
1468   Записывает в SourceIndex значение InstancePayload->LastSelectedIndex++
1469   Если (InstancePayload->LastSelectedIndex >= MaxIndex)
1471     Записывает в InstancePayload->LastSelectedIndex значение 0
1474 Иначе
1474   Если (SelectionMethod == BONESOCKETSEL_Random)
1477     Записывает в SourceIndex значение FMath::TruncToInt(InRandomStream.FRand() * ((float)MaxIndex - 0.5f))
1478     Записывает в InstancePayload->LastSelectedIndex значение SourceIndex
1481 Если (SourceIndex == -1)
1483   Возвращает INDEX_NONE
1485 Если (SourceIndex >= MaxIndex)
1487   Возвращает INDEX_NONE
1490 Возвращает SourceIndex
```

<a id="sym-1342721"></a>

## UParticleModuleLocationBoneSocket::RegeneratePreSelectedIndices

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1493 · function

```
void UParticleModuleLocationBoneSocket::RegeneratePreSelectedIndices(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,FRandomStream & InRandomStream)
```

AST · строки 1493–1510

```
1495 Если (SourceIndexMode == EBoneSocketSourceIndexMode::PreSelectedIndices)
1497   Объявляет — int32 MaxIndex = SourceType == BONESOCKETSOURCE_Sockets ? SourceComponent->GetSkeletalMeshAsset()->NumSockets() : SourceComponent->GetNumBones();
1498   Цикл — for (int32 i = 0; i < NumPreSelectedIndices; ++i)
1501     Записывает в InstancePayload->PreSelectedBoneSocketIndices[i] значение FMath::TruncToInt(InRandomStream.FRand() * ((float)MaxIndex - 0.5f))
1504   Если (InheritingBoneVelocity())
1507     Вызывает UpdatePrevBoneLocationsAndVelocities(InstancePayload, SourceComponent, 0.0f)
```

<a id="sym-1342722"></a>

## UParticleModuleLocationBoneSocket::SetSourceIndexMode

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1512 · function

```
void UParticleModuleLocationBoneSocket::SetSourceIndexMode()
```

AST · строки 1512–1529

```
1514 Если (SourceLocations.Num() > 0)
1516   Записывает в SourceIndexMode значение EBoneSocketSourceIndexMode::SourceLocations
1518 Иначе
1520   Если (InheritingBoneVelocity())
1522     Записывает в SourceIndexMode значение EBoneSocketSourceIndexMode::PreSelectedIndices
1524   Иначе
1526     Записывает в SourceIndexMode значение EBoneSocketSourceIndexMode::Direct
```

<a id="sym-1342723"></a>

## UParticleModuleLocationBoneSocket::ValidateLODLevels

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1531 · function

```
void UParticleModuleLocationBoneSocket::ValidateLODLevels(UParticleEmitter * Emitter,int32 iModule)
```

AST · строки 1531–1566

```
1533 Объявляет — const int32 NumLODLevels = Emitter->LODLevels.Num();
1534 Если ( NumLODLevels <= 1 )
1535   Завершает вызов без значения
1537 Объявляет — bool bRequiresValidate = false;
1538 Цикл — for (int32 iLOD=0; iLOD < NumLODLevels; ++iLOD)
1540   Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[iLOD];
1541   Объявляет — UParticleModuleLocationBoneSocket* LODModule = CastChecked<UParticleModuleLocationBoneSocket>(LODLevel->Modules[iModule]);
1542   Если (!LODModule->bInheritBoneVelocity && !LODModule->bUpdatePositionEachFrame)
1543     Переходит к следующей итерации — continue;
1545   Записывает в bRequiresValidate значение true
1548 Если (bRequiresValidate)
1550   Объявляет — UParticleModuleLocationBoneSocket* HighestLODModule = CastChecked<UParticleModuleLocationBoneSocket>(Emitter->LODLevels[0]->Modules[iModule]);
1552   Цикл — for (int32 iLOD=1; iLOD < NumLODLevels; ++iLOD)
1554     Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[iLOD];
1555     Объявляет — UParticleModuleLocationBoneSocket* LODModule = CastChecked<UParticleModuleLocationBoneSocket>(LODLevel->Modules[iModule]);
1556     Если (LODModule == HighestLODModule)
1557       Переходит к следующей итерации — continue;
1559     Если (LODModule->SourceLocations.Num() != HighestLODModule->SourceLocations.Num())
1561       Вызывает UE_LOGF(LogParticles, Warning, "UParticleModuleLocationBoneSocket: ParticleSystem '%ls' contains an Emitter '%ls' LOD '%d' with inconsistent SourceLocations that could lead to a crash or unexpected behaviour.  Fixing by copying the Highest LOD SourceLocations to LOD.", *Emitter->GetOuter()->GetFullName(), *Emitter->GetEmitterName().ToString(), iLOD)
1562       Записывает в LODModule->SourceLocations значение HighestLODModule->SourceLocations
```

<a id="sym-1342724"></a>

## UParticleModuleLocationBoneSocket::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1568 · function

```
void UParticleModuleLocationBoneSocket::PostLoad()
```

AST · строки 1568–1572

```
1570 Вызывает Super::PostLoad()
1571 Вызывает SetSourceIndexMode()
```

<a id="sym-1342725"></a>

## UParticleModuleLocationBoneSocket::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1574 · function

```
void UParticleModuleLocationBoneSocket::Spawn(const FSpawnContext & Context)
```

AST с фрагментами · строки 1574–1633

```
1576 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1578 Объявляет — FModuleLocationBoneSocketInstancePayload* InstancePayload = (FModuleLocationBoneSocketInstancePayload*)(Owner->GetModuleInstanceData(this));
1580 Если (InstancePayload == NULL)
1582   Завершает вызов без значения
1585 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
1588 Вызывает GetSkeletalMeshComponentSource(Context, InstancePayload)
1591 Если (!InstancePayload->SourceComponent.IsValid())
1593   Завершает вызов без значения
1595 Объявляет — USkeletalMeshComponent* SourceComponent = InstancePayload->SourceComponent.Get();
1597 Объявляет — int32 SourceIndex = SelectNextSpawnIndex(InstancePayload, SourceComponent, RandomStream);
1598 Если (SourceIndex == INDEX_NONE)
1600   Завершает вызов без значения
1603 Объявляет — FVector SourceLocation;
1604 Объявляет — FQuat RotationQuat = FQuat::Identity;
1605 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1606 Объявляет — const bool bMeshRotationActive = MeshRotationOffset > 0 && Owner->IsMeshRotationActive();
1607 Объявляет — FQuat* SourceRotation = (bMeshRotationActive) ? NULL : &RotationQuat;
1608 Если (GetParticleLocation(InstancePayload, Owner, SourceComponent, SourceIndex, SourceLocation, SourceRotation) == true)
1610   Операция — SPAWN_INIT { FModuleLocationBoneSocketParticlePayload* ParticlePayload = (FModuleLocationBoneSocketParticlePayload*)((uint8*)&Particle + Context.Offset)
1613   Записывает в ParticlePayload->SourceIndex значение SourceIndex
1614   Записывает в Particle.Location значение SourceLocation
1615   Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
1616   Если (InheritingBoneVelocity())
1619     Записывает в Particle.BaseVelocity значение FMath::Lerp<FVector3f>(Particle.BaseVelocity, InstancePayload->BoneSocketVelocities[SourceIndex], InheritVelocityScale)
1620     Вызывает ensureMsgf(!Particle.BaseVelocity.ContainsNaN(), TEXT("NaN in Particle Base Velocity. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
1622   Если (bMeshRotationActive)
1624     Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1625     Записывает в PayloadData->Rotation значение (FVector3f)RotationQuat.Euler()
1626     Если (Owner->CurrentLODLevel->RequiredModule->bUseLocalSpace == true)
1628       Записывает в PayloadData->Rotation значение (FVector3f)Context.GetTransform().InverseTransformVectorNoScale((FVector)PayloadData->Rotation)
```

<a id="sym-1342726"></a>

## UParticleModuleLocationBoneSocket::UpdatePrevBoneLocationsAndVelocities

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1635 · function

```
void UParticleModuleLocationBoneSocket::UpdatePrevBoneLocationsAndVelocities(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,float DeltaTime)
```

AST · строки 1635–1659

```
1637 Объявляет — const float InvDeltaTime = (DeltaTime > 0.0f) ? 1.0f / DeltaTime : 0.0f;
1640 Объявляет — int32 MaxIndex = GetMaxSourceIndex(InstancePayload, SourceComponent);
1641 Объявляет — FMatrix WorldBoneTM;
1642 Объявляет — FVector Offset;
1643 Цикл — for (int32 SourceIndex = 0; SourceIndex < MaxIndex; ++SourceIndex)
1645   Если (GetBoneInfoForSourceIndex(InstancePayload, SourceComponent, SourceIndex, WorldBoneTM, Offset) && SourceIndex < InstancePayload->BoneSocketVelocities.Num())
1648     Объявляет — const FVector3f CurrLocation = (FVector3f)WorldBoneTM.GetOrigin();
1649     Объявляет — const FVector3f Diff = CurrLocation - InstancePayload->PrevFrameBoneSocketPositions[SourceIndex];
1650     Записывает в InstancePayload->BoneSocketVelocities[SourceIndex] значение Diff * InvDeltaTime
1651     Записывает в InstancePayload->PrevFrameBoneSocketPositions[SourceIndex] значение CurrLocation
1653   Иначе
1655     Записывает в InstancePayload->BoneSocketVelocities[SourceIndex] значение FVector3f::ZeroVector
1656     Записывает в InstancePayload->PrevFrameBoneSocketPositions[SourceIndex] значение (FVector3f)SourceComponent->GetComponentLocation()
```

<a id="sym-1342727"></a>

## UParticleModuleLocationBoneSocket::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1661 · function

```
void UParticleModuleLocationBoneSocket::Update(const FUpdateContext & Context)
```

AST · строки 1661–1716

```
1663 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1664 Объявляет — FModuleLocationBoneSocketInstancePayload* InstancePayload = (FModuleLocationBoneSocketInstancePayload*)(Owner->GetModuleInstanceData(this));
1666 Если (!InstancePayload->SourceComponent.IsValid())
1668   Завершает вызов без значения
1671 Объявляет — USkeletalMeshComponent* SourceComponent = InstancePayload->SourceComponent.Get();
1672 Если (InheritingBoneVelocity())
1674   Вызывает UpdatePrevBoneLocationsAndVelocities(InstancePayload, SourceComponent, Context.DeltaTime)
1677 Если (bUpdatePositionEachFrame == false)
1679   Завершает вызов без значения
1683 Если (Owner->ParticleData == NULL)
1685   Завершает вызов без значения
1688 Объявляет — FVector SourceLocation;
1690 Объявляет — FQuat RotationQuat = FQuat::Identity;
1691 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
1692 Объявляет — const bool bMeshRotationActive = MeshRotationOffset > 0 && Owner->IsMeshRotationActive();
1693 Объявляет — FQuat* SourceRotation = (bMeshRotationActive) ? NULL : &RotationQuat;
1694 Объявляет — const FTransform& OwnerTM = Owner->Component.GetAsyncComponentToWorld();
1697 Операция — BEGIN_UPDATE_LOOP
1699 Объявляет — FModuleLocationBoneSocketParticlePayload* ParticlePayload = (FModuleLocationBoneSocketParticlePayload*)((uint8*)&Particle + Offset);
1700 Если (GetParticleLocation(InstancePayload, Owner, SourceComponent, ParticlePayload->SourceIndex, SourceLocation, SourceRotation) == true)
1702   Записывает в Particle.Location значение SourceLocation
1703   Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
1704   Если (bMeshRotationActive)
1706     Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
1707     Записывает в PayloadData->Rotation значение (FVector3f)RotationQuat.Euler()
1708     Если (Owner->CurrentLODLevel->RequiredModule->bUseLocalSpace == true)
1710       Записывает в PayloadData->Rotation значение (FVector3f)OwnerTM.InverseTransformVectorNoScale((FVector)PayloadData->Rotation)
1715 Операция — END_UPDATE_LOOP
```

<a id="sym-1342728"></a>

## UParticleModuleLocationBoneSocket::FinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1718 · function

```
void UParticleModuleLocationBoneSocket::FinalUpdate(const FUpdateContext & Context)
```

AST · строки 1718–1774

```
1720 Вызывает Super::FinalUpdate(Context)
1721 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1723 Объявляет — FModuleLocationBoneSocketInstancePayload* InstancePayload = (FModuleLocationBoneSocketInstancePayload*)(Owner->GetModuleInstanceData(this));
1725 Если (!InstancePayload->SourceComponent.IsValid())
1728   Завершает вызов без значения
1731 Объявляет — USkeletalMeshComponent* SourceComponent = InstancePayload->SourceComponent.Get();
1734 Если (Owner->ParticleData)
1736   Если (SourceType == BONESOCKETSOURCE_Sockets)
1738     Объявляет — bool bHaveDeadParticles = false;
1739     Операция — BEGIN_UPDATE_LOOP
1741     Объявляет — FModuleLocationBoneSocketParticlePayload* ParticlePayload = (FModuleLocationBoneSocketParticlePayload*)((uint8*)&Particle + Offset);
1742     Если (SourceComponent && SourceComponent->GetSkeletalMeshAsset())
1744       Объявляет — USkeletalMeshSocket* Socket;
1745       Объявляет — FVector SocketOffset;
1746       Если (GetSocketInfoForSourceIndex(InstancePayload, SourceComponent, ParticlePayload->SourceIndex, Socket, SocketOffset))
1749         Объявляет — int32 BoneIndex = SourceComponent->GetBoneIndex(Socket->BoneName);
1750         Если (BoneIndex != INDEX_NONE)
1752           Если ((SourceComponent->IsBoneHidden(BoneIndex)) || (SourceComponent->GetBoneTransform(BoneIndex).GetScale3D() == FVector::ZeroVector))
1756             Записывает в Particle.RelativeTime значение 1.1f
1757             Записывает в bHaveDeadParticles значение true
1763     Операция — END_UPDATE_LOOP
1765     Если (bHaveDeadParticles == true)
1767       Вызывает Owner->KillParticles()
1773 Вызывает RegeneratePreSelectedIndices(InstancePayload, SourceComponent, GetRandomStream(Context))
```

<a id="sym-1342729"></a>

## UParticleModuleLocationBoneSocket::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1776 · function

```
uint32 UParticleModuleLocationBoneSocket::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FModuleLocationBoneSocketParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1776–1779

```
1778 Возвращает sizeof(FModuleLocationBoneSocketParticlePayload)
```

<a id="sym-1342730"></a>

## UParticleModuleLocationBoneSocket::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1781 · function

```
uint32 UParticleModuleLocationBoneSocket::RequiredBytesPerInstance()
```

AST · строки 1781–1796

```
1787 Вызывает SetSourceIndexMode()
1790 Объявляет — int32 ArraySize = FMath::Max(SourceLocations.Num(), NumPreSelectedIndices);
1791 Объявляет — int32 ElemSize = (sizeof(FVector3f)* 2) + sizeof(int32);
1793 Объявляет — int32 BoneArraySize = ArraySize * ElemSize;
1795 Возвращает sizeof(FModuleLocationBoneSocketInstancePayload) + BoneArraySize
```

<a id="sym-1342731"></a>

## UParticleModuleLocationBoneSocket::PrepPerInstanceBlock

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1798 · function

```
uint32 UParticleModuleLocationBoneSocket::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

AST · строки 1798–1813

```
1800 Объявляет — FModuleLocationBoneSocketInstancePayload* Payload = (FModuleLocationBoneSocketInstancePayload*)InstData;
1801 Если (Payload)
1803   Вызывает FMemory::Memzero(Payload, sizeof(FModuleLocationBoneSocketInstancePayload))
1805   Объявляет — int32 ArraySize = FMath::Max(SourceLocations.Num(), NumPreSelectedIndices);
1807   Если (ArraySize > 0)
1809     Вызывает Payload->InitArrayProxies(ArraySize)
1812 Возвращает 0xffffffff
```

<a id="sym-1342732"></a>

## UParticleModuleLocationBoneSocket::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1815 · function

```
void UParticleModuleLocationBoneSocket::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 1815–1836

```
1817 Вызывает check(IsInGameThread())
1818 Объявляет — bool bFound = false;
1819 Цикл — for (int32 ParamIdx = 0; ParamIdx < PSysComp->InstanceParameters.Num(); ParamIdx++)
1821   Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[ParamIdx]);
1822   Если (Param->Name == SkelMeshActorParamName)
1824     Записывает в bFound значение true
1825     Выходит из ближайшего цикла или switch — break;
1829 Если (bFound == false)
1831   Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
1832   Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение SkelMeshActorParamName
1833   Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение PSPT_Actor
1834   Записывает в PSysComp->InstanceParameters[NewParamIndex].Actor значение NULL
```

<a id="sym-1342733"></a>

## UParticleModuleLocationBoneSocket::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1839 · function

```
void UParticleModuleLocationBoneSocket::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1839–1845

```
1841 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1843 Объявляет — FParticleResetContext ResetContext;
1844 Вызывает ResetContext.AddTemplate(this)
```

<a id="sym-1342734"></a>

## UParticleModuleLocationBoneSocket::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1847 · function

```
int32 UParticleModuleLocationBoneSocket::GetNumberOfCustomMenuOptions() const
```

AST · строки 1847–1850

```
1849 Возвращает 1
```

<a id="sym-1342735"></a>

## UParticleModuleLocationBoneSocket::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1852 · function

```
bool UParticleModuleLocationBoneSocket::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

AST · строки 1852–1860

```
1854 Если (InEntryIndex == 0)
1856   Записывает в OutDisplayString значение NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_AutoFill", "Auto-fill Bone/Socket Names").ToString()
1857   Возвращает true
1859 Возвращает false
```

<a id="sym-1342736"></a>

## UParticleModuleLocationBoneSocket::PerformCustomMenuEntry

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1862 · function

```
bool UParticleModuleLocationBoneSocket::PerformCustomMenuEntry(int32 InEntryIndex)
```

AST · строки 1862–1928

```
1864 Если (GIsEditor == true)
1866   Если (InEntryIndex == 0)
1869     Если (EditorSkelMesh != NULL)
1871       Если (SourceType == BONESOCKETSOURCE_Sockets)
1873         Объявляет — const TArray<USkeletalMeshSocket*>& Sockets = EditorSkelMesh->GetActiveSocketList();
1876         Если (Sockets.Num() > 0)
1878           Вызывает SourceLocations.Empty()
1879           Вызывает SourceLocations.AddZeroed( Sockets.Num() )
1881           Цикл — for (int32 SocketIdx = 0; SocketIdx < Sockets.Num(); SocketIdx++)
1883             Объявляет — FLocationBoneSocketInfo& Info = SourceLocations[SocketIdx];
1884             Объявляет — USkeletalMeshSocket* Socket = Sockets[SocketIdx];
1885             Если (Socket != NULL)
1887               Записывает в Info.BoneSocketName значение Socket->SocketName
1889             Иначе
1891               Записывает в Info.BoneSocketName значение NAME_None
1894           Возвращает true
1896         Иначе
1898           Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_EditorMeshNoSockets", "Editor mesh has no sockets.") )
1901       Иначе
1904         Если (EditorSkelMesh->GetRefSkeleton().GetNum() > 0)
1906           Вызывает SourceLocations.Empty()
1907           Цикл — for (int32 BoneIdx = 0; BoneIdx < EditorSkelMesh->GetRefSkeleton().GetNum(); BoneIdx++)
1909             Объявляет — int32 NewItemIdx = SourceLocations.AddZeroed();
1910             Объявляет — FLocationBoneSocketInfo& Info = SourceLocations[NewItemIdx];
1911             Записывает в Info.BoneSocketName значение EditorSkelMesh->GetRefSkeleton().GetBoneName(BoneIdx)
1913           Возвращает true
1915         Иначе
1917           Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_EditorMeshNoBones", "Editor mesh has no bones.") )
1921     Иначе
1923       Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_NoEditorMesh", "No editor mesh is set.") )
1927 Возвращает false
```

<a id="sym-1342737"></a>

## UParticleModuleLocationBoneSocket::GetMaxSourceIndex

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1931 · function

```
int32 UParticleModuleLocationBoneSocket::GetMaxSourceIndex(FModuleLocationBoneSocketInstancePayload * Payload,USkeletalMeshComponent * SourceComponent) const
```

AST · строки 1931–1962

```
1933 Вызывает check(Payload)
1934 Выбор ветви — switch (SourceIndexMode)
1936   Ветка EBoneSocketSourceIndexMode::SourceLocations
1938     Возвращает SourceLocations.Num()
1940   Ветка EBoneSocketSourceIndexMode::PreSelectedIndices
1942     Возвращает NumPreSelectedIndices
1944   Ветка EBoneSocketSourceIndexMode::Direct
1946     Если (SourceType == BONESOCKETSOURCE_Sockets)
1948       Если (ensure(SourceComponent->GetSkeletalMeshAsset()))
1950         Возвращает SourceComponent->GetSkeletalMeshAsset()->NumSockets()
1952       Возвращает 0
1954     Иначе
1956       Возвращает SourceComponent->GetNumBones()
1961 Возвращает 0
```

<a id="sym-1342738"></a>

## UParticleModuleLocationBoneSocket::GetSkeletalMeshComponentSource

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 1964 · function

```
void UParticleModuleLocationBoneSocket::GetSkeletalMeshComponentSource(const FContext & Context,FModuleLocationBoneSocketInstancePayload * InstancePayload)
```

AST · строки 1964–2023

```
1966 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1967 Если (Owner == NULL)
1969   Записывает в InstancePayload->SourceComponent значение nullptr
1970   Завершает вызов без значения
1973 Объявляет — UParticleSystemComponent* PSysComp = Owner->Component.AsComponent();
1974 Если (PSysComp == NULL)
1976   Записывает в InstancePayload->SourceComponent значение nullptr
1977   Завершает вызов без значения
1980 Объявляет — USkeletalMeshComponent* NewSkelComp = nullptr;
1982 Объявляет — AActor* Actor = nullptr;
1983 Вызывает PSysComp->GetActorParameter(SkelMeshActorParamName, Actor)
1984 Объявляет — USkeletalMeshComponent* AttachParentMesh = Cast<USkeletalMeshComponent>(PSysComp->GetAttachParent());
1986 Объявляет — bool bActorChanged = Actor != InstancePayload->CachedActor.Get();
1987 Объявляет — bool bAttachParentChanged = (AttachParentMesh && AttachParentMesh != InstancePayload->SourceComponent.Get());
1989 Если (!InstancePayload->SourceComponent.IsValid() || bActorChanged || bAttachParentChanged)
1991   Записывает в InstancePayload->SourceComponent значение nullptr
1992   Записывает в InstancePayload->CachedActor значение Actor
1994   Если (Actor)
1996     Объявляет — ASkeletalMeshActor* SkelMeshActor = Cast<ASkeletalMeshActor>(Actor);
1997     Если (SkelMeshActor != NULL)
1999       Записывает в NewSkelComp значение SkelMeshActor->GetSkeletalMeshComponent()
2001     Иначе
2001       Если (Actor)
2003         Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Actor->FindComponentByClass<USkeletalMeshComponent>();
2004         Если (SkeletalMeshComponent)
2006           Записывает в NewSkelComp значение SkeletalMeshComponent
2012   Если (AttachParentMesh)
2014     Записывает в NewSkelComp значение AttachParentMesh
2017   Если (NewSkelComp)
2019     Записывает в InstancePayload->SourceComponent значение NewSkelComp
2020     Вызывает RegeneratePreSelectedIndices(InstancePayload, NewSkelComp, GetRandomStream(Context))
```

<a id="sym-1342739"></a>

## UParticleModuleLocationBoneSocket::GetSocketInfoForSourceIndex

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2025 · function

```
bool UParticleModuleLocationBoneSocket::GetSocketInfoForSourceIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,int32 SourceIndex,USkeletalMeshSocket * & OutSocket,FVector & OutOffset) const
```

AST · строки 2025–2072

```
2027 Если (!ensureMsgf(SourceType == BONESOCKETSOURCE_Sockets, TEXT("Invalid source type %d for %s"), SourceType.GetIntValue(), *GetPathName()) || !ensureMsgf(SourceComponent, TEXT("Null SkeletalMeshComponent for %s"), *GetPathName()) || !ensureMsgf(SourceComponent->GetSkeletalMeshAsset(), TEXT("Null SkeletalMesh on Component %s for %s"), *SourceComponent->GetPathName(), *GetPathName()))
2031   Возвращает false
2034 Выбор ветви — switch (SourceIndexMode)
2036   Ветка EBoneSocketSourceIndexMode::SourceLocations
2038     Если (ensureMsgf(SourceLocations.IsValidIndex(SourceIndex), TEXT("Invalid index of %d for %s"), SourceIndex, *GetPathName()))
2040       Записывает в OutSocket значение SourceComponent->GetSkeletalMeshAsset()->FindSocket(SourceLocations[SourceIndex].BoneSocketName)
2041       Записывает в OutOffset значение SourceLocations[SourceIndex].Offset + UniversalOffset
2043     Иначе
2045       Возвращает false
2048     Выходит из ближайшего цикла или switch — break;
2049   Ветка EBoneSocketSourceIndexMode::PreSelectedIndices
2051     Если (ensureMsgf(InstancePayload, TEXT("Invalid instance payload parameter on GetSocketInfoForSourceIndex %d for %s"), SourceIndex, *GetPathName()) && ensureMsgf(SourceIndex >= 0 && SourceIndex < InstancePayload->PreSelectedBoneSocketIndices.Num(), TEXT("Invalid index of %d for %s"), SourceIndex, *GetPathName()))
2054       Записывает в OutSocket значение SourceComponent->GetSkeletalMeshAsset()->GetSocketByIndex(InstancePayload->PreSelectedBoneSocketIndices[SourceIndex])
2055       Записывает в OutOffset значение UniversalOffset
2057     Иначе
2059       Возвращает false
2063     Выходит из ближайшего цикла или switch — break;
2064   Ветка EBoneSocketSourceIndexMode::Direct
2066     Записывает в OutSocket значение SourceComponent->GetSkeletalMeshAsset()->GetSocketByIndex(SourceIndex)
2067     Записывает в OutOffset значение UniversalOffset
2069     Выходит из ближайшего цикла или switch — break;
2071 Возвращает OutSocket != nullptr
```

<a id="sym-1342740"></a>

## UParticleModuleLocationBoneSocket::GetBoneInfoForSourceIndex

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2074 · function

```
bool UParticleModuleLocationBoneSocket::GetBoneInfoForSourceIndex(FModuleLocationBoneSocketInstancePayload * InstancePayload,USkeletalMeshComponent * SourceComponent,int32 SourceIndex,FMatrix & OutBoneMatrix,FVector & OutOffset) const
```

AST · строки 2074–2120

```
2076 Объявляет — int32 BoneIndex = INDEX_NONE;
2077 Объявляет — FVector Offset = FVector::ZeroVector;
2078 Если (SourceType == BONESOCKETSOURCE_Sockets)
2080   Объявляет — USkeletalMeshSocket* Socket = nullptr;
2081   Если (GetSocketInfoForSourceIndex(InstancePayload, SourceComponent, SourceIndex, Socket, Offset))
2083     Записывает в BoneIndex значение SourceComponent->GetBoneIndex(Socket->BoneName)
2084     Возвращает false
2087 Иначе
2089   Выбор ветви — switch (SourceIndexMode)
2091     Ветка EBoneSocketSourceIndexMode::SourceLocations
2093       Записывает в BoneIndex значение SourceComponent->GetBoneIndex(SourceLocations[SourceIndex].BoneSocketName)
2094       Записывает в Offset значение SourceLocations[SourceIndex].Offset + UniversalOffset
2096       Выходит из ближайшего цикла или switch — break;
2097     Ветка EBoneSocketSourceIndexMode::PreSelectedIndices
2099       Записывает в BoneIndex значение InstancePayload->PreSelectedBoneSocketIndices[SourceIndex]
2100       Записывает в Offset значение UniversalOffset
2102       Выходит из ближайшего цикла или switch — break;
2103     Ветка EBoneSocketSourceIndexMode::Direct
2105       Записывает в BoneIndex значение SourceIndex
2106       Записывает в Offset значение UniversalOffset
2108       Выходит из ближайшего цикла или switch — break;
2112 Если (BoneIndex != INDEX_NONE)
2114   Записывает в OutBoneMatrix значение SourceComponent->GetBoneMatrix(BoneIndex)
2115   Записывает в OutOffset значение Offset
2116   Возвращает true
2119 Возвращает false
```

<a id="sym-1342741"></a>

## UParticleModuleLocationBoneSocket::GetParticleLocation

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2122 · function

```
bool UParticleModuleLocationBoneSocket::GetParticleLocation(FModuleLocationBoneSocketInstancePayload * InstancePayload,FParticleEmitterInstance * Owner,USkeletalMeshComponent * InSkelMeshComponent,int32 InBoneSocketIndex,FVector & OutPosition,FQuat * OutRotation)
```

AST · строки 2122–2186

```
2126 Вызывает check(InSkelMeshComponent)
2128 Если (SourceType == BONESOCKETSOURCE_Sockets)
2130   Если (InSkelMeshComponent->GetSkeletalMeshAsset())
2132     Объявляет — USkeletalMeshSocket* Socket;
2133     Объявляет — FVector SocketOffset;
2134     Если (GetSocketInfoForSourceIndex(InstancePayload, InSkelMeshComponent, InBoneSocketIndex, Socket, SocketOffset))
2136       Объявляет — FRotator SocketRotator(0,0,0);
2137       Объявляет — FMatrix SocketMatrix;
2138       Если (Socket->GetSocketMatrixWithOffset(SocketMatrix, InSkelMeshComponent, SocketOffset, SocketRotator) == false)
2140         Возвращает false
2142       Записывает в OutPosition значение SocketMatrix.GetOrigin()
2143       Если (OutRotation != NULL)
2145         Вызывает SocketMatrix.RemoveScaling()
2146         Записывает в *OutRotation значение SocketMatrix.ToQuat()
2149     Иначе
2151       Возвращает false
2154   Иначе
2156     Возвращает false
2159 Иначе
2161   Объявляет — FVector SocketOffset;
2162   Объявляет — FMatrix WorldBoneTM;
2163   Если (GetBoneInfoForSourceIndex(InstancePayload, InSkelMeshComponent, InBoneSocketIndex, WorldBoneTM, SocketOffset))
2165     Объявляет — FTranslationMatrix OffsetMatrix(SocketOffset);
2166     Объявляет — FMatrix ResultMatrix = OffsetMatrix * WorldBoneTM;
2167     Записывает в OutPosition значение ResultMatrix.GetOrigin()
2168     Если (OutRotation != NULL)
2170       Вызывает ResultMatrix.RemoveScaling()
2171       Записывает в *OutRotation значение ResultMatrix.ToQuat()
2174   Иначе
2176     Возвращает false
2180 Если (Owner->CurrentLODLevel->RequiredModule->bUseLocalSpace == true)
2182   Записывает в OutPosition значение Owner->Component.GetComponentTransform().InverseTransformPosition(OutPosition)
2185 Возвращает true
```

<a id="sym-1342742"></a>

## UParticleModuleLocationSkelVertSurface::UParticleModuleLocationSkelVertSurface

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2191 · function

```
UParticleModuleLocationSkelVertSurface::UParticleModuleLocationSkelVertSurface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2191–2217

```
2192 Инициализирует — : Super(ObjectInitializer)
2195 Операция — struct FConstructorStatics { FName NAME_VertSurfaceActor; FConstructorStatics() : NAME_VertSurfaceActor(TEXT("VertSurfaceActor")) { } }
2203 Объявляет — static FConstructorStatics ConstructorStatics;
2205 Записывает в bSpawnModule значение true
2206 Записывает в bUpdateModule значение true
2207 Записывает в bUpdateForGPUEmitter значение true
2208 Записывает в bFinalUpdateModule значение true
2209 Записывает в bSupported3DDrawMode значение true
2210 Записывает в SourceType значение VERTSURFACESOURCE_Vert
2211 Записывает в SkelMeshActorParamName значение ConstructorStatics.NAME_VertSurfaceActor
2212 Записывает в bOrientMeshEmitters значение true
2213 Записывает в bEnforceNormalCheck значение false
2214 Записывает в bInheritUV значение false
2215 Записывает в InheritUVChannel значение 0
2216 Записывает в InheritVelocityScale значение 1.0f
```

<a id="sym-1342743"></a>

## UParticleModuleLocationSkelVertSurface::UParticleModuleLocationSkelVertSurface::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2198 · function

```
UParticleModuleLocationSkelVertSurface::UParticleModuleLocationSkelVertSurface::FConstructorStatics::FConstructorStatics()
```

AST · строки 2198–2201

```
2199 Инициализирует — : NAME_VertSurfaceActor(TEXT("VertSurfaceActor"))
2200 Пустое тело функции.
```

<a id="sym-1342744"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2219 · prototype

```
DEFINE_STAT(STAT_ParticleSkelMeshSurfTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1342745"></a>

## UParticleModuleLocationSkelVertSurface::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2222 · function

```
void UParticleModuleLocationSkelVertSurface::PostLoad()
```

AST · строки 2222–2243

```
2224 Вызывает Super::PostLoad()
2226 Если (NormalCheckToleranceDegrees > 180.0f)
2228   Записывает в NormalCheckToleranceDegrees значение 180.0f
2230 Иначе
2230   Если (NormalCheckToleranceDegrees < 0.0f)
2232     Записывает в NormalCheckToleranceDegrees значение 0.0f
2235 Записывает в NormalCheckTolerance значение ((1.0f-(NormalCheckToleranceDegrees/180.0f))*2.0f)-1.0f
2237 Если (GetLinkerUEVersion() < VER_UE4_FIX_SKEL_VERT_ORIENT_MESH_PARTICLES)
2241   Записывает в bOrientMeshEmitters значение false
```

<a id="sym-1342746"></a>

## UParticleModuleLocationSkelVertSurface::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2246 · function

```
void UParticleModuleLocationSkelVertSurface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2246–2263

```
2248 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2250 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == "NormalCheckToleranceDegrees")
2252   Если (NormalCheckToleranceDegrees > 180.0f)
2254     Записывает в NormalCheckToleranceDegrees значение 180.0f
2256   Иначе
2256     Если (NormalCheckToleranceDegrees < 0.0f)
2258       Записывает в NormalCheckToleranceDegrees значение 0.0f
2261   Записывает в NormalCheckTolerance значение ((1.0f-(NormalCheckToleranceDegrees/180.0f))*2.0f)-1.0f
```

<a id="sym-1342747"></a>

## UParticleModuleLocationSkelVertSurface::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2266 · function

```
void UParticleModuleLocationSkelVertSurface::Spawn(const FSpawnContext & Context)
```

AST с фрагментами · строки 2266–2480

```
2268 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2269 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleSkelMeshSurfTime)
2270 Объявляет — FModuleLocationVertSurfaceInstancePayload* InstancePayload = (FModuleLocationVertSurfaceInstancePayload*)(Owner->GetModuleInstanceData(this));
2272 Если (InstancePayload == NULL)
2274   Завершает вызов без значения
2277 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
2279 Вызывает GetSkeletalMeshComponentSource(Context, InstancePayload)
2281 Если (!InstancePayload->MeshIsValid())
2283   Операция — SPAWN_INIT { Particle.RelativeTime = 1.1f
2288 Завершает вызов без значения
```

<a id="sym-1342748"></a>

## UParticleModuleLocationSkelVertSurface::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2482 · function

```
void UParticleModuleLocationSkelVertSurface::Update(const FUpdateContext & Context)
```

AST · строки 2482–2562

```
2484 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleSkelMeshSurfTime)
2486 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2487 Объявляет — FModuleLocationVertSurfaceInstancePayload* InstancePayload = (FModuleLocationVertSurfaceInstancePayload*)(Owner->GetModuleInstanceData(this));
2490 Вызывает GetSkeletalMeshComponentSource(Context, InstancePayload)
2492 Если (!InstancePayload->MeshIsValid())
2494   Завершает вызов без значения
2497 Объявляет — USkeletalMeshComponent* SourceComponent = InstancePayload->SourceComponent.Get();
2499 Если (bInheritBoneVelocity)
2501   Объявляет — const float InvDeltaTime = (Context.DeltaTime > 0.0f) ? 1.0f / Context.DeltaTime : 0.0f;
2504   Цикл — for(int32 ValidBoneIndex = 0; ValidBoneIndex < InstancePayload->NumValidAssociatedBoneIndices; ++ValidBoneIndex)
2506     Объявляет — int32 BoneIndex = InstancePayload->ValidAssociatedBoneIndices[ValidBoneIndex];
2507     Если (BoneIndex != INDEX_NONE)
2509       Объявляет — const FMatrix WorldBoneTM = SourceComponent->GetBoneMatrix(BoneIndex);
2510       Объявляет — const FVector3f Diff = (FVector3f)WorldBoneTM.GetOrigin() - InstancePayload->PrevFrameBonePositions[ValidBoneIndex];
2511       Записывает в InstancePayload->BoneVelocities[ValidBoneIndex] значение Diff * InvDeltaTime
2516 Если (bUpdatePositionEachFrame == false)
2518   Завершает вызов без значения
2522 Если (Owner->ParticleData == NULL)
2524   Завершает вызов без значения
2527 Объявляет — FVector SourceLocation;
2528 Объявляет — FQuat SourceRotation;
2529 Объявляет — const int32 MeshRotationOffset = Owner->GetMeshRotationOffset();
2530 Объявляет — const bool bMeshRotationActive = MeshRotationOffset > 0 && Owner->IsMeshRotationActive();
2531 Объявляет — const FTransform& OwnerTM = Owner->Component.GetAsyncComponentToWorld();
2533 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
2535 Операция — BEGIN_UPDATE_LOOP
2537 Объявляет — FModuleLocationVertSurfaceParticlePayload* ParticlePayload = (FModuleLocationVertSurfaceParticlePayload*)((uint8*)&Particle + Offset);
2538 Если (GetParticleLocation(Context, InstancePayload, SourceComponent, ParticlePayload->SourceIndex, SourceLocation, SourceRotation) == true)
2540   Записывает в Particle.Location значение SourceLocation
2541   Вызывает ensureMsgf(!Particle.Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *Context.GetTemplateName(), *Context.GetInstanceName())
2542   Если (bMeshRotationActive)
2544     Если (bOrientMeshEmitters)
2548       Записывает в SourceRotation значение SourceRotation * FQuat(FVector::UpVector, RandomStream.FRand()*(UE_PI*2.0f))
2551     Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
2552     Объявляет — FVector Rot = SourceRotation.Euler();
2553     Если (Owner->CurrentLODLevel->RequiredModule->bUseLocalSpace == true)
2555       Записывает в Rot значение OwnerTM.InverseTransformVectorNoScale(Rot)
2557     Записывает в PayloadData->Rotation значение (FVector3f)Rot
2561 Операция — END_UPDATE_LOOP
```

<a id="sym-1342749"></a>

## UParticleModuleLocationSkelVertSurface::FinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2564 · function

```
void UParticleModuleLocationSkelVertSurface::FinalUpdate(const FUpdateContext & Context)
```

AST · строки 2564–2592

```
2566 Вызывает Super::FinalUpdate(Context)
2568 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2569 Объявляет — FModuleLocationVertSurfaceInstancePayload* InstancePayload = (FModuleLocationVertSurfaceInstancePayload*)(Owner->GetModuleInstanceData(this));
2571 Если (!InstancePayload->MeshIsValid())
2573   Завершает вызов без значения
2576 Объявляет — USkeletalMeshComponent* SourceComponent = InstancePayload->SourceComponent.Get();
2578 Если (bInheritBoneVelocity)
2581   Цикл — for(int32 ValidBoneIndex = 0; ValidBoneIndex < InstancePayload->NumValidAssociatedBoneIndices; ++ValidBoneIndex)
2584     Объявляет — const int32 BoneIndex = InstancePayload->ValidAssociatedBoneIndices[ValidBoneIndex];
2585     Если (BoneIndex != INDEX_NONE)
2587       Объявляет — const FMatrix WorldBoneTM = SourceComponent->GetBoneMatrix(BoneIndex);
2588       Записывает в InstancePayload->PrevFrameBonePositions[ValidBoneIndex] значение (FVector3f)WorldBoneTM.GetOrigin()
```

<a id="sym-1342750"></a>

## UParticleModuleLocationSkelVertSurface::PrepPerInstanceBlock

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2594 · function

```
uint32 UParticleModuleLocationSkelVertSurface::PrepPerInstanceBlock(FParticleEmitterInstance * Owner,void * InstData)
```

AST · строки 2594–2603

```
2596 Объявляет — FModuleLocationVertSurfaceInstancePayload* Payload = (FModuleLocationVertSurfaceInstancePayload*)InstData;
2597 Если (Payload)
2599   Вызывает Payload->InitArrayProxies(ValidAssociatedBones.Num())
2602 Возвращает Super::PrepPerInstanceBlock(Owner, InstData)
```

<a id="sym-1342751"></a>

## UParticleModuleLocationSkelVertSurface::UpdateBoneIndicesList

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2606 · function

```
void UParticleModuleLocationSkelVertSurface::UpdateBoneIndicesList(FParticleEmitterInstance * Owner)
```

AST · строки 2606–2627

```
2608 Объявляет — FModuleLocationVertSurfaceInstancePayload* InstancePayload = (FModuleLocationVertSurfaceInstancePayload*)(Owner->GetModuleInstanceData(this));
2611 Объявляет — AActor* ActorInst = NULL;
2613 Если (USkeletalMeshComponent* SkelMeshComp = InstancePayload->SourceComponent.Get())
2615   Объявляет — int32 InsertionIndex = 0;
2616   Цикл — for (int32 FindBoneIdx = 0; FindBoneIdx < ValidAssociatedBones.Num(); FindBoneIdx++)
2618     Объявляет — const int32 BoneIdx = SkelMeshComp->GetSkeletalMeshAsset()->GetRefSkeleton().FindBoneIndex(ValidAssociatedBones[FindBoneIdx]);
2619     Если (BoneIdx != INDEX_NONE && ValidAssociatedBones.Num() > InsertionIndex)
2621       Записывает в InstancePayload->ValidAssociatedBoneIndices[InsertionIndex++] значение BoneIdx
2625   Записывает в InstancePayload->NumValidAssociatedBoneIndices значение InsertionIndex
```

<a id="sym-1342752"></a>

## UParticleModuleLocationSkelVertSurface::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2630 · function

```
uint32 UParticleModuleLocationSkelVertSurface::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FModuleLocationVertSurfaceParticlePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2630–2633

```
2632 Возвращает sizeof(FModuleLocationVertSurfaceParticlePayload)
```

<a id="sym-1342753"></a>

## UParticleModuleLocationSkelVertSurface::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2636 · function

```
uint32 UParticleModuleLocationSkelVertSurface::RequiredBytesPerInstance()
```

AST · строки 2636–2648

```
2642 Объявляет — const uint32 ArraySize = ValidAssociatedBones.Num();
2644 Объявляет — const uint32 ValidAssociatedBonesIndiceSize = ArraySize * sizeof(int32);
2646 Объявляет — const uint32 BoneArraySize = ArraySize * sizeof(FVector) * 2;
2647 Возвращает sizeof(FModuleLocationVertSurfaceInstancePayload) + ValidAssociatedBonesIndiceSize + BoneArraySize
```

<a id="sym-1342754"></a>

## UParticleModuleLocationSkelVertSurface::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2651 · function

```
void UParticleModuleLocationSkelVertSurface::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 2651–2672

```
2653 Вызывает check(IsInGameThread())
2654 Объявляет — bool bFound = false;
2655 Цикл — for (int32 ParamIdx = 0; ParamIdx < PSysComp->InstanceParameters.Num(); ParamIdx++)
2657   Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[ParamIdx]);
2658   Если (Param->Name == SkelMeshActorParamName)
2660     Записывает в bFound значение true
2661     Выходит из ближайшего цикла или switch — break;
2665 Если (bFound == false)
2667   Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
2668   Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение SkelMeshActorParamName
2669   Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение PSPT_Actor
2670   Записывает в PSysComp->InstanceParameters[NewParamIndex].Actor значение NULL
```

<a id="sym-1342755"></a>

## UParticleModuleLocationSkelVertSurface::GetNumberOfCustomMenuOptions

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2676 · function

```
int32 UParticleModuleLocationSkelVertSurface::GetNumberOfCustomMenuOptions() const
```

AST · строки 2676–2679

```
2678 Возвращает 1
```

<a id="sym-1342756"></a>

## UParticleModuleLocationSkelVertSurface::GetCustomMenuEntryDisplayString

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2682 · function

```
bool UParticleModuleLocationSkelVertSurface::GetCustomMenuEntryDisplayString(int32 InEntryIndex,FString & OutDisplayString) const
```

AST · строки 2682–2690

```
2684 Если (InEntryIndex == 0)
2686   Записывает в OutDisplayString значение NSLOCTEXT("UnrealEd", "Module_LocationVertSurface_AutoFill", "Auto-fill Bone Names").ToString()
2687   Возвращает true
2689 Возвращает false
```

<a id="sym-1342757"></a>

## UParticleModuleLocationSkelVertSurface::PerformCustomMenuEntry

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2693 · function

```
bool UParticleModuleLocationSkelVertSurface::PerformCustomMenuEntry(int32 InEntryIndex)
```

AST · строки 2693–2724

```
2695 Если (GIsEditor == true)
2697   Если (InEntryIndex == 0)
2700     Если (EditorSkelMesh != NULL)
2703       Если (EditorSkelMesh->GetRefSkeleton().GetRawBoneNum() > 0)
2705         Вызывает ValidAssociatedBones.Empty()
2706         Цикл — for (int32 BoneIdx = 0; BoneIdx < EditorSkelMesh->GetRefSkeleton().GetRawBoneNum(); BoneIdx++)
2708           Объявляет — int32 NewItemIdx = ValidAssociatedBones.AddZeroed();
2709           Записывает в ValidAssociatedBones[NewItemIdx] значение EditorSkelMesh->GetRefSkeleton().GetBoneName(BoneIdx)
2712       Иначе
2714         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_EditorMeshNoBones", "Editor mesh has no bones.") )
2717     Иначе
2719       Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Module_LocationBoneSocket_NoEditorMesh", "No editor mesh is set.") )
2723 Возвращает false
```

<a id="sym-1342758"></a>

## UParticleModuleLocationSkelVertSurface::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2726 · function

```
bool UParticleModuleLocationSkelVertSurface::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 2726–2735

```
2728 Если ( bInheritVertexColor && LODLevel && LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA<UParticleModuleTypeDataGpu>() )
2730   Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "Module_LocationSkelVertSurface_InheritVertexColorOnGPUError", "Inherit Vertex Color is not supported on GPU emitters.").ToString()
2731   Возвращает false
2734 Возвращает true
```

<a id="sym-1342759"></a>

## UParticleModuleLocationSkelVertSurface::GetSkeletalMeshComponentSource

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2739 · function

```
void UParticleModuleLocationSkelVertSurface::GetSkeletalMeshComponentSource(const FContext & Context,FModuleLocationVertSurfaceInstancePayload * InstancePayload)
```

AST · строки 2739–2833

```
2741 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2742 Если (Owner == NULL)
2744   Завершает вызов без значения
2747 Объявляет — UParticleSystemComponent* PSysComp = Owner->Component.AsComponent();
2748 Если (PSysComp == NULL)
2750   Завершает вызов без значения
2753 Объявляет — USkeletalMeshComponent* NewSkelMeshComp = nullptr;
2754 Объявляет — AActor* Actor = nullptr;
2755 Вызывает PSysComp->GetActorParameter(SkelMeshActorParamName, Actor)
2756 Объявляет — bool bChangedActor = InstancePayload->CachedActor.Get() != Actor;
2757 Если (!InstancePayload->SourceComponent.IsValid() || bChangedActor)
2759   Записывает в InstancePayload->SourceComponent значение nullptr
2760   Записывает в InstancePayload->CachedActor значение Actor
2761   Если (Actor == NULL)
2763     Завершает вызов без значения
2766   Объявляет — ASkeletalMeshActor* SkelMeshActor = Cast<ASkeletalMeshActor>(Actor);
2767   Если (SkelMeshActor != NULL)
2769     Записывает в NewSkelMeshComp значение SkelMeshActor->GetSkeletalMeshComponent()
2771   Иначе
2773     Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Actor->FindComponentByClass<USkeletalMeshComponent>();
2774     Если (SkeletalMeshComponent)
2776       Записывает в NewSkelMeshComp значение SkeletalMeshComponent
2781   Объявляет — bool bMeshIsValid = false;
2782   Объявляет — int32 MinLOD = INDEX_NONE;
2783   Если (NewSkelMeshComp && NewSkelMeshComp->GetScene() && NewSkelMeshComp->GetSkeletalMeshAsset())
2785     Объявляет — FSkeletalMeshRenderData* SkelMeshResource = NewSkelMeshComp->GetSkeletalMeshRenderData();
2786     Записывает в MinLOD значение SkelMeshResource->GetFirstValidLODIdx(NewSkelMeshComp->GetSkeletalMeshAsset()->GetMinLodIdx())
2788     Если (MinLOD != INDEX_NONE)
2790       Объявляет — FSkinWeightVertexBuffer* SkinWeightBuffer = NewSkelMeshComp->GetSkinWeightBuffer(MinLOD);
2791       Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[MinLOD];
2792       Объявляет — bool LODDataNumVerticesCorrect = LODData.GetNumVertices() > 0;
2793       Объявляет — bool LODDataPositonNumVerticesCorrect = LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices() > 0;
2794       Объявляет — bool bSkinWeightBuffer = SkinWeightBuffer != nullptr;
2795       Объявляет — bool SkinWeightBufferNumVerticesCorrect = bSkinWeightBuffer && (SkinWeightBuffer->GetNumVertices() > 0 && SkinWeightBuffer->GetNeedsCPUAccess());
2796       Объявляет — bool bIndexBufferValid = LODData.MultiSizeIndexContainer.IsIndexBufferValid();
2797       Объявляет — bool bIndexBufferFound = bIndexBufferValid && (LODData.MultiSizeIndexContainer.GetIndexBuffer() != nullptr);
2798       Объявляет — bool bIndexBufferNumCorrect = bIndexBufferFound && (LODData.MultiSizeIndexContainer.GetIndexBuffer()->Num() > 0);
2800       Записывает в bMeshIsValid значение LODDataNumVerticesCorrect && LODDataPositonNumVerticesCorrect && bSkinWeightBuffer && SkinWeightBufferNumVerticesCorrect && bIndexBufferValid && bIndexBufferFound && bIndexBufferNumCorrect
2811   Если (bMeshIsValid)
2813     Записывает в InstancePayload->MeshMinLOD значение MinLOD
2814     Записывает в InstancePayload->SourceComponent значение NewSkelMeshComp
2816   Иначе
2818     Вызывает UE_LOGF(LogParticles, Warning, "----------------------------------------------------------------------")
2819     Вызывает UE_LOGF(LogParticles, Warning, "Attempting to use Cascade SkelVertSurface module on mesh without valid data.")
2820     Вызывает UE_LOGF(LogParticles, Warning, "Likely due to CPU side buffers being stripped with r.FreeSkeletalMeshBuffers=1.")
2821     Вызывает UE_LOGF(LogParticles, Warning, "This emitter should probably be culled for this platform using detail mode.")
2822     Вызывает UE_LOGF(LogParticles, Warning, "Mesh: %ls", NewSkelMeshComp ? *NewSkelMeshComp->GetSkeletalMeshAsset()->GetFullName() : TEXT("NULL"))
2823     Вызывает UE_LOGF(LogParticles, Warning, "Comp: %ls", *Owner->Component.GetFullName())
2824     Вызывает UE_LOGF(LogParticles, Warning, "System: %ls", *Owner->Component.GetTemplate()->GetFullName())
2825     Вызывает UE_LOGF(LogParticles, Warning, "----------------------------------------------------------------------")
2827     Вызывает Owner->Component.DeactivateNextTick()
2828     Завершает вызов без значения
2831   Вызывает UpdateBoneIndicesList(Owner)
```

<a id="sym-1342760"></a>

## UParticleModuleLocationSkelVertSurface::GetParticleLocation

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2836 · function

```
bool UParticleModuleLocationSkelVertSurface::GetParticleLocation(const FContext & Context,FModuleLocationVertSurfaceInstancePayload * InstPayload,USkeletalMeshComponent * InSkelMeshComponent,int32 InPrimaryVertexIndex,FVector & OutPosition,FQuat & OutRotation,bool bSpawning)
```

AST · строки 2836–2926

```
2840 Вызывает check(InSkelMeshComponent)
2841 Вызывает checkSlow(InstPayload && InstPayload->MeshIsValid())
2842 Объявляет — FSkeletalMeshRenderData* SkelMeshResource = InSkelMeshComponent->GetSkeletalMeshRenderData();
2844 Если (SkelMeshResource)
2846   Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[InstPayload->MeshMinLOD];
2847   Объявляет — FSkinWeightVertexBuffer& SkinWeightBuffer = *InSkelMeshComponent->GetSkinWeightBuffer(InstPayload->MeshMinLOD);
2848   Если (SourceType == VERTSURFACESOURCE_Vert)
2850     Если ((uint32)InPrimaryVertexIndex >= LODData.GetNumVertices())
2853       Возвращает false
2856     Объявляет — FVector VertPos(USkeletalMeshComponent::GetSkinnedVertexPosition(InSkelMeshComponent, InPrimaryVertexIndex, LODData, SkinWeightBuffer));
2857     Записывает в OutPosition значение InSkelMeshComponent->GetComponentTransform().TransformPosition(VertPos)
2858     Записывает в OutRotation значение FQuat::Identity
2860   Иначе
2860     Если (SourceType == VERTSURFACESOURCE_Surface)
2862       Объявляет — FVector Verts[3];
2863       Объявляет — int32 VertIndex[3];
2864       Объявляет — int32 NumIndices = LODData.MultiSizeIndexContainer.GetIndexBuffer()->Num();
2865       Если (InPrimaryVertexIndex + 2 >= NumIndices)
2868         Возвращает false
2871       Записывает в VertIndex[0] значение LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get( InPrimaryVertexIndex )
2872       Записывает в VertIndex[1] значение LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get( InPrimaryVertexIndex+1 )
2873       Записывает в VertIndex[2] значение LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get( InPrimaryVertexIndex+2 )
2874       Записывает в Verts[0] значение InSkelMeshComponent->GetComponentTransform().TransformPosition((FVector)USkeletalMeshComponent::GetSkinnedVertexPosition(InSkelMeshComponent, VertIndex[0], LODData, SkinWeightBuffer))
2875       Записывает в Verts[1] значение InSkelMeshComponent->GetComponentTransform().TransformPosition((FVector)USkeletalMeshComponent::GetSkinnedVertexPosition(InSkelMeshComponent, VertIndex[1], LODData, SkinWeightBuffer))
2876       Записывает в Verts[2] значение InSkelMeshComponent->GetComponentTransform().TransformPosition((FVector)USkeletalMeshComponent::GetSkinnedVertexPosition(InSkelMeshComponent, VertIndex[2], LODData, SkinWeightBuffer))
2878       Объявляет — FVector V0ToV2 = (Verts[2] - Verts[0]);
2879       Вызывает V0ToV2.Normalize()
2880       Объявляет — FVector V0ToV1 = (Verts[1] - Verts[0]);
2881       Вызывает V0ToV1.Normalize()
2882       Объявляет — FVector Normal = V0ToV2 ^ V0ToV1;
2883       Вызывает Normal.Normalize()
2885       Если (bEnforceNormalCheck && bSpawning)
2887         Объявляет — float Dot = Normal | NormalToCompare;
2889         Если (Dot < ((2.0f*NormalCheckTolerance)-1.0f))
2891           Возвращает false
2894         Записывает в OutPosition значение (Verts[0] + Verts[1] + Verts[2]) / 3.0f
2896       Иначе
2898         Записывает в OutPosition значение (Verts[0] + Verts[1] + Verts[2]) / 3.0f
2901       Если (bOrientMeshEmitters)
2903         Объявляет — FVector Fwd = Normal ^ V0ToV1;
2904         Вызывает Fwd.Normalize()
2905         Объявляет — FMatrix Orientation(FMatrix::Identity);
2906         Вызывает Orientation.SetAxes(&V0ToV1, &Fwd, &Normal)
2907         Записывает в OutRotation значение FQuat(Orientation)
2908         Вызывает OutRotation.Normalize()
2911       Иначе
2913         Записывает в OutRotation значение FQuat::Identity
2918 Если (Context.Owner.CurrentLODLevel->RequiredModule->bUseLocalSpace == true)
2920   Записывает в OutPosition значение Context.GetTransform().InverseTransformPosition(OutPosition)
2923 Обновляет OutPosition операцией += с UniversalOffset
2925 Возвращает true
```

<a id="sym-1342761"></a>

## UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBone

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2929 · function

```
bool UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBone(FParticleEmitterInstance * Owner,FModuleLocationVertSurfaceInstancePayload * InstPayload,USkeletalMeshComponent * InSkelMeshComponent,int32 InVertexIndex,int32 * OutBoneIndex)
```

AST · строки 2929–2972

```
2931 Объявляет — FSkeletalMeshRenderData* SkelMeshResource = InSkelMeshComponent->GetSkeletalMeshRenderData();
2932 Если (SkelMeshResource)
2934   Вызывает check(InstPayload && InstPayload->MeshIsValid())
2935   Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[InstPayload->MeshMinLOD];
2937   Объявляет — FModuleLocationVertSurfaceInstancePayload* InstancePayload = (FModuleLocationVertSurfaceInstancePayload*)(Owner->GetModuleInstanceData(this));
2941   Объявляет — int32 SectionIndex;
2942   Объявляет — int32 VertIndex;
2943   Вызывает LODData.GetSectionFromVertexIndex(InVertexIndex, SectionIndex, VertIndex)
2945   Вызывает check(SectionIndex < LODData.RenderSections.Num())
2947   Объявляет — FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
2949   Если (ValidMaterialIndices.Num() > 0)
2952     Объявляет — bool bFound = false;
2953     Цикл — for (int32 ValidIdx = 0; ValidIdx < ValidMaterialIndices.Num(); ValidIdx++)
2955       Если (ValidMaterialIndices[ValidIdx] == Section.MaterialIndex)
2957         Записывает в bFound значение true
2958         Выходит из ближайшего цикла или switch — break;
2962     Если (!bFound)
2965       Возвращает false
2969   Возвращает VertInfluencedByActiveBoneTyped(LODData, InstPayload->MeshMinLOD, Section, VertIndex, InSkelMeshComponent, InstancePayload, OutBoneIndex)
2971 Возвращает false
```

<a id="sym-1342762"></a>

## UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBoneTyped

Source/Runtime/Engine/Private/Particles/ParticleModules_Location.cpp, строка 2974 · function

```
bool UParticleModuleLocationSkelVertSurface::VertInfluencedByActiveBoneTyped(FSkeletalMeshLODRenderData & LODData,int32 LODIndex,const FSkelMeshRenderSection & Section,int32 VertIndex,USkeletalMeshComponent * InSkelMeshComponent,FModuleLocationVertSurfaceInstancePayload * InstancePayload,int32 * OutBoneIndex)
```

AST с фрагментами · строки 2974–3015

```
2983 Объявляет — const TArray<int32>& LeaderBoneMap = InSkelMeshComponent->GetLeaderBoneMap();
2985 Объявляет — FSkinWeightVertexBuffer* WeightBuffer = InSkelMeshComponent->GetSkinWeightBuffer(LODIndex);
2986 Если (WeightBuffer)
2988   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
2990     Цикл — for (int32 InfluenceIndex = MAX_INFLUENCES - 1; InfluenceIndex >= MAX_INFLUENCES - Section.MaxBoneInfluences; InfluenceIndex--) #else
2992       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < Section.MaxBoneInfluences; InfluenceIndex++)
2992         Операция — 
2995   Объявляет — int32 BoneIndex = Section.BoneMap[WeightBuffer->GetBoneIndex(Section.GetVertexBufferIndex() + VertIndex, InfluenceIndex)];
2996   Если (InSkelMeshComponent->LeaderPoseComponent.IsValid())
2998     Вызывает check(LeaderBoneMap.Num() == InSkelMeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton().GetNum())
2999     Записывает в BoneIndex значение LeaderBoneMap[BoneIndex]
3002   Если (!InstancePayload->NumValidAssociatedBoneIndices || InstancePayload->ValidAssociatedBoneIndices.Contains(BoneIndex))
3004     Если (OutBoneIndex)
3006       Записывает в *OutBoneIndex значение BoneIndex
3009     Возвращает true
3014 Возвращает false
```

<a id="sym-1342763"></a>

## UParticleModuleMaterialBase::UParticleModuleMaterialBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Material.cpp, строка 16 · function

```
UParticleModuleMaterialBase::UParticleModuleMaterialBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1342764"></a>

## UParticleModuleMeshMaterial::UParticleModuleMeshMaterial

Source/Runtime/Engine/Private/Particles/ParticleModules_Material.cpp, строка 28 · function

```
UParticleModuleMeshMaterial::UParticleModuleMeshMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–33

```
29 Инициализирует — : Super(ObjectInitializer)
31 Записывает в bSpawnModule значение true
32 Записывает в bUpdateModule значение true
```

<a id="sym-1342765"></a>

## UParticleModuleMeshMaterial::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Material.cpp, строка 39 · function

```
void UParticleModuleMeshMaterial::Spawn(const FSpawnContext & Context)
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-1342766"></a>

## UParticleModuleMeshMaterial::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Material.cpp, строка 44 · function

```
uint32 UParticleModuleMeshMaterial::RequiredBytesPerInstance()
```

AST · строки 44–47

```
46 Возвращает 0
```

<a id="sym-1342767"></a>

## UParticleModuleMeshMaterial::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Material.cpp, строка 51 · function

```
bool UParticleModuleMeshMaterial::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 51–69

```
53 Если (LODLevel->RequiredModule->NamedMaterialOverrides.Num() > 0)
55   Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "MeshMaterialsWithNamedMaterialsError", "Cannot use Mesh Materials Module when using Named Material Overrides in the required module.").ToString()
56   Возвращает false
59 Если (UParticleModuleTypeDataMesh* MeshTypeData = Cast<UParticleModuleTypeDataMesh>(LODLevel->TypeDataModule))
61   Если (MeshTypeData->bOverrideMaterial)
63     Записывает в OutErrorString значение NSLOCTEXT("UnrealEd", "MeshMaterialsWithOverrideMaterialError", "Cannot use Mesh Materials Module when using OverrideMaterial in the mesh type data module.").ToString()
64     Возвращает false
68 Возвращает true
```

<a id="sym-1342768"></a>

## UParticleModuleOrbitBase::UParticleModuleOrbitBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 17 · function

```
UParticleModuleOrbitBase::UParticleModuleOrbitBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1342769"></a>

## UParticleModuleOrbit::UParticleModuleOrbit

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 30 · function

```
UParticleModuleOrbit::UParticleModuleOrbit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–36

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в bSpawnModule значение true
34 Записывает в bUpdateModule значение true
35 Записывает в ChainMode значение EOChainMode_Add
```

<a id="sym-1342770"></a>

## UParticleModuleOrbit::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 38 · function

```
void UParticleModuleOrbit::InitializeDefaults()
```

AST · строки 38–63

```
40 Если (!OffsetAmount.IsCreated())
42   Объявляет — UDistributionVectorUniform* DistributionOffsetAmount = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionOffsetAmount"));
43   Записывает в DistributionOffsetAmount->Min значение FVector(0.0f, 0.0f, 0.0f)
44   Записывает в DistributionOffsetAmount->Max значение FVector(0.0f, 50.0f, 0.0f)
45   Записывает в OffsetAmount.Distribution значение DistributionOffsetAmount
48 Если (!RotationAmount.IsCreated())
50   Объявляет — UDistributionVectorUniform* DistributionRotationAmount = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionRotationAmount"));
51   Записывает в DistributionRotationAmount->Min значение FVector(0.0f, 0.0f, 0.0f)
52   Записывает в DistributionRotationAmount->Max значение FVector(1.0f, 1.0f, 1.0f)
53   Записывает в RotationAmount.Distribution значение DistributionRotationAmount
56 Если (!RotationRateAmount.IsCreated())
58   Объявляет — UDistributionVectorUniform* DistributionRotationRateAmount = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionRotationRateAmount"));
59   Записывает в DistributionRotationRateAmount->Min значение FVector(0.0f, 0.0f, 0.0f)
60   Записывает в DistributionRotationRateAmount->Max значение FVector(1.0f, 1.0f, 1.0f)
61   Записывает в RotationRateAmount.Distribution значение DistributionRotationRateAmount
```

<a id="sym-1342771"></a>

## UParticleModuleOrbit::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 65 · function

```
void UParticleModuleOrbit::PostInitProperties()
```

AST · строки 65–72

```
67 Вызывает Super::PostInitProperties()
68 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
70   Вызывает InitializeDefaults()
```

<a id="sym-1342772"></a>

## UParticleModuleOrbit::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 74 · function

```
void UParticleModuleOrbit::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 74–102

```
76 Выбор ветви — switch (ChainMode)
78   Ветка EOChainMode_Add
80     Вызывает EmitterInfo.OrbitOffset.AddDistribution(OffsetAmount.Distribution)
81     Вызывает EmitterInfo.OrbitInitialRotation.AddDistribution(RotationAmount.Distribution)
82     Вызывает EmitterInfo.OrbitRotationRate.AddDistribution(RotationRateAmount.Distribution)
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EOChainMode_Scale
88     Вызывает EmitterInfo.OrbitOffset.ScaleByVectorDistribution(OffsetAmount.Distribution)
89     Вызывает EmitterInfo.OrbitInitialRotation.ScaleByVectorDistribution(RotationAmount.Distribution)
90     Вызывает EmitterInfo.OrbitRotationRate.ScaleByVectorDistribution(RotationRateAmount.Distribution)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка EOChainMode_Link
96     Вызывает EmitterInfo.OrbitOffset.Initialize(OffsetAmount.Distribution)
97     Вызывает EmitterInfo.OrbitInitialRotation.Initialize(RotationAmount.Distribution)
98     Вызывает EmitterInfo.OrbitRotationRate.Initialize(RotationRateAmount.Distribution)
100     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1342773"></a>

## UParticleModuleOrbit::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 105 · function

```
void UParticleModuleOrbit::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 105–109

```
107 Вызывает InitializeDefaults()
108 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342774"></a>

## UParticleModuleOrbit::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 112 · function

```
void UParticleModuleOrbit::Spawn(const FSpawnContext & Context)
```

AST · строки 112–168

```
114 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
116 Операция — SPAWN_INIT
118 Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
120 Если (OffsetOptions.bProcessDuringSpawn == true)
123   Объявляет — FVector LocalOffset;
124   Если (OffsetOptions.bUseEmitterTime == false)
126     Записывает в LocalOffset значение OffsetAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
128   Иначе
130     Записывает в LocalOffset значение OffsetAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
132   Обновляет OrbitPayload.BaseOffset операцией += с (FVector3f)LocalOffset
133   Записывает в OrbitPayload.PreviousOffset значение OrbitPayload.Offset
134   Обновляет OrbitPayload.Offset операцией += с (FVector3f)LocalOffset
137 Если (RotationOptions.bProcessDuringSpawn == true)
140   Объявляет — FVector LocalRotation;
141   Если (RotationOptions.bUseEmitterTime == false)
143     Записывает в LocalRotation значение RotationAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
145   Иначе
147     Записывает в LocalRotation значение RotationAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
149   Обновляет OrbitPayload.Rotation операцией += с (FVector3f)LocalRotation
152 Если (RotationRateOptions.bProcessDuringSpawn == true)
155   Объявляет — FVector LocalRotationRate;
156   Если (RotationRateOptions.bUseEmitterTime == false)
158     Записывает в LocalRotationRate значение RotationRateAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
160   Иначе
162     Записывает в LocalRotationRate значение RotationRateAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
164   Обновляет OrbitPayload.BaseRotationRate операцией += с (FVector3f)LocalRotationRate
165   Обновляет OrbitPayload.RotationRate операцией += с (FVector3f)LocalRotationRate
```

<a id="sym-1342775"></a>

## UParticleModuleOrbit::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 170 · function

```
void UParticleModuleOrbit::Update(const FUpdateContext & Context)
```

AST · строки 170–230

```
172 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
173 Операция — BEGIN_UPDATE_LOOP
175 Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
177 Если (OffsetOptions.bProcessDuringUpdate == true)
180   Объявляет — FVector LocalOffset;
181   Если (OffsetOptions.bUseEmitterTime == false)
183     Записывает в LocalOffset значение OffsetAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
185   Иначе
187     Записывает в LocalOffset значение OffsetAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
192   Записывает в OrbitPayload.PreviousOffset значение OrbitPayload.Offset
193   Обновляет OrbitPayload.Offset операцией += с (FVector3f)LocalOffset
196 Если (RotationOptions.bProcessDuringUpdate == true)
199   Объявляет — FVector LocalRotation;
200   Если (RotationOptions.bUseEmitterTime == false)
202     Записывает в LocalRotation значение RotationAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
204   Иначе
206     Записывает в LocalRotation значение RotationAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
208   Обновляет OrbitPayload.Rotation операцией += с (FVector3f)LocalRotation
212 Если (RotationRateOptions.bProcessDuringUpdate == true)
215   Объявляет — FVector LocalRotationRate;
216   Если (RotationRateOptions.bUseEmitterTime == false)
218     Записывает в LocalRotationRate значение RotationRateAmount.GetValue(Particle.RelativeTime, Context.GetDistributionData())
220   Иначе
222     Записывает в LocalRotationRate значение RotationRateAmount.GetValue(Owner->EmitterTime, Context.GetDistributionData())
226   Обновляет OrbitPayload.RotationRate операцией += с (FVector3f)LocalRotationRate
229 Операция — END_UPDATE_LOOP
```

<a id="sym-1342776"></a>

## UParticleModuleOrbit::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 232 · function

```
uint32 UParticleModuleOrbit::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FOrbitChainModuleInstancePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает sizeof(FOrbitChainModuleInstancePayload)
```

<a id="sym-1342777"></a>

## UParticleModuleOrbit::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 237 · function

```
uint32 UParticleModuleOrbit::RequiredBytesPerInstance()
```

AST · строки 237–240

```
239 Возвращает 0
```

<a id="sym-1342778"></a>

## UParticleModuleOrbit::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Orbit.cpp, строка 243 · function

```
bool UParticleModuleOrbit::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 243–267

```
245 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
247   Если (!IsDistributionAllowedOnGPU(OffsetAmount.Distribution))
249     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "OffsetAmount" ).ToString()
250     Возвращает false
253   Если (!IsDistributionAllowedOnGPU(RotationAmount.Distribution))
255     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "RotationAmount" ).ToString()
256     Возвращает false
259   Если (!IsDistributionAllowedOnGPU(RotationRateAmount.Distribution))
261     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "RotationRateAmount" ).ToString()
262     Возвращает false
266 Возвращает true
```

<a id="sym-1342779"></a>

## UParticleModuleParameterBase::UParticleModuleParameterBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 23 · function

```
UParticleModuleParameterBase::UParticleModuleParameterBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-1342780"></a>

## UParticleModuleParameterDynamic::UParticleModuleParameterDynamic

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 35 · function

```
UParticleModuleParameterDynamic::UParticleModuleParameterDynamic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–40

```
36 Инициализирует — : Super(ObjectInitializer)
38 Записывает в bSpawnModule значение true
39 Записывает в bUpdateModule значение true
```

<a id="sym-1342781"></a>

## UParticleModuleParameterDynamic::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 42 · function

```
void UParticleModuleParameterDynamic::InitializeDefaults()
```

AST · строки 42–51

```
44 Цикл — for(int32 ParamIdx = 0; ParamIdx < DynamicParams.Num(); ++ParamIdx)
46   Если (!DynamicParams[ParamIdx].ParamValue.IsCreated())
48     Записывает в DynamicParams[ParamIdx].ParamValue.Distribution значение NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParam1"))
```

<a id="sym-1342782"></a>

## UParticleModuleParameterDynamic::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 53 · function

```
void UParticleModuleParameterDynamic::PostInitProperties()
```

AST · строки 53–79

```
55 Вызывает Super::PostInitProperties()
56 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
59   Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
67   Объявляет — static FConstructorStatics ConstructorStatics;
69   Объявляет — UDistributionFloatConstant* NewParam1 = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParam1"));
69   Записывает в NewParam1->Constant значение 1.0f
70   Объявляет — UDistributionFloatConstant* NewParam2 = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParam2"));
70   Записывает в NewParam2->Constant значение 1.0f
71   Объявляет — UDistributionFloatConstant* NewParam3 = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParam3"));
71   Записывает в NewParam3->Constant значение 1.0f
72   Объявляет — UDistributionFloatConstant* NewParam4 = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionParam4"));
72   Записывает в NewParam4->Constant значение 1.0f
74   Вызывает DynamicParams.Add(FEmitterDynamicParameter(ConstructorStatics.NAME_None, false, EDPV_UserSet, NewParam1))
75   Вызывает DynamicParams.Add(FEmitterDynamicParameter(ConstructorStatics.NAME_None, false, EDPV_UserSet, NewParam2))
76   Вызывает DynamicParams.Add(FEmitterDynamicParameter(ConstructorStatics.NAME_None, false, EDPV_UserSet, NewParam3))
77   Вызывает DynamicParams.Add(FEmitterDynamicParameter(ConstructorStatics.NAME_None, false, EDPV_UserSet, NewParam4))
```

<a id="sym-1342783"></a>

## UParticleModuleParameterDynamic::PostInitProperties::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 62 · function

```
UParticleModuleParameterDynamic::PostInitProperties::FConstructorStatics::FConstructorStatics()
```

AST · строки 62–65

```
63 Инициализирует — : NAME_None(TEXT("None"))
64 Пустое тело функции.
```

<a id="sym-1342784"></a>

## ParticleDynamicParameter_GetIndexFromFlag

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 102 · function

```
int32 ParticleDynamicParameter_GetIndexFromFlag(int32 InFlags)
```

AST · строки 102–116

```
104 Выбор ветви — switch (InFlags)
106   Ветка EDPU_UPDATE_0
107     Возвращает 0
108   Ветка EDPU_UPDATE_1
109     Возвращает 1
110   Ветка EDPU_UPDATE_2
111     Возвращает 2
112   Ветка EDPU_UPDATE_3
113     Возвращает 3
115 Возвращает INDEX_NONE
```

<a id="sym-1342785"></a>

## UParticleModuleParameterDynamic::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 118 · function

```
void UParticleModuleParameterDynamic::PostLoad()
```

AST · строки 118–122

```
120 Вызывает Super::PostLoad()
121 Вызывает UpdateUsageFlags()
```

<a id="sym-1342786"></a>

## UParticleModuleParameterDynamic::CanTickInAnyThread

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 124 · function

```
bool UParticleModuleParameterDynamic::CanTickInAnyThread()
```

AST · строки 124–134

```
126 Перебор — for (FEmitterDynamicParameter& Parm : DynamicParams)
128   Если (!Parm.ParamValue.OkForParallel())
130     Возвращает false
133 Возвращает true
```

<a id="sym-1342787"></a>

## UParticleModuleParameterDynamic::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 137 · function

```
void UParticleModuleParameterDynamic::Spawn(const FSpawnContext & Context)
```

AST · строки 137–140

```
139 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342788"></a>

## UParticleModuleParameterDynamic::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 142 · function

```
void UParticleModuleParameterDynamic::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 142–166

```
144 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
146 Операция — SPAWN_INIT
148 Вызывает PARTICLE_ELEMENT(FEmitterDynamicParameterPayload, DynamicPayload)
149 Если (DynamicParams[0].ValueMethod != EDPV_AutoSet)
151   Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue(Context, DynamicParams[0], Particle, Owner, InRandomStream)
153 Если (DynamicParams[1].ValueMethod != EDPV_AutoSet)
155   Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue(Context, DynamicParams[1], Particle, Owner, InRandomStream)
157 Если (DynamicParams[2].ValueMethod != EDPV_AutoSet)
159   Записывает в DynamicPayload.DynamicParameterValue[2] значение GetParameterValue(Context, DynamicParams[2], Particle, Owner, InRandomStream)
161 Если (DynamicParams[3].ValueMethod != EDPV_AutoSet)
163   Записывает в DynamicPayload.DynamicParameterValue[3] значение GetParameterValue(Context, DynamicParams[3], Particle, Owner, InRandomStream)
```

<a id="sym-1342789"></a>

## UParticleModuleParameterDynamic::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 168 · function

```
void UParticleModuleParameterDynamic::Update(const FUpdateContext & Context)
```

AST · строки 168–363

```
170 Если (UpdateFlags == EDPU_UPDATE_NONE)
173   Завершает вызов без значения
176 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
177 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
180   Завершает вызов без значения
183 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
186 Объявляет — int32 ParameterIndex = ParticleDynamicParameter_GetIndexFromFlag(UpdateFlags);
188 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
189 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
191 Выбор ветви — switch (UpdateFlags)
193   Ветка EDPU_UPDATE_0
194   Ветка EDPU_UPDATE_1
195   Ветка EDPU_UPDATE_2
196   Ветка EDPU_UPDATE_3
199     Вызывает check(ParameterIndex != INDEX_NONE)
200     Объявляет — FEmitterDynamicParameter& DynParam = DynamicParams[ParameterIndex];
201     Если (bUsesVelocity == false)
203       Операция — BEGIN_UPDATE_LOOP
205       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
206       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
207       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
208       Записывает в DynamicPayload.DynamicParameterValue[ParameterIndex] значение GetParameterValue_UserSet(Context, DynParam, Particle, Owner, &RandomStream)
210       Операция — END_UPDATE_LOOP
212     Иначе
214       Операция — BEGIN_UPDATE_LOOP
216       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
217       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
218       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
219       Записывает в DynamicPayload.DynamicParameterValue[ParameterIndex] значение GetParameterValue(Context, DynParam, Particle, Owner, &RandomStream)
221       Операция — END_UPDATE_LOOP
224     Выходит из ближайшего цикла или switch — break;
225   Ветка EDPU_UPDATE_01
228     Объявляет — FEmitterDynamicParameter& DynParam0 = DynamicParams[0];
229     Объявляет — FEmitterDynamicParameter& DynParam1 = DynamicParams[1];
230     Если (bUsesVelocity == false)
232       Операция — BEGIN_UPDATE_LOOP
234       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
235       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
236       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
237       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue_UserSet(Context, DynParam0, Particle, Owner, &RandomStream)
238       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue_UserSet(Context, DynParam1, Particle, Owner, &RandomStream)
240       Операция — END_UPDATE_LOOP
242     Иначе
244       Операция — BEGIN_UPDATE_LOOP
246       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
247       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
248       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
249       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue(Context, DynParam0, Particle, Owner, &RandomStream)
250       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue(Context, DynParam1, Particle, Owner, &RandomStream)
252       Операция — END_UPDATE_LOOP
255     Выходит из ближайшего цикла или switch — break;
256   Ветка EDPU_UPDATE_012
259     Объявляет — FEmitterDynamicParameter& DynParam0 = DynamicParams[0];
260     Объявляет — FEmitterDynamicParameter& DynParam1 = DynamicParams[1];
261     Объявляет — FEmitterDynamicParameter& DynParam2 = DynamicParams[2];
262     Если (bUsesVelocity == false)
264       Операция — BEGIN_UPDATE_LOOP
266       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
267       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
268       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
269       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue_UserSet(Context, DynParam0, Particle, Owner, &RandomStream)
270       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue_UserSet(Context, DynParam1, Particle, Owner, &RandomStream)
271       Записывает в DynamicPayload.DynamicParameterValue[2] значение GetParameterValue_UserSet(Context, DynParam2, Particle, Owner, &RandomStream)
273       Операция — END_UPDATE_LOOP
275     Иначе
277       Операция — BEGIN_UPDATE_LOOP
279       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
280       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
281       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
282       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue(Context, DynParam0, Particle, Owner, &RandomStream)
283       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue(Context, DynParam1, Particle, Owner, &RandomStream)
284       Записывает в DynamicPayload.DynamicParameterValue[2] значение GetParameterValue(Context, DynParam2, Particle, Owner, &RandomStream)
286       Операция — END_UPDATE_LOOP
289     Выходит из ближайшего цикла или switch — break;
290   Ветка EDPU_UPDATE_ALL
292     Объявляет — FEmitterDynamicParameter& DynParam0 = DynamicParams[0];
293     Объявляет — FEmitterDynamicParameter& DynParam1 = DynamicParams[1];
294     Объявляет — FEmitterDynamicParameter& DynParam2 = DynamicParams[2];
295     Объявляет — FEmitterDynamicParameter& DynParam3 = DynamicParams[3];
296     Если (bUsesVelocity == false)
298       Операция — BEGIN_UPDATE_LOOP
300       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
301       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
302       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
303       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue_UserSet(Context, DynParam0, Particle, Owner, &RandomStream)
304       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue_UserSet(Context, DynParam1, Particle, Owner, &RandomStream)
305       Записывает в DynamicPayload.DynamicParameterValue[2] значение GetParameterValue_UserSet(Context, DynParam2, Particle, Owner, &RandomStream)
306       Записывает в DynamicPayload.DynamicParameterValue[3] значение GetParameterValue_UserSet(Context, DynParam3, Particle, Owner, &RandomStream)
308       Операция — END_UPDATE_LOOP
310     Иначе
312       Операция — BEGIN_UPDATE_LOOP
314       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
315       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
316       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
317       Записывает в DynamicPayload.DynamicParameterValue[0] значение GetParameterValue(Context, DynParam0, Particle, Owner, &RandomStream)
318       Записывает в DynamicPayload.DynamicParameterValue[1] значение GetParameterValue(Context, DynParam1, Particle, Owner, &RandomStream)
319       Записывает в DynamicPayload.DynamicParameterValue[2] значение GetParameterValue(Context, DynParam2, Particle, Owner, &RandomStream)
320       Записывает в DynamicPayload.DynamicParameterValue[3] значение GetParameterValue(Context, DynParam3, Particle, Owner, &RandomStream)
322       Операция — END_UPDATE_LOOP
325     Выходит из ближайшего цикла или switch — break;
326   Ветка default
328     Объявляет — FEmitterDynamicParameter& DynParam0 = DynamicParams[0];
329     Объявляет — FEmitterDynamicParameter& DynParam1 = DynamicParams[1];
330     Объявляет — FEmitterDynamicParameter& DynParam2 = DynamicParams[2];
331     Объявляет — FEmitterDynamicParameter& DynParam3 = DynamicParams[3];
332     Если (bUsesVelocity == false)
334       Операция — BEGIN_UPDATE_LOOP
336       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
337       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
338       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
339       Записывает в DynamicPayload.DynamicParameterValue[0] значение (UpdateFlags & EDPU_UPDATE_0) ? GetParameterValue_UserSet(Context, DynParam0, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[0]
340       Записывает в DynamicPayload.DynamicParameterValue[1] значение (UpdateFlags & EDPU_UPDATE_1) ? GetParameterValue_UserSet(Context, DynParam1, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[1]
341       Записывает в DynamicPayload.DynamicParameterValue[2] значение (UpdateFlags & EDPU_UPDATE_2) ? GetParameterValue_UserSet(Context, DynParam2, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[2]
342       Записывает в DynamicPayload.DynamicParameterValue[3] значение (UpdateFlags & EDPU_UPDATE_3) ? GetParameterValue_UserSet(Context, DynParam3, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[3]
344       Операция — END_UPDATE_LOOP
346     Иначе
348       Операция — BEGIN_UPDATE_LOOP
350       Объявляет — FEmitterDynamicParameterPayload& DynamicPayload = *((FEmitterDynamicParameterPayload*)(ParticleBase + CurrentOffset));
351       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
352       Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
353       Записывает в DynamicPayload.DynamicParameterValue[0] значение (UpdateFlags & EDPU_UPDATE_0) ? GetParameterValue(Context, DynParam0, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[0]
354       Записывает в DynamicPayload.DynamicParameterValue[1] значение (UpdateFlags & EDPU_UPDATE_1) ? GetParameterValue(Context, DynParam1, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[1]
355       Записывает в DynamicPayload.DynamicParameterValue[2] значение (UpdateFlags & EDPU_UPDATE_2) ? GetParameterValue(Context, DynParam2, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[2]
356       Записывает в DynamicPayload.DynamicParameterValue[3] значение (UpdateFlags & EDPU_UPDATE_3) ? GetParameterValue(Context, DynParam3, Particle, Owner, &RandomStream) : DynamicPayload.DynamicParameterValue[3]
358       Операция — END_UPDATE_LOOP
361     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1342790"></a>

## UParticleModuleParameterDynamic::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 365 · function

```
uint32 UParticleModuleParameterDynamic::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FEmitterDynamicParameterPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает sizeof(FEmitterDynamicParameterPayload)
```

<a id="sym-1342791"></a>

## UParticleModuleParameterDynamic::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 370 · function

```
void UParticleModuleParameterDynamic::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-1342792"></a>

## UParticleModuleParameterDynamic::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 375 · function

```
void UParticleModuleParameterDynamic::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 375–380

```
377 Вызывает InitializeDefaults()
378 Вызывает UpdateUsageFlags()
379 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342793"></a>

## UParticleModuleParameterDynamic::GetCurveObjects

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 383 · function

```
void UParticleModuleParameterDynamic::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

AST · строки 383–395

```
385 Объявляет — FParticleCurvePair* NewCurve;
387 Цикл — for (int32 ParamIndex = 0; ParamIndex < 4; ParamIndex++)
389   Записывает в NewCurve значение new(OutCurves) FParticleCurvePair
390   Вызывает check(NewCurve)
391   Записывает в NewCurve->CurveObject значение DynamicParams[ParamIndex].ParamValue.Distribution
392   Записывает в NewCurve->CurveName значение FString::Printf(TEXT("%s (DP%d)"), *(DynamicParams[ParamIndex].ParamName.ToString()), ParamIndex)
```

<a id="sym-1342794"></a>

## UParticleModuleParameterDynamic::GetParticleSysParamsUtilized

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 397 · function

```
void UParticleModuleParameterDynamic::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

AST · строки 397–399

```
398 Пустое тело функции.
```

<a id="sym-1342795"></a>

## UParticleModuleParameterDynamic::GetParticleParametersUtilized

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 401 · function

```
void UParticleModuleParameterDynamic::GetParticleParametersUtilized(TArray<FString> & ParticleParameterList)
```

AST · строки 401–403

```
402 Пустое тело функции.
```

<a id="sym-1342796"></a>

## UParticleModuleParameterDynamic::UpdateParameterNames

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 405 · function

```
void UParticleModuleParameterDynamic::UpdateParameterNames(UMaterialInterface * InMaterialInterface)
```

AST · строки 405–420

```
407 Объявляет — const TArray<FName>& ParamNames = InMaterialInterface->GetCachedExpressionData().DynamicParameterNames;
408 Вызывает check(DynamicParams.Num() == 4)
409 Цикл — for (int32 ParamIndex = 0; ParamIndex < 4; ParamIndex++)
411   Если (ParamNames.IsValidIndex(ParamIndex))
413     Записывает в DynamicParams[ParamIndex].ParamName значение ParamNames[ParamIndex]
415   Иначе
417     Записывает в DynamicParams[ParamIndex].ParamName значение NAME_None
```

<a id="sym-1342797"></a>

## UParticleModuleParameterDynamic::RefreshModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 422 · function

```
void UParticleModuleParameterDynamic::RefreshModule(UInterpCurveEdSetup * EdSetup,UParticleEmitter * InEmitter,int32 InLODLevel)
```

AST · строки 422–464

```
424 Ветка препроцессора — #if WITH_EDITOR
426   Объявляет — UParticleLODLevel* LODLevel = InEmitter->LODLevels[(InLODLevel < InEmitter->LODLevels.Num()) ? InLODLevel : 0];
427   Если (LODLevel)
429     Объявляет — bool bIsMeshEmitter = false;
430     Если (LODLevel->TypeDataModule)
432       Если (LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataMesh::StaticClass()))
434         Записывает в bIsMeshEmitter значение true
438     Объявляет — UMaterialInterface* MaterialInterface = LODLevel->RequiredModule ? LODLevel->RequiredModule->Material : nullptr;
439     Если ( bIsMeshEmitter )
441       Объявляет — UParticleModuleMeshMaterial* MeshMaterialModule = nullptr;
442       Вызывает LODLevel->Modules.FindItemByClass( &MeshMaterialModule )
443       Если ( MeshMaterialModule && MeshMaterialModule->MeshMaterials.Num() > 0 )
446         Записывает в MaterialInterface значение MeshMaterialModule->MeshMaterials[0]
450     Если (MaterialInterface)
452       Вызывает UpdateParameterNames(MaterialInterface)
453       Цикл — for (int32 ParamIndex = 0; ParamIndex < 4; ParamIndex++)
455         Объявляет — FString TempName = FString::Printf(TEXT("%s (DP%d)"), *(DynamicParams[ParamIndex].ParamName.ToString()), ParamIndex);
457         Вызывает EdSetup->ChangeCurveName( DynamicParams[ParamIndex].ParamValue.Distribution, TempName)
```

<a id="sym-1342798"></a>

## UParticleModuleParameterDynamic::UpdateUsageFlags

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 466 · function

```
void UParticleModuleParameterDynamic::UpdateUsageFlags()
```

AST · строки 466–517

```
468 Если (FPlatformProperties::HasEditorOnlyData())
470   Записывает в bUsesVelocity значение false
471   Записывает в UpdateFlags значение EDPU_UPDATE_ALL
472   Цикл — for (int32 Index = 0; Index < 4; Index++)
474     Объявляет — FEmitterDynamicParameter& DynParam = DynamicParams[Index];
475     Если (DynParam.bSpawnTimeOnly == true)
477       Обновляет UpdateFlags операцией &= с ~(1 << Index)
479     Если ((DynParam.ValueMethod != EDPV_UserSet && DynParam.ValueMethod != EDPV_AutoSet) || (DynParam.bScaleVelocityByParamValue == true))
482       Записывает в bUsesVelocity значение true
487   Если ( (UpdateFlags != EDPU_UPDATE_0) && (UpdateFlags != EDPU_UPDATE_1) && (UpdateFlags != EDPU_UPDATE_2) && (UpdateFlags != EDPU_UPDATE_3) && (UpdateFlags != EDPU_UPDATE_01) && (UpdateFlags != EDPU_UPDATE_012) && (UpdateFlags != EDPU_UPDATE_ALL) && (UpdateFlags != EDPU_UPDATE_NONE) )
493     Цикл — for (int32 Index = 0; Index < 4; Index++)
495       Объявляет — FEmitterDynamicParameter& DynParam = DynamicParams[Index];
496       Если ((DynParam.bSpawnTimeOnly == true) && (DynParam.bScaleVelocityByParamValue == EDPV_UserSet))
499         Объявляет — UDistributionFloatConstant* DistConstant = Cast<UDistributionFloatConstant>(DynParam.ParamValue.Distribution);
500         Если (DistConstant != NULL)
502           Если (Index == 3)
504             Если (UpdateFlags == EDPU_UPDATE_012)
507               Переходит к следующей итерации — continue;
511           Обновляет UpdateFlags операцией &= с (1 << Index)
```

<a id="sym-1342799"></a>

## UParticleModuleParameterDynamic_Seeded::UParticleModuleParameterDynamic_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 522 · function

```
UParticleModuleParameterDynamic_Seeded::UParticleModuleParameterDynamic_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 522–529

```
523 Инициализирует — : Super(ObjectInitializer)
525 Записывает в bSpawnModule значение true
526 Записывает в bUpdateModule значение true
527 Записывает в bSupportsRandomSeed значение true
528 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342800"></a>

## UParticleModuleParameterDynamic_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Parameter.cpp, строка 531 · function

```
void UParticleModuleParameterDynamic_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 531–538

```
533 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
535   Объявляет — FParticleRandomSeedInstancePayload* Payload = (FParticleRandomSeedInstancePayload*)(Owner->GetModuleInstanceData(this));
536   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342801"></a>

## UParticleModuleSizeBase::UParticleModuleSizeBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 25 · function

```
UParticleModuleSizeBase::UParticleModuleSizeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1342802"></a>

## UParticleModuleSize::UParticleModuleSize

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 39 · function

```
UParticleModuleSize::UParticleModuleSize(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–44

```
40 Инициализирует — : Super(ObjectInitializer)
42 Записывает в bSpawnModule значение true
43 Записывает в bUpdateModule значение false
```

<a id="sym-1342803"></a>

## UParticleModuleSize::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 46 · function

```
void UParticleModuleSize::InitializeDefaults()
```

AST · строки 46–55

```
48 Если (!StartSize.IsCreated())
50   Объявляет — UDistributionVectorUniform* DistributionStartSize = NewObject<UDistributionVectorUniform>(this, TEXT("DistributionStartSize"));
51   Записывает в DistributionStartSize->Min значение FVector(1.0f, 1.0f, 1.0f)
52   Записывает в DistributionStartSize->Max значение FVector(1.0f, 1.0f, 1.0f)
53   Записывает в StartSize.Distribution значение DistributionStartSize
```

<a id="sym-1342804"></a>

## UParticleModuleSize::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 57 · function

```
void UParticleModuleSize::PostInitProperties()
```

AST · строки 57–64

```
59 Вызывает Super::PostInitProperties()
60 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
62   Вызывает InitializeDefaults()
```

<a id="sym-1342805"></a>

## UParticleModuleSize::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 66 · function

```
void UParticleModuleSize::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 66–76

```
68 Объявляет — float MinSize = 0.0f;
69 Объявляет — float MaxSize = 0.0f;
70 Вызывает StartSize.GetValue()
71 Вызывает StartSize.GetOutRange( MinSize, MaxSize )
72 Обновляет EmitterInfo.MaxSize.X операцией *= с MaxSize
73 Обновляет EmitterInfo.MaxSize.Y операцией *= с MaxSize
74 Вызывает EmitterInfo.SpawnModules.Add( this )
75 Вызывает EmitterInfo.SizeScale.InitializeWithConstant( FVector( 1.0f, 1.0f, 1.0f ) )
```

<a id="sym-1342806"></a>

## UParticleModuleSize::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 79 · function

```
void UParticleModuleSize::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 79–83

```
81 Вызывает InitializeDefaults()
82 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342807"></a>

## UParticleModuleSize::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 86 · function

```
void UParticleModuleSize::Spawn(const FSpawnContext & Context)
```

AST · строки 86–89

```
88 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342808"></a>

## UParticleModuleSize::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 91 · function

```
void UParticleModuleSize::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 91–101

```
93 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
95 Операция — SPAWN_INIT
96 Объявляет — FVector Size = StartSize.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
97 Обновляет Particle.Size операцией += с (FVector3f)Size
99 Вызывает AdjustParticleBaseSizeForUVFlipping(Size, Owner->CurrentLODLevel->RequiredModule->UVFlippingMode, *InRandomStream)
100 Обновляет Particle.BaseSize операцией += с (FVector3f)Size
```

<a id="sym-1342809"></a>

## UParticleModuleSize_Seeded::UParticleModuleSize_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 106 · function

```
UParticleModuleSize_Seeded::UParticleModuleSize_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 106–112

```
107 Инициализирует — : Super(ObjectInitializer)
109 Записывает в bSpawnModule значение true
110 Записывает в bSupportsRandomSeed значение true
111 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342810"></a>

## UParticleModuleSize_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 114 · function

```
void UParticleModuleSize_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 114–121

```
116 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
118   Объявляет — FParticleRandomSeedInstancePayload* Payload = Owner->GetModuleRandomSeedInstanceData(this);
119   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342811"></a>

## UParticleModuleSizeMultiplyLife::UParticleModuleSizeMultiplyLife

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 126 · function

```
UParticleModuleSizeMultiplyLife::UParticleModuleSizeMultiplyLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 126–134

```
127 Инициализирует — : Super(ObjectInitializer)
129 Записывает в bSpawnModule значение true
130 Записывает в bUpdateModule значение true
131 Записывает в MultiplyX значение true
132 Записывает в MultiplyY значение true
133 Записывает в MultiplyZ значение true
```

<a id="sym-1342812"></a>

## UParticleModuleSizeMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 136 · function

```
void UParticleModuleSizeMultiplyLife::InitializeDefaults()
```

AST · строки 136–142

```
138 Если (!LifeMultiplier.IsCreated())
140   Записывает в LifeMultiplier.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionLifeMultiplier"))
```

<a id="sym-1342813"></a>

## UParticleModuleSizeMultiplyLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 144 · function

```
void UParticleModuleSizeMultiplyLife::PostInitProperties()
```

AST · строки 144–151

```
146 Вызывает Super::PostInitProperties()
147 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
149   Вызывает InitializeDefaults()
```

<a id="sym-1342814"></a>

## UParticleModuleSizeMultiplyLife::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 153 · function

```
void UParticleModuleSizeMultiplyLife::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 153–168

```
155 Объявляет — FVector AxisScaleMask( MultiplyX ? 1.0f : 0.0f, MultiplyY ? 1.0f : 0.0f, MultiplyZ ? 1.0f : 0.0f );
160 Объявляет — FVector AxisKeepMask( 1.0f - AxisScaleMask.X, 1.0f - AxisScaleMask.Y, 1.0f - AxisScaleMask.Z );
165 Вызывает EmitterInfo.SizeScale.Initialize( LifeMultiplier.Distribution )
166 Вызывает EmitterInfo.SizeScale.ScaleByConstantVector( AxisScaleMask )
167 Вызывает EmitterInfo.SizeScale.AddConstantVector( AxisKeepMask )
```

<a id="sym-1342815"></a>

## UParticleModuleSizeMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 171 · function

```
void UParticleModuleSizeMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 171–175

```
173 Вызывает InitializeDefaults()
174 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342816"></a>

## UParticleModuleSizeMultiplyLife::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 177 · function

```
bool UParticleModuleSizeMultiplyLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 177–189

```
179 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
181   Если (!IsDistributionAllowedOnGPU(LifeMultiplier.Distribution))
183     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "LifeMultiplier" ).ToString()
184     Возвращает false
188 Возвращает true
```

<a id="sym-1342817"></a>

## UParticleModuleSizeMultiplyLife::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 193 · function

```
void UParticleModuleSizeMultiplyLife::Spawn(const FSpawnContext & Context)
```

AST · строки 193–211

```
195 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
197 Операция — SPAWN_INIT
198 Объявляет — FVector SizeScale = LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData());
199 Если (MultiplyX)
201   Обновляет Particle.Size.X операцией *= с SizeScale.X
203 Если (MultiplyY)
205   Обновляет Particle.Size.Y операцией *= с SizeScale.Y
207 Если (MultiplyZ)
209   Обновляет Particle.Size.Z операцией *= с SizeScale.Z
```

<a id="sym-1342818"></a>

## UParticleModuleSizeMultiplyLife::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 213 · function

```
void UParticleModuleSizeMultiplyLife::Update(const FUpdateContext & Context)
```

AST с фрагментами · строки 213–294

```
215 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
216 Если ((Owner == NULL) || (Owner->ActiveParticles <= 0) || (Owner->ParticleData == NULL) || (Owner->ParticleIndices == NULL))
219   Завершает вызов без значения
221 Объявляет — const FRawDistribution* FastDistribution = LifeMultiplier.GetFastRawDistribution();
222 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride))
223 Вызывает FPlatformMisc::Prefetch(Owner->ParticleData, (Owner->ParticleIndices[0] * Owner->ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
224 Если (MultiplyX && MultiplyY && MultiplyZ)
226   Если (FastDistribution)
228     Объявляет — FVector3f SizeScale;
230     Операция — BEGIN_UPDATE_LOOP
231     Вызывает FastDistribution->GetValue3None(Particle.RelativeTime, &SizeScale.X)
232     Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride))
233     Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
234     Обновляет Particle.Size.X операцией *= с SizeScale.X
235     Обновляет Particle.Size.Y операцией *= с SizeScale.Y
236     Обновляет Particle.Size.Z операцией *= с SizeScale.Z
237     Операция — END_UPDATE_LOOP
239   Иначе
241     Операция — BEGIN_UPDATE_LOOP { FVector3f SizeScale(LifeMultiplier.GetValue(Particle.RelativeTime, Context.GetDistributionData())); FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride)); FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE); Particle.Size.X *= SizeScale.X; Particle.Size.Y *= SizeScale.Y; Particle.Size.Z *= SizeScale.Z
250   Операция — END_UPDATE_LOOP
```

<a id="sym-1342819"></a>

## UParticleModuleSizeMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 296 · function

```
void UParticleModuleSizeMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 296–313

```
298 Записывает в LifeMultiplier.Distribution значение NewObject<UDistributionVectorConstantCurve>(this)
299 Объявляет — UDistributionVectorConstantCurve* LifeMultiplierDist = Cast<UDistributionVectorConstantCurve>(LifeMultiplier.Distribution);
300 Если (LifeMultiplierDist)
303   Цикл — for (int32 Key = 0; Key < 2; Key++)
305     Объявляет — int32 KeyIndex = LifeMultiplierDist->CreateNewKey(Key * 1.0f);
306     Цикл — for (int32 SubIndex = 0; SubIndex < 3; SubIndex++)
308       Вызывает LifeMultiplierDist->SetKeyOut(SubIndex, KeyIndex, 1.0f)
311   Записывает в LifeMultiplierDist->bIsDirty значение true
```

<a id="sym-1342820"></a>

## UParticleModuleSizeScale::UParticleModuleSizeScale

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 319 · function

```
UParticleModuleSizeScale::UParticleModuleSizeScale(const FObjectInitializer & ObjectInitializer)
```

AST · строки 319–327

```
320 Инициализирует — : Super(ObjectInitializer)
322 Записывает в bSpawnModule значение true
323 Записывает в bUpdateModule значение true
324 Записывает в EnableX значение true
325 Записывает в EnableY значение true
326 Записывает в EnableZ значение true
```

<a id="sym-1342821"></a>

## UParticleModuleSizeScale::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 329 · function

```
void UParticleModuleSizeScale::InitializeDefaults()
```

AST · строки 329–335

```
331 Если (!SizeScale.IsCreated())
333   Записывает в SizeScale.Distribution значение NewObject<UDistributionVectorConstant>(this, TEXT("DistributionSizeScale"))
```

<a id="sym-1342822"></a>

## UParticleModuleSizeScale::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 337 · function

```
void UParticleModuleSizeScale::PostInitProperties()
```

AST · строки 337–344

```
339 Вызывает Super::PostInitProperties()
340 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
342   Вызывает InitializeDefaults()
```

<a id="sym-1342823"></a>

## UParticleModuleSizeScale::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 346 · function

```
void UParticleModuleSizeScale::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Передаёт управление EmitterInfo.SizeScale.Initialize с аргументами  SizeScale.Distribution . Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает EmitterInfo.SizeScale.Initialize( SizeScale.Distribution )
```

<a id="sym-1342824"></a>

## UParticleModuleSizeScale::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 352 · function

```
void UParticleModuleSizeScale::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 352–356

```
354 Вызывает InitializeDefaults()
355 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342825"></a>

## UParticleModuleSizeScale::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 358 · function

```
bool UParticleModuleSizeScale::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 358–370

```
360 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
362   Если (!IsDistributionAllowedOnGPU(SizeScale.Distribution))
364     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "SizeScale" ).ToString()
365     Возвращает false
369 Возвращает true
```

<a id="sym-1342826"></a>

## UParticleModuleSizeScale::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 374 · function

```
void UParticleModuleSizeScale::Spawn(const FSpawnContext & Context)
```

AST · строки 374–380

```
376 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
377 Операция — SPAWN_INIT
378 Объявляет — FVector3f ScaleFactor(SizeScale.GetValue(Particle.RelativeTime, Context.GetDistributionData()));
379 Записывает в Particle.Size значение GetParticleBaseSize(*ParticleBase) * ScaleFactor
```

<a id="sym-1342827"></a>

## UParticleModuleSizeScale::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 382 · function

```
void UParticleModuleSizeScale::Update(const FUpdateContext & Context)
```

AST · строки 382–389

```
384 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
385 Операция — BEGIN_UPDATE_LOOP
386 Объявляет — FVector3f ScaleFactor(SizeScale.GetValue(Particle.RelativeTime, Context.GetDistributionData()));
387 Записывает в Particle.Size значение GetParticleBaseSize(Particle) * ScaleFactor
388 Операция — END_UPDATE_LOOP
```

<a id="sym-1342828"></a>

## UParticleModuleSizeScale::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 391 · function

```
void UParticleModuleSizeScale::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 391–399

```
393 Объявляет — UDistributionVectorConstant* SizeScaleDist = Cast<UDistributionVectorConstant>(SizeScale.Distribution);
394 Если (SizeScaleDist)
396   Записывает в SizeScaleDist->Constant значение FVector(1.0f,1.0f,1.0f)
397   Записывает в SizeScaleDist->bIsDirty значение true
```

<a id="sym-1342829"></a>

## UParticleModuleSizeScaleBySpeed::UParticleModuleSizeScaleBySpeed

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 404 · function

```
UParticleModuleSizeScaleBySpeed::UParticleModuleSizeScaleBySpeed(const FObjectInitializer & ObjectInitializer)
```

AST · строки 404–410

```
405 Инициализирует — : Super(ObjectInitializer)
407 Записывает в bUpdateModule значение true
408 Записывает в MaxScale.X значение 1
409 Записывает в MaxScale.Y значение 1
```

<a id="sym-1342830"></a>

## UParticleModuleSizeScaleBySpeed::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 412 · function

```
void UParticleModuleSizeScaleBySpeed::Update(const FUpdateContext & Context)
```

AST · строки 412–424

```
414 Объявляет — FVector Scale(SpeedScale.X, SpeedScale.Y, 1.0f);
415 Объявляет — FVector ScaleMax(MaxScale.X, MaxScale.Y, 1.0f);
417 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
418 Операция — BEGIN_UPDATE_LOOP
419 Объявляет — FVector Size = Scale * Particle.Velocity.Size();
420 Записывает в Size значение Size.ComponentMax(FVector(1.0f))
421 Записывает в Size значение Size.ComponentMin(ScaleMax)
422 Записывает в Particle.Size значение GetParticleBaseSize(Particle) * (FVector3f)Size
423 Операция — END_UPDATE_LOOP
```

<a id="sym-1342831"></a>

## UParticleModuleSizeScaleBySpeed::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Size.cpp, строка 431 · function

```
void UParticleModuleSizeScaleBySpeed::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 431–435

```
433 Записывает в EmitterInfo.SizeScaleBySpeed значение SpeedScale
434 Записывает в EmitterInfo.MaxSizeScaleBySpeed значение MaxScale
```

<a id="sym-1342832"></a>

## UParticleModuleSpawnBase::UParticleModuleSpawnBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 17 · function

```
UParticleModuleSpawnBase::UParticleModuleSpawnBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bProcessSpawnRate значение true
21 Записывает в bProcessBurstList значение true
```

<a id="sym-1342833"></a>

## UParticleModuleSpawn::UParticleModuleSpawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 31 · function

```
UParticleModuleSpawn::UParticleModuleSpawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–37

```
32 Инициализирует — : Super(ObjectInitializer)
34 Записывает в bProcessSpawnRate значение true
35 Записывает в LODDuplicate значение false
36 Записывает в bApplyGlobalSpawnRateScale значение true
```

<a id="sym-1342834"></a>

## UParticleModuleSpawn::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 39 · function

```
void UParticleModuleSpawn::InitializeDefaults()
```

AST · строки 39–61

```
41 Если (!Rate.IsCreated())
43   Объявляет — UDistributionFloatConstant* RequiredDistributionSpawnRate = NewObject<UDistributionFloatConstant>(this, TEXT("RequiredDistributionSpawnRate"));
44   Записывает в RequiredDistributionSpawnRate->Constant значение 20.0f
45   Записывает в Rate.Distribution значение RequiredDistributionSpawnRate
48 Если (!RateScale.IsCreated())
50   Объявляет — UDistributionFloatConstant* RequiredDistributionSpawnRateScale = NewObject<UDistributionFloatConstant>(this, TEXT("RequiredDistributionSpawnRateScale"));
51   Записывает в RequiredDistributionSpawnRateScale->Constant значение 1.0f
52   Записывает в RateScale.Distribution значение RequiredDistributionSpawnRateScale
55 Если (!BurstScale.IsCreated())
57   Объявляет — UDistributionFloatConstant* BurstScaleDistribution = NewObject<UDistributionFloatConstant>(this, TEXT("BurstScaleDistribution"));
58   Записывает в BurstScaleDistribution->Constant значение 1.0f
59   Записывает в BurstScale.Distribution значение BurstScaleDistribution
```

<a id="sym-1342835"></a>

## UParticleModuleSpawn::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 63 · function

```
void UParticleModuleSpawn::PostInitProperties()
```

AST · строки 63–70

```
65 Вызывает Super::PostInitProperties()
66 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
68   Вызывает InitializeDefaults()
```

<a id="sym-1342836"></a>

## UParticleModuleSpawn::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 72 · function

```
void UParticleModuleSpawn::PostLoad()
```

AST · строки 72–84

```
74 Вызывает Super::PostLoad()
76 Если (GetLinkerUEVersion() < VER_UE4_GLOBAL_EMITTER_SPAWN_RATE_SCALE && Rate.Distribution)
78   Вызывает Rate.Distribution->ConditionalPostLoad()
79   Если (Rate.Distribution->IsA(UDistributionFloatConstant::StaticClass()) && Rate.GetValue() <= 1.0f)
81     Записывает в bApplyGlobalSpawnRateScale значение false
```

<a id="sym-1342837"></a>

## UParticleModuleSpawn::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 87 · function

```
void UParticleModuleSpawn::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 87–104

```
89 Вызывает InitializeDefaults()
91 Цикл — for (int32 Index = 0; Index < BurstList.Num(); Index++)
93   Объявляет — FParticleBurst* Burst = &(BurstList[Index]);
96   Записывает в Burst->Count значение FMath::Max<int32>(0, Burst->Count)
97   Если (Burst->CountLow > -1)
99     Записывает в Burst->CountLow значение FMath::Min<int32>(Burst->Count, Burst->CountLow)
103 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342838"></a>

## UParticleModuleSpawn::GetSpawnAmount

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 107 · function

```
bool UParticleModuleSpawn::GetSpawnAmount(const FContext & Context,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number,float & InRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–111

```
110 Возвращает false
```

<a id="sym-1342839"></a>

## UParticleModuleSpawn::GenerateLODModuleValues

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 113 · function

```
bool UParticleModuleSpawn::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

AST · строки 113–153

```
116 Объявляет — UParticleModuleSpawn* SpawnSource = Cast<UParticleModuleSpawn>(SourceModule);
117 Если (!SpawnSource)
119   Возвращает false
122 Объявляет — bool bResult = true;
123 Если (FPlatformProperties::HasEditorOnlyData())
127   Если (ConvertFloatDistribution(Rate.Distribution, SpawnSource->Rate.Distribution, Percentage) == false)
129     Записывает в bResult значение false
134   Вызывает check(BurstList.Num() == SpawnSource->BurstList.Num())
135   Цикл — for (int32 BurstIndex = 0; BurstIndex < SpawnSource->BurstList.Num(); BurstIndex++)
137     Объявляет — FParticleBurst* SourceBurst = &(SpawnSource->BurstList[BurstIndex]);
138     Объявляет — FParticleBurst* Burst = &(BurstList[BurstIndex]);
140     Записывает в Burst->Time значение SourceBurst->Time
142     Если (Burst->Count > 0)
144       Записывает в Burst->Count значение FMath::TruncToInt(SourceBurst->Count * (Percentage / 100.0f))
145       Если (Burst->Count == 0)
147         Записывает в Burst->Count значение 1
152 Возвращает bResult
```

<a id="sym-1342840"></a>

## UParticleModuleSpawn::GetMaximumSpawnRate

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 155 · function

```
float UParticleModuleSpawn::GetMaximumSpawnRate()
```

AST · строки 155–164

```
157 Объявляет — float MinSpawn, MaxSpawn;
158 Объявляет — float MinScale, MaxScale;
160 Вызывает Rate.GetOutRange(MinSpawn, MaxSpawn)
161 Вызывает RateScale.GetOutRange(MinScale, MaxScale)
163 Возвращает (MaxSpawn * MaxScale)
```

<a id="sym-1342841"></a>

## UParticleModuleSpawn::GetEstimatedSpawnRate

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 166 · function

```
float UParticleModuleSpawn::GetEstimatedSpawnRate()
```

AST · строки 166–235

```
168 Объявляет — float MinSpawn, MaxSpawn;
169 Объявляет — float MinScale, MaxScale;
171 Вызывает Rate.GetOutRange(MinSpawn, MaxSpawn)
172 Вызывает RateScale.GetOutRange(MinScale, MaxScale)
174 Объявляет — UDistributionFloatConstantCurve* RateScaleCurve = Cast<UDistributionFloatConstantCurve>(RateScale.Distribution);
175 Если (RateScaleCurve != NULL)
178   Объявляет — int32 KeyCount = RateScaleCurve->GetNumKeys();
179   Если (KeyCount > 1)
181     Объявляет — float SummedAverage = 0.0f;
182     Объявляет — float LastKeyIn = RateScaleCurve->GetKeyIn(KeyCount - 1);
183     Объявляет — float PrevKeyIn = FMath::Max<float>(0.0f, RateScaleCurve->GetKeyIn(0));
184     Объявляет — float TotalTime = FMath::Max<float>(1.0f, LastKeyIn - PrevKeyIn);
185     Объявляет — float PrevKeyOut = RateScaleCurve->GetKeyOut(0, 0);
186     Цикл — for (int32 KeyIndex = 1; KeyIndex < KeyCount; KeyIndex++)
188       Объявляет — float KeyIn = RateScaleCurve->GetKeyIn(KeyIndex);
189       Объявляет — float KeyOut = RateScaleCurve->GetKeyOut(0, KeyIndex);
191       Объявляет — float Delta = (KeyIn - PrevKeyIn) / TotalTime;
192       Объявляет — float Avg = (KeyOut + PrevKeyOut) / 2.0f;
193       Обновляет SummedAverage операцией += с Delta * Avg
195       Записывает в PrevKeyIn значение KeyIn
196       Записывает в PrevKeyOut значение KeyOut
199     Записывает в MaxScale значение SummedAverage
204 Объявляет — UDistributionFloatConstantCurve* RateCurve = Cast<UDistributionFloatConstantCurve>(Rate.Distribution);
205 Если (RateCurve != NULL)
208   Объявляет — int32 KeyCount = RateCurve->GetNumKeys();
209   Если (KeyCount > 1)
211     Объявляет — float SummedAverage = 0.0f;
212     Объявляет — float LastKeyIn = RateCurve->GetKeyIn(KeyCount - 1);
213     Объявляет — float PrevKeyIn = FMath::Max<float>(0.0f, RateCurve->GetKeyIn(0));
214     Объявляет — float TotalTime = FMath::Max<float>(1.0f, LastKeyIn - PrevKeyIn);
215     Объявляет — float PrevKeyOut = RateCurve->GetKeyOut(0, 0);
216     Цикл — for (int32 KeyIndex = 1; KeyIndex < KeyCount; KeyIndex++)
218       Объявляет — float KeyIn = RateCurve->GetKeyIn(KeyIndex);
219       Объявляет — float KeyOut = RateCurve->GetKeyOut(0, KeyIndex);
221       Объявляет — float Delta = (KeyIn - PrevKeyIn) / TotalTime;
222       Объявляет — float Avg = ((KeyOut + PrevKeyOut) * MaxScale) / 2.0f;
223       Обновляет SummedAverage операцией += с Delta * Avg
225       Записывает в PrevKeyIn значение KeyIn
226       Записывает в PrevKeyOut значение KeyOut
229     Записывает в MaxSpawn значение SummedAverage
230     Возвращает MaxSpawn
234 Возвращает (MaxSpawn * MaxScale)
```

<a id="sym-1342842"></a>

## UParticleModuleSpawn::GetMaximumBurstCount

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 237 · function

```
int32 UParticleModuleSpawn::GetMaximumBurstCount()
```

AST · строки 237–246

```
240 Объявляет — int32 MaxBurst = 0;
241 Цикл — for (int32 BurstIndex = 0; BurstIndex < BurstList.Num(); BurstIndex++)
243   Обновляет MaxBurst операцией += с BurstList[BurstIndex].Count
245 Возвращает MaxBurst
```

<a id="sym-1342843"></a>

## UParticleModuleSpawn::GetGlobalRateScale

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 248 · function

```
float UParticleModuleSpawn::GetGlobalRateScale() const
```

AST · строки 248–252

```
250 Объявляет — static const auto EmitterRateScaleCVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.EmitterSpawnRateScale"));
251 Возвращает (bApplyGlobalSpawnRateScale && EmitterRateScaleCVar) ? EmitterRateScaleCVar->GetValueOnAnyThread() : 1.0f
```

<a id="sym-1342844"></a>

## UParticleModuleSpawnPerUnit::UParticleModuleSpawnPerUnit

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 257 · function

```
UParticleModuleSpawnPerUnit::UParticleModuleSpawnPerUnit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 257–264

```
258 Инициализирует — : Super(ObjectInitializer)
260 Записывает в bSpawnModule значение false
261 Записывает в bUpdateModule значение false
262 Записывает в UnitScalar значение 50.0f
263 Записывает в MovementTolerance значение 0.1f
```

<a id="sym-1342845"></a>

## UParticleModuleSpawnPerUnit::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 266 · function

```
void UParticleModuleSpawnPerUnit::InitializeDefaults()
```

AST · строки 266–274

```
268 Если (!SpawnPerUnit.IsCreated())
270   Объявляет — UDistributionFloatConstant* RequiredDistributionSpawnPerUnit = NewObject<UDistributionFloatConstant>(this, TEXT("RequiredDistributionSpawnPerUnit"));
271   Записывает в RequiredDistributionSpawnPerUnit->Constant значение 0.0f
272   Записывает в SpawnPerUnit.Distribution значение RequiredDistributionSpawnPerUnit
```

<a id="sym-1342846"></a>

## UParticleModuleSpawnPerUnit::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 276 · function

```
void UParticleModuleSpawnPerUnit::PostInitProperties()
```

AST · строки 276–283

```
278 Вызывает Super::PostInitProperties()
279 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
281   Вызывает InitializeDefaults()
```

<a id="sym-1342847"></a>

## UParticleModuleSpawnPerUnit::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 285 · function

```
void UParticleModuleSpawnPerUnit::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Выполняет присваивание EmitterInfo.SpawnPerUnitModule из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в EmitterInfo.SpawnPerUnitModule значение this
```

<a id="sym-1342848"></a>

## UParticleModuleSpawnPerUnit::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 291 · function

```
void UParticleModuleSpawnPerUnit::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 291–295

```
293 Вызывает InitializeDefaults()
294 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342849"></a>

## UParticleModuleSpawnPerUnit::RequiredBytesPerInstance

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 298 · function

```
uint32 UParticleModuleSpawnPerUnit::RequiredBytesPerInstance()
```

Возвращает результат sizeof с аргументами FParticleSpawnPerUnitInstancePayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает sizeof(FParticleSpawnPerUnitInstancePayload)
```

<a id="sym-1342850"></a>

## UParticleModuleSpawnPerUnit::GetSpawnAmount

Source/Runtime/Engine/Private/Particles/ParticleModules_Spawn.cpp, строка 303 · function

```
bool UParticleModuleSpawnPerUnit::GetSpawnAmount(const FContext & Context,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number,float & Rate)
```

AST · строки 303–394

```
306 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
307 Вызывает check(Owner)
309 Объявляет — bool bMoved = false;
310 Объявляет — FParticleSpawnPerUnitInstancePayload* SPUPayload = NULL;
311 Объявляет — float NewTravelLeftover = 0.0f;
313 Объявляет — float ParticlesPerUnit = SpawnPerUnit.GetValue(Owner->EmitterTime, Context.GetDistributionData()) / UnitScalar;
315 Если (ParticlesPerUnit >= 0.0f)
317   Объявляет — float LeftoverTravel = 0.0f;
318   Объявляет — uint8* InstData = Owner->GetModuleInstanceData(this);
319   Если (InstData)
321     Записывает в SPUPayload значение (FParticleSpawnPerUnitInstancePayload*)InstData
322     Записывает в LeftoverTravel значение SPUPayload->CurrentDistanceTravelled
326   Объявляет — FVector TravelDirection = Owner->Location - Owner->OldLocation;
327   Объявляет — FVector RemoveComponentMultiplier( bIgnoreMovementAlongX ? 0.0f : 1.0f, bIgnoreMovementAlongY ? 0.0f : 1.0f, bIgnoreMovementAlongZ ? 0.0f : 1.0f );
332   Обновляет TravelDirection операцией *= с RemoveComponentMultiplier
335   Объявляет — float TravelDistance = TravelDirection.Size();
336   Если (MaxFrameDistance > 0.0f)
338     Если (TravelDistance > MaxFrameDistance)
342       Записывает в TravelDistance значение 0.0f
343       Если ( SPUPayload )
345         Записывает в SPUPayload->CurrentDistanceTravelled значение 0.0f
350   Если (TravelDistance > 0.0f)
352     Если (TravelDistance > (MovementTolerance * UnitScalar))
354       Записывает в bMoved значение true
358     Вызывает TravelDirection.Normalize()
361     Объявляет — float NewLeftover = (TravelDistance + LeftoverTravel) * ParticlesPerUnit;
362     Записывает в Number значение FMath::FloorToInt(NewLeftover)
363     Объявляет — float InvDeltaTime = (DeltaTime > 0.0f) ? 1.0f / DeltaTime : 0.0f;
364     Записывает в Rate значение Number * InvDeltaTime
365     Записывает в NewTravelLeftover значение (TravelDistance + LeftoverTravel) - (Number * UnitScalar)
366     Если (SPUPayload)
368       Записывает в SPUPayload->CurrentDistanceTravelled значение FMath::Max<float>(0.0f, NewTravelLeftover)
372   Иначе
374     Записывает в Number значение 0
375     Записывает в Rate значение 0.0f
378 Иначе
380   Записывает в Number значение 0
381   Записывает в Rate значение 0.0f
384 Если (bIgnoreSpawnRateWhenMoving == true)
386   Если (bMoved == true)
388     Возвращает false
390   Возвращает true
393 Возвращает bProcessSpawnRate
```

<a id="sym-1342851"></a>

## UParticleModuleVectorFieldBase::UParticleModuleVectorFieldBase

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 24 · function

```
UParticleModuleVectorFieldBase::UParticleModuleVectorFieldBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-1342852"></a>

## UParticleModuleVectorFieldGlobal::UParticleModuleVectorFieldGlobal

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 29 · function

```
UParticleModuleVectorFieldGlobal::UParticleModuleVectorFieldGlobal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-1342853"></a>

## UParticleModuleVectorFieldGlobal::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 34 · function

```
void UParticleModuleVectorFieldGlobal::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 34–38

```
36 Записывает в EmitterInfo.GlobalVectorFieldScale значение GlobalVectorFieldScale
37 Записывает в EmitterInfo.GlobalVectorFieldTightness значение GlobalVectorFieldTightness
```

<a id="sym-1342854"></a>

## UParticleModuleVectorFieldScale::UParticleModuleVectorFieldScale

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 43 · function

```
UParticleModuleVectorFieldScale::UParticleModuleVectorFieldScale(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–46

```
44 Инициализирует — : Super(ObjectInitializer)
45 Пустое тело функции.
```

<a id="sym-1342855"></a>

## UParticleModuleVectorFieldScale::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 48 · function

```
void UParticleModuleVectorFieldScale::InitializeDefaults()
```

AST · строки 48–56

```
50 Если (!VectorFieldScaleRaw.IsCreated())
52   Объявляет — UDistributionFloatConstant* DistributionVectorFieldScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionVectorFieldScale"));
53   Записывает в DistributionVectorFieldScale->Constant значение 1.0f
54   Записывает в VectorFieldScaleRaw.Distribution значение DistributionVectorFieldScale
```

<a id="sym-1342856"></a>

## UParticleModuleVectorFieldScale::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 57 · function

```
void UParticleModuleVectorFieldScale::PostInitProperties()
```

AST · строки 57–64

```
59 Вызывает Super::PostInitProperties()
60 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
62   Вызывает InitializeDefaults()
```

<a id="sym-1342857"></a>

## UParticleModuleVectorFieldScale::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 66 · function

```
void UParticleModuleVectorFieldScale::PostLoad()
```

AST · строки 66–77

```
68 Вызывает Super::PostLoad()
69 Ветка препроцессора — #if WITH_EDITOR
70   Если (VectorFieldScale_DEPRECATED)
72     Записывает в VectorFieldScaleRaw.Distribution значение VectorFieldScale_DEPRECATED
73     Вызывает VectorFieldScaleRaw.Initialize()
75   Записывает в VectorFieldScale_DEPRECATED значение nullptr
```

<a id="sym-1342858"></a>

## UParticleModuleVectorFieldScale::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 80 · function

```
void UParticleModuleVectorFieldScale::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 80–84

```
82 Вызывает InitializeDefaults()
83 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342859"></a>

## UParticleModuleVectorFieldScale::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 87 · function

```
void UParticleModuleVectorFieldScale::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Передаёт управление EmitterInfo.VectorFieldScale.ScaleByDistribution с аргументами VectorFieldScaleRaw.Distribution. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает EmitterInfo.VectorFieldScale.ScaleByDistribution(VectorFieldScaleRaw.Distribution)
```

<a id="sym-1342860"></a>

## UParticleModuleVectorFieldScale::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 94 · function

```
bool UParticleModuleVectorFieldScale::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 94–106

```
96 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
98   Если (!IsDistributionAllowedOnGPU(VectorFieldScaleRaw.Distribution))
100     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "VectorFieldScale" ).ToString()
101     Возвращает false
105 Возвращает true
```

<a id="sym-1342861"></a>

## UParticleModuleVectorFieldScaleOverLife::UParticleModuleVectorFieldScaleOverLife

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 112 · function

```
UParticleModuleVectorFieldScaleOverLife::UParticleModuleVectorFieldScaleOverLife(const FObjectInitializer & ObjectInitializer)
```

AST · строки 112–115

```
113 Инициализирует — : Super(ObjectInitializer)
114 Пустое тело функции.
```

<a id="sym-1342862"></a>

## UParticleModuleVectorFieldScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 117 · function

```
void UParticleModuleVectorFieldScaleOverLife::InitializeDefaults()
```

AST · строки 117–125

```
119 Если (!VectorFieldScaleOverLifeRaw.IsCreated())
121   Объявляет — UDistributionFloatConstant* DistributionVectorFieldScaleOverLife = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionVectorFieldScaleOverLife"));
122   Записывает в DistributionVectorFieldScaleOverLife->Constant значение 1.0f
123   Записывает в VectorFieldScaleOverLifeRaw.Distribution значение DistributionVectorFieldScaleOverLife
```

<a id="sym-1342863"></a>

## UParticleModuleVectorFieldScaleOverLife::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 127 · function

```
void UParticleModuleVectorFieldScaleOverLife::PostInitProperties()
```

AST · строки 127–134

```
129 Вызывает Super::PostInitProperties()
130 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
132   Вызывает InitializeDefaults()
```

<a id="sym-1342864"></a>

## UParticleModuleVectorFieldScaleOverLife::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 136 · function

```
void UParticleModuleVectorFieldScaleOverLife::PostLoad()
```

AST · строки 136–147

```
138 Вызывает Super::PostLoad()
139 Ветка препроцессора — #if WITH_EDITOR
140   Если (VectorFieldScaleOverLife_DEPRECATED)
142     Записывает в VectorFieldScaleOverLifeRaw.Distribution значение VectorFieldScaleOverLife_DEPRECATED
143     Вызывает VectorFieldScaleOverLifeRaw.Initialize()
145   Записывает в VectorFieldScaleOverLife_DEPRECATED значение nullptr
```

<a id="sym-1342865"></a>

## UParticleModuleVectorFieldScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 150 · function

```
void UParticleModuleVectorFieldScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 150–154

```
152 Вызывает InitializeDefaults()
153 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342866"></a>

## UParticleModuleVectorFieldScaleOverLife::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 157 · function

```
void UParticleModuleVectorFieldScaleOverLife::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

Передаёт управление EmitterInfo.VectorFieldScaleOverLife.ScaleByDistribution с аргументами VectorFieldScaleOverLifeRaw.Distribution. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает EmitterInfo.VectorFieldScaleOverLife.ScaleByDistribution(VectorFieldScaleOverLifeRaw.Distribution)
```

<a id="sym-1342867"></a>

## UParticleModuleVectorFieldScaleOverLife::IsValidForLODLevel

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 164 · function

```
bool UParticleModuleVectorFieldScaleOverLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

AST · строки 164–176

```
166 Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass()))
168   Если (!IsDistributionAllowedOnGPU(VectorFieldScaleOverLifeRaw.Distribution))
170     Записывает в OutErrorString значение GetDistributionNotAllowedOnGPUText(StaticClass()->GetName(), "VectorFieldScaleOverLife" ).ToString()
171     Возвращает false
175 Возвращает true
```

<a id="sym-1342868"></a>

## UParticleModuleVectorFieldLocal::UParticleModuleVectorFieldLocal

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 182 · function

```
UParticleModuleVectorFieldLocal::UParticleModuleVectorFieldLocal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 182–190

```
183 Инициализирует — : Super(ObjectInitializer)
185 Записывает в RelativeScale3D значение FVector(1.0f, 1.0f, 1.0f)
187 Записывает в Intensity значение 1.0
188 Записывает в Tightness значение 0.0
189 Записывает в bUseFixDT значение true
```

<a id="sym-1342869"></a>

## UParticleModuleVectorFieldLocal::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 192 · function

```
void UParticleModuleVectorFieldLocal::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 192–205

```
194 Записывает в EmitterInfo.LocalVectorField значение VectorField
195 Вызывает EmitterInfo.LocalVectorFieldTransform.SetTranslation(RelativeTranslation)
196 Вызывает EmitterInfo.LocalVectorFieldTransform.SetRotation(RelativeRotation.Quaternion())
197 Вызывает EmitterInfo.LocalVectorFieldTransform.SetScale3D(RelativeScale3D)
198 Записывает в EmitterInfo.LocalVectorFieldIntensity значение Intensity
199 Записывает в EmitterInfo.LocalVectorFieldTightness значение Tightness
200 Записывает в EmitterInfo.bLocalVectorFieldIgnoreComponentTransform значение bIgnoreComponentTransform
201 Записывает в EmitterInfo.bLocalVectorFieldTileX значение bTileX
202 Записывает в EmitterInfo.bLocalVectorFieldTileY значение bTileY
203 Записывает в EmitterInfo.bLocalVectorFieldTileZ значение bTileZ
204 Записывает в EmitterInfo.bLocalVectorFieldUseFixDT значение bUseFixDT
```

<a id="sym-1342870"></a>

## UParticleModuleVectorFieldRotation::UParticleModuleVectorFieldRotation

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 210 · function

```
UParticleModuleVectorFieldRotation::UParticleModuleVectorFieldRotation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 210–213

```
211 Инициализирует — : Super(ObjectInitializer)
212 Пустое тело функции.
```

<a id="sym-1342871"></a>

## UParticleModuleVectorFieldRotation::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 215 · function

```
void UParticleModuleVectorFieldRotation::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 215–219

```
217 Записывает в EmitterInfo.LocalVectorFieldMinInitialRotation значение MinInitialRotation
218 Записывает в EmitterInfo.LocalVectorFieldMaxInitialRotation значение MaxInitialRotation
```

<a id="sym-1342872"></a>

## UParticleModuleVectorFieldRotationRate::UParticleModuleVectorFieldRotationRate

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 224 · function

```
UParticleModuleVectorFieldRotationRate::UParticleModuleVectorFieldRotationRate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 224–227

```
225 Инициализирует — : Super(ObjectInitializer)
226 Пустое тело функции.
```

<a id="sym-1342873"></a>

## UParticleModuleVectorFieldRotationRate::CompileModule

Source/Runtime/Engine/Private/Particles/ParticleModules_VectorField.cpp, строка 229 · function

```
void UParticleModuleVectorFieldRotationRate::CompileModule(FParticleEmitterBuildInfo & EmitterInfo)
```

AST · строки 229–232

```
231 Обновляет EmitterInfo.LocalVectorFieldRotationRate операцией += с RotationRate
```

<a id="sym-1342874"></a>

## UParticleModuleVelocityBase::UParticleModuleVelocityBase

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 28 · function

```
UParticleModuleVelocityBase::UParticleModuleVelocityBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-1342875"></a>

## UParticleModuleVelocity::UParticleModuleVelocity

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 41 · function

```
UParticleModuleVelocity::UParticleModuleVelocity(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–45

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в bSpawnModule значение true
```

<a id="sym-1342876"></a>

## UParticleModuleVelocity::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 47 · function

```
void UParticleModuleVelocity::InitializeDefaults()
```

AST · строки 47–58

```
49 Если (!StartVelocity.IsCreated())
51   Записывает в StartVelocity.Distribution значение NewObject<UDistributionVectorUniform>(this, TEXT("DistributionStartVelocity"))
54 Если (!StartVelocityRadial.IsCreated())
56   Записывает в StartVelocityRadial.Distribution значение NewObject<UDistributionFloatUniform>(this, TEXT("DistributionStartVelocityRadial"))
```

<a id="sym-1342877"></a>

## UParticleModuleVelocity::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 60 · function

```
void UParticleModuleVelocity::PostInitProperties()
```

AST · строки 60–67

```
62 Вызывает Super::PostInitProperties()
63 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
65   Вызывает InitializeDefaults()
```

<a id="sym-1342878"></a>

## UParticleModuleVelocity::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 70 · function

```
void UParticleModuleVelocity::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–74

```
72 Вызывает InitializeDefaults()
73 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342879"></a>

## UParticleModuleVelocity::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 77 · function

```
void UParticleModuleVelocity::Spawn(const FSpawnContext & Context)
```

AST · строки 77–80

```
79 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342880"></a>

## UParticleModuleVelocity::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 82 · function

```
void UParticleModuleVelocity::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST · строки 82–119

```
84 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
86 Операция — SPAWN_INIT
88 Объявляет — FVector Vel = StartVelocity.GetValue(Owner->EmitterTime, Context.GetDistributionData(), 0, InRandomStream);
89 Объявляет — FVector FromOrigin = (Particle.Location - Owner->EmitterToSimulation.GetOrigin()).GetSafeNormal();
91 Объявляет — FVector OwnerScale(1.0f);
92 Если (bApplyOwnerScale == true)
94   Записывает в OwnerScale значение Context.GetTransform().GetScale3D()
97 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
98 Вызывает check(LODLevel)
99 Если (LODLevel->RequiredModule->bUseLocalSpace)
101   Если (bInWorldSpace == true)
103     Записывает в Vel значение Owner->SimulationToWorld.InverseTransformVector(Vel)
105   Иначе
107     Записывает в Vel значение Owner->EmitterToSimulation.TransformVector(Vel)
110 Иначе
110   Если (bInWorldSpace == false)
112     Записывает в Vel значение Owner->EmitterToSimulation.TransformVector(Vel)
114 Обновляет Vel операцией *= с OwnerScale
115 Обновляет Vel операцией += с FromOrigin * StartVelocityRadial.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream) * OwnerScale
116 Обновляет Particle.Velocity операцией += с (FVector3f)Vel
117 Обновляет Particle.BaseVelocity операцией += с (FVector3f)Vel
```

<a id="sym-1342881"></a>

## UParticleModuleVelocity_Seeded::UParticleModuleVelocity_Seeded

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 124 · function

```
UParticleModuleVelocity_Seeded::UParticleModuleVelocity_Seeded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–130

```
125 Инициализирует — : Super(ObjectInitializer)
127 Записывает в bSpawnModule значение true
128 Записывает в bSupportsRandomSeed значение true
129 Записывает в bRequiresLoopingNotification значение true
```

<a id="sym-1342882"></a>

## UParticleModuleVelocity_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 132 · function

```
void UParticleModuleVelocity_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

AST · строки 132–139

```
134 Если (RandomSeedInfo.bResetSeedOnEmitterLooping == true)
136   Объявляет — FParticleRandomSeedInstancePayload* Payload = (FParticleRandomSeedInstancePayload*)(Owner->GetModuleInstanceData(this));
137   Вызывает PrepRandomSeedInstancePayload(Owner, Payload, RandomSeedInfo)
```

<a id="sym-1342883"></a>

## UParticleModuleVelocityInheritParent::UParticleModuleVelocityInheritParent

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 144 · function

```
UParticleModuleVelocityInheritParent::UParticleModuleVelocityInheritParent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 144–148

```
145 Инициализирует — : Super(ObjectInitializer)
147 Записывает в bSpawnModule значение true
```

<a id="sym-1342884"></a>

## UParticleModuleVelocityInheritParent::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 150 · function

```
void UParticleModuleVelocityInheritParent::InitializeDefaults()
```

AST · строки 150–158

```
152 Если (!Scale.IsCreated())
154   Объявляет — UDistributionVectorConstant* DistributionScale = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionScale"));
155   Записывает в DistributionScale->Constant значение FVector(1.0f, 1.0f, 1.0f)
156   Записывает в Scale.Distribution значение DistributionScale
```

<a id="sym-1342885"></a>

## UParticleModuleVelocityInheritParent::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 160 · function

```
void UParticleModuleVelocityInheritParent::PostInitProperties()
```

AST · строки 160–167

```
162 Вызывает Super::PostInitProperties()
163 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
165   Вызывает InitializeDefaults()
```

<a id="sym-1342886"></a>

## UParticleModuleVelocityInheritParent::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 170 · function

```
void UParticleModuleVelocityInheritParent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 170–174

```
172 Вызывает InitializeDefaults()
173 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342887"></a>

## UParticleModuleVelocityInheritParent::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 177 · function

```
void UParticleModuleVelocityInheritParent::Spawn(const FSpawnContext & Context)
```

AST · строки 177–202

```
179 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
181 Операция — SPAWN_INIT
183 Объявляет — FVector Vel(0.0f);
185 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
186 Вызывает check(LODLevel)
187 Если (LODLevel->RequiredModule->bUseLocalSpace)
189   Записывает в Vel значение Context.GetTransform().InverseTransformVector(Owner->Component.GetPartSysVelocity())
191 Иначе
193   Записывает в Vel значение Owner->Component.GetPartSysVelocity()
196 Объявляет — FVector vScale = Scale.GetValue(Owner->EmitterTime, Context.GetDistributionData());
198 Обновляет Vel операцией *= с vScale
200 Обновляет Particle.Velocity операцией += с (FVector3f)Vel
201 Обновляет Particle.BaseVelocity операцией += с (FVector3f)Vel
```

<a id="sym-1342888"></a>

## UParticleModuleVelocityOverLifetime::UParticleModuleVelocityOverLifetime

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 207 · function

```
UParticleModuleVelocityOverLifetime::UParticleModuleVelocityOverLifetime(const FObjectInitializer & ObjectInitializer)
```

AST · строки 207–214

```
208 Инициализирует — : Super(ObjectInitializer)
210 Записывает в bSpawnModule значение true
211 Записывает в bUpdateModule значение true
213 Записывает в Absolute значение false
```

<a id="sym-1342889"></a>

## UParticleModuleVelocityOverLifetime::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 216 · function

```
void UParticleModuleVelocityOverLifetime::InitializeDefaults()
```

AST · строки 216–222

```
218 Если (!VelOverLife.IsCreated())
220   Записывает в VelOverLife.Distribution значение NewObject<UDistributionVectorConstantCurve>(this, TEXT("DistributionVelOverLife"))
```

<a id="sym-1342890"></a>

## UParticleModuleVelocityOverLifetime::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 224 · function

```
void UParticleModuleVelocityOverLifetime::PostInitProperties()
```

AST · строки 224–231

```
226 Вызывает Super::PostInitProperties()
227 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
229   Вызывает InitializeDefaults()
```

<a id="sym-1342891"></a>

## UParticleModuleVelocityOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 234 · function

```
void UParticleModuleVelocityOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 234–238

```
236 Вызывает InitializeDefaults()
237 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342892"></a>

## UParticleModuleVelocityOverLifetime::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 241 · function

```
void UParticleModuleVelocityOverLifetime::Spawn(const FSpawnContext & Context)
```

AST · строки 241–255

```
243 Если (Absolute)
245   Операция — SPAWN_INIT
246   Объявляет — FVector OwnerScale(1.0f);
247   Если (bApplyOwnerScale == true)
249     Записывает в OwnerScale значение Context.GetTransform().GetScale3D()
251   Объявляет — FVector Vel = VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * OwnerScale;
252   Записывает в Particle.Velocity значение (FVector3f)Vel
253   Записывает в Particle.BaseVelocity значение (FVector3f)Vel
```

<a id="sym-1342893"></a>

## UParticleModuleVelocityOverLifetime::Update

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 257 · function

```
void UParticleModuleVelocityOverLifetime::Update(const FUpdateContext & Context)
```

AST · строки 257–364

```
259 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
260 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
261 Вызывает check(LODLevel)
262 Объявляет — FVector OwnerScale(1.0f);
263 Объявляет — const FTransform& OwnerTM = Owner->Component.GetAsyncComponentToWorld();
264 Если (bApplyOwnerScale == true)
266   Записывает в OwnerScale значение OwnerTM.GetScale3D()
268 Если (Absolute)
270   Если (LODLevel->RequiredModule->bUseLocalSpace == false)
272     Если (bInWorldSpace == false)
274       Объявляет — FVector Vel;
275       Объявляет — const FMatrix LocalToWorld = OwnerTM.ToMatrixNoScale();
276       Операция — BEGIN_UPDATE_LOOP
278       Записывает в Vel значение VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
279       Записывает в Particle.Velocity значение FVector4f(LocalToWorld.TransformVector(Vel) * OwnerScale)
281       Операция — END_UPDATE_LOOP
283     Иначе
285       Операция — BEGIN_UPDATE_LOOP
287       Записывает в Particle.Velocity значение FVector3f(VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * OwnerScale)
289       Операция — END_UPDATE_LOOP
292   Иначе
294     Если (bInWorldSpace == false)
296       Операция — BEGIN_UPDATE_LOOP
298       Записывает в Particle.Velocity значение FVector3f(VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * OwnerScale)
300       Операция — END_UPDATE_LOOP
302     Иначе
304       Объявляет — FVector Vel;
305       Объявляет — const FMatrix LocalToWorld = OwnerTM.ToMatrixNoScale();
306       Объявляет — const FMatrix InvMat = LocalToWorld.InverseFast();
307       Операция — BEGIN_UPDATE_LOOP
309       Записывает в Vel значение VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
310       Записывает в Particle.Velocity значение FVector4f(InvMat.TransformVector(Vel) * OwnerScale)
312       Операция — END_UPDATE_LOOP
316 Иначе
318   Если (LODLevel->RequiredModule->bUseLocalSpace == false)
320     Объявляет — FVector Vel;
321     Если (bInWorldSpace == false)
323       Объявляет — const FMatrix LocalToWorld = OwnerTM.ToMatrixNoScale();
324       Операция — BEGIN_UPDATE_LOOP
326       Записывает в Vel значение VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
327       Обновляет Particle.Velocity операцией *= с FVector4f(LocalToWorld.TransformVector(Vel) * OwnerScale)
329       Операция — END_UPDATE_LOOP
331     Иначе
333       Операция — BEGIN_UPDATE_LOOP
335       Обновляет Particle.Velocity операцией *= с FVector3f(VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * OwnerScale)
337       Операция — END_UPDATE_LOOP
340   Иначе
342     Если (bInWorldSpace == false)
344       Операция — BEGIN_UPDATE_LOOP
346       Обновляет Particle.Velocity операцией *= с FVector3f(VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData()) * OwnerScale)
348       Операция — END_UPDATE_LOOP
350     Иначе
352       Объявляет — FVector Vel;
353       Объявляет — const FMatrix LocalToWorld = OwnerTM.ToMatrixNoScale();
354       Объявляет — const FMatrix InvMat = LocalToWorld.InverseFast();
355       Операция — BEGIN_UPDATE_LOOP
357       Записывает в Vel значение VelOverLife.GetValue(Particle.RelativeTime, Context.GetDistributionData())
358       Обновляет Particle.Velocity операцией *= с FVector4f(InvMat.TransformVector(Vel) * OwnerScale)
360       Операция — END_UPDATE_LOOP
```

<a id="sym-1342894"></a>

## UParticleModuleVelocityCone::UParticleModuleVelocityCone

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 369 · function

```
UParticleModuleVelocityCone::UParticleModuleVelocityCone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 369–375

```
370 Инициализирует — : Super(ObjectInitializer)
372 Записывает в bSpawnModule значение true
373 Записывает в bSupported3DDrawMode значение true
374 Записывает в Direction значение FVector(0.0f, 0.0f, 1.0f)
```

<a id="sym-1342895"></a>

## UParticleModuleVelocityCone::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 377 · function

```
void UParticleModuleVelocityCone::InitializeDefaults()
```

AST · строки 377–388

```
379 Если (!Angle.IsCreated())
381   Записывает в Angle.Distribution значение NewObject<UDistributionFloatUniform>(this, TEXT("DistributionAngle"))
384 Если (!Velocity.IsCreated())
386   Записывает в Velocity.Distribution значение NewObject<UDistributionFloatUniform>(this, TEXT("DistributionVelocity"))
```

<a id="sym-1342896"></a>

## UParticleModuleVelocityCone::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 390 · function

```
void UParticleModuleVelocityCone::PostInitProperties()
```

AST · строки 390–397

```
392 Вызывает Super::PostInitProperties()
393 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
395   Вызывает InitializeDefaults()
```

<a id="sym-1342897"></a>

## UParticleModuleVelocityCone::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 400 · function

```
void UParticleModuleVelocityCone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 400–404

```
402 Вызывает InitializeDefaults()
403 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1342898"></a>

## UParticleModuleVelocityCone::Spawn

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 407 · function

```
void UParticleModuleVelocityCone::Spawn(const FSpawnContext & Context)
```

AST · строки 407–410

```
409 Вызывает SpawnEx(Context, &GetRandomStream(Context))
```

<a id="sym-1342899"></a>

## UParticleModuleVelocityCone::SpawnEx

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 412 · function

```
void UParticleModuleVelocityCone::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

AST с фрагментами · строки 412–483

```
414 Объявляет — static const float TwoPI = 2.0f * UE_PI;
415 Объявляет — static const float ToRads = UE_PI / 180.0f;
416 Объявляет — static const int32 UUPerRad = 10430;
417 Объявляет — static const FVector DefaultDirection(0.0f, 0.0f, 1.0f);
419 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
422 Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
423 Вызывает check(LODLevel)
424 Объявляет — FVector OwnerScale(1.0f);
425 Если (bApplyOwnerScale == true)
427   Записывает в OwnerScale значение Context.GetTransform().GetScale3D()
431 Операция — SPAWN_INIT { // Calculate the default position (prior to the Direction vector being factored in) const float SpawnAngle = Angle.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream)
435 Объявляет — const float SpawnVelocity = Velocity.GetValue(Owner->EmitterTime, Context.GetDistributionData(), InRandomStream);
436 Объявляет — const float LatheAngle = InRandomStream->FRand() * TwoPI;
437 Объявляет — const FRotator DefaultDirectionRotater((int32)(SpawnAngle * ToRads * UUPerRad), (int32)(LatheAngle * UUPerRad), 0);
438 Объявляет — const FRotationMatrix DefaultDirectionRotation(DefaultDirectionRotater);
439 Объявляет — const FVector DefaultSpawnDirection = DefaultDirectionRotation.TransformVector(DefaultDirection);
442 Объявляет — FVector ForwardDirection = DefaultDirection;
443 Если (Direction != FVector::ZeroVector)
445   Записывает в ForwardDirection значение Direction.GetSafeNormal()
447 Объявляет — FVector UpDirection(0.0f, 0.0f, 1.0f);
448 Объявляет — FVector RightDirection(1.0f, 0.0f, 0.0f);
450 Если ((ForwardDirection != UpDirection) && (-ForwardDirection != UpDirection))
452   Записывает в RightDirection значение UpDirection ^ ForwardDirection
453   Записывает в UpDirection значение ForwardDirection ^ RightDirection
455 Иначе
457   Записывает в UpDirection значение ForwardDirection ^ RightDirection
458   Записывает в RightDirection значение UpDirection ^ ForwardDirection
461 Объявляет — FMatrix DirectionRotation;
462 Вызывает DirectionRotation.SetIdentity()
463 Вызывает DirectionRotation.SetAxis(0, RightDirection.GetSafeNormal())
464 Вызывает DirectionRotation.SetAxis(1, UpDirection.GetSafeNormal())
465 Вызывает DirectionRotation.SetAxis(2, ForwardDirection)
466 Объявляет — FVector SpawnDirection = DirectionRotation.TransformVector(DefaultSpawnDirection);
469 Если (!LODLevel->RequiredModule->bUseLocalSpace && !bInWorldSpace)
471   Записывает в SpawnDirection значение Context.GetTransform().TransformVector(SpawnDirection)
473 Иначе
473   Если (LODLevel->RequiredModule->bUseLocalSpace && bInWorldSpace)
475     Записывает в SpawnDirection значение Context.GetTransform().InverseTransformVector(SpawnDirection)
479 Объявляет — const FVector3f FinalVelocity(SpawnDirection * SpawnVelocity * OwnerScale);
480 Обновляет Particle.Velocity операцией += с FinalVelocity
481 Обновляет Particle.BaseVelocity операцией += с FinalVelocity
```

<a id="sym-1342900"></a>

## UParticleModuleVelocityCone::Render3DPreview

Source/Runtime/Engine/Private/Particles/ParticleModules_Velocity.cpp, строка 485 · function

```
void UParticleModuleVelocityCone::Render3DPreview(const FPreviewContext & Context)
```

AST · строки 485–605

```
487 Ветка препроцессора — #if WITH_EDITOR
488   Объявляет — float ConeMaxAngle = 0.0f;
489   Объявляет — float ConeMinAngle = 0.0f;
490   Вызывает Angle.GetOutRange(ConeMinAngle, ConeMaxAngle)
492   Объявляет — float ConeMaxVelocity = 0.0f;
493   Объявляет — float ConeMinVelocity = 0.0f;
494   Вызывает Velocity.GetOutRange(ConeMinVelocity, ConeMaxVelocity)
496   Объявляет — float MaxLifetime = 0.0f;
497   Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
498   Объявляет — TArray<TObjectPtr<UParticleModule>>& Modules = Owner->SpriteTemplate->GetCurrentLODLevel(Owner)->Modules;
499   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ModuleIndex++)
501     Объявляет — UParticleModuleLifetimeBase* LifetimeMod = Cast<UParticleModuleLifetimeBase>(Modules[ModuleIndex]);
502     Если (LifetimeMod != NULL)
504       Записывает в MaxLifetime значение LifetimeMod->GetMaxLifetime()
505       Выходит из ближайшего цикла или switch — break;
509   Объявляет — const int32 ConeSides = 16;
510   Объявляет — const float ConeRadius = ConeMaxVelocity * MaxLifetime;
513   Объявляет — const FVector DefaultDirection(0.0f, 0.0f, 1.0f);
514   Объявляет — const FVector ForwardDirection = (Direction != FVector::ZeroVector)? Direction.GetSafeNormal(): DefaultDirection;
515   Объявляет — FVector UpDirection(0.0f, 0.0f, 1.0f);
516   Объявляет — FVector RightDirection(1.0f, 0.0f, 0.0f);
518   Если ((ForwardDirection != UpDirection) && (-ForwardDirection != UpDirection))
520     Записывает в RightDirection значение UpDirection ^ ForwardDirection
521     Записывает в UpDirection значение ForwardDirection ^ RightDirection
523   Иначе
525     Записывает в UpDirection значение ForwardDirection ^ RightDirection
526     Записывает в RightDirection значение UpDirection ^ ForwardDirection
529   Объявляет — FMatrix DirectionRotation;
530   Вызывает DirectionRotation.SetIdentity()
531   Вызывает DirectionRotation.SetAxis(0, RightDirection.GetSafeNormal())
532   Вызывает DirectionRotation.SetAxis(1, UpDirection.GetSafeNormal())
533   Вызывает DirectionRotation.SetAxis(2, ForwardDirection)
536   Объявляет — UParticleLODLevel* LODLevel = Owner->SpriteTemplate->GetCurrentLODLevel(Owner);
537   Вызывает check(LODLevel)
538   Объявляет — FVector OwnerScale(1.0f);
539   Объявляет — FMatrix OwnerRotation(FMatrix::Identity);
540   Объявляет — FVector LocalToWorldOrigin(0.0f);
541   Объявляет — FMatrix LocalToWorld(FMatrix::Identity);
542   Если (UParticleSystemComponent* Component = Owner->Component.AsComponent())
544     Если (AActor* Actor = Component->GetOwner())
546       Если (bApplyOwnerScale == true)
548         Записывает в OwnerScale значение Context.GetTransform().GetScale3D()
551       Записывает в OwnerRotation значение FQuatRotationMatrix(Actor->GetActorQuat())
553     Записывает в LocalToWorldOrigin значение Context.GetTransform().GetLocation()
554     Записывает в LocalToWorld значение Context.GetTransform().ToMatrixWithScale().RemoveTranslation()
555     Вызывает LocalToWorld.RemoveScaling()
557   Объявляет — FMatrix Transform;
558   Вызывает Transform.SetIdentity()
561   Объявляет — const FRotationMatrix XToZRotation(FRotator((int32)(UE_HALF_PI * 10430), 0, 0));
562   Обновляет Transform операцией *= с XToZRotation
565   Вызывает Transform.SetAxis(0, Transform.GetScaledAxis( EAxis::X ) * OwnerScale.X)
566   Вызывает Transform.SetAxis(1, Transform.GetScaledAxis( EAxis::Y ) * OwnerScale.Y)
567   Вызывает Transform.SetAxis(2, Transform.GetScaledAxis( EAxis::Z ) * OwnerScale.Z)
570   Обновляет Transform операцией *= с DirectionRotation
573   Если (!LODLevel->RequiredModule->bUseLocalSpace && !bInWorldSpace)
575     Обновляет Transform операцией *= с LocalToWorld
577   Иначе
577     Если (LODLevel->RequiredModule->bUseLocalSpace && bInWorldSpace)
579       Обновляет Transform операцией *= с OwnerRotation
580       Обновляет Transform операцией *= с LocalToWorld.InverseFast()
582     Иначе
582       Если (!bInWorldSpace)
584         Обновляет Transform операцией *= с OwnerRotation
588   Вызывает Transform.SetOrigin(LocalToWorldOrigin)
590   Объявляет — TArray<FVector> OuterVerts;
591   Объявляет — TArray<FVector> InnerVerts;
593   Объявляет — FPrimitiveDrawInterface* PDI = Context.PDI;
596   Вызывает DrawWireCone(PDI, InnerVerts, Transform, ConeRadius, ConeMinAngle, ConeSides, ModuleEditorColor, SDPG_World)
597   Вызывает DrawWireCone(PDI, OuterVerts, Transform, ConeRadius, ConeMaxAngle, ConeSides, ModuleEditorColor, SDPG_World)
600   Цикл — for (int32 i = 0; i < ConeSides; ++i)
602     Вызывает PDI->DrawLine( OuterVerts[i], InnerVerts[i], ModuleEditorColor, SDPG_World )
```

<a id="sym-1342901"></a>

## FParticlePerfStats::bCSVStatsEnabled

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 31 · prototype

```
TAtomic<bool> FParticlePerfStats::bCSVStatsEnabled(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1342902"></a>

## FParticlePerfStats::bStatsEnabled

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 32 · prototype

```
TAtomic<bool> FParticlePerfStats::bStatsEnabled(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1342903"></a>

## __anon952bc47e0102

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 72 · function

```
__anon952bc47e0102(IConsoleVariable* CVar)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — []
73 Вызывает check(CVar)
74 Вызывает FParticlePerfStats::SetStatsEnabled(CVar->GetBool())
```

<a id="sym-1342904"></a>

## __anon952bc47e0202

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 96 · function

```
__anon952bc47e0202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 96–127

```
95 Захват лямбды — []
97 Если (Args.Num() < 1)
99   Завершает вызов без значения
102 Объявляет — const int32 NumFrames = FCString::Atoi(*Args[0]);
103 Если (NumFrames <= 0)
105   Завершает вызов без значения
108 Объявляет — bool bGatherWorldStats = false;
109 Объявляет — bool bGatherSystemStats = true;
110 Объявляет — bool bGatherComponentStats = false;
112 Если (Args.Num() > 1)
114   Записывает в bGatherWorldStats значение FCString::Atoi(*Args[1]) != 0
116 Если (Args.Num() > 2)
118   Записывает в bGatherSystemStats значение FCString::Atoi(*Args[2]) != 0
120 Если (Args.Num() > 3)
122   Записывает в bGatherComponentStats значение FCString::Atoi(*Args[3]) != 0
125 Объявляет — FParticlePerfStatsListenerPtr NewTimedTest = MakeShared<FParticlePerfStatsListener_TimedTest, ESPMode::ThreadSafe>(NumFrames, bGatherWorldStats, bGatherSystemStats, bGatherComponentStats);
126 Вызывает FParticlePerfStatsManager::AddListener(NewTimedTest)
```

<a id="sym-1342905"></a>

## FParticlePerfStatsManager::AddListener

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 131 · function

```
void FParticlePerfStatsManager::AddListener(FParticlePerfStatsListenerPtr Listener,bool bReset)
```

AST · строки 131–157

```
133 Если (bReset)
135   Вызывает Reset()
138 Если (FParticlePerfStats::GetStatsEnabled())
140   Вызывает Listeners.Add(Listener)
141   Вызывает Listener->Begin()
144   Если (Listener->NeedsWorldStats())
146     Вызывает FParticlePerfStats::AddWorldStatReader()
148   Если (Listener->NeedsSystemStats() || Listener->NeedsMemoryStats())
150     Вызывает FParticlePerfStats::AddSystemStatReader()
152   Если (Listener->NeedsComponentStats())
154     Вызывает FParticlePerfStats::AddComponentStatReader()
```

<a id="sym-1342906"></a>

## FParticlePerfStatsManager::RemoveListener

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 159 · function

```
void FParticlePerfStatsManager::RemoveListener(FParticlePerfStatsListener * Listener)
```

AST · строки 159–162

```
161 Вызывает RemoveListener(Listener->AsShared())
```

<a id="sym-1342907"></a>

## FParticlePerfStatsManager::RemoveListener

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 164 · function

```
void FParticlePerfStatsManager::RemoveListener(FParticlePerfStatsListenerPtr Listener)
```

AST · строки 164–191

```
167 Вызывает ENQUEUE_RENDER_COMMAND(FRemoveParticlePerfStatsListenerCmd) ( [Listener](FRHICommandListImmediate& RHICmdList)mutable { Listener.Reset(); } )
175 Вызывает Listener->End()
176 Вызывает Listeners.Remove(Listener)
179 Если (Listener->NeedsWorldStats())
181   Вызывает FParticlePerfStats::RemoveWorldStatReader()
183 Если (Listener->NeedsSystemStats() || Listener->NeedsMemoryStats())
185   Вызывает FParticlePerfStats::RemoveSystemStatReader()
187 Если (Listener->NeedsComponentStats())
189   Вызывает FParticlePerfStats::RemoveComponentStatReader()
```

<a id="sym-1342908"></a>

## FParticlePerfStatsManager::RemoveListener::__anon952bc47e0302

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 170 · function

```
FParticlePerfStatsManager::RemoveListener::__anon952bc47e0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [Listener]
171 Вызывает Listener.Reset()
```

<a id="sym-1342909"></a>

## FParticlePerfStatsManager::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 193 · function

```
void FParticlePerfStatsManager::Reset()
```

AST · строки 193–241

```
195 Вызывает FlushRenderingCommands()
198 Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::WorldToPerfStatsGuard);
199 Перебор — for (auto& WorldStatsPair : WorldToPerfStats)
201   Если (const UWorld* World = WorldStatsPair.Key.GetEvenIfUnreachable())
203     Записывает в World->ParticlePerfStats значение nullptr
206 Вызывает WorldToPerfStats.Empty()
209 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
211   Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::SystemToPerfStatsGuard);
212   Перебор — for (auto& SystemStatsPair : SystemToPerfStats)
214     Если (const UFXSystemAsset* System = SystemStatsPair.Key.GetEvenIfUnreachable())
216       Записывает в System->ParticlePerfStats значение nullptr
219   Вызывает SystemToPerfStats.Empty()
223 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
225   Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::ComponentToPerfStatsGuard);
226   Цикл — for (TObjectIterator<UFXSystemComponent> CompIt; CompIt; ++CompIt)
228     Записывает в CompIt->ParticlePerfStats значение nullptr
229     Вызывает CompIt->MarkRenderStateDirty()
231   Вызывает ComponentToPerfStats.Empty()
233   Ветка препроцессора — #else
235     Цикл — for (TObjectIterator<UFXSystemComponent> CompIt; CompIt; ++CompIt)
237       Вызывает CompIt->MarkRenderStateDirty()
```

<a id="sym-1342910"></a>

## FParticlePerfStatsManager::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 243 · function

```
void FParticlePerfStatsManager::Tick()
```

AST · строки 243–439

```
245 Если (FParticlePerfStats::ShouldGatherStats())
247   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleStats_TickGT)
249   Вызывает check(Listeners.Num() > 0)
251   Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
253     Если (GParticlePerfStatsMemoryMode != 0 && Listeners.ContainsByPredicate([](const FParticlePerfStatsListenerPtr& Listener) { return Listener->NeedsMemoryStats();}))
255       Вызывает checkSlow(FParticlePerfStats::GetGatherSystemStats() && FParticlePerfStats::GetStatsEnabled())
256       Объявляет — const bool bIncludeAssetSize = GParticlePerfStatsMemoryMode > 1;
257       Объявляет — const bool bComponentUseResourceSize = GParticlePerfStatsMemoryMode == 3;
260       Если (bIncludeAssetSize)
262         Цикл — for (TObjectIterator<UFXSystemAsset> It; It; ++It)
264           Объявляет — UFXSystemAsset* FXAsset = *It;
265           Если (!IsValid(FXAsset) || FXAsset->IsUnreachable() || FXAsset->HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
267             Переходит к следующей итерации — continue;
270           Объявляет — FParticlePerfStats* Stats = FParticlePerfStatsManager::GetSystemPerfStats(FXAsset);
271           Если (!Stats->MemoryKB_Asset.IsSet())
273             Объявляет — FResourceSizeEx ResSize = FResourceSizeEx(EResourceSizeMode::EstimatedTotal);
274             Вызывает FXAsset->GetResourceSizeEx(ResSize)
275             Записывает в Stats->MemoryKB_Asset значение ResSize.GetTotalMemoryBytes()
281       Цикл — for (TObjectIterator<UFXSystemComponent> It; It; ++It)
283         Объявляет — UFXSystemComponent* FXComponent = *It;
284         Объявляет — UFXSystemAsset* FXAsset = IsValid(FXComponent) ? FXComponent->GetFXSystemAsset() : nullptr;
285         Если (!IsValid(FXAsset) || FXComponent->IsUnreachable() || FXComponent->HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
287           Переходит к следующей итерации — continue;
290         Объявляет — FParticlePerfStats* Stats = FParticlePerfStatsManager::GetSystemPerfStats(FXAsset);
291         Если (bComponentUseResourceSize)
293           Обновляет Stats->GetGameThreadStats().MemoryBytes операцией += с FArchiveCountMem(FXComponent).GetMax()
295           Объявляет — FResourceSizeEx CompResSize = FResourceSizeEx(EResourceSizeMode::EstimatedTotal);
296           Вызывает FXComponent->GetResourceSizeEx(CompResSize)
297           Обновляет Stats->GetGameThreadStats().MemoryBytes операцией += с CompResSize.GetTotalMemoryBytes()
299         Иначе
301           Обновляет Stats->GetGameThreadStats().MemoryBytes операцией += с FXComponent->GetApproxMemoryUsage()
308   Объявляет — TArray<FParticlePerfStatsListenerPtr, TInlineAllocator<8>> ToRemove;
309   Перебор — for (FParticlePerfStatsListenerPtr& Listener : Listeners)
311     Если (Listener.IsValid() == false || (Listener.IsUnique() && Listener->AllowOrphaned() == false) || Listener->Tick() == false)
313       Вызывает ToRemove.Add(Listener)
318   Вызывает ENQUEUE_RENDER_COMMAND(FParticlePerfStatsListenersRTTick) ( [ListenersRT=TArray<FParticlePerfStatsListenerPtr, TInlineAllocator<8>>(Listeners)](FRHICommandListImmediate& RHICmdList) { SCOPE_CYCLE_COUNTER(STAT_ParticleStats_TickRT); for (FParticlePerfStatsListenerPtr Listener : ListenersRT) { Listener->TickRT(); } //Reset current frame data { FScopeLock ScopeLock(&FParticlePerfStatsManager::WorldToPerfStatsGuard); for (auto it = WorldToPerfStats.CreateIterator(); it; ++it) { it.Value()->TickRT(); } } #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS { FScopeLock ScopeLock(&FParticlePerfStatsManager::SystemToPerfStatsGuard); for (auto it = SystemToPerfStats.CreateIterator(); it; ++it) { it.Value()->TickRT(); } } #endif #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS { FScopeLock ScopeLock(&FParticlePerfStatsManager::ComponentToPerfStatsGuard); for (auto it = ComponentToPerfStats.CreateIterator(); it; ++it) { it.Value()->TickRT(); } } #endif } )
360   Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::WorldToPerfStatsGuard);
361   Цикл — for (auto it = WorldToPerfStats.CreateIterator(); it; ++it)
363     Если (it->Key.Get())
365       Вызывает it.Value()->Tick()
367     Иначе
369       Вызывает FreeWorldStatsPool.Emplace(it.Value().Release())
370       Перебор — for (FParticlePerfStatsListenerPtr& Listener : Listeners)
372         Вызывает Listener->OnRemoveWorld(it.Key())
374       Вызывает it.RemoveCurrent()
378   Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
380     Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::SystemToPerfStatsGuard);
381     Цикл — for (auto it = SystemToPerfStats.CreateIterator(); it; ++it)
383       Если (it->Key.Get())
385         Вызывает it.Value()->Tick()
387       Иначе
389         Ветка препроцессора — #if WITH_PARTICLE_PERF_CSV_STATS
390           Вызывает it.Value()->ResetStatNames()
392         Вызывает it.Value()->MemoryKB_Asset.Reset()
393         Вызывает FreeSystemStatsPool.Emplace(it.Value().Release())
394         Перебор — for (FParticlePerfStatsListenerPtr& Listener : Listeners)
396           Вызывает Listener->OnRemoveSystem(it.Key())
398         Вызывает it.RemoveCurrent()
404   Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
406     Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::ComponentToPerfStatsGuard);
407     Цикл — for (auto it = ComponentToPerfStats.CreateIterator(); it; ++it)
409       Если (it->Key.Get())
411         Вызывает it.Value()->Tick()
413       Иначе
415         Вызывает FreeComponentStatsPool.Emplace(it.Value().Release())
416         Перебор — for (FParticlePerfStatsListenerPtr& Listener : Listeners)
418           Вызывает Listener->OnRemoveComponent(it.Key())
420         Вызывает it.RemoveCurrent()
426   Перебор — for (FParticlePerfStatsListenerPtr& Listener : ToRemove)
428     Вызывает RemoveListener(Listener)
431 Иначе
434   Цикл с условием — while (Listeners.Num())
436     Вызывает RemoveListener(Listeners.Last())
```

<a id="sym-1342911"></a>

## FParticlePerfStatsManager::Tick::__anon952bc47e0402

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 253 · function

```
FParticlePerfStatsManager::Tick::__anon952bc47e0402(const FParticlePerfStatsListenerPtr& Listener)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает Listener->NeedsMemoryStats()
```

<a id="sym-1342912"></a>

## FParticlePerfStatsManager::Tick::__anon952bc47e0502

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 321 · function

```
FParticlePerfStatsManager::Tick::__anon952bc47e0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 321–355

```
320 Захват лямбды — [ListenersRT=TArray<FParticlePerfStatsListenerPtr, TInlineAllocator<8>>(Listeners)]
322 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleStats_TickRT)
323 Перебор — for (FParticlePerfStatsListenerPtr Listener : ListenersRT)
325   Вызывает Listener->TickRT()
330 Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::WorldToPerfStatsGuard);
331 Цикл — for (auto it = WorldToPerfStats.CreateIterator(); it; ++it)
333   Вызывает it.Value()->TickRT()
336 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
338   Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::SystemToPerfStatsGuard);
339   Цикл — for (auto it = SystemToPerfStats.CreateIterator(); it; ++it)
341     Вызывает it.Value()->TickRT()
346 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
348   Объявляет — FScopeLock ScopeLock(&FParticlePerfStatsManager::ComponentToPerfStatsGuard);
349   Цикл — for (auto it = ComponentToPerfStats.CreateIterator(); it; ++it)
351     Вызывает it.Value()->TickRT()
```

<a id="sym-1342913"></a>

## FParticlePerfStats::PopulateStatNames

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 442 · function

```
void FParticlePerfStats::PopulateStatNames(const FName InName)
```

AST · строки 442–460

```
444 Если (CSVStat_Total == NAME_None)
446   Объявляет — const FString StatName = InName.ToString();
447   Записывает в CSVStat_Total значение FName(*FString::Printf(TEXT("Total/%s"), *StatName), 0, false)
448   Записывает в CSVStat_GTOnly значение FName(*FString::Printf(TEXT("GTOnly/%s"), *StatName), 0, false)
449   Записывает в CSVStat_InstAvgGT значение FName(*FString::Printf(TEXT("InstAvgGT/%s"), *StatName), 0, false)
450   Записывает в CSVStat_RT значение FName(*FString::Printf(TEXT("RT/%s"), *StatName), 0, false)
451   Записывает в CSVStat_InstAvgRT значение FName(*FString::Printf(TEXT("InstAvgRT/%s"), *StatName), 0, false)
452   Записывает в CSVStat_GPU значение FName(*FString::Printf(TEXT("GPU/%s"), *StatName), 0, false)
453   Записывает в CSVStat_InstAvgGPU значение FName(*FString::Printf(TEXT("InstAvgGPU/%s"), *StatName), 0, false)
454   Записывает в CSVStat_Count значение FName(*FString::Printf(TEXT("Count/%s"), *StatName), 0, false)
455   Записывает в CSVStat_Activation значение FName(*FString::Printf(TEXT("Activation/%s"), *StatName), 0, false)
456   Записывает в CSVStat_Waits значение FName(*FString::Printf(TEXT("Waits/%s"), *StatName), 0, false)
457   Записывает в CSVStat_Culled значение FName(*FString::Printf(TEXT("Culled/%s"), *StatName), 0, false)
458   Записывает в CSVStat_MemoryKB значение FName(*FString::Printf(TEXT("MemoryKB/%s"), *StatName), 0, false)
```

<a id="sym-1342914"></a>

## FParticlePerfStats::ResetStatNames

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 462 · function

```
void FParticlePerfStats::ResetStatNames()
```

AST · строки 462–476

```
464 Записывает в CSVStat_Total значение NAME_None
465 Записывает в CSVStat_GTOnly значение NAME_None
466 Записывает в CSVStat_InstAvgGT значение NAME_None
467 Записывает в CSVStat_RT значение NAME_None
468 Записывает в CSVStat_InstAvgRT значение NAME_None
469 Записывает в CSVStat_GPU значение NAME_None
470 Записывает в CSVStat_InstAvgGPU значение NAME_None
471 Записывает в CSVStat_Count значение NAME_None
472 Записывает в CSVStat_Activation значение NAME_None
473 Записывает в CSVStat_Waits значение NAME_None
474 Записывает в CSVStat_Culled значение NAME_None
475 Записывает в CSVStat_MemoryKB значение NAME_None
```

<a id="sym-1342915"></a>

## FParticlePerfStatsManager::GetWorldPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 479 · function

```
FParticlePerfStats * FParticlePerfStatsManager::GetWorldPerfStats(const UWorld * World)
```

AST · строки 479–506

```
481 Вызывает checkSlow(World && FParticlePerfStats::GetGatherWorldStats() && FParticlePerfStats::GetStatsEnabled())
483 Если (World->ParticlePerfStats == nullptr)
485   Объявляет — FScopeLock ScopeLock(&WorldToPerfStatsGuard);
486   Объявляет — TUniquePtr<FParticlePerfStats>& PerfStats = WorldToPerfStats.FindOrAdd(World);
487   Если (PerfStats == nullptr)
489     Если (FreeWorldStatsPool.Num())
491       Записывает в PerfStats значение FreeWorldStatsPool.Pop()
493     Иначе
495       Вызывает PerfStats.Reset(new FParticlePerfStats())
498   Записывает в World->ParticlePerfStats значение PerfStats.Get()
500   Перебор — for (auto& Listener : Listeners)
502     Вызывает Listener->OnAddWorld(World)
505 Возвращает World->ParticlePerfStats
```

<a id="sym-1342916"></a>

## FParticlePerfStatsManager::GetSystemPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 508 · function

```
FParticlePerfStats * FParticlePerfStatsManager::GetSystemPerfStats(const UFXSystemAsset * FXAsset)
```

AST · строки 508–542

```
510 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
511   Вызывает checkSlow(FXAsset && FParticlePerfStats::GetGatherSystemStats() && FParticlePerfStats::GetStatsEnabled())
512   Если (FXAsset->ParticlePerfStats == nullptr)
514     Объявляет — FScopeLock ScopeLock(&SystemToPerfStatsGuard);
515     Объявляет — TUniquePtr<FParticlePerfStats>& PerfStats = SystemToPerfStats.FindOrAdd(FXAsset);
516     Если (PerfStats == nullptr)
518       Если (FreeSystemStatsPool.Num())
520         Записывает в PerfStats значение FreeSystemStatsPool.Pop()
522       Иначе
524         Вызывает PerfStats.Reset(new FParticlePerfStats())
528     Записывает в FXAsset->ParticlePerfStats значение PerfStats.Get()
529     Ветка препроцессора — #if WITH_PARTICLE_PERF_CSV_STATS
530       Вызывает FXAsset->ParticlePerfStats->PopulateStatNames(FXAsset->GetFName())
533     Перебор — for (auto& Listener : Listeners)
535       Вызывает Listener->OnAddSystem(FXAsset)
538   Возвращает FXAsset->ParticlePerfStats
539   Ветка препроцессора — #else
540     Возвращает nullptr
```

<a id="sym-1342917"></a>

## FParticlePerfStatsManager::GetComponentPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 544 · function

```
FParticlePerfStats * FParticlePerfStatsManager::GetComponentPerfStats(const UFXSystemComponent * FXComponent)
```

AST · строки 544–575

```
546 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
547   Вызывает checkSlow(FXComponent && FParticlePerfStats::GetGatherComponentStats() && FParticlePerfStats::GetStatsEnabled())
548   Если (FXComponent->ParticlePerfStats == nullptr)
550     Объявляет — FScopeLock ScopeLock(&ComponentToPerfStatsGuard);
551     Объявляет — TUniquePtr<FParticlePerfStats>& PerfStats = ComponentToPerfStats.FindOrAdd(FXComponent);
552     Если (PerfStats == nullptr)
554       Если (FreeComponentStatsPool.Num())
556         Записывает в PerfStats значение FreeComponentStatsPool.Pop()
558       Иначе
560         Вызывает PerfStats.Reset(new FParticlePerfStats())
564     Записывает в FXComponent->ParticlePerfStats значение PerfStats.Get()
566     Перебор — for (auto& Listener : Listeners)
568       Вызывает Listener->OnAddComponent(FXComponent)
571   Возвращает FXComponent->ParticlePerfStats
572   Ветка препроцессора — #else
573     Возвращает nullptr
```

<a id="sym-1342918"></a>

## FParticlePerfStatsManager::TogglePerfStatsRender

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 577 · function

```
void FParticlePerfStatsManager::TogglePerfStatsRender(UWorld * World)
```

AST · строки 577–594

```
579 Ветка препроцессора — #if ENABLE_PARTICLE_PERF_STATS_RENDER
580   Если (auto* Found = DebugRenderListenerUsers.Find(World))
583     Вызывает RemoveListener(*Found)
584     Вызывает DebugRenderListenerUsers.Remove(World)
586   Иначе
589     Объявляет — TSharedPtr<FParticlePerfStatsListener_DebugRender, ESPMode::ThreadSafe> NewListener = MakeShared<FParticlePerfStatsListener_DebugRender, ESPMode::ThreadSafe>();
590     Записывает в DebugRenderListenerUsers.Add(World) значение NewListener
591     Вызывает AddListener(NewListener)
```

<a id="sym-1342919"></a>

## FParticlePerfStatsManager::RenderStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 596 · function

```
int32 FParticlePerfStatsManager::RenderStats(class UWorld * World,class FViewport * Viewport,class FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 596–606

```
598 Ветка препроцессора — #if ENABLE_PARTICLE_PERF_STATS_RENDER
600   Если (auto* DebugRenderListener = DebugRenderListenerUsers.Find(World))
602     Возвращает (*DebugRenderListener)->RenderStats(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation)
605 Возвращает Y
```

<a id="sym-1342920"></a>

## FParticlePerfStatsManager::OnStartup

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 608 · function

```
void FParticlePerfStatsManager::OnStartup()
```

AST · строки 608–618

```
610 Записывает в BeginFrameHandle значение FCoreDelegates::OnBeginFrame.AddStatic(Tick)
611 Ветка препроцессора — #if CSV_PROFILER_STATS && !UE_BUILD_SHIPPING
612   Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
614     Записывает в CSVStartHandle значение CSVProfiler->OnCSVProfileStart().AddStatic(FParticlePerfStatsListener_CSVProfiler::OnCSVStart)
615     Записывает в CSVEndHandle значение CSVProfiler->OnCSVProfileEnd().AddStatic(FParticlePerfStatsListener_CSVProfiler::OnCSVEnd)
```

<a id="sym-1342921"></a>

## FParticlePerfStatsManager::OnShutdown

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 620 · function

```
void FParticlePerfStatsManager::OnShutdown()
```

AST · строки 620–630

```
622 Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameHandle)
623 Ветка препроцессора — #if CSV_PROFILER_STATS && !UE_BUILD_SHIPPING
624   Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
626     Вызывает CSVProfiler->OnCSVProfileStart().Remove(CSVStartHandle)
627     Вызывает CSVProfiler->OnCSVProfileEnd().Remove(CSVEndHandle)
```

<a id="sym-1342922"></a>

## FParticlePerfStats::GetWorldPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 634 · function

```
FParticlePerfStats * FParticlePerfStats::GetWorldPerfStats(const UWorld * World)
```

Возвращает результат FParticlePerfStatsManager::GetWorldPerfStats с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает FParticlePerfStatsManager::GetWorldPerfStats(World)
```

<a id="sym-1342923"></a>

## FParticlePerfStats::GetSystemPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 639 · function

```
FParticlePerfStats * FParticlePerfStats::GetSystemPerfStats(const UFXSystemAsset * FXAsset)
```

Возвращает результат FParticlePerfStatsManager::GetSystemPerfStats с аргументами FXAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает FParticlePerfStatsManager::GetSystemPerfStats(FXAsset)
```

<a id="sym-1342924"></a>

## FParticlePerfStats::GetComponentPerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 644 · function

```
FParticlePerfStats * FParticlePerfStats::GetComponentPerfStats(const UFXSystemComponent * FXComponent)
```

Возвращает результат FParticlePerfStatsManager::GetComponentPerfStats с аргументами FXComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает FParticlePerfStatsManager::GetComponentPerfStats(FXComponent)
```

<a id="sym-1342925"></a>

## FParticlePerfStats::ResetGT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 649 · function

```
void FParticlePerfStats::ResetGT()
```

AST · строки 649–653

```
651 Вызывает check(IsInGameThread())
652 Вызывает GetGameThreadStats().Reset()
```

<a id="sym-1342926"></a>

## FParticlePerfStats::ResetRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 655 · function

```
void FParticlePerfStats::ResetRT()
```

AST · строки 655–660

```
657 Вызывает check(IsInActualRenderingThread())
658 Вызывает GetRenderThreadStats().Reset()
659 Вызывает GetGPUStats().Reset()
```

<a id="sym-1342927"></a>

## FParticlePerfStats::FParticlePerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 662 · function

```
FParticlePerfStats::FParticlePerfStats()
```

AST · строки 662–664

```
663 Пустое тело функции.
```

<a id="sym-1342928"></a>

## FParticlePerfStats::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 666 · function

```
void FParticlePerfStats::Reset(bool bSyncWithRT)
```

AST · строки 666–687

```
668 Вызывает check(IsInGameThread())
670 Вызывает ResetGT()
672 Если (bSyncWithRT)
674   Вызывает FlushRenderingCommands()
675   Вызывает ResetRT()
677 Иначе
679   Вызывает ENQUEUE_RENDER_COMMAND(FResetParticlePerfStats) ( [&](FRHICommandListImmediate& RHICmdList) { ResetRT(); } )
```

<a id="sym-1342929"></a>

## FParticlePerfStats::Reset::__anon952bc47e0602

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 682 · function

```
FParticlePerfStats::Reset::__anon952bc47e0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 682–684

```
681 Захват лямбды — [&]
683 Вызывает ResetRT()
```

<a id="sym-1342930"></a>

## FParticlePerfStats::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 689 · function

```
void FParticlePerfStats::Tick()
```

AST · строки 689–693

```
691 Вызывает check(IsInGameThread())
692 Вызывает GetGameThreadStats().Reset()
```

<a id="sym-1342931"></a>

## FParticlePerfStats::TickRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 695 · function

```
void FParticlePerfStats::TickRT()
```

AST · строки 695–700

```
697 Вызывает check(IsInRenderingThread())
698 Вызывает GetRenderThreadStats().Reset()
699 Вызывает GetGPUStats().Reset()
```

<a id="sym-1342932"></a>

## FAccumulatedParticlePerfStats_GT::FAccumulatedParticlePerfStats_GT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 704 · function

```
FAccumulatedParticlePerfStats_GT::FAccumulatedParticlePerfStats_GT()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает Reset()
```

<a id="sym-1342933"></a>

## FAccumulatedParticlePerfStats_GT::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 709 · function

```
void FAccumulatedParticlePerfStats_GT::Reset()
```

AST · строки 709–716

```
711 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerFrameTotalCycles)
712 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerInstanceCycles)
714 Записывает в NumFrames значение 0
715 Вызывает AccumulatedStats.Reset()
```

<a id="sym-1342934"></a>

## FAccumulatedParticlePerfStats_GT::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 718 · function

```
void FAccumulatedParticlePerfStats_GT::Tick(FParticlePerfStats & Stats)
```

AST · строки 718–733

```
720 Объявляет — FParticlePerfStats_GT& GTStats = Stats.GetGameThreadStats();
721 Если (GTStats.NumInstances > 0)
723   Операция — ++NumFrames
724   Обновляет AccumulatedStats.NumInstances операцией += с GTStats.NumInstances
725   Обновляет AccumulatedStats.TickGameThreadCycles операцией += с GTStats.TickGameThreadCycles
726   Обновляет AccumulatedStats.TickConcurrentCycles операцией += с GTStats.TickConcurrentCycles
727   Обновляет AccumulatedStats.FinalizeCycles операцией += с GTStats.FinalizeCycles
728   Обновляет AccumulatedStats.EndOfFrameCycles операцией += с GTStats.EndOfFrameCycles
730   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerFrameTotalCycles, GTStats.GetTotalCycles())
731   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerInstanceCycles, GTStats.GetPerInstanceAvgCycles())
```

<a id="sym-1342935"></a>

## FAccumulatedParticlePerfStats_RT::FAccumulatedParticlePerfStats_RT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 737 · function

```
FAccumulatedParticlePerfStats_RT::FAccumulatedParticlePerfStats_RT()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает Reset()
```

<a id="sym-1342936"></a>

## FAccumulatedParticlePerfStats_RT::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 742 · function

```
void FAccumulatedParticlePerfStats_RT::Reset()
```

AST · строки 742–749

```
744 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerFrameTotalCycles)
745 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerInstanceCycles)
747 Записывает в NumFrames значение 0
748 Вызывает AccumulatedStats.Reset()
```

<a id="sym-1342937"></a>

## FAccumulatedParticlePerfStats_RT::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 751 · function

```
void FAccumulatedParticlePerfStats_RT::Tick(FParticlePerfStats & Stats)
```

AST · строки 751–764

```
753 Объявляет — FParticlePerfStats_RT& RTStats = Stats.GetRenderThreadStats();
754 Если (RTStats.NumInstances > 0)
756   Операция — ++NumFrames
757   Обновляет AccumulatedStats.NumInstances операцией += с RTStats.NumInstances
758   Обновляет AccumulatedStats.RenderUpdateCycles операцией += с RTStats.RenderUpdateCycles
759   Обновляет AccumulatedStats.GetDynamicMeshElementsCycles операцией += с RTStats.GetDynamicMeshElementsCycles
761   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerFrameTotalCycles, RTStats.GetTotalCycles())
762   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerInstanceCycles, RTStats.GetPerInstanceAvgCycles())
```

<a id="sym-1342938"></a>

## FAccumulatedParticlePerfStats_GPU::FAccumulatedParticlePerfStats_GPU

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 768 · function

```
FAccumulatedParticlePerfStats_GPU::FAccumulatedParticlePerfStats_GPU()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает Reset()
```

<a id="sym-1342939"></a>

## FAccumulatedParticlePerfStats_GPU::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 773 · function

```
void FAccumulatedParticlePerfStats_GPU::Reset()
```

AST · строки 773–780

```
775 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerFrameTotalMicroseconds)
776 Вызывает FAccumulatedParticlePerfStats::ResetMaxArray(MaxPerInstanceMicroseconds)
778 Записывает в NumFrames значение 0
779 Вызывает AccumulatedStats.Reset()
```

<a id="sym-1342940"></a>

## FAccumulatedParticlePerfStats_GPU::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 782 · function

```
void FAccumulatedParticlePerfStats_GPU::Tick(FParticlePerfStats & Stats)
```

AST · строки 782–794

```
784 Объявляет — FParticlePerfStats_GPU& GPUStats = Stats.GetGPUStats();
785 Если (GPUStats.NumInstances > 0)
787   Операция — ++NumFrames
788   Обновляет AccumulatedStats.NumInstances операцией += с GPUStats.NumInstances
789   Обновляет AccumulatedStats.TotalMicroseconds операцией += с GPUStats.TotalMicroseconds
791   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerFrameTotalMicroseconds, GPUStats.GetTotalMicroseconds())
792   Вызывает FAccumulatedParticlePerfStats::AddMax(MaxPerInstanceMicroseconds, GPUStats.GetPerInstanceAvgMicroseconds())
```

<a id="sym-1342941"></a>

## FAccumulatedParticlePerfStats::FAccumulatedParticlePerfStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 798 · function

```
FAccumulatedParticlePerfStats::FAccumulatedParticlePerfStats()
```

AST · строки 798–802

```
800 Вызывает ResetGT()
801 Вызывает ResetRT()
```

<a id="sym-1342942"></a>

## FAccumulatedParticlePerfStats::ResetGT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 804 · function

```
void FAccumulatedParticlePerfStats::ResetGT()
```

Передаёт управление GameThreadStats.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 804–807

```
806 Вызывает GameThreadStats.Reset()
```

<a id="sym-1342943"></a>

## FAccumulatedParticlePerfStats::ResetRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 809 · function

```
void FAccumulatedParticlePerfStats::ResetRT()
```

AST · строки 809–813

```
811 Вызывает RenderThreadStats.Reset()
812 Вызывает GPUStats.Reset()
```

<a id="sym-1342944"></a>

## FAccumulatedParticlePerfStats::Reset

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 815 · function

```
void FAccumulatedParticlePerfStats::Reset(bool bSyncWithRT)
```

AST · строки 815–835

```
817 Вызывает ResetGT()
819 Если (bSyncWithRT)
821   Вызывает FlushRenderingCommands()
822   Вызывает ResetRT()
824 Иначе
827   Вызывает ENQUEUE_RENDER_COMMAND(FResetAccumulatedParticlePerfMaxRT) ( [&](FRHICommandListImmediate& RHICmdList) { ResetRT(); } )
```

<a id="sym-1342945"></a>

## FAccumulatedParticlePerfStats::Reset::__anon952bc47e0702

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 830 · function

```
FAccumulatedParticlePerfStats::Reset::__anon952bc47e0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [&]
831 Вызывает ResetRT()
```

<a id="sym-1342946"></a>

## FAccumulatedParticlePerfStats::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 837 · function

```
void FAccumulatedParticlePerfStats::Tick(FParticlePerfStats & Stats)
```

AST · строки 837–841

```
839 Вызывает check(IsInGameThread())
840 Вызывает GameThreadStats.Tick(Stats)
```

<a id="sym-1342947"></a>

## FAccumulatedParticlePerfStats::TickRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 843 · function

```
void FAccumulatedParticlePerfStats::TickRT(FParticlePerfStats & Stats)
```

AST · строки 843–848

```
845 Вызывает check(IsInRenderingThread())
846 Вызывает RenderThreadStats.Tick(Stats)
847 Вызывает GPUStats.Tick(Stats)
```

<a id="sym-1342948"></a>

## FAccumulatedParticlePerfStats::AddMax

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 850 · function

```
void FAccumulatedParticlePerfStats::AddMax(TArray<uint64,TInlineAllocator<ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES>> & MaxArray,int64 NewValue)
```

AST · строки 850–859

```
852 Объявляет — int32 InsertIndex;
853 Записывает в InsertIndex значение MaxArray.IndexOfByPredicate([&](uint32 v) {return NewValue > v; })
854 Если (InsertIndex != INDEX_NONE)
856   Вызывает MaxArray.Pop(EAllowShrinking::No)
857   Вызывает MaxArray.Insert(NewValue, InsertIndex)
```

<a id="sym-1342949"></a>

## FAccumulatedParticlePerfStats::AddMax::__anon952bc47e0802

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 853 · function

```
FAccumulatedParticlePerfStats::AddMax::__anon952bc47e0802(uint32 v)
```

Лямбда AST · строки 853–853

```
853 Захват лямбды — [&]
853 Возвращает NewValue > v
```

<a id="sym-1342950"></a>

## FAccumulatedParticlePerfStats::ResetMaxArray

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 861 · function

```
void FAccumulatedParticlePerfStats::ResetMaxArray(TArray<uint64,TInlineAllocator<ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES>> & MaxArray)
```

AST · строки 861–868

```
863 Вызывает MaxArray.SetNumUninitialized(ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES)
864 Цикл — for (int32 i = 0; i < ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES; ++i)
866   Записывает в MaxArray[i] значение 0
```

<a id="sym-1342951"></a>

## FParticlePerfStatsListener_GatherAll::Begin

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 872 · function

```
void FParticlePerfStatsListener_GatherAll::Begin()
```

AST · строки 872–901

```
875 Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
877 Вызывает FParticlePerfStatsManager::ForAllWorldStats( [&](TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats) { AccumulatedWorldStats.Add(WeakWorld) = MakeUnique<FAccumulatedParticlePerfStats>(); } )
884 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
885   Вызывает FParticlePerfStatsManager::ForAllSystemStats( [&](TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats) { AccumulatedSystemStats.Add(WeakSystem) = MakeUnique<FAccumulatedParticlePerfStats>(); } )
893 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
894   Вызывает FParticlePerfStatsManager::ForAllComponentStats( [&](TWeakObjectPtr<const UFXSystemComponent>& WeakComponent, TUniquePtr<FParticlePerfStats>& Stats) { AccumulatedComponentStats.Add(WeakComponent) = MakeUnique<FAccumulatedParticlePerfStats>(); } )
```

<a id="sym-1342952"></a>

## FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0902

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 879 · function

```
FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0902(TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [&]
880 Записывает в AccumulatedWorldStats.Add(WeakWorld) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342953"></a>

## FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0a02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 887 · function

```
FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0a02(TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [&]
888 Записывает в AccumulatedSystemStats.Add(WeakSystem) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342954"></a>

## FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0b02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 896 · function

```
FParticlePerfStatsListener_GatherAll::Begin::__anon952bc47e0b02(TWeakObjectPtr<const UFXSystemComponent>& WeakComponent, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 896–898

```
895 Захват лямбды — [&]
897 Записывает в AccumulatedComponentStats.Add(WeakComponent) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342955"></a>

## FParticlePerfStatsListener_GatherAll::End

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 903 · function

```
void FParticlePerfStatsListener_GatherAll::End()
```

AST · строки 903–913

```
905 Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
906 Вызывает AccumulatedWorldStats.Empty()
907 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
908   Вызывает AccumulatedSystemStats.Empty()
910 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
911   Вызывает AccumulatedComponentStats.Empty()
```

<a id="sym-1342956"></a>

## FParticlePerfStatsListener_GatherAll::TickStats_Internal

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 916 · function

```
void FParticlePerfStatsListener_GatherAll::TickStats_Internal(TMap<TWeakObjectPtr<T>,TUniquePtr<FAccumulatedParticlePerfStats>> & StatsMap,TFunc Func)
```

AST · строки 916–939

```
918 Объявляет — TArray<TWeakObjectPtr<T>, TInlineAllocator<8>> ToRemove;
919 Перебор — for (TPair<TWeakObjectPtr<T>, TUniquePtr<FAccumulatedParticlePerfStats>>& Pair : StatsMap)
921   Если (T* Key = Pair.Key.Get())
923     Объявляет — FAccumulatedParticlePerfStats& Stats = *Pair.Value;
925     Если (FParticlePerfStats* CurrentFrameStats = Key->ParticlePerfStats)
927       Вызывает Func(Stats, *CurrentFrameStats)
930   Иначе
932     Вызывает ToRemove.Add(Pair.Key)
935 Перебор — for (TWeakObjectPtr<T>& Item : ToRemove)
937   Вызывает StatsMap.Remove(Item)
```

<a id="sym-1342957"></a>

## FParticlePerfStatsListener_GatherAll::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 941 · function

```
bool FParticlePerfStatsListener_GatherAll::Tick()
```

AST · строки 941–958

```
943 Объявляет — auto TickFunc = [](FAccumulatedParticlePerfStats& Stats, FParticlePerfStats& FrameStats) { Stats.Tick(FrameStats); };
948 Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
949 Вызывает TickStats_Internal(AccumulatedWorldStats, TickFunc)
950 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
951   Вызывает TickStats_Internal(AccumulatedSystemStats, TickFunc)
953 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
954   Вызывает TickStats_Internal(AccumulatedComponentStats, TickFunc)
957 Возвращает true
```

<a id="sym-1342958"></a>

## FParticlePerfStatsListener_GatherAll::Tick::__anon952bc47e0c02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 944 · function

```
FParticlePerfStatsListener_GatherAll::Tick::__anon952bc47e0c02(FAccumulatedParticlePerfStats& Stats, FParticlePerfStats& FrameStats)
```

Лямбда AST · строки 944–946

```
943 Захват лямбды — []
945 Вызывает Stats.Tick(FrameStats)
```

<a id="sym-1342959"></a>

## FParticlePerfStatsListener_GatherAll::TickRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 960 · function

```
void FParticlePerfStatsListener_GatherAll::TickRT()
```

AST · строки 960–975

```
962 Объявляет — auto TickFunc = [](FAccumulatedParticlePerfStats& Stats, FParticlePerfStats& FrameStats) { Stats.TickRT(FrameStats); };
967 Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
968 Вызывает TickStats_Internal(AccumulatedWorldStats, TickFunc)
969 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
970   Вызывает TickStats_Internal(AccumulatedSystemStats, TickFunc)
972 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
973   Вызывает TickStats_Internal(AccumulatedComponentStats, TickFunc)
```

<a id="sym-1342960"></a>

## FParticlePerfStatsListener_GatherAll::TickRT::__anon952bc47e0d02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 963 · function

```
FParticlePerfStatsListener_GatherAll::TickRT::__anon952bc47e0d02(FAccumulatedParticlePerfStats& Stats, FParticlePerfStats& FrameStats)
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — []
964 Вызывает Stats.TickRT(FrameStats)
```

<a id="sym-1342961"></a>

## FParticlePerfStatsListener_GatherAll::OnAddWorld

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 977 · function

```
void FParticlePerfStatsListener_GatherAll::OnAddWorld(const TWeakObjectPtr<const UWorld> & NewWorld)
```

AST · строки 977–984

```
979 Если (bGatherWorldStats)
981   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
982   Записывает в AccumulatedWorldStats.Add(NewWorld) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342962"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveWorld

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 986 · function

```
void FParticlePerfStatsListener_GatherAll::OnRemoveWorld(const TWeakObjectPtr<const UWorld> & World)
```

AST · строки 986–993

```
988 Если (bGatherWorldStats)
990   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
991   Вызывает AccumulatedWorldStats.Remove(World)
```

<a id="sym-1342963"></a>

## FParticlePerfStatsListener_GatherAll::OnAddSystem

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 996 · function

```
void FParticlePerfStatsListener_GatherAll::OnAddSystem(const TWeakObjectPtr<const UFXSystemAsset> & NewSystem)
```

AST · строки 996–1003

```
998 Если (bGatherSystemStats)
1000   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
1001   Записывает в AccumulatedSystemStats.Add(NewSystem) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342964"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveSystem

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1005 · function

```
void FParticlePerfStatsListener_GatherAll::OnRemoveSystem(const TWeakObjectPtr<const UFXSystemAsset> & System)
```

AST · строки 1005–1012

```
1007 Если (bGatherSystemStats)
1009   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
1010   Вызывает AccumulatedSystemStats.Remove(System)
```

<a id="sym-1342965"></a>

## FParticlePerfStatsListener_GatherAll::OnAddComponent

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1016 · function

```
void FParticlePerfStatsListener_GatherAll::OnAddComponent(const TWeakObjectPtr<const UFXSystemComponent> & NewComponent)
```

AST · строки 1016–1023

```
1018 Если (bGatherComponentStats)
1020   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
1021   Записывает в AccumulatedComponentStats.Add(NewComponent) значение MakeUnique<FAccumulatedParticlePerfStats>()
```

<a id="sym-1342966"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveComponent

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1025 · function

```
void FParticlePerfStatsListener_GatherAll::OnRemoveComponent(const TWeakObjectPtr<const UFXSystemComponent> & Component)
```

AST · строки 1025–1032

```
1027 Если (bGatherComponentStats)
1029   Объявляет — FScopeLock Lock(&AccumulatedStatsGuard);
1030   Вызывает AccumulatedComponentStats.Remove(Component)
```

<a id="sym-1342967"></a>

## FParticlePerfStatsListener_GatherAll::DumpStatsToDevice

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1035 · function

```
void FParticlePerfStatsListener_GatherAll::DumpStatsToDevice(FOutputDevice & Ar)
```

AST · строки 1035–1140

```
1037 Вызывает FlushRenderingCommands()
1039 Объявляет — FString tempString;
1041 Вызывает Ar.Logf(TEXT(",**** Particle Performance Stats"))
1042 Вызывает Ar.Logf(TEXT(",Name,Average PerFrame GameThread,Average PerInstance GameThread,Average PerFrame RenderThread,Average PerInstance RenderThread,NumFrames,Total Instances,Total Tick GameThread,Total Tick Concurrent,Total Finalize,Total End Of Frame,Total Render Update,Total Get Dynamic Mesh Elements,Max PerFrame GameThread,Max Range PerFrame GameThread,Max PerFrame RenderThread,Max Range PerFrame RenderThread"))
1044 Объявляет — auto WriteStats = [&tempString](FOutputDevice& Ar, const FString& Name, FAccumulatedParticlePerfStats* PerfStats) { if(PerfStats == nullptr) { return; } const FAccumulatedParticlePerfStats_GT& GTStats = PerfStats->GetGameThreadStats(); const FAccumulatedParticlePerfStats_RT& RTStats = PerfStats->GetRenderThreadStats(); if ((GTStats.NumFrames == 0 && RTStats.NumFrames == 0) || (GTStats.AccumulatedStats.NumInstances == 0 && RTStats.AccumulatedStats.NumInstances == 0)) { return; } const uint64 TotalGameThread = GTStats.GetTotalCycles(); const uint64 TotalRenderThread = RTStats.GetTotalCycles(); const uint64 MaxPerFrameTotalGameThreadFirst = GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles[0] : 0; const uint64 MaxPerFrameTotalGameThreadLast = GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles.Last() : 0; const uint64 MaxPerFrameTotalRenderThreadFirst = RTStats.MaxPerFrameTotalCycles.Num() > 0 ? RTStats.MaxPerFrameTotalCycles[0] : 0; const uint64 MaxPerFrameTotalRenderThreadLast = RTStats.MaxPerFrameTotalCycles.Num() > 0 ? RTStats.MaxPerFrameTotalCycles.Last() : 0; //TODO: Add per instance max? tempString.Reset(); tempString.Appendf(TEXT(",%s"), *Name); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.GetPerFrameAvgCycles()) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.GetPerInstanceAvgCycles()) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.GetPerFrameAvgCycles()) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.GetPerInstanceAvgCycles()) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(GTStats.NumFrames)); tempString.Appendf(TEXT(",%u"), uint32(GTStats.AccumulatedStats.NumInstances)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickGameThreadCycles) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickConcurrentCycles) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.FinalizeCycles) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.EndOfFrameCycles) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.RenderUpdateCycles) * 1000.0)); tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.GetDynamicMeshElementsCycles) * 1000.0)); tempString.Appendf(TEXT(",%u,[ "), uint32(FPlatformTime::ToMilliseconds64(GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles[0] : 0) * 1000.0)); for (uint64 v : GTStats.MaxPerFrameTotalCycles) { tempString.Appendf(TEXT("%u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0)); } tempString.Append(TEXT("]")); tempString.Appendf(TEXT(",%u,[ "), uint32(FPlatformTime::ToMilliseconds64(RTStats.MaxPerInstanceCycles.Num() > 0 ? RTStats.MaxPerInstanceCycles[0] : 0) * 1000.0)); for (uint64 v : RTStats.MaxPerFrameTotalCycles) { tempString.Appendf(TEXT("%u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0)); } tempString.Append(TEXT("]")); Ar.Log(*tempString); };
1101 Если (bGatherWorldStats)
1103   Вызывает Ar.Logf(TEXT(",** Per World Stats"))
1104   Цикл — for (auto it = AccumulatedWorldStats.CreateIterator(); it; ++it)
1106     Если (auto* Key = it.Key().Get())
1108       Вызывает WriteStats(Ar, Key->GetFName().ToString(), it.Value().Get())
1113 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
1114   Если (bGatherSystemStats)
1116     Вызывает Ar.Logf(TEXT(",** Per System Stats"))
1117     Цикл — for (auto it = AccumulatedSystemStats.CreateIterator(); it; ++it)
1119       Если (auto* Key = it.Key().Get())
1121         Вызывает WriteStats(Ar, Key->GetFName().ToString(), it.Value().Get())
1127 Ветка препроцессора — #if WITH_PER_COMPONENT_PARTICLE_PERF_STATS
1128   Если (bGatherComponentStats)
1130     Вызывает Ar.Logf(TEXT(",** Per Component Stats"))
1131     Цикл — for (auto it = AccumulatedComponentStats.CreateIterator(); it; ++it)
1133       Если (auto* Key = it.Key().Get())
1135         Вызывает WriteStats(Ar, Key->GetFName().ToString(), it.Value().Get())
```

<a id="sym-1342968"></a>

## FParticlePerfStatsListener_GatherAll::DumpStatsToDevice::__anon952bc47e0e02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1045 · function

```
FParticlePerfStatsListener_GatherAll::DumpStatsToDevice::__anon952bc47e0e02(FOutputDevice& Ar, const FString& Name, FAccumulatedParticlePerfStats* PerfStats)
```

Лямбда AST · строки 1045–1099

```
1044 Захват лямбды — [&tempString]
1046 Если (PerfStats == nullptr)
1048   Завершает вызов без значения
1051 Объявляет — const FAccumulatedParticlePerfStats_GT& GTStats = PerfStats->GetGameThreadStats();
1052 Объявляет — const FAccumulatedParticlePerfStats_RT& RTStats = PerfStats->GetRenderThreadStats();
1054 Если ((GTStats.NumFrames == 0 && RTStats.NumFrames == 0) || (GTStats.AccumulatedStats.NumInstances == 0 && RTStats.AccumulatedStats.NumInstances == 0))
1056   Завершает вызов без значения
1059 Объявляет — const uint64 TotalGameThread = GTStats.GetTotalCycles();
1060 Объявляет — const uint64 TotalRenderThread = RTStats.GetTotalCycles();
1062 Объявляет — const uint64 MaxPerFrameTotalGameThreadFirst = GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles[0] : 0;
1063 Объявляет — const uint64 MaxPerFrameTotalGameThreadLast = GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles.Last() : 0;
1065 Объявляет — const uint64 MaxPerFrameTotalRenderThreadFirst = RTStats.MaxPerFrameTotalCycles.Num() > 0 ? RTStats.MaxPerFrameTotalCycles[0] : 0;
1066 Объявляет — const uint64 MaxPerFrameTotalRenderThreadLast = RTStats.MaxPerFrameTotalCycles.Num() > 0 ? RTStats.MaxPerFrameTotalCycles.Last() : 0;
1069 Вызывает tempString.Reset()
1070 Вызывает tempString.Appendf(TEXT(",%s"), *Name)
1071 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.GetPerFrameAvgCycles()) * 1000.0))
1072 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.GetPerInstanceAvgCycles()) * 1000.0))
1073 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.GetPerFrameAvgCycles()) * 1000.0))
1074 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.GetPerInstanceAvgCycles()) * 1000.0))
1075 Вызывает tempString.Appendf(TEXT(",%u"), uint32(GTStats.NumFrames))
1076 Вызывает tempString.Appendf(TEXT(",%u"), uint32(GTStats.AccumulatedStats.NumInstances))
1077 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickGameThreadCycles) * 1000.0))
1078 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickConcurrentCycles) * 1000.0))
1079 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.FinalizeCycles) * 1000.0))
1080 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.EndOfFrameCycles) * 1000.0))
1081 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.RenderUpdateCycles) * 1000.0))
1082 Вызывает tempString.Appendf(TEXT(",%u"), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.GetDynamicMeshElementsCycles) * 1000.0))
1084 Вызывает tempString.Appendf(TEXT(",%u,[ "), uint32(FPlatformTime::ToMilliseconds64(GTStats.MaxPerFrameTotalCycles.Num() > 0 ? GTStats.MaxPerFrameTotalCycles[0] : 0) * 1000.0))
1085 Перебор — for (uint64 v : GTStats.MaxPerFrameTotalCycles)
1087   Вызывает tempString.Appendf(TEXT("%u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0))
1089 Вызывает tempString.Append(TEXT("]"))
1091 Вызывает tempString.Appendf(TEXT(",%u,[ "), uint32(FPlatformTime::ToMilliseconds64(RTStats.MaxPerInstanceCycles.Num() > 0 ? RTStats.MaxPerInstanceCycles[0] : 0) * 1000.0))
1092 Перебор — for (uint64 v : RTStats.MaxPerFrameTotalCycles)
1094   Вызывает tempString.Appendf(TEXT("%u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0))
1096 Вызывает tempString.Append(TEXT("]"))
1098 Вызывает Ar.Log(*tempString)
```

<a id="sym-1342969"></a>

## FParticlePerfStatsListener_GatherAll::DumpStatsToFile

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1142 · function

```
void FParticlePerfStatsListener_GatherAll::DumpStatsToFile()
```

AST · строки 1142–1158

```
1144 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1145   Объявляет — const FString PathName = FPaths::ProfilingDir() + TEXT("ParticlePerf");
1146   Вызывает IFileManager::Get().MakeDirectory(*PathName)
1148   Объявляет — const FString Filename = FString::Printf(TEXT("ParticlePerf-%s.csv"), *FDateTime::Now().ToString(TEXT("%d-%H.%M.%S")));
1149   Объявляет — const FString FilePath = PathName / Filename;
1151   Если (FArchive* FileAr = IFileManager::Get().CreateDebugFileWriter(*FilePath))
1153     Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> FileArWrapper(new FOutputDeviceArchiveWrapper(FileAr));
1154     Вызывает DumpStatsToDevice(*FileArWrapper.Get())
1155     Операция — delete FileAr
```

<a id="sym-1342970"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1162 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UWorld * World)
```

AST · строки 1162–1169

```
1164 Если (TUniquePtr<FAccumulatedParticlePerfStats>* StatsPtr = AccumulatedWorldStats.Find(World))
1166   Возвращает StatsPtr->Get()
1168 Возвращает nullptr
```

<a id="sym-1342971"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1172 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemAsset * System)
```

AST · строки 1172–1179

```
1174 Если (TUniquePtr<FAccumulatedParticlePerfStats>* StatsPtr = AccumulatedSystemStats.Find(System))
1176   Возвращает StatsPtr->Get()
1178 Возвращает nullptr
```

<a id="sym-1342972"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1182 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemComponent * Component)
```

AST · строки 1182–1189

```
1184 Если (TUniquePtr<FAccumulatedParticlePerfStats>* StatsPtr = AccumulatedComponentStats.Find(Component))
1186   Возвращает StatsPtr->Get()
1188 Возвращает nullptr
```

<a id="sym-1342973"></a>

## FParticlePerfStatsListener_TimedTest::FParticlePerfStatsListener_TimedTest

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1194 · function

```
FParticlePerfStatsListener_TimedTest::FParticlePerfStatsListener_TimedTest(int32 NumFrames,bool bInGatherWorldStats,bool bInGatherSystemStats,bool bInGatherComponentStats)
```

AST · строки 1194–1199

```
1195 Инициализирует — : FParticlePerfStatsListener_GatherAll(bInGatherWorldStats, bInGatherSystemStats, bInGatherComponentStats) , FramesRemaining(NumFrames)
1197 Пустое тело функции.
```

<a id="sym-1342974"></a>

## FParticlePerfStatsListener_TimedTest::End

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1201 · function

```
void FParticlePerfStatsListener_TimedTest::End()
```

AST · строки 1201–1209

```
1204 Если (GLog != nullptr)
1206   Вызывает DumpStatsToDevice(*GLog)
1208 Вызывает DumpStatsToFile()
```

<a id="sym-1342975"></a>

## FParticlePerfStatsListener_TimedTest::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1211 · function

```
bool FParticlePerfStatsListener_TimedTest::Tick()
```

AST · строки 1211–1216

```
1213 Вызывает FParticlePerfStatsListener_GatherAll::Tick()
1215 Возвращает --FramesRemaining > 0
```

<a id="sym-1342976"></a>

## OnDetailedCSVStatsEnabledChanged

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1222 · prototype

```
void OnDetailedCSVStatsEnabledChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342977)

<a id="sym-1342977"></a>

## OnDetailedCSVStatsEnabledChanged

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1232 · function

```
void OnDetailedCSVStatsEnabledChanged(IConsoleVariable * Variable)
```

AST · строки 1232–1256

```
1234 Объявляет — const bool bDetailedCSVStats = CVarWriteDetailedCSVStats->GetBool();
1236 Вызывает FParticlePerfStats::SetCSVStatsEnabled(bDetailedCSVStats)
1238 Объявляет — FCsvProfiler* CSVProfiler = FCsvProfiler::Get();
1239 Если (CSVProfiler)
1241   Вызывает CSVProfiler->EnableCategoryByIndex(CSV_CATEGORY_INDEX(Particles), bDetailedCSVStats)
1242   Вызывает CSV_METADATA(TEXT("DetailedFXStats"), bDetailedCSVStats ? TEXT("1") : TEXT("0"))
1245 Если (bDetailedCSVStats)
1247   Если (CSVProfiler && CSVProfiler->IsCapturing())
1249     Вызывает FParticlePerfStatsListener_CSVProfiler::OnCSVStart()
1252 Иначе
1254   Вызывает FParticlePerfStatsListener_CSVProfiler::OnCSVEnd()
```

<a id="sym-1342978"></a>

## FParticlePerfStatsListener_CSVProfiler::OnCSVStart

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1259 · function

```
void FParticlePerfStatsListener_CSVProfiler::OnCSVStart()
```

AST · строки 1259–1267

```
1261 Объявляет — const bool bDetailedCSVStats = CVarWriteDetailedCSVStats->GetBool();
1262 Если (bDetailedCSVStats && CSVListener.IsValid() == false)
1264   Записывает в CSVListener значение MakeShared<FParticlePerfStatsListener_CSVProfiler, ESPMode::ThreadSafe>()
1265   Вызывает FParticlePerfStatsManager::AddListener(CSVListener)
```

<a id="sym-1342979"></a>

## FParticlePerfStatsListener_CSVProfiler::OnCSVEnd

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1269 · function

```
void FParticlePerfStatsListener_CSVProfiler::OnCSVEnd()
```

AST · строки 1269–1276

```
1271 Если (CSVListener.IsValid())
1273   Вызывает FParticlePerfStatsManager::RemoveListener(CSVListener.Get())
1274   Вызывает CSVListener.Reset()
```

<a id="sym-1342980"></a>

## FParticlePerfStatsListener_CSVProfiler::Tick

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1278 · function

```
bool FParticlePerfStatsListener_CSVProfiler::Tick()
```

AST · строки 1278–1326

```
1280 Вызывает check(FParticlePerfStats::GetCSVStatsEnabled())
1282 Вызывает FParticlePerfStatsListener_GatherAll::Tick()
1284 Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
1286   Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
1287     Вызывает FParticlePerfStatsManager::ForAllSystemStats( [&](TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats) { if (Stats->GetGameThreadStats().NumInstances > 0) { if (const UFXSystemAsset* System = WeakSystem.Get()) { const float TotalTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetTotalCycles()) * 1000.0f; const float GTTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetTotalCycles_GTOnly()) * 1000.0f; const float AvgTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetPerInstanceAvgCycles()) * 1000.0f; const int32 Count = (int32)Stats->GetGameThreadStats().NumInstances; const float Activation = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().ActivationCycles) * 1000.0f; const float Wait = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().WaitCycles) * 1000.0f; Stats->PopulateStatNames(System->GetFName()); CSVProfiler->RecordCustomStat(Stats->CSVStat_Total, CSV_CATEGORY_INDEX(Particles), TotalTime, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_GTOnly, CSV_CATEGORY_INDEX(Particles), GTTime, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgGT, CSV_CATEGORY_INDEX(Particles), AvgTime, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_Count, CSV_CATEGORY_INDEX(Particles), Count, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_Activation, CSV_CATEGORY_INDEX(Particles), Activation, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_Waits, CSV_CATEGORY_INDEX(Particles), Wait, ECsvCustomStatOp::Set); if (!Stats->CSVStat_MemoryKB.IsNone()) { const uint64 MemoryBytes = Stats->GetGameThreadStats().MemoryBytes + Stats->MemoryKB_Asset.Get(0); const int32 MemoryKB = (int32)FMath::DivideAndRoundUp(MemoryBytes, 1024ull); CSVProfiler->RecordCustomStat(Stats->CSVStat_MemoryKB, CSV_CATEGORY_INDEX(Particles), MemoryKB, ECsvCustomStatOp::Set); } } } } )
1322   Возвращает true
1325 Возвращает false
```

<a id="sym-1342981"></a>

## FParticlePerfStatsListener_CSVProfiler::Tick::__anon952bc47e0f02

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1289 · function

```
FParticlePerfStatsListener_CSVProfiler::Tick::__anon952bc47e0f02(TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 1289–1319

```
1288 Захват лямбды — [&]
1290 Если (Stats->GetGameThreadStats().NumInstances > 0)
1292   Если (const UFXSystemAsset* System = WeakSystem.Get())
1294     Объявляет — const float TotalTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetTotalCycles()) * 1000.0f;
1295     Объявляет — const float GTTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetTotalCycles_GTOnly()) * 1000.0f;
1296     Объявляет — const float AvgTime = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().GetPerInstanceAvgCycles()) * 1000.0f;
1297     Объявляет — const int32 Count = (int32)Stats->GetGameThreadStats().NumInstances;
1298     Объявляет — const float Activation = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().ActivationCycles) * 1000.0f;
1299     Объявляет — const float Wait = FPlatformTime::ToMilliseconds64(Stats->GetGameThreadStats().WaitCycles) * 1000.0f;
1301     Вызывает Stats->PopulateStatNames(System->GetFName())
1303     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_Total, CSV_CATEGORY_INDEX(Particles), TotalTime, ECsvCustomStatOp::Set)
1304     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_GTOnly, CSV_CATEGORY_INDEX(Particles), GTTime, ECsvCustomStatOp::Set)
1305     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgGT, CSV_CATEGORY_INDEX(Particles), AvgTime, ECsvCustomStatOp::Set)
1306     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_Count, CSV_CATEGORY_INDEX(Particles), Count, ECsvCustomStatOp::Set)
1308     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_Activation, CSV_CATEGORY_INDEX(Particles), Activation, ECsvCustomStatOp::Set)
1309     Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_Waits, CSV_CATEGORY_INDEX(Particles), Wait, ECsvCustomStatOp::Set)
1311     Если (!Stats->CSVStat_MemoryKB.IsNone())
1313       Объявляет — const uint64 MemoryBytes = Stats->GetGameThreadStats().MemoryBytes + Stats->MemoryKB_Asset.Get(0);
1314       Объявляет — const int32 MemoryKB = (int32)FMath::DivideAndRoundUp(MemoryBytes, 1024ull);
1315       Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_MemoryKB, CSV_CATEGORY_INDEX(Particles), MemoryKB, ECsvCustomStatOp::Set)
```

<a id="sym-1342982"></a>

## FParticlePerfStatsListener_CSVProfiler::TickRT

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1328 · function

```
void FParticlePerfStatsListener_CSVProfiler::TickRT()
```

AST · строки 1328–1355

```
1330 Вызывает FParticlePerfStatsListener_GatherAll::TickRT()
1331 Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
1333   Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
1334     Вызывает FParticlePerfStatsManager::ForAllSystemStats( [&](TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats) { if (const UFXSystemAsset* System = WeakSystem.Get()) { Stats->PopulateStatNames(System->GetFName()); const float RTTime = FPlatformTime::ToMilliseconds64(Stats->GetRenderThreadStats().GetTotalCycles()) * 1000.0f; const float RTAvgTime = FPlatformTime::ToMilliseconds64(Stats->GetRenderThreadStats().GetPerInstanceAvgCycles()) * 1000.0f; CSVProfiler->RecordCustomStat(Stats->CSVStat_RT, CSV_CATEGORY_INDEX(Particles), RTTime, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgRT, CSV_CATEGORY_INDEX(Particles), RTAvgTime, ECsvCustomStatOp::Set); const float GpuTime = float(Stats->GetGPUStats().GetTotalMicroseconds()); const float GpuAvgTime = float(Stats->GetGPUStats().GetPerInstanceAvgMicroseconds()); CSVProfiler->RecordCustomStat(Stats->CSVStat_GPU, CSV_CATEGORY_INDEX(Particles), GpuTime, ECsvCustomStatOp::Set); CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgGPU, CSV_CATEGORY_INDEX(Particles), GpuAvgTime, ECsvCustomStatOp::Set); } } )
```

<a id="sym-1342983"></a>

## FParticlePerfStatsListener_CSVProfiler::TickRT::__anon952bc47e1002

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1336 · function

```
FParticlePerfStatsListener_CSVProfiler::TickRT::__anon952bc47e1002(TWeakObjectPtr<const UFXSystemAsset>& WeakSystem, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 1336–1351

```
1335 Захват лямбды — [&]
1337 Если (const UFXSystemAsset* System = WeakSystem.Get())
1339   Вызывает Stats->PopulateStatNames(System->GetFName())
1341   Объявляет — const float RTTime = FPlatformTime::ToMilliseconds64(Stats->GetRenderThreadStats().GetTotalCycles()) * 1000.0f;
1342   Объявляет — const float RTAvgTime = FPlatformTime::ToMilliseconds64(Stats->GetRenderThreadStats().GetPerInstanceAvgCycles()) * 1000.0f;
1343   Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_RT, CSV_CATEGORY_INDEX(Particles), RTTime, ECsvCustomStatOp::Set)
1344   Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgRT, CSV_CATEGORY_INDEX(Particles), RTAvgTime, ECsvCustomStatOp::Set)
1346   Объявляет — const float GpuTime = float(Stats->GetGPUStats().GetTotalMicroseconds());
1347   Объявляет — const float GpuAvgTime = float(Stats->GetGPUStats().GetPerInstanceAvgMicroseconds());
1348   Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_GPU, CSV_CATEGORY_INDEX(Particles), GpuTime, ECsvCustomStatOp::Set)
1349   Вызывает CSVProfiler->RecordCustomStat(Stats->CSVStat_InstAvgGPU, CSV_CATEGORY_INDEX(Particles), GpuAvgTime, ECsvCustomStatOp::Set)
```

<a id="sym-1342984"></a>

## FParticlePerfStatsListener_CSVProfiler::End

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1357 · function

```
void FParticlePerfStatsListener_CSVProfiler::End()
```

AST · строки 1357–1364

```
1359 Если (GLog != nullptr)
1361   Вызывает DumpStatsToDevice(*GLog)
1363 Вызывает DumpStatsToFile()
```

<a id="sym-1342985"></a>

## FParticlePerfStatsListener_DebugRender::RenderStats

Source/Runtime/Engine/Private/Particles/ParticlePerfStats.cpp, строка 1370 · function

```
int32 FParticlePerfStatsListener_DebugRender::RenderStats(class UWorld * World,class FViewport * Viewport,class FCanvas * Canvas,int32,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 1370–1477

```
1372 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
1373   Объявляет — UFont* Font = GEngine->GetSmallFont();
1374   Вызывает check(Font != nullptr)
1376   Объявляет — float CharWidth = 0.0f;
1377   Объявляет — float CharHeight = 0.0f;
1378   Вызывает Font->GetCharSize('W', CharWidth, CharHeight)
1379   Объявляет — const float ColumnWidth = 32 * CharWidth;
1380   Объявляет — const int32 FontHeight = Font->GetMaxCharHeight() + 2.0f;
1382   Объявляет — int32 X = 100;
1386   Объявляет — int32 NumRows = 0;
1387   Цикл — for (auto it = AccumulatedSystemStats.CreateIterator(); it; ++it)
1389     Объявляет — FAccumulatedParticlePerfStats* PerfStats = it.Value().Get();
1390     Если (PerfStats == nullptr || PerfStats->GetGameThreadStats().NumFrames == 0)
1392       Переходит к следующей итерации — continue;
1394     Операция — ++NumRows
1398   Объявляет — static FLinearColor HeaderBackground = FLinearColor(1.0f, 1.0f, 1.0f, 0.5f);
1399   Объявляет — static FLinearColor BackgroundColors[] = { FLinearColor(0.6f, 0.6f, 0.6f, 0.5f), FLinearColor(0.4f, 0.4f, 0.4f, 0.5f) };
1402   Вызывает Canvas->DrawTile(X - 2, Y - 1, (ColumnWidth * 5) + 4, FontHeight, 0.0f, 0.0f, 1.0f, 1.0f, HeaderBackground)
1403   Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 0, Y, TEXT("System Name"), Font, FLinearColor::Yellow)
1404   Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 1, Y, TEXT("Average PerFrame GT | GT CNC | RT | GPU"), Font, FLinearColor::Yellow)
1405   Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 2, Y, TEXT("Average PerInstance GT | GT CNC | RT | GPU"), Font, FLinearColor::Yellow)
1406   Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 3, Y, TEXT("Peak PerFrame GT | RT"), Font, FLinearColor::Yellow)
1407   Обновляет Y операцией += с FontHeight
1409   Объявляет — FString tempString;
1410   Объявляет — int32 RowNum = 0;
1411   Цикл — for (auto it = AccumulatedSystemStats.CreateIterator(); it; ++it)
1413     Объявляет — FAccumulatedParticlePerfStats* PerfStats = it.Value().Get();
1414     Если (PerfStats == nullptr)
1416       Переходит к следующей итерации — continue;
1419     Объявляет — const FAccumulatedParticlePerfStats_GT& GTStats = PerfStats->GetGameThreadStats();
1420     Объявляет — const FAccumulatedParticlePerfStats_RT& RTStats = PerfStats->GetRenderThreadStats();
1421     Объявляет — const FAccumulatedParticlePerfStats_GPU& GPUStats = PerfStats->GetGPUStats();
1422     Объявляет — const UFXSystemAsset* System = it.Key().Get();
1423     Если (GTStats.NumFrames == 0 || RTStats.NumFrames == 0 || System == nullptr)
1425       Переходит к следующей итерации — continue;
1429     Операция — ++RowNum
1430     Вызывает Canvas->DrawTile(X - 2, Y - 1, (ColumnWidth * 5) + 4, FontHeight, 0.0f, 0.0f, 1.0f, 1.0f, BackgroundColors[RowNum & 1])
1433     Объявляет — FString SystemName = System->GetFName().ToString();
1434     Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 0, Y, *SystemName, Font, FLinearColor::Yellow)
1437     Вызывает tempString.Reset()
1438     Вызывает tempString.Appendf( TEXT("%4u | %4u | %4u | %4u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickGameThreadCycles + GTStats.AccumulatedStats.FinalizeCycles) * 1000.0 / double(GTStats.NumFrames)), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickConcurrentCycles + GTStats.AccumulatedStats.EndOfFrameCycles) * 1000.0 / double(GTStats.NumFrames)), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.RenderUpdateCycles + RTStats.AccumulatedStats.GetDynamicMeshElementsCycles) * 1000.0 / double(RTStats.NumFrames)), uint32((double(GPUStats.AccumulatedStats.TotalMicroseconds) / 1000.0) / double(GTStats.NumFrames)) )
1445     Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 1, Y, *tempString, Font, FLinearColor::Yellow)
1448     Вызывает tempString.Reset()
1449     Вызывает tempString.Appendf( TEXT("%4u | %4u | %4u | %4u"), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickGameThreadCycles + GTStats.AccumulatedStats.FinalizeCycles) * 1000.0 / double(GTStats.AccumulatedStats.NumInstances)), uint32(FPlatformTime::ToMilliseconds64(GTStats.AccumulatedStats.TickConcurrentCycles + GTStats.AccumulatedStats.EndOfFrameCycles) * 1000.0 / double(GTStats.AccumulatedStats.NumInstances)), uint32(FPlatformTime::ToMilliseconds64(RTStats.AccumulatedStats.RenderUpdateCycles + RTStats.AccumulatedStats.GetDynamicMeshElementsCycles) * 1000.0 / double(RTStats.AccumulatedStats.NumInstances)), uint32((double(GPUStats.AccumulatedStats.TotalMicroseconds) / 1000.0) / double(GTStats.AccumulatedStats.NumInstances)) )
1456     Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 2, Y, *tempString, Font, FLinearColor::Yellow)
1459     Вызывает tempString.Reset()
1460     Вызывает tempString.Append(TEXT("GT[ "))
1461     Перебор — for (uint64 v : GTStats.MaxPerFrameTotalCycles)
1463       Вызывает tempString.Appendf(TEXT("%4u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0))
1465     Вызывает tempString.Append(TEXT("] RT["))
1466     Перебор — for (uint64 v : RTStats.MaxPerFrameTotalCycles)
1468       Вызывает tempString.Appendf(TEXT("%4u "), uint32(FPlatformTime::ToMilliseconds64(v) * 1000.0))
1470     Вызывает tempString.Append(TEXT("]"))
1471     Вызывает Canvas->DrawShadowedString(X + ColumnWidth * 3, Y, *tempString, Font, FLinearColor::Yellow)
1473     Обновляет Y операцией += с FontHeight
1476 Возвращает Y
```

<a id="sym-1342986"></a>

## FParticleTexCoordVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 19 · function

```
void FParticleTexCoordVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 19–38

```
21 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector2f>(TEXT("FParticleTexCoordVertexBuffer"), 4 * MAX_PARTICLES_PER_INSTANCE) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
27 Объявляет — TRHIBufferInitializer<FVector2f> Vertices = RHICmdList.CreateBufferInitializer(CreateDesc);
29 Цикл — for (uint32 SpriteIndex = 0; SpriteIndex < MAX_PARTICLES_PER_INSTANCE; ++SpriteIndex)
31   Записывает в Vertices[SpriteIndex*4 + 0] значение FVector2f(0.0f, 0.0f)
32   Записывает в Vertices[SpriteIndex*4 + 1] значение FVector2f(0.0f, 1.0f)
33   Записывает в Vertices[SpriteIndex*4 + 2] значение FVector2f(1.0f, 1.0f)
34   Записывает в Vertices[SpriteIndex*4 + 3] значение FVector2f(1.0f, 0.0f)
37 Записывает в VertexBufferRHI значение Vertices.Finalize()
```

<a id="sym-1342987"></a>

## FParticleEightTexCoordVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 46 · function

```
void FParticleEightTexCoordVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 46–70

```
48 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector2f>(TEXT("FParticleEightTexCoordVertexBuffer"), 8 * MAX_PARTICLES_PER_INSTANCE) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
54 Объявляет — TRHIBufferInitializer<FVector2f> Vertices = RHICmdList.CreateBufferInitializer(CreateDesc);
56 Цикл — for (uint32 SpriteIndex = 0; SpriteIndex < MAX_PARTICLES_PER_INSTANCE; ++SpriteIndex)
59   Записывает в Vertices[SpriteIndex*8 + 0] значение FVector2f(0.0f, 0.0f)
60   Записывает в Vertices[SpriteIndex*8 + 1] значение FVector2f(0.0f, 1.0f)
61   Записывает в Vertices[SpriteIndex*8 + 2] значение FVector2f(1.0f, 1.0f)
62   Записывает в Vertices[SpriteIndex*8 + 3] значение FVector2f(1.0f, 0.0f)
63   Записывает в Vertices[SpriteIndex*8 + 4] значение FVector2f(1.0f, 0.0f)
64   Записывает в Vertices[SpriteIndex*8 + 5] значение FVector2f(1.0f, 0.0f)
65   Записывает в Vertices[SpriteIndex*8 + 6] значение FVector2f(1.0f, 0.0f)
66   Записывает в Vertices[SpriteIndex*8 + 7] значение FVector2f(1.0f, 0.0f)
69 Записывает в VertexBufferRHI значение Vertices.Finalize()
```

<a id="sym-1342988"></a>

## FParticleIndexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 78 · function

```
void FParticleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 78–104

```
83 Объявляет — const uint32 MaxParticles = 65536 / 4;
85 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint16>(TEXT("FParticleIndexBuffer"), 6 * MaxParticles) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
91 Объявляет — TRHIBufferInitializer<uint16> Indices = RHICmdList.CreateBufferInitializer(CreateDesc);
93 Цикл — for (uint32 SpriteIndex = 0; SpriteIndex < MaxParticles; ++SpriteIndex)
95   Записывает в Indices[SpriteIndex*6 + 0] значение SpriteIndex*4 + 0
96   Записывает в Indices[SpriteIndex*6 + 1] значение SpriteIndex*4 + 2
97   Записывает в Indices[SpriteIndex*6 + 2] значение SpriteIndex*4 + 3
98   Записывает в Indices[SpriteIndex*6 + 3] значение SpriteIndex*4 + 0
99   Записывает в Indices[SpriteIndex*6 + 4] значение SpriteIndex*4 + 1
100   Записывает в Indices[SpriteIndex*6 + 5] значение SpriteIndex*4 + 2
103 Записывает в IndexBufferRHI значение Indices.Finalize()
```

<a id="sym-1342989"></a>

## FSixTriangleParticleIndexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 112 · function

```
void FSixTriangleParticleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 112–152

```
117 Объявляет — const uint32 MaxParticles = 65536 / 8;
119 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint16>(TEXT("FSixTriangleParticleIndexBuffer"), 6 * 3 * MaxParticles) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
125 Объявляет — TRHIBufferInitializer<uint16> Indices = RHICmdList.CreateBufferInitializer(CreateDesc);
127 Цикл — for (uint32 SpriteIndex = 0; SpriteIndex < MaxParticles; ++SpriteIndex)
129   Записывает в Indices[SpriteIndex*18 + 0] значение SpriteIndex*8 + 0
130   Записывает в Indices[SpriteIndex*18 + 1] значение SpriteIndex*8 + 1
131   Записывает в Indices[SpriteIndex*18 + 2] значение SpriteIndex*8 + 2
132   Записывает в Indices[SpriteIndex*18 + 3] значение SpriteIndex*8 + 0
133   Записывает в Indices[SpriteIndex*18 + 4] значение SpriteIndex*8 + 2
134   Записывает в Indices[SpriteIndex*18 + 5] значение SpriteIndex*8 + 3
136   Записывает в Indices[SpriteIndex*18 + 6] значение SpriteIndex*8 + 0
137   Записывает в Indices[SpriteIndex*18 + 7] значение SpriteIndex*8 + 3
138   Записывает в Indices[SpriteIndex*18 + 8] значение SpriteIndex*8 + 4
139   Записывает в Indices[SpriteIndex*18 + 9] значение SpriteIndex*8 + 0
140   Записывает в Indices[SpriteIndex*18 + 10] значение SpriteIndex*8 + 4
141   Записывает в Indices[SpriteIndex*18 + 11] значение SpriteIndex*8 + 5
143   Записывает в Indices[SpriteIndex*18 + 12] значение SpriteIndex*8 + 0
144   Записывает в Indices[SpriteIndex*18 + 13] значение SpriteIndex*8 + 5
145   Записывает в Indices[SpriteIndex*18 + 14] значение SpriteIndex*8 + 6
146   Записывает в Indices[SpriteIndex*18 + 15] значение SpriteIndex*8 + 0
147   Записывает в Indices[SpriteIndex*18 + 16] значение SpriteIndex*8 + 6
148   Записывает в Indices[SpriteIndex*18 + 17] значение SpriteIndex*8 + 7
151 Записывает в IndexBufferRHI значение Indices.Finalize()
```

<a id="sym-1342990"></a>

## FParticleScratchVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 160 · function

```
void FParticleScratchVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 160–174

```
163 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FParticleScratchVertexBuffer"), GParticleScratchVertexBufferSize) .AddUsage(EBufferUsageFlags::Volatile | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
168 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
169 Записывает в VertexBufferSRV_A32B32G32R32F значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1342991"></a>

## FParticleScratchVertexBuffer::GetShaderParam

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 176 · function

```
FParticleShaderParamRef FParticleScratchVertexBuffer::GetShaderParam()
```

AST · строки 176–179

```
178 Возвращает VertexBufferSRV_A32B32G32R32F
```

<a id="sym-1342992"></a>

## FParticleScratchVertexBuffer::GetBufferParam

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 181 · function

```
FParticleBufferParamRef FParticleScratchVertexBuffer::GetBufferParam()
```

AST · строки 181–184

```
183 Возвращает VertexBufferRHI
```

<a id="sym-1342993"></a>

## FParticleScratchVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleResources.cpp, строка 187 · function

```
void FParticleScratchVertexBuffer::ReleaseRHI()
```

AST · строки 187–191

```
189 Вызывает VertexBufferSRV_A32B32G32R32F.SafeRelease()
190 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1342994"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 28 · prototype

```
FParticleKeyGenParameters, SHADER_PARAMETER(FVector4f,ViewOrigin)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1342995"></a>

## FParticleSortKeyGenCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 45 · prototype

```
FParticleSortKeyGenCS::DECLARE_SHADER_TYPE(FParticleSortKeyGenCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1342996"></a>

## FParticleSortKeyGenCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 49 · function

```
void FParticleSortKeyGenCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 49–55

```
51 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
52 Вызывает OutEnvironment.SetDefine( TEXT("THREAD_COUNT"), PARTICLE_KEY_GEN_THREAD_COUNT )
53 Вызывает OutEnvironment.SetDefine( TEXT("TEXTURE_SIZE_X"), GParticleSimulationTextureSizeX )
54 Вызывает OutEnvironment.SetDefine( TEXT("TEXTURE_SIZE_Y"), GParticleSimulationTextureSizeY )
```

<a id="sym-1342997"></a>

## FParticleSortKeyGenCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 57 · function

```
bool FParticleSortKeyGenCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 57–61

```
60 Возвращает !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-1342998"></a>

## FParticleSortKeyGenCS::FParticleSortKeyGenCS

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 64 · function

```
FParticleSortKeyGenCS::FParticleSortKeyGenCS()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1342999"></a>

## FParticleSortKeyGenCS::FParticleSortKeyGenCS

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 69 · function

```
FParticleSortKeyGenCS::FParticleSortKeyGenCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 69–77

```
70 Инициализирует — : FGlobalShader(Initializer)
72 Вызывает InParticleIndices.Bind( Initializer.ParameterMap, TEXT("InParticleIndices") )
73 Вызывает PositionTexture.Bind( Initializer.ParameterMap, TEXT("PositionTexture") )
74 Вызывает PositionTextureSampler.Bind( Initializer.ParameterMap, TEXT("PositionTextureSampler") )
75 Вызывает OutKeys.Bind( Initializer.ParameterMap, TEXT("OutKeys") )
76 Вызывает OutParticleIndices.Bind( Initializer.ParameterMap, TEXT("OutParticleIndices") )
```

<a id="sym-1343000"></a>

## FParticleSortKeyGenCS::SetParameters

Source/Runtime/Engine/Private/Particles/ParticleSortingGPU.cpp, строка 79 · function

```
void FParticleSortKeyGenCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FParticleKeyGenParameters & KeyGenParameters,FRHIUnorderedAccessView * OutKeysUAV,FRHIUnorderedAccessView * OutIndicesUAV,FRHITexture * PositionTextureRHI,FRHIShaderResourceView * InIndicesSRV)
```

AST · строки 79–95

```
88 Объявляет — FParticleKeyGenUniformBufferRef KeyGenUniformBuffer = FParticleKeyGenUniformBufferRef::CreateUniformBufferImmediate(KeyGenParameters, UniformBuffer_SingleDraw);
89 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FParticleKeyGenParameters>(), KeyGenUniformBuffer)
91 Вызывает SetUAVParameter(BatchedParameters, OutKeys, OutKeysUAV)
92 Вызывает SetUAVParameter(BatchedParameters, OutParticleIndices, OutIndicesUAV)
93 Вызывает SetTextureParameter(BatchedParameters, PositionTexture, PositionTextureRHI)
94 Вызывает SetSRVParameter(BatchedParameters, InParticleIndices, InIndicesSRV)
```

