# Записи 1410001–1411000

[По модулям](README.md) · [Предыдущий том](symbols-1410.md) · [Следующий том](symbols-1412.md)

<a id="sym-1410001"></a>

## Chaos::TGeometryParticleHandleImp::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 575 · function

```
const TRotation<T,d> Chaos::TGeometryParticleHandleImp::R() const
```

Возвращает результат GeometryParticles->GetR с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–575

```
575 Возвращает GeometryParticles->GetR(ParticleIdx)
```

<a id="sym-1410002"></a>

## Chaos::TGeometryParticleHandleImp::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 577 · function

```
TRotation<T,d> Chaos::TGeometryParticleHandleImp::R()
```

Возвращает результат GeometryParticles->GetR с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–577

```
577 Возвращает GeometryParticles->GetR(ParticleIdx)
```

<a id="sym-1410003"></a>

## Chaos::TGeometryParticleHandleImp::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 578 · function

```
const TRotation<T,d> Chaos::TGeometryParticleHandleImp::GetR() const
```

Возвращает результат GeometryParticles->GetR с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–578

```
578 Возвращает GeometryParticles->GetR(ParticleIdx)
```

<a id="sym-1410004"></a>

## Chaos::TGeometryParticleHandleImp::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 579 · function

```
void Chaos::TGeometryParticleHandleImp::SetR(const TRotation<T,d> & InR,bool bInvalidate=false)
```

Передаёт управление GeometryParticles->SetR с аргументами ParticleIdx, InR. Сам вызов записан как отдельная инструкция.

AST · строки 579–579

```
579 Вызывает GeometryParticles->SetR(ParticleIdx, InR)
```

<a id="sym-1410005"></a>

## Chaos::TGeometryParticleHandleImp::GetRf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 580 · function

```
const TRotation<FRealSingle,d> Chaos::TGeometryParticleHandleImp::GetRf() const
```

Возвращает результат GeometryParticles->GetRf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–580

```
580 Возвращает GeometryParticles->GetRf(ParticleIdx)
```

<a id="sym-1410006"></a>

## Chaos::TGeometryParticleHandleImp::SetRf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 581 · function

```
void Chaos::TGeometryParticleHandleImp::SetRf(const TRotation<FRealSingle,d> & InR,bool bInvalidate=false)
```

Передаёт управление GeometryParticles->SetRf с аргументами ParticleIdx, InR. Сам вызов записан как отдельная инструкция.

AST · строки 581–581

```
581 Вызывает GeometryParticles->SetRf(ParticleIdx, InR)
```

<a id="sym-1410007"></a>

## Chaos::TGeometryParticleHandleImp::GetTransformXR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 583 · function

```
FRigidTransform3 Chaos::TGeometryParticleHandleImp::GetTransformXR() const
```

AST · строки 583–583

```
583 Возвращает FRigidTransform3(GetX(), GetR())
```

<a id="sym-1410008"></a>

## Chaos::TGeometryParticleHandleImp::InitTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 586 · function

```
void Chaos::TGeometryParticleHandleImp::InitTransform(const FVec3 & InP,const FRotation3 & InQ)
```

AST · строки 586–590

```
588 Вызывает SetX(InP)
589 Вызывает SetR(InQ)
```

<a id="sym-1410009"></a>

## Chaos::TGeometryParticleHandleImp::SetXR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 592 · prototype

```
void Chaos::TGeometryParticleHandleImp::SetXR(const FParticlePositionRotation & XR)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410292)

<a id="sym-1410010"></a>

## Chaos::TGeometryParticleHandleImp::SetNonFrequentData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 594 · function

```
void Chaos::TGeometryParticleHandleImp::SetNonFrequentData(const FParticleNonFrequentData & InData)
```

AST · строки 594–604

```
596 Ветка препроцессора — #if CHAOS_DEBUG_NAME
597   Вызывает SetDebugName(InData.DebugName())
600 Вызывает SetGeometry(Chaos::FImplicitObjectPtr(InData.GetGeometry()))
601 Вызывает SetUniqueIdx(InData.UniqueIdx())
602 Вызывает SetSpatialIdx(InData.SpatialIdx())
603 Вызывает SetParticleID(InData.ParticleID())
```

<a id="sym-1410011"></a>

## Chaos::TGeometryParticleHandleImp::HasCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 606 · function

```
bool Chaos::TGeometryParticleHandleImp::HasCollision() const
```

Возвращает результат GeometryParticles->HasCollision с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает GeometryParticles->HasCollision(ParticleIdx)
```

<a id="sym-1410012"></a>

## Chaos::TGeometryParticleHandleImp::SetHasCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 608 · function

```
void Chaos::TGeometryParticleHandleImp::SetHasCollision(const bool bHasCollision)
```

AST · строки 608–611

```
610 Записывает в GeometryParticles->HasCollision(ParticleIdx) значение bHasCollision
```

<a id="sym-1410013"></a>

## Chaos::TGeometryParticleHandleImp::SyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 613 · function

```
ESyncState Chaos::TGeometryParticleHandleImp::SyncState() const
```

Возвращает результат GeometryParticles->SyncState с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает GeometryParticles->SyncState(ParticleIdx)
```

<a id="sym-1410014"></a>

## Chaos::TGeometryParticleHandleImp::SetSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 618 · function

```
void Chaos::TGeometryParticleHandleImp::SetSyncState(ESyncState State)
```

AST · строки 618–621

```
620 Записывает в GeometryParticles->SyncState(ParticleIdx) значение State
```

<a id="sym-1410015"></a>

## Chaos::TGeometryParticleHandleImp::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 623 · function

```
const FImplicitObjectRef Chaos::TGeometryParticleHandleImp::GetGeometry() const
```

AST · строки 623–623

```
623 Возвращает GeometryParticles->GetGeometry(ParticleIdx).GetReference()
```

<a id="sym-1410016"></a>

## Chaos::TGeometryParticleHandleImp::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 624 · function

```
void Chaos::TGeometryParticleHandleImp::SetGeometry(const FImplicitObjectPtr & InGeometry)
```

Передаёт управление GeometryParticles->SetGeometry с аргументами ParticleIdx, InGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 624–624

```
624 Вызывает GeometryParticles->SetGeometry(ParticleIdx, InGeometry)
```

<a id="sym-1410017"></a>

## Chaos::TGeometryParticleHandleImp::MergeGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 625 · prototype

```
void Chaos::TGeometryParticleHandleImp::MergeGeometry(TArray<Chaos::FImplicitObjectPtr> && Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410018"></a>

## Chaos::TGeometryParticleHandleImp::LockGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 629 · prototype

```
void Chaos::TGeometryParticleHandleImp::LockGeometry()
```

Комментарий исходника

```
Set a flag on all Unions to indicate that any add/remove operations are errors.
This is called when the shapes are shared between GT/PT
```

<a id="sym-1410019"></a>

## Chaos::TGeometryParticleHandleImp::Geometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 632 · function

```
TSerializablePtr<FImplicitObject> Chaos::TGeometryParticleHandleImp::Geometry() const
```

AST · строки 632–632

```
632 Вызывает check(false)
632 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1410020"></a>

## Chaos::TGeometryParticleHandleImp::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 635 · function

```
void Chaos::TGeometryParticleHandleImp::SetGeometry(TSerializablePtr<FImplicitObject> InGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 635–635

```
635 Вызывает check(false)
```

<a id="sym-1410021"></a>

## Chaos::TGeometryParticleHandleImp::SharedGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 638 · function

```
TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> Chaos::TGeometryParticleHandleImp::SharedGeometry() const
```

AST · строки 638–638

```
638 Вызывает check(false)
638 Возвращает nullptr
```

<a id="sym-1410022"></a>

## Chaos::TGeometryParticleHandleImp::SetSharedGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 641 · function

```
void Chaos::TGeometryParticleHandleImp::SetSharedGeometry(TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> InGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 641–641

```
641 Вызывает check(false)
```

<a id="sym-1410023"></a>

## Chaos::TGeometryParticleHandleImp::SharedGeometryLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 644 · function

```
const TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> & Chaos::TGeometryParticleHandleImp::SharedGeometryLowLevel() const
```

Границы Ctags · строки 644–644

```
644 Вызывает check(false)
644 Объявляет — static TSharedPtr<const FImplicitObject, ESPMode::ThreadSafe> DummyPtr(nullptr);
644 Возвращает DummyPtr
```

<a id="sym-1410024"></a>

## Chaos::TGeometryParticleHandleImp::DynamicGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 647 · function

```
const TUniquePtr<FImplicitObject> & Chaos::TGeometryParticleHandleImp::DynamicGeometry() const
```

Границы Ctags · строки 647–647

```
647 Вызывает check(false)
647 Объявляет — static TUniquePtr<FImplicitObject> DummyPtr(nullptr);
647 Возвращает DummyPtr
```

<a id="sym-1410025"></a>

## Chaos::TGeometryParticleHandleImp::SetDynamicGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 650 · function

```
void Chaos::TGeometryParticleHandleImp::SetDynamicGeometry(TUniquePtr<FImplicitObject> && Unique)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 650–650

```
650 Вызывает check(false)
```

<a id="sym-1410026"></a>

## Chaos::TGeometryParticleHandleImp::ShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 652 · function

```
const FShapesArray & Chaos::TGeometryParticleHandleImp::ShapesArray() const
```

Возвращает результат GeometryParticles->ShapesArray с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 652–652

```
652 Возвращает GeometryParticles->ShapesArray(ParticleIdx)
```

<a id="sym-1410027"></a>

## Chaos::TGeometryParticleHandleImp::ShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 654 · function

```
const FShapeInstanceArray & Chaos::TGeometryParticleHandleImp::ShapeInstances() const
```

Возвращает результат GeometryParticles->ShapeInstances с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 654–654

```
654 Возвращает GeometryParticles->ShapeInstances(ParticleIdx)
```

<a id="sym-1410028"></a>

## Chaos::TGeometryParticleHandleImp::RemoveShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 656 · prototype

```
void Chaos::TGeometryParticleHandleImp::RemoveShape(FPerShapeData * InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410029"></a>

## Chaos::TGeometryParticleHandleImp::RemoveShapesAtSortedIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 657 · prototype

```
void Chaos::TGeometryParticleHandleImp::RemoveShapesAtSortedIndices(const TArrayView<const int32> & InIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410030"></a>

## Chaos::TGeometryParticleHandleImp::LocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 659 · function

```
const TAABB<T,d> & Chaos::TGeometryParticleHandleImp::LocalBounds() const
```

Возвращает результат GeometryParticles->LocalBounds с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 659–659

```
659 Возвращает GeometryParticles->LocalBounds(ParticleIdx)
```

<a id="sym-1410031"></a>

## Chaos::TGeometryParticleHandleImp::SetLocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 660 · function

```
void Chaos::TGeometryParticleHandleImp::SetLocalBounds(const TAABB<T,d> & NewBounds)
```

AST · строки 660–660

```
660 Записывает в GeometryParticles->LocalBounds(ParticleIdx) значение NewBounds
```

<a id="sym-1410032"></a>

## Chaos::TGeometryParticleHandleImp::CCDAxisThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 662 · function

```
const TVector<T,d> & Chaos::TGeometryParticleHandleImp::CCDAxisThreshold() const
```

Возвращает результат GeometryParticles->CCDAxisThreshold с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 662–662

```
662 Возвращает GeometryParticles->CCDAxisThreshold(ParticleIdx)
```

<a id="sym-1410033"></a>

## Chaos::TGeometryParticleHandleImp::WorldSpaceInflatedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 664 · function

```
const TAABB<T,d> & Chaos::TGeometryParticleHandleImp::WorldSpaceInflatedBounds() const
```

Возвращает результат GeometryParticles->WorldSpaceInflatedBounds с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 664–664

```
664 Возвращает GeometryParticles->WorldSpaceInflatedBounds(ParticleIdx)
```

<a id="sym-1410034"></a>

## Chaos::TGeometryParticleHandleImp::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 670 · function

```
void Chaos::TGeometryParticleHandleImp::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion)
```

Передаёт управление GeometryParticles->UpdateWorldSpaceState с аргументами ParticleIdx, WorldTransform, BoundsExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает GeometryParticles->UpdateWorldSpaceState(ParticleIdx, WorldTransform, BoundsExpansion)
```

<a id="sym-1410035"></a>

## Chaos::TGeometryParticleHandleImp::UpdateWorldSpaceStateSwept

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 683 · function

```
void Chaos::TGeometryParticleHandleImp::UpdateWorldSpaceStateSwept(const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion,const FVec3 & DeltaX)
```

Передаёт управление GeometryParticles->UpdateWorldSpaceStateSwept с аргументами ParticleIdx, WorldTransform, BoundsExpansion, DeltaX. Сам вызов записан как отдельная инструкция.

AST · строки 683–686

```
685 Вызывает GeometryParticles->UpdateWorldSpaceStateSwept(ParticleIdx, WorldTransform, BoundsExpansion, DeltaX)
```

<a id="sym-1410036"></a>

## Chaos::TGeometryParticleHandleImp::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 688 · function

```
bool Chaos::TGeometryParticleHandleImp::HasBounds() const
```

Возвращает результат GeometryParticles->HasBounds с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает GeometryParticles->HasBounds(ParticleIdx)
```

<a id="sym-1410037"></a>

## Chaos::TGeometryParticleHandleImp::SetHasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 689 · function

```
void Chaos::TGeometryParticleHandleImp::SetHasBounds(bool bHasBounds)
```

AST · строки 689–689

```
689 Записывает в GeometryParticles->HasBounds(ParticleIdx) значение bHasBounds
```

<a id="sym-1410038"></a>

## Chaos::TGeometryParticleHandleImp::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 691 · function

```
FSpatialAccelerationIdx Chaos::TGeometryParticleHandleImp::SpatialIdx() const
```

Возвращает результат GeometryParticles->SpatialIdx с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–691

```
691 Возвращает GeometryParticles->SpatialIdx(ParticleIdx)
```

<a id="sym-1410039"></a>

## Chaos::TGeometryParticleHandleImp::SetSpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 692 · function

```
void Chaos::TGeometryParticleHandleImp::SetSpatialIdx(FSpatialAccelerationIdx Idx)
```

AST · строки 692–692

```
692 Записывает в GeometryParticles->SpatialIdx(ParticleIdx) значение Idx
```

<a id="sym-1410040"></a>

## Chaos::TGeometryParticleHandleImp::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 695 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::TGeometryParticleHandleImp::DebugName() const
```

Возвращает результат GeometryParticles->DebugName с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 695–695

```
695 Возвращает GeometryParticles->DebugName(ParticleIdx)
```

<a id="sym-1410041"></a>

## Chaos::TGeometryParticleHandleImp::SetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 696 · function

```
void Chaos::TGeometryParticleHandleImp::SetDebugName(const TSharedPtr<FString,ESPMode::ThreadSafe> & InDebugName)
```

AST · строки 696–696

```
696 Записывает в GeometryParticles->DebugName(ParticleIdx) значение InDebugName
```

<a id="sym-1410042"></a>

## Chaos::TGeometryParticleHandleImp::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 698 · function

```
const FString & Chaos::TGeometryParticleHandleImp::GetDebugName() const
```

Возвращает результат GeometryParticles->GetDebugName с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 698–698

```
698 Возвращает GeometryParticles->GetDebugName(ParticleIdx)
```

<a id="sym-1410043"></a>

## Chaos::TGeometryParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 700 · prototype

```
EObjectStateType Chaos::TGeometryParticleHandleImp::ObjectState() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410370)

<a id="sym-1410044"></a>

## Chaos::TGeometryParticleHandleImp::GTGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 702 · function

```
TGeometryParticle<T,d> * Chaos::TGeometryParticleHandleImp::GTGeometryParticle() const
```

Возвращает результат GeometryParticles->GTGeometryParticle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–702

```
702 Возвращает GeometryParticles->GTGeometryParticle(ParticleIdx)
```

<a id="sym-1410045"></a>

## Chaos::TGeometryParticleHandleImp::GTGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 703 · function

```
TGeometryParticle<T,d> * & Chaos::TGeometryParticleHandleImp::GTGeometryParticle()
```

Возвращает результат GeometryParticles->GTGeometryParticle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 703–703

```
703 Возвращает GeometryParticles->GTGeometryParticle(ParticleIdx)
```

<a id="sym-1410046"></a>

## Chaos::TGeometryParticleHandleImp::PhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 705 · function

```
const IPhysicsProxyBase * Chaos::TGeometryParticleHandleImp::PhysicsProxy() const
```

Возвращает результат GeometryParticles->PhysicsProxy с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–705

```
705 Возвращает GeometryParticles->PhysicsProxy(ParticleIdx)
```

<a id="sym-1410047"></a>

## Chaos::TGeometryParticleHandleImp::PhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 706 · function

```
IPhysicsProxyBase * Chaos::TGeometryParticleHandleImp::PhysicsProxy()
```

Возвращает результат GeometryParticles->PhysicsProxy с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–706

```
706 Возвращает GeometryParticles->PhysicsProxy(ParticleIdx)
```

<a id="sym-1410048"></a>

## Chaos::TGeometryParticleHandleImp::SetPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 707 · function

```
void Chaos::TGeometryParticleHandleImp::SetPhysicsProxy(IPhysicsProxyBase * PhysicsProxy)
```

Передаёт управление GeometryParticles->SetPhysicsProxy с аргументами ParticleIdx, PhysicsProxy. Сам вызов записан как отдельная инструкция.

AST · строки 707–707

```
707 Вызывает GeometryParticles->SetPhysicsProxy(ParticleIdx, PhysicsProxy)
```

<a id="sym-1410049"></a>

## Chaos::TGeometryParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 709 · prototype

```
const TKinematicGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToKinematicParticle() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410363)

<a id="sym-1410050"></a>

## Chaos::TGeometryParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 710 · prototype

```
TKinematicGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToKinematicParticle()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410362)

<a id="sym-1410051"></a>

## Chaos::TGeometryParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 712 · prototype

```
const TPBDRigidParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToRigidParticle() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410364)

<a id="sym-1410052"></a>

## Chaos::TGeometryParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 713 · prototype

```
TPBDRigidParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToRigidParticle()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410365)

<a id="sym-1410053"></a>

## Chaos::TGeometryParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 715 · prototype

```
const TPBDRigidClusteredParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToClustered() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410366)

<a id="sym-1410054"></a>

## Chaos::TGeometryParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 716 · prototype

```
TPBDRigidClusteredParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToClustered()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410367)

<a id="sym-1410055"></a>

## Chaos::TGeometryParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 718 · prototype

```
const TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToGeometryCollection() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410368)

<a id="sym-1410056"></a>

## Chaos::TGeometryParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 719 · prototype

```
TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToGeometryCollection()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410369)

<a id="sym-1410057"></a>

## Chaos::TGeometryParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 721 · function

```
const TGeometryParticleHandle<T,d> * Chaos::TGeometryParticleHandleImp::Handle() const
```

Возвращает результат GetHandleHelper с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–721

```
721 Возвращает GetHandleHelper(this)
```

<a id="sym-1410058"></a>

## Chaos::TGeometryParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 722 · function

```
TGeometryParticleHandle<T,d> * Chaos::TGeometryParticleHandleImp::Handle()
```

Возвращает результат GetHandleHelper с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–722

```
722 Возвращает GetHandleHelper(this)
```

<a id="sym-1410059"></a>

## Chaos::TGeometryParticleHandleImp::GetHandleIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 725 · function

```
int32 Chaos::TGeometryParticleHandleImp::GetHandleIdx() const
```

AST · строки 725–725

```
725 Возвращает HandleIdx
```

<a id="sym-1410060"></a>

## Chaos::TGeometryParticleHandleImp::Sleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 727 · function

```
bool Chaos::TGeometryParticleHandleImp::Sleeping() const
```

Возвращает результат GeometryParticleSleeping с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает GeometryParticleSleeping(*this)
```

<a id="sym-1410061"></a>

## Chaos::TGeometryParticleHandleImp::AuxilaryValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 730 · function

```
const auto & Chaos::TGeometryParticleHandleImp::AuxilaryValue(const Container & AuxContainer) const
```

Возвращает результат индексирования AuxContainer значением HandleIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AuxContainer.

Границы Ctags · строки 730–733

```
732 Возвращает AuxContainer[HandleIdx]
```

<a id="sym-1410062"></a>

## Chaos::TGeometryParticleHandleImp::AuxilaryValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 736 · function

```
auto & Chaos::TGeometryParticleHandleImp::AuxilaryValue(Container & AuxContainer)
```

Возвращает результат индексирования AuxContainer значением HandleIdx. Проверка допустимости индекса внутри оператора [] зависит от типа AuxContainer.

Границы Ctags · строки 736–739

```
738 Возвращает AuxContainer[HandleIdx]
```

<a id="sym-1410063"></a>

## Chaos::TGeometryParticleHandleImp::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 741 · function

```
EResimType Chaos::TGeometryParticleHandleImp::ResimType() const
```

Возвращает результат GeometryParticles->ResimType с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает GeometryParticles->ResimType(ParticleIdx)
```

<a id="sym-1410064"></a>

## Chaos::TGeometryParticleHandleImp::SetResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 743 · function

```
void Chaos::TGeometryParticleHandleImp::SetResimType(EResimType ResimType)
```

AST · строки 743–743

```
743 Записывает в GeometryParticles->ResimType(ParticleIdx) значение ResimType
```

<a id="sym-1410065"></a>

## Chaos::TGeometryParticleHandleImp::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 746 · function

```
bool Chaos::TGeometryParticleHandleImp::EnabledDuringResim() const
```

Возвращает результат GeometryParticles->EnabledDuringResim с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает GeometryParticles->EnabledDuringResim(ParticleIdx)
```

<a id="sym-1410066"></a>

## Chaos::TGeometryParticleHandleImp::SetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 747 · function

```
void Chaos::TGeometryParticleHandleImp::SetEnabledDuringResim(bool bEnabledDuringResim)
```

AST · строки 747–747

```
747 Записывает в GeometryParticles->EnabledDuringResim(ParticleIdx) значение bEnabledDuringResim
```

<a id="sym-1410067"></a>

## Chaos::TGeometryParticleHandleImp::LightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 749 · function

```
bool Chaos::TGeometryParticleHandleImp::LightWeightDisabled() const
```

Возвращает результат GeometryParticles->LightWeightDisabled с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–749

```
749 Возвращает GeometryParticles->LightWeightDisabled(ParticleIdx)
```

<a id="sym-1410068"></a>

## Chaos::TGeometryParticleHandleImp::SetLightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 750 · function

```
void Chaos::TGeometryParticleHandleImp::SetLightWeightDisabled(bool bLightWeightDisabled)
```

AST · строки 750–750

```
750 Записывает в GeometryParticles->LightWeightDisabled(ParticleIdx) значение bLightWeightDisabled
```

<a id="sym-1410069"></a>

## Chaos::TGeometryParticleHandleImp::ListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 752 · function

```
EGeometryParticleListMask Chaos::TGeometryParticleHandleImp::ListMask() const
```

Возвращает результат GeometryParticles->ListMask с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает GeometryParticles->ListMask(ParticleIdx)
```

<a id="sym-1410070"></a>

## Chaos::TGeometryParticleHandleImp::IsInAnyList

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 757 · function

```
bool Chaos::TGeometryParticleHandleImp::IsInAnyList(const EGeometryParticleListMask ListMask) const
```

AST · строки 757–760

```
759 Возвращает (GeometryParticles->ListMask(ParticleIdx) & ListMask) != EGeometryParticleListMask::None
```

<a id="sym-1410071"></a>

## Chaos::TGeometryParticleHandleImp::IsInAllLists

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 762 · function

```
bool Chaos::TGeometryParticleHandleImp::IsInAllLists(const EGeometryParticleListMask ListMask) const
```

AST · строки 762–765

```
764 Возвращает (GeometryParticles->ListMask(ParticleIdx) & ListMask) == ListMask
```

<a id="sym-1410072"></a>

## Chaos::TGeometryParticleHandleImp::AddToLists

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 767 · function

```
void Chaos::TGeometryParticleHandleImp::AddToLists(const EGeometryParticleListMask ListMask)
```

AST · строки 767–770

```
769 Обновляет GeometryParticles->ListMask(ParticleIdx) операцией |= с ListMask
```

<a id="sym-1410073"></a>

## Chaos::TGeometryParticleHandleImp::RemoveFromLists

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 772 · function

```
void Chaos::TGeometryParticleHandleImp::RemoveFromLists(const EGeometryParticleListMask ListMask)
```

AST · строки 772–775

```
774 Обновляет GeometryParticles->ListMask(ParticleIdx) операцией &= с ~ListMask
```

<a id="sym-1410074"></a>

## Chaos::TGeometryParticleHandleImp::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 778 · function

```
FParticleID Chaos::TGeometryParticleHandleImp::ParticleID() const
```

Возвращает результат GeometryParticles->ParticleID с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает GeometryParticles->ParticleID(ParticleIdx)
```

<a id="sym-1410075"></a>

## Chaos::TGeometryParticleHandleImp::SetParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 779 · function

```
void Chaos::TGeometryParticleHandleImp::SetParticleID(const FParticleID & ParticleID)
```

AST · строки 779–793

```
789 Если (ParticleID.GlobalID != INDEX_NONE || ParticleID.LocalID != INDEX_NONE)
791   Записывает в GeometryParticles->ParticleID(ParticleIdx) значение ParticleID
```

<a id="sym-1410076"></a>

## Chaos::TGeometryParticleHandleImp::MoveToSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 796 · function

```
void Chaos::TGeometryParticleHandleImp::MoveToSOA(TGeometryParticles<T,d> & ToSOA)
```

AST · строки 796–819

```
798 Операция — static_assert(bPersistent, "Cannot move particles from a transient handle");
799 Вызывает check(ToSOA.ParticleType() == Type)
800 Если (GeometryParticles != &ToSOA)
802   Вызывает GeometryParticles->MoveToOtherParticles(ParticleIdx, ToSOA)
803   Если (static_cast<uint32>(ParticleIdx) < GeometryParticles->Size())
805     Записывает в GeometryParticles->Handle(ParticleIdx)->ParticleIdx значение ParticleIdx
808   Объявляет — const int32 NewParticleIdx = ToSOA.Size() - 1;
809   Записывает в ParticleIdx значение NewParticleIdx
812   Вызывает check(GeometryParticles->GetContainerListMask() != EGeometryParticleListMask::None)
813   Вызывает check(ToSOA.GetContainerListMask() != EGeometryParticleListMask::None)
814   Обновляет ToSOA.ListMask(ParticleIdx) операцией &= с ~GeometryParticles->GetContainerListMask()
815   Обновляет ToSOA.ListMask(ParticleIdx) операцией |= с ToSOA.GetContainerListMask()
817   Записывает в GeometryParticles значение &ToSOA
```

<a id="sym-1410077"></a>

## Chaos::TGeometryParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 821 · function

```
EParticleType Chaos::TGeometryParticleHandleImp::StaticType()
```

AST · строки 821–821

```
821 Возвращает EParticleType::Static
```

<a id="sym-1410078"></a>

## Chaos::TGeometryParticleHandleImp::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 823 · prototype

```
FString Chaos::TGeometryParticleHandleImp::ToString() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410372)

<a id="sym-1410079"></a>

## Chaos::TGeometryParticleHandleImp::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 825 · function

```
void Chaos::TGeometryParticleHandleImp::Serialize(FChaosArchive & Ar)
```

AST · строки 825–830

```
827 Вызывает THandleBase::Serialize(Ar)
828 Операция — Ar << HandleIdx
829 Вызывает GeometryParticles->SetHandle(ParticleIdx, this)
```

<a id="sym-1410080"></a>

## Chaos::TGeometryParticleHandleImp::WeakParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 832 · function

```
FWeakParticleHandle & Chaos::TGeometryParticleHandleImp::WeakParticleHandle()
```

Возвращает результат GeometryParticles->WeakParticleHandle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 832–835

```
834 Возвращает GeometryParticles->WeakParticleHandle(ParticleIdx)
```

<a id="sym-1410081"></a>

## Chaos::TGeometryParticleHandleImp::ParticleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 840 · function

```
FConstraintHandleArray & Chaos::TGeometryParticleHandleImp::ParticleConstraints()
```

Возвращает результат GeometryParticles->ParticleConstraints с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 840–843

```
842 Возвращает GeometryParticles->ParticleConstraints(ParticleIdx)
```

<a id="sym-1410082"></a>

## Chaos::TGeometryParticleHandleImp::ParticleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 848 · function

```
const FConstraintHandleArray & Chaos::TGeometryParticleHandleImp::ParticleConstraints() const
```

Возвращает результат GeometryParticles->ParticleConstraints с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 848–851

```
850 Возвращает GeometryParticles->ParticleConstraints(ParticleIdx)
```

<a id="sym-1410083"></a>

## Chaos::TGeometryParticleHandleImp::AddConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 853 · function

```
void Chaos::TGeometryParticleHandleImp::AddConstraintHandle(FConstraintHandle * InConstraintHandle)
```

Возвращает результат GeometryParticles->AddConstraintHandle с аргументами ParticleIdx, InConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает GeometryParticles->AddConstraintHandle(ParticleIdx, InConstraintHandle)
```

<a id="sym-1410084"></a>

## Chaos::TGeometryParticleHandleImp::RemoveConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 858 · function

```
void Chaos::TGeometryParticleHandleImp::RemoveConstraintHandle(FConstraintHandle * InConstraintHandle)
```

Возвращает результат GeometryParticles->RemoveConstraintHandle с аргументами ParticleIdx, InConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает GeometryParticles->RemoveConstraintHandle(ParticleIdx, InConstraintHandle)
```

<a id="sym-1410085"></a>

## Chaos::TGeometryParticleHandleImp::ParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 863 · function

```
FParticleCollisions & Chaos::TGeometryParticleHandleImp::ParticleCollisions()
```

Возвращает результат GeometryParticles->ParticleCollisions с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 863–866

```
865 Возвращает GeometryParticles->ParticleCollisions(ParticleIdx)
```

<a id="sym-1410086"></a>

## Chaos::TGeometryParticleHandleImp::ParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 868 · function

```
const FParticleCollisions & Chaos::TGeometryParticleHandleImp::ParticleCollisions() const
```

Возвращает результат GeometryParticles->ParticleCollisions с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 868–871

```
870 Возвращает GeometryParticles->ParticleCollisions(ParticleIdx)
```

<a id="sym-1410087"></a>

## Chaos::TGeometryParticleHandleImp::IsInConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 873 · function

```
bool Chaos::TGeometryParticleHandleImp::IsInConstraintGraph() const
```

AST · строки 873–876

```
875 Возвращает (GetConstraintGraphNode() != nullptr)
```

<a id="sym-1410088"></a>

## Chaos::TGeometryParticleHandleImp::GetConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 878 · function

```
Private::FPBDIslandParticle * Chaos::TGeometryParticleHandleImp::GetConstraintGraphNode() const
```

Возвращает результат GeometryParticles->ConstraintGraphNode с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–881

```
880 Возвращает GeometryParticles->ConstraintGraphNode(ParticleIdx)
```

<a id="sym-1410089"></a>

## Chaos::TGeometryParticleHandleImp::SetConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 883 · function

```
void Chaos::TGeometryParticleHandleImp::SetConstraintGraphNode(Private::FPBDIslandParticle * InNode)
```

AST · строки 883–886

```
885 Записывает в GeometryParticles->ConstraintGraphNode(ParticleIdx) значение InNode
```

<a id="sym-1410090"></a>

## Chaos::TGeometryParticleHandleImp::ConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 889 · function

```
int32 Chaos::TGeometryParticleHandleImp::ConstraintGraphIndex() const
```

AST · строки 889–889

```
889 Возвращает INDEX_NONE
```

<a id="sym-1410091"></a>

## Chaos::TGeometryParticleHandleImp::SetConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 890 · function

```
void Chaos::TGeometryParticleHandleImp::SetConstraintGraphIndex(const int32 InGraphIndex)
```

AST · строки 890–890

```
890 Пустое тело функции.
```

<a id="sym-1410092"></a>

## Chaos::TGeometryParticleHandleImp::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 902 · prototype

```
int32 Chaos::TGeometryParticleHandleImp::GetPayload(int32 Idx)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1399.md#sym-1398219) · [вариант 2](symbols-1399.md#sym-1398220)

<a id="sym-1410093"></a>

## Chaos::TGeometryParticleHandleImp::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 906 · prototype

```
int32 Chaos::TGeometryParticleHandleImp::GetPayload(int32 Idx)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1399.md#sym-1398219) · [вариант 2](symbols-1399.md#sym-1398220)

<a id="sym-1410094"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 911 · function

```
TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(TTransientGeometryParticleHandle<T,d> * Handle)
```

Возвращает результат Handle->GeometryParticles->Handle с аргументами Handle->ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–914

```
913 Возвращает Handle->GeometryParticles->Handle(Handle->ParticleIdx)
```

<a id="sym-1410095"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 916 · function

```
const TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(const TTransientGeometryParticleHandle<T,d> * Handle)
```

Возвращает результат Handle->GeometryParticles->Handle с аргументами Handle->ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–919

```
918 Возвращает Handle->GeometryParticles->Handle(Handle->ParticleIdx)
```

<a id="sym-1410096"></a>

## Chaos::TKinematicGeometryParticleHandleImp::TKinematicGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 936 · function

```
Chaos::TKinematicGeometryParticleHandleImp::TKinematicGeometryParticleHandleImp()
```

AST · строки 936–939

```
937 Инициализирует — : TGeometryParticleHandleImp<T, d, bPersistent>()
938 Пустое тело функции.
```

<a id="sym-1410097"></a>

## Chaos::TKinematicGeometryParticleHandleImp::TKinematicGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 941 · function

```
Chaos::TKinematicGeometryParticleHandleImp::TKinematicGeometryParticleHandleImp(TSerializablePtr<TKinematicGeometryParticles<T,d>> Particles,int32 InIdx,int32 InGlobalIdx,const FKinematicGeometryParticleParameters & Params)
```

AST · строки 941–945

```
942 Инициализирует — : TGeometryParticleHandleImp<T, d, bPersistent>(TSerializablePtr<TGeometryParticles<T, d>>(Particles), InIdx, InGlobalIdx, Params)
944 Вызывает KinematicGeometryParticleDefaultConstruct<T, d>(*this, Params)
```

<a id="sym-1410098"></a>

## Chaos::TKinematicGeometryParticleHandleImp::CreateParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 948 · function

```
TUniquePtr<TKinematicGeometryParticleHandleImp<T,d,bPersistent>> Chaos::TKinematicGeometryParticleHandleImp::CreateParticleHandle(TSerializablePtr<TKinematicGeometryParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FKinematicGeometryParticleParameters & Params=FKinematicGeometryParticleParameters ())
```

AST · строки 948–951

```
950 Возвращает TGeometryParticleHandleImp<T, d, bPersistent>::CreateParticleHandleHelper(InParticles, InParticleIdx, InHandleIdx, Params)
```

<a id="sym-1410099"></a>

## Chaos::TKinematicGeometryParticleHandleImp::ToSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 953 · function

```
TSerializablePtr<TKinematicGeometryParticleHandleImp<T,d,bPersistent>> Chaos::TKinematicGeometryParticleHandleImp::ToSerializable() const
```

AST · строки 953–958

```
955 Объявляет — TSerializablePtr<TKinematicGeometryParticleHandleImp<T, d, bPersistent>> Serializable;
956 Вызывает Serializable.SetFromRawLowLevel(this)
957 Возвращает Serializable
```

<a id="sym-1410100"></a>

## Chaos::TKinematicGeometryParticleHandleImp::V

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 961 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::V() const
```

Возвращает результат KinematicGeometryParticles->GetV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает KinematicGeometryParticles->GetV(ParticleIdx)
```

<a id="sym-1410101"></a>

## Chaos::TKinematicGeometryParticleHandleImp::V

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 963 · function

```
TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::V()
```

Возвращает результат KinematicGeometryParticles->GetV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–963

```
963 Возвращает KinematicGeometryParticles->GetV(ParticleIdx)
```

<a id="sym-1410102"></a>

## Chaos::TKinematicGeometryParticleHandleImp::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 964 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::GetV() const
```

Возвращает результат KinematicGeometryParticles->GetV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–964

```
964 Возвращает KinematicGeometryParticles->GetV(ParticleIdx)
```

<a id="sym-1410103"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 965 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetV(const TVector<T,d> & InV,bool bInvalidate=false)
```

Передаёт управление KinematicGeometryParticles->SetV с аргументами ParticleIdx, InV. Сам вызов записан как отдельная инструкция.

AST · строки 965–965

```
965 Вызывает KinematicGeometryParticles->SetV(ParticleIdx, InV)
```

<a id="sym-1410104"></a>

## Chaos::TKinematicGeometryParticleHandleImp::GetVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 966 · function

```
const TVector<FRealSingle,d> Chaos::TKinematicGeometryParticleHandleImp::GetVf() const
```

Возвращает результат KinematicGeometryParticles->GetVf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–966

```
966 Возвращает KinematicGeometryParticles->GetVf(ParticleIdx)
```

<a id="sym-1410105"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 967 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetVf(const TVector<FRealSingle,d> & InV,bool bInvalidate=false)
```

Передаёт управление KinematicGeometryParticles->SetVf с аргументами ParticleIdx, InV. Сам вызов записан как отдельная инструкция.

AST · строки 967–967

```
967 Вызывает KinematicGeometryParticles->SetVf(ParticleIdx, InV)
```

<a id="sym-1410106"></a>

## Chaos::TKinematicGeometryParticleHandleImp::W

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 970 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::W() const
```

Возвращает результат KinematicGeometryParticles->GetW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–970

```
970 Возвращает KinematicGeometryParticles->GetW(ParticleIdx)
```

<a id="sym-1410107"></a>

## Chaos::TKinematicGeometryParticleHandleImp::W

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 972 · function

```
TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::W()
```

Возвращает результат KinematicGeometryParticles->GetW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–972

```
972 Возвращает KinematicGeometryParticles->GetW(ParticleIdx)
```

<a id="sym-1410108"></a>

## Chaos::TKinematicGeometryParticleHandleImp::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 973 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticleHandleImp::GetW() const
```

Возвращает результат KinematicGeometryParticles->GetW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–973

```
973 Возвращает KinematicGeometryParticles->GetW(ParticleIdx)
```

<a id="sym-1410109"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 974 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetW(const TVector<T,d> & InW,bool bInvalidate=false)
```

Передаёт управление KinematicGeometryParticles->SetW с аргументами ParticleIdx, InW. Сам вызов записан как отдельная инструкция.

AST · строки 974–974

```
974 Вызывает KinematicGeometryParticles->SetW(ParticleIdx, InW)
```

<a id="sym-1410110"></a>

## Chaos::TKinematicGeometryParticleHandleImp::GetWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 975 · function

```
const TVector<FRealSingle,d> Chaos::TKinematicGeometryParticleHandleImp::GetWf() const
```

Возвращает результат KinematicGeometryParticles->GetWf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–975

```
975 Возвращает KinematicGeometryParticles->GetWf(ParticleIdx)
```

<a id="sym-1410111"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 976 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetWf(const TVector<FRealSingle,d> & InW,bool bInvalidate=false)
```

Передаёт управление KinematicGeometryParticles->SetWf с аргументами ParticleIdx, InW. Сам вызов записан как отдельная инструкция.

AST · строки 976–976

```
976 Вызывает KinematicGeometryParticles->SetWf(ParticleIdx, InW)
```

<a id="sym-1410112"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 979 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetVelocities(const FParticleVelocities & Velocities)
```

AST · строки 979–983

```
981 Вызывает SetV(Velocities.V())
982 Вызывает SetW(Velocities.W())
```

<a id="sym-1410113"></a>

## Chaos::TKinematicGeometryParticleHandleImp::SetKinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 985 · function

```
void Chaos::TKinematicGeometryParticleHandleImp::SetKinematicTarget(const FKinematicTarget & InKinematicTarget,bool bInvalidate=true)
```

AST · строки 985–988

```
987 Записывает в KinematicGeometryParticles->KinematicTarget(ParticleIdx) значение InKinematicTarget
```

<a id="sym-1410114"></a>

## Chaos::TKinematicGeometryParticleHandleImp::KinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 990 · function

```
const FKinematicTarget & Chaos::TKinematicGeometryParticleHandleImp::KinematicTarget() const
```

Возвращает результат KinematicGeometryParticles->KinematicTarget с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 990–990

```
990 Возвращает KinematicGeometryParticles->KinematicTarget(ParticleIdx)
```

<a id="sym-1410115"></a>

## Chaos::TKinematicGeometryParticleHandleImp::KinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 991 · function

```
FKinematicTarget & Chaos::TKinematicGeometryParticleHandleImp::KinematicTarget()
```

Возвращает результат KinematicGeometryParticles->KinematicTarget с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 991–991

```
991 Возвращает KinematicGeometryParticles->KinematicTarget(ParticleIdx)
```

<a id="sym-1410116"></a>

## Chaos::TKinematicGeometryParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 994 · function

```
const TKinematicGeometryParticleHandleImp<T,d,true> * Chaos::TKinematicGeometryParticleHandleImp::Handle() const
```

Возвращает результат KinematicGeometryParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает KinematicGeometryParticles->Handle(ParticleIdx)
```

<a id="sym-1410117"></a>

## Chaos::TKinematicGeometryParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 995 · function

```
TKinematicGeometryParticleHandleImp<T,d,true> * Chaos::TKinematicGeometryParticleHandleImp::Handle()
```

Возвращает результат KinematicGeometryParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–995

```
995 Возвращает KinematicGeometryParticles->Handle(ParticleIdx)
```

<a id="sym-1410118"></a>

## Chaos::TKinematicGeometryParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 997 · prototype

```
EObjectStateType Chaos::TKinematicGeometryParticleHandleImp::ObjectState() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410371)

<a id="sym-1410119"></a>

## Chaos::TKinematicGeometryParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 998 · function

```
EParticleType Chaos::TKinematicGeometryParticleHandleImp::StaticType()
```

AST · строки 998–998

```
998 Возвращает EParticleType::Kinematic
```

<a id="sym-1410120"></a>

## Chaos::TPBDRigidParticleHandleImp::TPBDRigidParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1022 · function

```
Chaos::TPBDRigidParticleHandleImp::TPBDRigidParticleHandleImp()
```

AST · строки 1022–1025

```
1023 Инициализирует — : TKinematicGeometryParticleHandleImp<T, d, bPersistent>()
1024 Пустое тело функции.
```

<a id="sym-1410121"></a>

## Chaos::TPBDRigidParticleHandleImp::TPBDRigidParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1027 · function

```
Chaos::TPBDRigidParticleHandleImp::TPBDRigidParticleHandleImp(TSerializablePtr<TPBDRigidParticles<T,d>> Particles,int32 InIdx,int32 InGlobalIdx,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 1027–1048

```
1028 Инициализирует — : TKinematicGeometryParticleHandleImp<T, d, bPersistent>(TSerializablePtr<TKinematicGeometryParticles<T, d>>(Particles), InIdx, InGlobalIdx, Params)
1030 Вызывает PBDRigidParticleDefaultConstruct<T, d>(*this, Params)
1031 Вызывает SetCollisionConstraintFlags(0)
1032 Вызывает SetDisabled(Params.bDisabled)
1033 Вызывает SetPreVf(this->GetVf())
1034 Вызывает SetPreWf(this->GetWf())
1035 Вызывает SetSolverBodyIndex(INDEX_NONE)
1036 Вызывает SetP(this->GetX())
1037 Вызывает SetQf(this->GetRf())
1038 Вызывает SetVSmooth(this->GetV())
1039 Вызывает SetWSmooth(this->GetW())
1040 Вызывает SetAcceleration(TVector<T, d>(0))
1041 Вызывает SetAngularAcceleration(TVector<T, d>(0))
1042 Вызывает SetObjectStateLowLevel(Params.bStartSleeping ? EObjectStateType::Sleeping : EObjectStateType::Dynamic)
1043 Вызывает SetPreObjectStateLowLevel(ObjectState())
1044 Вызывает SetSleepType(ESleepType::MaterialSleep)
1045 Вызывает SetSleepCounter(0)
1046 Вызывает SetDisableCounter(0)
1047 Вызывает SetInvIConditioning(TVec3<FRealSingle>(1))
```

<a id="sym-1410122"></a>

## Chaos::TPBDRigidParticleHandleImp::CreateParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1051 · function

```
TUniquePtr<TPBDRigidParticleHandleImp<T,d,bPersistent>> Chaos::TPBDRigidParticleHandleImp::CreateParticleHandle(TSerializablePtr<TPBDRigidParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 1051–1054

```
1053 Возвращает TGeometryParticleHandleImp<T, d, bPersistent>::CreateParticleHandleHelper(InParticles, InParticleIdx, InHandleIdx, Params)
```

<a id="sym-1410123"></a>

## Chaos::TPBDRigidParticleHandleImp::ToSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1056 · function

```
TSerializablePtr<TPBDRigidParticleHandleImp<T,d,bPersistent>> Chaos::TPBDRigidParticleHandleImp::ToSerializable() const
```

AST · строки 1056–1061

```
1058 Объявляет — TSerializablePtr<TPBDRigidParticleHandleImp<T, d, bPersistent>> Serializable;
1059 Вызывает Serializable.SetFromRawLowLevel(this)
1060 Возвращает Serializable
```

<a id="sym-1410124"></a>

## Chaos::TPBDRigidParticleHandleImp::operator TPBDRigidParticleHandleImp<T,d,false>&

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1063 · function

```
Chaos::TPBDRigidParticleHandleImp::operator TPBDRigidParticleHandleImp<T,d,false>&()
```

Границы Ctags · строки 1063–1063

```
1063 Возвращает reinterpret_cast<TPBDRigidParticleHandleImp<T, d, false>&>(*this)
```

<a id="sym-1410125"></a>

## Chaos::TPBDRigidParticleHandleImp::IsKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1065 · function

```
bool Chaos::TPBDRigidParticleHandleImp::IsKinematic() const
```

AST · строки 1065–1065

```
1065 Возвращает ObjectState() == EObjectStateType::Kinematic
```

<a id="sym-1410126"></a>

## Chaos::TPBDRigidParticleHandleImp::IsDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1066 · function

```
bool Chaos::TPBDRigidParticleHandleImp::IsDynamic() const
```

AST · строки 1066–1066

```
1066 Возвращает (ObjectState() == EObjectStateType::Dynamic) || (ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-1410127"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1068 · function

```
const TUniquePtr<TBVHParticles<T,d>> & Chaos::TPBDRigidParticleHandleImp::CollisionParticles() const
```

Возвращает результат PBDRigidParticles->CollisionParticles с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1068–1068

```
1068 Возвращает PBDRigidParticles->CollisionParticles(ParticleIdx)
```

<a id="sym-1410128"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1069 · function

```
TUniquePtr<TBVHParticles<T,d>> & Chaos::TPBDRigidParticleHandleImp::CollisionParticles()
```

Возвращает результат PBDRigidParticles->CollisionParticles с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1069–1069

```
1069 Возвращает PBDRigidParticles->CollisionParticles(ParticleIdx)
```

<a id="sym-1410129"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionParticlesSize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1071 · function

```
int32 Chaos::TPBDRigidParticleHandleImp::CollisionParticlesSize() const
```

Возвращает результат PBDRigidParticles->CollisionParticlesSize с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает PBDRigidParticles->CollisionParticlesSize(ParticleIdx)
```

<a id="sym-1410130"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionParticlesInitIfNeeded

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1072 · function

```
void Chaos::TPBDRigidParticleHandleImp::CollisionParticlesInitIfNeeded()
```

Передаёт управление PBDRigidParticles->CollisionParticlesInitIfNeeded с аргументами ParticleIdx. Сам вызов записан как отдельная инструкция.

AST · строки 1072–1072

```
1072 Вызывает PBDRigidParticles->CollisionParticlesInitIfNeeded(ParticleIdx)
```

<a id="sym-1410131"></a>

## Chaos::TPBDRigidParticleHandleImp::SetCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1073 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetCollisionParticles(TParticles<T,d> && Points)
```

AST · строки 1073–1073

```
1073 Вызывает PBDRigidParticles->SetCollisionParticles(ParticleIdx, MoveTemp(Points))
```

<a id="sym-1410132"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1075 · function

```
int32 Chaos::TPBDRigidParticleHandleImp::CollisionGroup() const
```

Возвращает результат PBDRigidParticles->CollisionGroup с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1075

```
1075 Возвращает PBDRigidParticles->CollisionGroup(ParticleIdx)
```

<a id="sym-1410133"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1076 · function

```
int32 & Chaos::TPBDRigidParticleHandleImp::CollisionGroup()
```

Возвращает результат PBDRigidParticles->CollisionGroup с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1076–1076

```
1076 Возвращает PBDRigidParticles->CollisionGroup(ParticleIdx)
```

<a id="sym-1410134"></a>

## Chaos::TPBDRigidParticleHandleImp::SetCollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1077 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetCollisionGroup(const int32 InCollisionGroup)
```

AST · строки 1077–1077

```
1077 Записывает в PBDRigidParticles->CollisionGroup(ParticleIdx) значение InCollisionGroup
```

<a id="sym-1410135"></a>

## Chaos::TPBDRigidParticleHandleImp::HasCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1079 · function

```
bool Chaos::TPBDRigidParticleHandleImp::HasCollisionConstraintFlag(const ECollisionConstraintFlags Flag) const
```

Возвращает результат PBDRigidParticles->HasCollisionConstraintFlag с аргументами Flag, ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1079

```
1079 Возвращает PBDRigidParticles->HasCollisionConstraintFlag(Flag, ParticleIdx)
```

<a id="sym-1410136"></a>

## Chaos::TPBDRigidParticleHandleImp::AddCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1080 · function

```
void Chaos::TPBDRigidParticleHandleImp::AddCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

Передаёт управление PBDRigidParticles->AddCollisionConstraintFlag с аргументами Flag, ParticleIdx. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1080

```
1080 Вызывает PBDRigidParticles->AddCollisionConstraintFlag(Flag, ParticleIdx)
```

<a id="sym-1410137"></a>

## Chaos::TPBDRigidParticleHandleImp::RemoveCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1081 · function

```
void Chaos::TPBDRigidParticleHandleImp::RemoveCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

Передаёт управление PBDRigidParticles->RemoveCollisionConstraintFlag с аргументами Flag, ParticleIdx. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1081

```
1081 Вызывает PBDRigidParticles->RemoveCollisionConstraintFlag(Flag, ParticleIdx)
```

<a id="sym-1410138"></a>

## Chaos::TPBDRigidParticleHandleImp::SetCollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1082 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetCollisionConstraintFlags(const uint32 Flags)
```

Передаёт управление PBDRigidParticles->SetCollisionConstraintFlags с аргументами ParticleIdx, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 1082–1082

```
1082 Вызывает PBDRigidParticles->SetCollisionConstraintFlags(ParticleIdx, Flags)
```

<a id="sym-1410139"></a>

## Chaos::TPBDRigidParticleHandleImp::CollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1083 · function

```
uint32 Chaos::TPBDRigidParticleHandleImp::CollisionConstraintFlags() const
```

Возвращает результат PBDRigidParticles->CollisionConstraintFlags с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1083

```
1083 Возвращает PBDRigidParticles->CollisionConstraintFlags(ParticleIdx)
```

<a id="sym-1410140"></a>

## Chaos::TPBDRigidParticleHandleImp::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1085 · function

```
bool Chaos::TPBDRigidParticleHandleImp::Disabled() const
```

Возвращает результат PBDRigidParticles->Disabled с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1085

```
1085 Возвращает PBDRigidParticles->Disabled(ParticleIdx)
```

<a id="sym-1410141"></a>

## Chaos::TPBDRigidParticleHandleImp::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1087 · function

```
bool & Chaos::TPBDRigidParticleHandleImp::Disabled()
```

Возвращает результат PBDRigidParticles->DisabledRef с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1087–1087

```
1087 Возвращает PBDRigidParticles->DisabledRef(ParticleIdx)
```

<a id="sym-1410142"></a>

## Chaos::TPBDRigidParticleHandleImp::SetDisabledLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1090 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetDisabledLowLevel(bool disabled)
```

Передаёт управление PBDRigidParticles->SetDisabledLowLevel с аргументами ParticleIdx, disabled. Сам вызов записан как отдельная инструкция.

AST · строки 1090–1090

```
1090 Вызывает PBDRigidParticles->SetDisabledLowLevel(ParticleIdx, disabled)
```

<a id="sym-1410143"></a>

## Chaos::TPBDRigidParticleHandleImp::SetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1091 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetDisabled(const bool InDisabled)
```

AST · строки 1091–1091

```
1091 Записывает в PBDRigidParticles->DisabledRef(ParticleIdx) значение InDisabled
```

<a id="sym-1410144"></a>

## Chaos::TPBDRigidParticleHandleImp::PreV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1094 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::PreV() const
```

Возвращает результат PBDRigidParticles->GetPreV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1094

```
1094 Возвращает PBDRigidParticles->GetPreV(ParticleIdx)
```

<a id="sym-1410145"></a>

## Chaos::TPBDRigidParticleHandleImp::PreV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1096 · function

```
TVector<T,d> Chaos::TPBDRigidParticleHandleImp::PreV()
```

Возвращает результат PBDRigidParticles->GetPreV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1096

```
1096 Возвращает PBDRigidParticles->GetPreV(ParticleIdx)
```

<a id="sym-1410146"></a>

## Chaos::TPBDRigidParticleHandleImp::GetPreV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1097 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::GetPreV() const
```

Возвращает результат PBDRigidParticles->GetPreV с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1097

```
1097 Возвращает PBDRigidParticles->GetPreV(ParticleIdx)
```

<a id="sym-1410147"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPreV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1098 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPreV(const TVector<T,d> & InPreV)
```

Передаёт управление PBDRigidParticles->SetPreV с аргументами ParticleIdx, InPreV. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1098

```
1098 Вызывает PBDRigidParticles->SetPreV(ParticleIdx, InPreV)
```

<a id="sym-1410148"></a>

## Chaos::TPBDRigidParticleHandleImp::GetPreVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1099 · function

```
const TVector<FRealSingle,d> Chaos::TPBDRigidParticleHandleImp::GetPreVf() const
```

Возвращает результат PBDRigidParticles->GetPreVf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1099

```
1099 Возвращает PBDRigidParticles->GetPreVf(ParticleIdx)
```

<a id="sym-1410149"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPreVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1100 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPreVf(const TVector<FRealSingle,d> & InPreV)
```

Передаёт управление PBDRigidParticles->SetPreVf с аргументами ParticleIdx, InPreV. Сам вызов записан как отдельная инструкция.

AST · строки 1100–1100

```
1100 Вызывает PBDRigidParticles->SetPreVf(ParticleIdx, InPreV)
```

<a id="sym-1410150"></a>

## Chaos::TPBDRigidParticleHandleImp::PreW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1103 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::PreW() const
```

Возвращает результат PBDRigidParticles->GetPreW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1103

```
1103 Возвращает PBDRigidParticles->GetPreW(ParticleIdx)
```

<a id="sym-1410151"></a>

## Chaos::TPBDRigidParticleHandleImp::PreW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1105 · function

```
TVector<T,d> Chaos::TPBDRigidParticleHandleImp::PreW()
```

Возвращает результат PBDRigidParticles->GetPreW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1105

```
1105 Возвращает PBDRigidParticles->GetPreW(ParticleIdx)
```

<a id="sym-1410152"></a>

## Chaos::TPBDRigidParticleHandleImp::GetPreW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1106 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::GetPreW() const
```

Возвращает результат PBDRigidParticles->GetPreW с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1106

```
1106 Возвращает PBDRigidParticles->GetPreW(ParticleIdx)
```

<a id="sym-1410153"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPreW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1107 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPreW(const TVector<T,d> & InPreW)
```

Передаёт управление PBDRigidParticles->SetPreW с аргументами ParticleIdx, InPreW. Сам вызов записан как отдельная инструкция.

AST · строки 1107–1107

```
1107 Вызывает PBDRigidParticles->SetPreW(ParticleIdx, InPreW)
```

<a id="sym-1410154"></a>

## Chaos::TPBDRigidParticleHandleImp::GetPreWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1108 · function

```
const TVector<FRealSingle,d> Chaos::TPBDRigidParticleHandleImp::GetPreWf() const
```

Возвращает результат PBDRigidParticles->GetPreWf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1108

```
1108 Возвращает PBDRigidParticles->GetPreWf(ParticleIdx)
```

<a id="sym-1410155"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPreWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1109 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPreWf(const TVector<FRealSingle,d> & InPreW)
```

Передаёт управление PBDRigidParticles->SetPreWf с аргументами ParticleIdx, InPreW. Сам вызов записан как отдельная инструкция.

AST · строки 1109–1109

```
1109 Вызывает PBDRigidParticles->SetPreWf(ParticleIdx, InPreW)
```

<a id="sym-1410156"></a>

## Chaos::TPBDRigidParticleHandleImp::SolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1111 · function

```
int32 Chaos::TPBDRigidParticleHandleImp::SolverBodyIndex() const
```

Возвращает результат PBDRigidParticles->SolverBodyIndex с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1111

```
1111 Возвращает PBDRigidParticles->SolverBodyIndex(ParticleIdx)
```

<a id="sym-1410157"></a>

## Chaos::TPBDRigidParticleHandleImp::SetSolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1112 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetSolverBodyIndex(const int32 InSolverBodyIndex)
```

Передаёт управление PBDRigidParticles->SetSolverBodyIndex с аргументами ParticleIdx, InSolverBodyIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1112–1112

```
1112 Вызывает PBDRigidParticles->SetSolverBodyIndex(ParticleIdx, InSolverBodyIndex)
```

<a id="sym-1410158"></a>

## Chaos::TPBDRigidParticleHandleImp::P

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1115 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::P() const
```

Возвращает результат PBDRigidParticles->GetP с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1115–1115

```
1115 Возвращает PBDRigidParticles->GetP(ParticleIdx)
```

<a id="sym-1410159"></a>

## Chaos::TPBDRigidParticleHandleImp::P

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1117 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::P()
```

Границы Ctags с фрагментами · строки 1117–1121

```
1118 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PBDRigidParticles->P(ParticleIdx);
1120 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1410160"></a>

## Chaos::TPBDRigidParticleHandleImp::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1122 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::GetP() const
```

Возвращает результат PBDRigidParticles->GetP с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1122–1122

```
1122 Возвращает PBDRigidParticles->GetP(ParticleIdx)
```

<a id="sym-1410161"></a>

## Chaos::TPBDRigidParticleHandleImp::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1123 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetP(const TVector<T,d> & InP)
```

Передаёт управление PBDRigidParticles->SetP с аргументами ParticleIdx, InP. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1123

```
1123 Вызывает PBDRigidParticles->SetP(ParticleIdx, InP)
```

<a id="sym-1410162"></a>

## Chaos::TPBDRigidParticleHandleImp::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1126 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticleHandleImp::Q() const
```

Возвращает результат PBDRigidParticles->GetQ с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1126

```
1126 Возвращает PBDRigidParticles->GetQ(ParticleIdx)
```

<a id="sym-1410163"></a>

## Chaos::TPBDRigidParticleHandleImp::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1128 · function

```
TRotation<T,d> Chaos::TPBDRigidParticleHandleImp::Q()
```

Возвращает результат PBDRigidParticles->GetQ с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1128

```
1128 Возвращает PBDRigidParticles->GetQ(ParticleIdx)
```

<a id="sym-1410164"></a>

## Chaos::TPBDRigidParticleHandleImp::GetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1129 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticleHandleImp::GetQ() const
```

Возвращает результат PBDRigidParticles->GetQ с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает PBDRigidParticles->GetQ(ParticleIdx)
```

<a id="sym-1410165"></a>

## Chaos::TPBDRigidParticleHandleImp::SetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1130 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetQ(const TRotation<T,d> & InQ)
```

Передаёт управление PBDRigidParticles->SetQ с аргументами ParticleIdx, InQ. Сам вызов записан как отдельная инструкция.

AST · строки 1130–1130

```
1130 Вызывает PBDRigidParticles->SetQ(ParticleIdx, InQ)
```

<a id="sym-1410166"></a>

## Chaos::TPBDRigidParticleHandleImp::GetQf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1131 · function

```
const TRotation<FRealSingle,d> Chaos::TPBDRigidParticleHandleImp::GetQf() const
```

Возвращает результат PBDRigidParticles->GetQf с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1131–1131

```
1131 Возвращает PBDRigidParticles->GetQf(ParticleIdx)
```

<a id="sym-1410167"></a>

## Chaos::TPBDRigidParticleHandleImp::SetQf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1132 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetQf(const TRotation<FRealSingle,d> & InQ)
```

Передаёт управление PBDRigidParticles->SetQf с аргументами ParticleIdx, InQ. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1132

```
1132 Вызывает PBDRigidParticles->SetQf(ParticleIdx, InQ)
```

<a id="sym-1410168"></a>

## Chaos::TPBDRigidParticleHandleImp::XCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1135 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::XCom() const
```

Возвращает результат PBDRigidParticles->XCom с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1135

```
1135 Возвращает PBDRigidParticles->XCom(ParticleIdx)
```

<a id="sym-1410169"></a>

## Chaos::TPBDRigidParticleHandleImp::PCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1136 · function

```
const TVector<T,d> Chaos::TPBDRigidParticleHandleImp::PCom() const
```

Возвращает результат PBDRigidParticles->PCom с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1136–1136

```
1136 Возвращает PBDRigidParticles->PCom(ParticleIdx)
```

<a id="sym-1410170"></a>

## Chaos::TPBDRigidParticleHandleImp::RCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1139 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticleHandleImp::RCom() const
```

Возвращает результат PBDRigidParticles->RCom с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1139

```
1139 Возвращает PBDRigidParticles->RCom(ParticleIdx)
```

<a id="sym-1410171"></a>

## Chaos::TPBDRigidParticleHandleImp::QCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1140 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticleHandleImp::QCom() const
```

Возвращает результат PBDRigidParticles->QCom с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1140–1140

```
1140 Возвращает PBDRigidParticles->QCom(ParticleIdx)
```

<a id="sym-1410172"></a>

## Chaos::TPBDRigidParticleHandleImp::InitTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1143 · function

```
void Chaos::TPBDRigidParticleHandleImp::InitTransform(const FVec3 & InP,const FRotation3 & InQ)
```

AST · строки 1143–1149

```
1145 Вызывает SetX(InP)
1146 Вызывает SetR(InQ)
1147 Вызывает SetP(InP)
1148 Вызывает SetQ(InQ)
```

<a id="sym-1410173"></a>

## Chaos::TPBDRigidParticleHandleImp::SetTransformPQCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1152 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetTransformPQCom(const TVector<T,d> & InPCom,const TRotation<T,d> & InQCom)
```

Передаёт управление PBDRigidParticles->SetTransformPQCom с аргументами ParticleIdx, InPCom, InQCom. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1152

```
1152 Вызывает PBDRigidParticles->SetTransformPQCom(ParticleIdx, InPCom, InQCom)
```

<a id="sym-1410174"></a>

## Chaos::TPBDRigidParticleHandleImp::GetTransformPQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1154 · function

```
FRigidTransform3 Chaos::TPBDRigidParticleHandleImp::GetTransformPQ() const
```

AST · строки 1154–1154

```
1154 Возвращает FRigidTransform3(GetP(), GetQ())
```

<a id="sym-1410175"></a>

## Chaos::TPBDRigidParticleHandleImp::GetTransformXRCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1156 · function

```
FRigidTransform3 Chaos::TPBDRigidParticleHandleImp::GetTransformXRCom() const
```

AST · строки 1156–1156

```
1156 Возвращает FRigidTransform3(XCom(), RCom())
```

<a id="sym-1410176"></a>

## Chaos::TPBDRigidParticleHandleImp::GetTransformPQCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1158 · function

```
FRigidTransform3 Chaos::TPBDRigidParticleHandleImp::GetTransformPQCom() const
```

AST · строки 1158–1158

```
1158 Возвращает FRigidTransform3(PCom(), QCom())
```

<a id="sym-1410177"></a>

## Chaos::TPBDRigidParticleHandleImp::VSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1160 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::VSmooth() const
```

Возвращает результат PBDRigidParticles->VSmooth с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1160–1160

```
1160 Возвращает PBDRigidParticles->VSmooth(ParticleIdx)
```

<a id="sym-1410178"></a>

## Chaos::TPBDRigidParticleHandleImp::VSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1161 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::VSmooth()
```

Возвращает результат PBDRigidParticles->VSmooth с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1161–1161

```
1161 Возвращает PBDRigidParticles->VSmooth(ParticleIdx)
```

<a id="sym-1410179"></a>

## Chaos::TPBDRigidParticleHandleImp::SetVSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1162 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetVSmooth(const TVector<T,d> & InVSmooth)
```

AST · строки 1162–1162

```
1162 Записывает в PBDRigidParticles->VSmooth(ParticleIdx) значение InVSmooth
```

<a id="sym-1410180"></a>

## Chaos::TPBDRigidParticleHandleImp::WSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1164 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::WSmooth() const
```

Возвращает результат PBDRigidParticles->WSmooth с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1164–1164

```
1164 Возвращает PBDRigidParticles->WSmooth(ParticleIdx)
```

<a id="sym-1410181"></a>

## Chaos::TPBDRigidParticleHandleImp::WSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1165 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::WSmooth()
```

Возвращает результат PBDRigidParticles->WSmooth с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1165–1165

```
1165 Возвращает PBDRigidParticles->WSmooth(ParticleIdx)
```

<a id="sym-1410182"></a>

## Chaos::TPBDRigidParticleHandleImp::SetWSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1166 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetWSmooth(const TVector<T,d> & InWSmooth)
```

AST · строки 1166–1166

```
1166 Записывает в PBDRigidParticles->WSmooth(ParticleIdx) значение InWSmooth
```

<a id="sym-1410183"></a>

## Chaos::TPBDRigidParticleHandleImp::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1168 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::Acceleration() const
```

Возвращает результат PBDRigidParticles->Acceleration с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1168–1168

```
1168 Возвращает PBDRigidParticles->Acceleration(ParticleIdx)
```

<a id="sym-1410184"></a>

## Chaos::TPBDRigidParticleHandleImp::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1169 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::Acceleration()
```

Возвращает результат PBDRigidParticles->Acceleration с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1169–1169

```
1169 Возвращает PBDRigidParticles->Acceleration(ParticleIdx)
```

<a id="sym-1410185"></a>

## Chaos::TPBDRigidParticleHandleImp::SetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1170 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetAcceleration(const TVector<T,d> & InAcceleration)
```

AST · строки 1170–1170

```
1170 Записывает в PBDRigidParticles->Acceleration(ParticleIdx) значение InAcceleration
```

<a id="sym-1410186"></a>

## Chaos::TPBDRigidParticleHandleImp::AddForce

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1172 · function

```
void Chaos::TPBDRigidParticleHandleImp::AddForce(const TVector<T,d> & InF,bool bInvalidate=true)
```

AST · строки 1172–1175

```
1174 Вызывает SetAcceleration(Acceleration() + InF * InvM())
```

<a id="sym-1410187"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1177 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::AngularAcceleration() const
```

Возвращает результат PBDRigidParticles->AngularAcceleration с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1177–1177

```
1177 Возвращает PBDRigidParticles->AngularAcceleration(ParticleIdx)
```

<a id="sym-1410188"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1178 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::AngularAcceleration()
```

Возвращает результат PBDRigidParticles->AngularAcceleration с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1178–1178

```
1178 Возвращает PBDRigidParticles->AngularAcceleration(ParticleIdx)
```

<a id="sym-1410189"></a>

## Chaos::TPBDRigidParticleHandleImp::SetAngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1179 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetAngularAcceleration(const TVector<T,d> & InAngularAcceleration)
```

AST · строки 1179–1179

```
1179 Записывает в PBDRigidParticles->AngularAcceleration(ParticleIdx) значение InAngularAcceleration
```

<a id="sym-1410190"></a>

## Chaos::TPBDRigidParticleHandleImp::AddTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1181 · prototype

```
void Chaos::TPBDRigidParticleHandleImp::AddTorque(const TVector<T,d> & InTorque,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398215)

<a id="sym-1410191"></a>

## Chaos::TPBDRigidParticleHandleImp::SetTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1182 · prototype

```
void Chaos::TPBDRigidParticleHandleImp::SetTorque(const TVector<T,d> & InTorque,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398216)

<a id="sym-1410192"></a>

## Chaos::TPBDRigidParticleHandleImp::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1184 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::LinearImpulseVelocity() const
```

Возвращает результат PBDRigidParticles->LinearImpulseVelocity с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1184–1184

```
1184 Возвращает PBDRigidParticles->LinearImpulseVelocity(ParticleIdx)
```

<a id="sym-1410193"></a>

## Chaos::TPBDRigidParticleHandleImp::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1185 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::LinearImpulseVelocity()
```

Возвращает результат PBDRigidParticles->LinearImpulseVelocity с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1185–1185

```
1185 Возвращает PBDRigidParticles->LinearImpulseVelocity(ParticleIdx)
```

<a id="sym-1410194"></a>

## Chaos::TPBDRigidParticleHandleImp::SetLinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1186 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetLinearImpulseVelocity(const TVector<T,d> & InLinearImpulseVelocity,bool bInvalidate=false)
```

AST · строки 1186–1186

```
1186 Записывает в PBDRigidParticles->LinearImpulseVelocity(ParticleIdx) значение InLinearImpulseVelocity
```

<a id="sym-1410195"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1188 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::AngularImpulseVelocity() const
```

Возвращает результат PBDRigidParticles->AngularImpulseVelocity с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1188–1188

```
1188 Возвращает PBDRigidParticles->AngularImpulseVelocity(ParticleIdx)
```

<a id="sym-1410196"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1189 · function

```
TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::AngularImpulseVelocity()
```

Возвращает результат PBDRigidParticles->AngularImpulseVelocity с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1189–1189

```
1189 Возвращает PBDRigidParticles->AngularImpulseVelocity(ParticleIdx)
```

<a id="sym-1410197"></a>

## Chaos::TPBDRigidParticleHandleImp::SetAngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1190 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetAngularImpulseVelocity(const TVector<T,d> & InAngularImpulseVelocity,bool bInvalidate=false)
```

AST · строки 1190–1190

```
1190 Записывает в PBDRigidParticles->AngularImpulseVelocity(ParticleIdx) значение InAngularImpulseVelocity
```

<a id="sym-1410198"></a>

## Chaos::TPBDRigidParticleHandleImp::SetDynamics

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1192 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetDynamics(const FParticleDynamics & Dynamics)
```

AST · строки 1192–1198

```
1194 Вызывает SetAcceleration(Dynamics.Acceleration())
1195 Вызывает SetAngularAcceleration(Dynamics.AngularAcceleration())
1196 Вызывает SetLinearImpulseVelocity(Dynamics.LinearImpulseVelocity())
1197 Вызывает SetAngularImpulseVelocity(Dynamics.AngularImpulseVelocity())
```

<a id="sym-1410199"></a>

## Chaos::TPBDRigidParticleHandleImp::SetMassProps

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1200 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetMassProps(const FParticleMassProps & Props)
```

AST · строки 1200–1210

```
1202 Вызывает SetCenterOfMass(Props.CenterOfMass())
1203 Вызывает SetRotationOfMass(Props.RotationOfMass())
1204 Вызывает SetI(Props.I())
1205 Вызывает SetInvI(Props.InvI())
1206 Вызывает SetM(Props.M())
1207 Вызывает SetInvM(Props.InvM())
1209 Вызывает SetInertiaConditioningDirty()
```

<a id="sym-1410200"></a>

## Chaos::TPBDRigidParticleHandleImp::SetDynamicMisc

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1213 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetDynamicMisc(const FParticleDynamicMisc & DynamicMisc,FPBDRigidsEvolutionBase & Evolution)
```

AST · строки 1213–1213

```
1213 Пустое тело функции.
```

<a id="sym-1410201"></a>

## Chaos::TPBDRigidParticleHandleImp::ResetSmoothedVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1215 · function

```
void Chaos::TPBDRigidParticleHandleImp::ResetSmoothedVelocities()
```

AST · строки 1215–1219

```
1217 Вызывает SetVSmooth(GetV())
1218 Вызывает SetWSmooth(GetW())
```

<a id="sym-1410202"></a>

## Chaos::TPBDRigidParticleHandleImp::I

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1222 · function

```
const TVec3<FRealSingle> & Chaos::TPBDRigidParticleHandleImp::I() const
```

Возвращает результат PBDRigidParticles->I с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1222–1222

```
1222 Возвращает PBDRigidParticles->I(ParticleIdx)
```

<a id="sym-1410203"></a>

## Chaos::TPBDRigidParticleHandleImp::I

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1223 · function

```
TVec3<FRealSingle> & Chaos::TPBDRigidParticleHandleImp::I()
```

Возвращает результат PBDRigidParticles->I с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1223–1223

```
1223 Возвращает PBDRigidParticles->I(ParticleIdx)
```

<a id="sym-1410204"></a>

## Chaos::TPBDRigidParticleHandleImp::SetI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1224 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetI(const TVec3<FRealSingle> & InI)
```

AST · строки 1224–1224

```
1224 Записывает в PBDRigidParticles->I(ParticleIdx) значение InI
```

<a id="sym-1410205"></a>

## Chaos::TPBDRigidParticleHandleImp::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1227 · function

```
const TVec3<FRealSingle> & Chaos::TPBDRigidParticleHandleImp::InvI() const
```

Возвращает результат PBDRigidParticles->InvI с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1227–1227

```
1227 Возвращает PBDRigidParticles->InvI(ParticleIdx)
```

<a id="sym-1410206"></a>

## Chaos::TPBDRigidParticleHandleImp::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1228 · function

```
TVec3<FRealSingle> & Chaos::TPBDRigidParticleHandleImp::InvI()
```

Возвращает результат PBDRigidParticles->InvI с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1228–1228

```
1228 Возвращает PBDRigidParticles->InvI(ParticleIdx)
```

<a id="sym-1410207"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1229 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInvI(const TVec3<FRealSingle> & InInvI)
```

AST · строки 1229–1229

```
1229 Записывает в PBDRigidParticles->InvI(ParticleIdx) значение InInvI
```

<a id="sym-1410208"></a>

## Chaos::TPBDRigidParticleHandleImp::M

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1231 · function

```
T Chaos::TPBDRigidParticleHandleImp::M() const
```

Возвращает результат PBDRigidParticles->M с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1231

```
1231 Возвращает PBDRigidParticles->M(ParticleIdx)
```

<a id="sym-1410209"></a>

## Chaos::TPBDRigidParticleHandleImp::M

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1232 · function

```
T & Chaos::TPBDRigidParticleHandleImp::M()
```

Возвращает результат PBDRigidParticles->M с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1232–1232

```
1232 Возвращает PBDRigidParticles->M(ParticleIdx)
```

<a id="sym-1410210"></a>

## Chaos::TPBDRigidParticleHandleImp::SetM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1233 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetM(const T & InM)
```

AST · строки 1233–1233

```
1233 Записывает в PBDRigidParticles->M(ParticleIdx) значение InM
```

<a id="sym-1410211"></a>

## Chaos::TPBDRigidParticleHandleImp::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1235 · function

```
T Chaos::TPBDRigidParticleHandleImp::InvM() const
```

Возвращает результат PBDRigidParticles->InvM с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1235

```
1235 Возвращает PBDRigidParticles->InvM(ParticleIdx)
```

<a id="sym-1410212"></a>

## Chaos::TPBDRigidParticleHandleImp::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1236 · function

```
T & Chaos::TPBDRigidParticleHandleImp::InvM()
```

Возвращает результат PBDRigidParticles->InvM с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1236–1236

```
1236 Возвращает PBDRigidParticles->InvM(ParticleIdx)
```

<a id="sym-1410213"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1237 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInvM(const T & InInvM)
```

AST · строки 1237–1237

```
1237 Записывает в PBDRigidParticles->InvM(ParticleIdx) значение InInvM
```

<a id="sym-1410214"></a>

## Chaos::TPBDRigidParticleHandleImp::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1239 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticleHandleImp::CenterOfMass() const
```

Возвращает результат PBDRigidParticles->CenterOfMass с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1239–1239

```
1239 Возвращает PBDRigidParticles->CenterOfMass(ParticleIdx)
```

<a id="sym-1410215"></a>

## Chaos::TPBDRigidParticleHandleImp::SetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1240 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetCenterOfMass(const TVector<T,d> & InCenterOfMass,bool bInvalidate=false)
```

AST · строки 1240–1240

```
1240 Записывает в PBDRigidParticles->CenterOfMass(ParticleIdx) значение InCenterOfMass
```

<a id="sym-1410216"></a>

## Chaos::TPBDRigidParticleHandleImp::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1242 · function

```
const TRotation<T,d> & Chaos::TPBDRigidParticleHandleImp::RotationOfMass() const
```

Возвращает результат PBDRigidParticles->RotationOfMass с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1242–1242

```
1242 Возвращает PBDRigidParticles->RotationOfMass(ParticleIdx)
```

<a id="sym-1410217"></a>

## Chaos::TPBDRigidParticleHandleImp::SetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1243 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetRotationOfMass(const TRotation<T,d> & InRotationOfMass,bool bInvalidate=false)
```

AST · строки 1243–1243

```
1243 Записывает в PBDRigidParticles->RotationOfMass(ParticleIdx) значение InRotationOfMass
```

<a id="sym-1410218"></a>

## Chaos::TPBDRigidParticleHandleImp::InvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1247 · function

```
const TVec3<FRealSingle> & Chaos::TPBDRigidParticleHandleImp::InvIConditioning() const
```

Возвращает результат PBDRigidParticles->InvIConditioning с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1247–1247

```
1247 Возвращает PBDRigidParticles->InvIConditioning(ParticleIdx)
```

<a id="sym-1410219"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1248 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInvIConditioning(const TVec3<FRealSingle> & InInvIConditioning)
```

AST · строки 1248–1248

```
1248 Записывает в PBDRigidParticles->InvIConditioning(ParticleIdx) значение InInvIConditioning
```

<a id="sym-1410220"></a>

## Chaos::TPBDRigidParticleHandleImp::ConditionedInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1251 · function

```
TVec3<FRealSingle> Chaos::TPBDRigidParticleHandleImp::ConditionedInvI() const
```

AST · строки 1251–1251

```
1251 Возвращает InvIConditioning() * InvI()
```

<a id="sym-1410221"></a>

## Chaos::TPBDRigidParticleHandleImp::ConditionedI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1252 · function

```
TVec3<FRealSingle> Chaos::TPBDRigidParticleHandleImp::ConditionedI() const
```

AST · строки 1252–1252

```
1252 Возвращает I() / InvIConditioning()
```

<a id="sym-1410222"></a>

## Chaos::TPBDRigidParticleHandleImp::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1254 · function

```
T Chaos::TPBDRigidParticleHandleImp::LinearEtherDrag() const
```

Возвращает результат PBDRigidParticles->LinearEtherDrag с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1254–1254

```
1254 Возвращает PBDRigidParticles->LinearEtherDrag(ParticleIdx)
```

<a id="sym-1410223"></a>

## Chaos::TPBDRigidParticleHandleImp::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1255 · function

```
T & Chaos::TPBDRigidParticleHandleImp::LinearEtherDrag()
```

Возвращает результат PBDRigidParticles->LinearEtherDrag с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1255–1255

```
1255 Возвращает PBDRigidParticles->LinearEtherDrag(ParticleIdx)
```

<a id="sym-1410224"></a>

## Chaos::TPBDRigidParticleHandleImp::SetLinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1256 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetLinearEtherDrag(const T & InLinearEtherDrag)
```

AST · строки 1256–1256

```
1256 Записывает в PBDRigidParticles->LinearEtherDrag(ParticleIdx) значение InLinearEtherDrag
```

<a id="sym-1410225"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1258 · function

```
T Chaos::TPBDRigidParticleHandleImp::AngularEtherDrag() const
```

Возвращает результат PBDRigidParticles->AngularEtherDrag с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1258

```
1258 Возвращает PBDRigidParticles->AngularEtherDrag(ParticleIdx)
```

<a id="sym-1410226"></a>

## Chaos::TPBDRigidParticleHandleImp::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1259 · function

```
T & Chaos::TPBDRigidParticleHandleImp::AngularEtherDrag()
```

Возвращает результат PBDRigidParticles->AngularEtherDrag с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1259–1259

```
1259 Возвращает PBDRigidParticles->AngularEtherDrag(ParticleIdx)
```

<a id="sym-1410227"></a>

## Chaos::TPBDRigidParticleHandleImp::SetAngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1260 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetAngularEtherDrag(const T & InAngularEtherDrag)
```

AST · строки 1260–1260

```
1260 Записывает в PBDRigidParticles->AngularEtherDrag(ParticleIdx) значение InAngularEtherDrag
```

<a id="sym-1410228"></a>

## Chaos::TPBDRigidParticleHandleImp::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1262 · function

```
T Chaos::TPBDRigidParticleHandleImp::MaxLinearSpeedSq() const
```

Возвращает результат PBDRigidParticles->MaxLinearSpeedSq с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1262

```
1262 Возвращает PBDRigidParticles->MaxLinearSpeedSq(ParticleIdx)
```

<a id="sym-1410229"></a>

## Chaos::TPBDRigidParticleHandleImp::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1263 · function

```
T & Chaos::TPBDRigidParticleHandleImp::MaxLinearSpeedSq()
```

Возвращает результат PBDRigidParticles->MaxLinearSpeedSq с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1263–1263

```
1263 Возвращает PBDRigidParticles->MaxLinearSpeedSq(ParticleIdx)
```

<a id="sym-1410230"></a>

## Chaos::TPBDRigidParticleHandleImp::SetMaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1264 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetMaxLinearSpeedSq(const T & InMaxLinearSpeed)
```

AST · строки 1264–1264

```
1264 Записывает в PBDRigidParticles->MaxLinearSpeedSq(ParticleIdx) значение InMaxLinearSpeed
```

<a id="sym-1410231"></a>

## Chaos::TPBDRigidParticleHandleImp::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1266 · function

```
T Chaos::TPBDRigidParticleHandleImp::MaxAngularSpeedSq() const
```

Возвращает результат PBDRigidParticles->MaxAngularSpeedSq с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1266

```
1266 Возвращает PBDRigidParticles->MaxAngularSpeedSq(ParticleIdx)
```

<a id="sym-1410232"></a>

## Chaos::TPBDRigidParticleHandleImp::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1267 · function

```
T & Chaos::TPBDRigidParticleHandleImp::MaxAngularSpeedSq()
```

Возвращает результат PBDRigidParticles->MaxAngularSpeedSq с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1267–1267

```
1267 Возвращает PBDRigidParticles->MaxAngularSpeedSq(ParticleIdx)
```

<a id="sym-1410233"></a>

## Chaos::TPBDRigidParticleHandleImp::SetMaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1268 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetMaxAngularSpeedSq(const T & InMaxAngularSpeed)
```

AST · строки 1268–1268

```
1268 Записывает в PBDRigidParticles->MaxAngularSpeedSq(ParticleIdx) значение InMaxAngularSpeed
```

<a id="sym-1410234"></a>

## Chaos::TPBDRigidParticleHandleImp::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1270 · function

```
FRealSingle Chaos::TPBDRigidParticleHandleImp::InitialOverlapDepenetrationVelocity() const
```

Возвращает результат PBDRigidParticles->InitialOverlapDepenetrationVelocity с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1270–1270

```
1270 Возвращает PBDRigidParticles->InitialOverlapDepenetrationVelocity(ParticleIdx)
```

<a id="sym-1410235"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1271 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInitialOverlapDepenetrationVelocity(FRealSingle InVel)
```

AST · строки 1271–1271

```
1271 Записывает в PBDRigidParticles->InitialOverlapDepenetrationVelocity(ParticleIdx) значение InVel
```

<a id="sym-1410236"></a>

## Chaos::TPBDRigidParticleHandleImp::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1273 · function

```
FRealSingle Chaos::TPBDRigidParticleHandleImp::SleepThresholdMultiplier() const
```

Возвращает результат PBDRigidParticles->SleepThresholdMultiplier с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1273

```
1273 Возвращает PBDRigidParticles->SleepThresholdMultiplier(ParticleIdx)
```

<a id="sym-1410237"></a>

## Chaos::TPBDRigidParticleHandleImp::SetSleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1274 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetSleepThresholdMultiplier(FRealSingle Multiplier)
```

AST · строки 1274–1274

```
1274 Записывает в PBDRigidParticles->SleepThresholdMultiplier(ParticleIdx) значение Multiplier
```

<a id="sym-1410238"></a>

## Chaos::TPBDRigidParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1276 · function

```
EObjectStateType Chaos::TPBDRigidParticleHandleImp::ObjectState() const
```

Возвращает результат PBDRigidParticles->ObjectState с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1276

```
1276 Возвращает PBDRigidParticles->ObjectState(ParticleIdx)
```

<a id="sym-1410239"></a>

## Chaos::TPBDRigidParticleHandleImp::PreObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1277 · function

```
EObjectStateType Chaos::TPBDRigidParticleHandleImp::PreObjectState() const
```

Возвращает результат PBDRigidParticles->PreObjectState с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1277

```
1277 Возвращает PBDRigidParticles->PreObjectState(ParticleIdx)
```

<a id="sym-1410240"></a>

## Chaos::TPBDRigidParticleHandleImp::SetObjectStateLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1279 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetObjectStateLowLevel(EObjectStateType InState)
```

Передаёт управление PBDRigidParticles->SetObjectState с аргументами ParticleIdx, InState. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1279

```
1279 Вызывает PBDRigidParticles->SetObjectState(ParticleIdx, InState)
```

<a id="sym-1410241"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPreObjectStateLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1280 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPreObjectStateLowLevel(EObjectStateType InState)
```

AST · строки 1280–1280

```
1280 Записывает в PBDRigidParticles->PreObjectState(ParticleIdx) значение InState
```

<a id="sym-1410242"></a>

## Chaos::TPBDRigidParticleHandleImp::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1282 · function

```
bool Chaos::TPBDRigidParticleHandleImp::IsSleeping() const
```

AST · строки 1282–1282

```
1282 Возвращает ObjectState() == EObjectStateType::Sleeping
```

<a id="sym-1410243"></a>

## Chaos::TPBDRigidParticleHandleImp::WasSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1283 · function

```
bool Chaos::TPBDRigidParticleHandleImp::WasSleeping() const
```

AST · строки 1283–1283

```
1283 Возвращает PreObjectState() == EObjectStateType::Sleeping
```

<a id="sym-1410244"></a>

## Chaos::TPBDRigidParticleHandleImp::Sleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1285 · function

```
bool Chaos::TPBDRigidParticleHandleImp::Sleeping() const
```

Возвращает результат PBDRigidParticles->Sleeping с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1285

```
1285 Возвращает PBDRigidParticles->Sleeping(ParticleIdx)
```

<a id="sym-1410245"></a>

## Chaos::TPBDRigidParticleHandleImp::SetSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1286 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetSleeping(bool bSleeping)
```

Передаёт управление PBDRigidParticles->SetSleeping с аргументами ParticleIdx, bSleeping. Сам вызов записан как отдельная инструкция.

AST · строки 1286–1286

```
1286 Вызывает PBDRigidParticles->SetSleeping(ParticleIdx, bSleeping)
```

<a id="sym-1410246"></a>

## Chaos::TPBDRigidParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1289 · function

```
const TPBDRigidParticleHandleImp<T,d,true> * Chaos::TPBDRigidParticleHandleImp::Handle() const
```

Возвращает результат PBDRigidParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1289

```
1289 Возвращает PBDRigidParticles->Handle(ParticleIdx)
```

<a id="sym-1410247"></a>

## Chaos::TPBDRigidParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1290 · function

```
TPBDRigidParticleHandleImp<T,d,true> * Chaos::TPBDRigidParticleHandleImp::Handle()
```

Возвращает результат PBDRigidParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1290

```
1290 Возвращает PBDRigidParticles->Handle(ParticleIdx)
```

<a id="sym-1410248"></a>

## Chaos::TPBDRigidParticleHandleImp::ControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1292 · function

```
FRigidParticleControlFlags Chaos::TPBDRigidParticleHandleImp::ControlFlags() const
```

Возвращает результат PBDRigidParticles->ControlFlags с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает PBDRigidParticles->ControlFlags(ParticleIdx)
```

<a id="sym-1410249"></a>

## Chaos::TPBDRigidParticleHandleImp::SetControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1298 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetControlFlags(const FRigidParticleControlFlags Flags)
```

AST · строки 1298–1301

```
1300 Записывает в PBDRigidParticles->ControlFlags(ParticleIdx) значение Flags
```

<a id="sym-1410250"></a>

## Chaos::TPBDRigidParticleHandleImp::GravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1303 · function

```
bool Chaos::TPBDRigidParticleHandleImp::GravityEnabled() const
```

AST · строки 1303–1306

```
1305 Возвращает ControlFlags().GetGravityEnabled()
```

<a id="sym-1410251"></a>

## Chaos::TPBDRigidParticleHandleImp::SetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1308 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetGravityEnabled(bool bEnabled)
```

AST · строки 1308–1311

```
1310 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetGravityEnabled(bEnabled)
```

<a id="sym-1410252"></a>

## Chaos::TPBDRigidParticleHandleImp::GravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1313 · function

```
int32 Chaos::TPBDRigidParticleHandleImp::GravityGroupIndex() const
```

AST · строки 1313–1316

```
1315 Возвращает ControlFlags().GetGravityGroupIndex()
```

<a id="sym-1410253"></a>

## Chaos::TPBDRigidParticleHandleImp::SetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1318 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetGravityGroupIndex(int32 GravityGroupIndex)
```

AST · строки 1318–1321

```
1320 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetGravityGroupIndex(GravityGroupIndex)
```

<a id="sym-1410254"></a>

## Chaos::TPBDRigidParticleHandleImp::UpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1323 · function

```
bool Chaos::TPBDRigidParticleHandleImp::UpdateKinematicFromSimulation() const
```

AST · строки 1323–1326

```
1325 Возвращает ControlFlags().GetUpdateKinematicFromSimulation()
```

<a id="sym-1410255"></a>

## Chaos::TPBDRigidParticleHandleImp::SetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1328 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

AST · строки 1328–1331

```
1330 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1410256"></a>

## Chaos::TPBDRigidParticleHandleImp::GyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1333 · function

```
bool Chaos::TPBDRigidParticleHandleImp::GyroscopicTorqueEnabled() const
```

AST · строки 1333–1336

```
1335 Возвращает ControlFlags().GetGyroscopicTorqueEnabled()
```

<a id="sym-1410257"></a>

## Chaos::TPBDRigidParticleHandleImp::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1338 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetGyroscopicTorqueEnabled(bool bEnabled)
```

AST · строки 1338–1341

```
1340 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetGyroscopicTorqueEnabled(bEnabled)
```

<a id="sym-1410258"></a>

## Chaos::TPBDRigidParticleHandleImp::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1343 · function

```
bool Chaos::TPBDRigidParticleHandleImp::CCDEnabled() const
```

AST · строки 1343–1346

```
1345 Возвращает ControlFlags().GetCCDEnabled()
```

<a id="sym-1410259"></a>

## Chaos::TPBDRigidParticleHandleImp::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1348 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetCCDEnabled(bool bEnabled)
```

AST · строки 1348–1351

```
1350 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetCCDEnabled(bEnabled)
```

<a id="sym-1410260"></a>

## Chaos::TPBDRigidParticleHandleImp::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1353 · function

```
bool Chaos::TPBDRigidParticleHandleImp::MACDEnabled() const
```

AST · строки 1353–1356

```
1355 Возвращает ControlFlags().GetMACDEnabled()
```

<a id="sym-1410261"></a>

## Chaos::TPBDRigidParticleHandleImp::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1358 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetMACDEnabled(bool bEnabled)
```

AST · строки 1358–1361

```
1360 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetMACDEnabled(bEnabled)
```

<a id="sym-1410262"></a>

## Chaos::TPBDRigidParticleHandleImp::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1363 · function

```
bool Chaos::TPBDRigidParticleHandleImp::PartialIslandSleepAllowed() const
```

AST · строки 1363–1366

```
1365 Возвращает ControlFlags().GetPartialIslandSleepAllowed()
```

<a id="sym-1410263"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1368 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPartialIslandSleepAllowed(bool bEnabled)
```

AST · строки 1368–1371

```
1370 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetPartialIslandSleepAllowed(bEnabled)
```

<a id="sym-1410264"></a>

## Chaos::TPBDRigidParticleHandleImp::IterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1373 · function

```
Private::FIterationSettings Chaos::TPBDRigidParticleHandleImp::IterationSettings() const
```

Возвращает результат PBDRigidParticles->ParticleIterationCounts с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1373–1376

```
1375 Возвращает PBDRigidParticles->ParticleIterationCounts(ParticleIdx)
```

<a id="sym-1410265"></a>

## Chaos::TPBDRigidParticleHandleImp::SetIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1378 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetIterationSettings(const Private::FIterationSettings & IterationSettingsIn)
```

AST · строки 1378–1381

```
1380 Записывает в PBDRigidParticles->ParticleIterationCounts(ParticleIdx) значение IterationSettingsIn
```

<a id="sym-1410266"></a>

## Chaos::TPBDRigidParticleHandleImp::SetPositionSolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1383 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetPositionSolverIterations(const int32 PositionIterationsIn)
```

AST · строки 1383–1386

```
1385 Вызывает PBDRigidParticles->ParticleIterationCounts(ParticleIdx).SetNumPositionIterations(PositionIterationsIn)
```

<a id="sym-1410267"></a>

## Chaos::TPBDRigidParticleHandleImp::SetVelocitySolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1388 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetVelocitySolverIterations(const int32 VelocityIterationsIn)
```

AST · строки 1388–1391

```
1390 Вызывает PBDRigidParticles->ParticleIterationCounts(ParticleIdx).SetNumVelocityIterations(VelocityIterationsIn)
```

<a id="sym-1410268"></a>

## Chaos::TPBDRigidParticleHandleImp::SetProjectionSolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1393 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetProjectionSolverIterations(const int32 ProjectionIterationsIn)
```

AST · строки 1393–1396

```
1395 Вызывает PBDRigidParticles->ParticleIterationCounts(ParticleIdx).SetNumProjectionIterations(ProjectionIterationsIn)
```

<a id="sym-1410269"></a>

## Chaos::TPBDRigidParticleHandleImp::OneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1398 · function

```
bool Chaos::TPBDRigidParticleHandleImp::OneWayInteraction() const
```

AST · строки 1398–1401

```
1400 Возвращает ControlFlags().GetOneWayInteractionEnabled()
```

<a id="sym-1410270"></a>

## Chaos::TPBDRigidParticleHandleImp::SetOneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1403 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetOneWayInteraction(bool bEnabled)
```

AST · строки 1403–1406

```
1405 Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetOneWayInteractionEnabled(bEnabled)
```

<a id="sym-1410271"></a>

## Chaos::TPBDRigidParticleHandleImp::InertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1408 · function

```
bool Chaos::TPBDRigidParticleHandleImp::InertiaConditioningEnabled() const
```

AST · строки 1408–1411

```
1410 Возвращает ControlFlags().GetInertiaConditioningEnabled()
```

<a id="sym-1410272"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1413 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInertiaConditioningEnabled(bool bEnabled)
```

AST · строки 1413–1422

```
1417 Если (bEnabled != InertiaConditioningEnabled())
1419   Вызывает PBDRigidParticles->ControlFlags(ParticleIdx).SetInertiaConditioningEnabled(bEnabled)
1420   Вызывает SetInertiaConditioningDirty()
```

<a id="sym-1410273"></a>

## Chaos::TPBDRigidParticleHandleImp::InertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1424 · function

```
bool Chaos::TPBDRigidParticleHandleImp::InertiaConditioningDirty()
```

AST · строки 1424–1427

```
1426 Возвращает PBDRigidParticles->TransientFlags(ParticleIdx).GetInertiaConditioningDirty()
```

<a id="sym-1410274"></a>

## Chaos::TPBDRigidParticleHandleImp::SetInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1429 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetInertiaConditioningDirty()
```

AST · строки 1429–1432

```
1431 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).SetInertiaConditioningDirty()
```

<a id="sym-1410275"></a>

## Chaos::TPBDRigidParticleHandleImp::ClearInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1434 · function

```
void Chaos::TPBDRigidParticleHandleImp::ClearInertiaConditioningDirty()
```

AST · строки 1434–1437

```
1436 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).ClearInertiaConditioningDirty()
```

<a id="sym-1410276"></a>

## Chaos::TPBDRigidParticleHandleImp::UseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1439 · function

```
bool Chaos::TPBDRigidParticleHandleImp::UseIgnoreCollisionManager() const
```

AST · строки 1439–1442

```
1441 Возвращает PBDRigidParticles->TransientFlags(ParticleIdx).GetUseIgnoreCollisionManager()
```

<a id="sym-1410277"></a>

## Chaos::TPBDRigidParticleHandleImp::SetUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1444 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetUseIgnoreCollisionManager()
```

AST · строки 1444–1447

```
1446 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).SetUseIgnoreCollisionManager()
```

<a id="sym-1410278"></a>

## Chaos::TPBDRigidParticleHandleImp::ClearUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1449 · function

```
void Chaos::TPBDRigidParticleHandleImp::ClearUseIgnoreCollisionManager()
```

AST · строки 1449–1452

```
1451 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).ClearUseIgnoreCollisionManager()
```

<a id="sym-1410279"></a>

## Chaos::TPBDRigidParticleHandleImp::IsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1454 · function

```
bool Chaos::TPBDRigidParticleHandleImp::IsMovingKinematic() const
```

AST · строки 1454–1457

```
1456 Возвращает IsKinematic() && PBDRigidParticles->TransientFlags(ParticleIdx).GetIsMovingKinematic()
```

<a id="sym-1410280"></a>

## Chaos::TPBDRigidParticleHandleImp::SetIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1459 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetIsMovingKinematic()
```

AST · строки 1459–1462

```
1461 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).SetIsMovingKinematic()
```

<a id="sym-1410281"></a>

## Chaos::TPBDRigidParticleHandleImp::ClearIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1464 · function

```
void Chaos::TPBDRigidParticleHandleImp::ClearIsMovingKinematic()
```

AST · строки 1464–1467

```
1466 Вызывает PBDRigidParticles->TransientFlags(ParticleIdx).ClearIsMovingKinematic()
```

<a id="sym-1410282"></a>

## Chaos::TPBDRigidParticleHandleImp::SleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1469 · function

```
ESleepType Chaos::TPBDRigidParticleHandleImp::SleepType() const
```

Возвращает результат PBDRigidParticles->SleepType с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1469–1469

```
1469 Возвращает PBDRigidParticles->SleepType(ParticleIdx)
```

<a id="sym-1410283"></a>

## Chaos::TPBDRigidParticleHandleImp::SetSleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1471 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetSleepType(ESleepType SleepType)
```

Передаёт управление PBDRigidParticles->SetSleepType с аргументами ParticleIdx, SleepType. Сам вызов записан как отдельная инструкция.

AST · строки 1471–1471

```
1471 Вызывает PBDRigidParticles->SetSleepType(ParticleIdx, SleepType)
```

<a id="sym-1410284"></a>

## Chaos::TPBDRigidParticleHandleImp::SleepCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1473 · function

```
int8 Chaos::TPBDRigidParticleHandleImp::SleepCounter() const
```

Возвращает результат PBDRigidParticles->SleepCounter с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает PBDRigidParticles->SleepCounter(ParticleIdx)
```

<a id="sym-1410285"></a>

## Chaos::TPBDRigidParticleHandleImp::SetSleepCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1478 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetSleepCounter(int8 SleepCounter)
```

AST · строки 1478–1481

```
1480 Записывает в PBDRigidParticles->SleepCounter(ParticleIdx) значение SleepCounter
```

<a id="sym-1410286"></a>

## Chaos::TPBDRigidParticleHandleImp::DisableCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1483 · function

```
int8 Chaos::TPBDRigidParticleHandleImp::DisableCounter() const
```

Возвращает результат PBDRigidParticles->DisableCounter с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает PBDRigidParticles->DisableCounter(ParticleIdx)
```

<a id="sym-1410287"></a>

## Chaos::TPBDRigidParticleHandleImp::SetDisableCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1488 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetDisableCounter(int8 DisableCounter)
```

AST · строки 1488–1491

```
1490 Записывает в PBDRigidParticles->DisableCounter(ParticleIdx) значение DisableCounter
```

<a id="sym-1410288"></a>

## Chaos::TPBDRigidParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1493 · function

```
EParticleType Chaos::TPBDRigidParticleHandleImp::StaticType()
```

AST · строки 1493–1493

```
1493 Возвращает EParticleType::Rigid
```

<a id="sym-1410289"></a>

## Chaos::TPBDRigidParticleHandleImp::IslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1496 · function

```
int32 Chaos::TPBDRigidParticleHandleImp::IslandIndex() const
```

AST · строки 1496–1496

```
1496 Возвращает INDEX_NONE
```

<a id="sym-1410290"></a>

## Chaos::TPBDRigidParticleHandleImp::IslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1497 · function

```
int32 & Chaos::TPBDRigidParticleHandleImp::IslandIndex()
```

Границы Ctags · строки 1497–1497

```
1497 Объявляет — static int32 Dummy = INDEX_NONE;
1497 Возвращает Dummy
```

<a id="sym-1410291"></a>

## Chaos::TPBDRigidParticleHandleImp::SetIslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1498 · function

```
void Chaos::TPBDRigidParticleHandleImp::SetIslandIndex(const int32 InIslandIndex)
```

AST · строки 1498–1498

```
1498 Пустое тело функции.
```

<a id="sym-1410292"></a>

## Chaos::TGeometryParticleHandleImp::SetXR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1503 · function

```
void Chaos::TGeometryParticleHandleImp::SetXR(const FParticlePositionRotation & XR)
```

AST · строки 1503–1512

```
1505 Вызывает SetX(XR.X())
1506 Вызывает SetR(XR.R())
1507 Если (auto Rigid = CastToRigidParticle())
1509   Вызывает Rigid->SetP(GetX())
1510   Вызывает Rigid->SetQf(GetRf())
```

<a id="sym-1410293"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::TPBDRigidClusteredParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1527 · function

```
Chaos::TPBDRigidClusteredParticleHandleImp::TPBDRigidClusteredParticleHandleImp()
```

AST · строки 1527–1530

```
1528 Инициализирует — : TPBDRigidParticleHandleImp<T, d, bPersistent>()
1529 Пустое тело функции.
```

<a id="sym-1410294"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::TPBDRigidClusteredParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1532 · function

```
Chaos::TPBDRigidClusteredParticleHandleImp::TPBDRigidClusteredParticleHandleImp(TSerializablePtr<TPBDRigidClusteredParticles<T,d>> Particles,int32 InIdx,int32 InGlobalIdx,const FPBDRigidParticleParameters & Params)
```

AST · строки 1532–1536

```
1533 Инициализирует — : TPBDRigidParticleHandleImp<T, d, bPersistent>(TSerializablePtr<TPBDRigidParticles<T, d>>(Particles), InIdx, InGlobalIdx, Params)
1535 Вызывает PBDRigidClusteredParticleDefaultConstruct<T, d>(*this, Params)
```

<a id="sym-1410295"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::CreateParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1539 · function

```
TUniquePtr<TPBDRigidClusteredParticleHandleImp<T,d,bPersistent>> Chaos::TPBDRigidClusteredParticleHandleImp::CreateParticleHandle(TSerializablePtr<TPBDRigidClusteredParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 1539–1542

```
1541 Возвращает TGeometryParticleHandleImp<T, d, bPersistent>::CreateParticleHandleHelper(InParticles, InParticleIdx, InHandleIdx, Params)
```

<a id="sym-1410296"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ToSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1544 · function

```
TSerializablePtr<TPBDRigidClusteredParticleHandleImp<T,d,bPersistent>> Chaos::TPBDRigidClusteredParticleHandleImp::ToSerializable() const
```

AST · строки 1544–1549

```
1546 Объявляет — TSerializablePtr<TPBDRigidClusteredParticleHandleImp<T, d, bPersistent>> Serializable;
1547 Вызывает Serializable.SetFromRawLowLevel(this)
1548 Возвращает Serializable
```

<a id="sym-1410297"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::PhysicsProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1551 · function

```
const TSet<IPhysicsProxyBase * > & Chaos::TPBDRigidClusteredParticleHandleImp::PhysicsProxies() const
```

Возвращает результат PBDRigidClusteredParticles->PhysicsProxies с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1551–1551

```
1551 Возвращает PBDRigidClusteredParticles->PhysicsProxies(ParticleIdx)
```

<a id="sym-1410298"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::AddPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1552 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::AddPhysicsProxy(IPhysicsProxyBase * PhysicsProxy)
```

AST · строки 1552–1552

```
1552 Вызывает PBDRigidClusteredParticles->PhysicsProxies(ParticleIdx).Add(PhysicsProxy)
```

<a id="sym-1410299"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::RemovePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1553 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::RemovePhysicsProxy(IPhysicsProxyBase * PhysicsProxy)
```

AST · строки 1553–1553

```
1553 Вызывает PBDRigidClusteredParticles->PhysicsProxies(ParticleIdx).Remove(PhysicsProxy)
```

<a id="sym-1410300"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClearPhysicsProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1554 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::ClearPhysicsProxies()
```

AST · строки 1554–1554

```
1554 Вызывает PBDRigidClusteredParticles->PhysicsProxies(ParticleIdx).Empty()
```

<a id="sym-1410301"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetClusterId

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1556 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetClusterId(const ClusterId & Id)
```

AST · строки 1556–1556

```
1556 Записывает в PBDRigidClusteredParticles->ClusterIds(ParticleIdx) значение Id
```

<a id="sym-1410302"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClusterIds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1557 · function

```
const ClusterId & Chaos::TPBDRigidClusteredParticleHandleImp::ClusterIds() const
```

Возвращает результат PBDRigidClusteredParticles->ClusterIds с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1557–1557

```
1557 Возвращает PBDRigidClusteredParticles->ClusterIds(ParticleIdx)
```

<a id="sym-1410303"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClusterIds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1558 · function

```
ClusterId & Chaos::TPBDRigidClusteredParticleHandleImp::ClusterIds()
```

Возвращает результат PBDRigidClusteredParticles->ClusterIds с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1558–1558

```
1558 Возвращает PBDRigidClusteredParticles->ClusterIds(ParticleIdx)
```

<a id="sym-1410304"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Parent

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1560 · function

```
FPBDRigidClusteredParticleHandle * Chaos::TPBDRigidClusteredParticleHandleImp::Parent() const
```

AST · строки 1560–1560

```
1560 Возвращает (ClusterIds().Id)? ClusterIds().Id->CastToClustered(): nullptr
```

<a id="sym-1410305"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1562 · function

```
const TRigidTransform<T,d> & Chaos::TPBDRigidClusteredParticleHandleImp::ChildToParent() const
```

Возвращает результат PBDRigidClusteredParticles->ChildToParent с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1562–1562

```
1562 Возвращает PBDRigidClusteredParticles->ChildToParent(ParticleIdx)
```

<a id="sym-1410306"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1563 · function

```
TRigidTransform<T,d> & Chaos::TPBDRigidClusteredParticleHandleImp::ChildToParent()
```

Возвращает результат PBDRigidClusteredParticles->ChildToParent с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1563–1563

```
1563 Возвращает PBDRigidClusteredParticles->ChildToParent(ParticleIdx)
```

<a id="sym-1410307"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1564 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetChildToParent(const TRigidTransform<T,d> & Xf)
```

AST · строки 1564–1564

```
1564 Записывает в PBDRigidClusteredParticles->ChildToParent(ParticleIdx) значение Xf
```

<a id="sym-1410308"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClusterGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1566 · function

```
const int32 & Chaos::TPBDRigidClusteredParticleHandleImp::ClusterGroupIndex() const
```

Возвращает результат PBDRigidClusteredParticles->ClusterGroupIndex с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1566–1566

```
1566 Возвращает PBDRigidClusteredParticles->ClusterGroupIndex(ParticleIdx)
```

<a id="sym-1410309"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClusterGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1567 · function

```
int32 & Chaos::TPBDRigidClusteredParticleHandleImp::ClusterGroupIndex()
```

Возвращает результат PBDRigidClusteredParticles->ClusterGroupIndex с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1567–1567

```
1567 Возвращает PBDRigidClusteredParticles->ClusterGroupIndex(ParticleIdx)
```

<a id="sym-1410310"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetClusterGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1568 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetClusterGroupIndex(const int32 Idx)
```

AST · строки 1568–1568

```
1568 Записывает в PBDRigidClusteredParticles->ClusterGroupIndex(ParticleIdx) значение Idx
```

<a id="sym-1410311"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::InternalCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1570 · function

```
bool Chaos::TPBDRigidClusteredParticleHandleImp::InternalCluster() const
```

AST · строки 1570–1570

```
1570 Возвращает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).GetInternalCluster()
```

<a id="sym-1410312"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetInternalCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1571 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetInternalCluster(bool bValue)
```

AST · строки 1571–1571

```
1571 Вызывает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).SetInternalCluster(bValue)
```

<a id="sym-1410313"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::GetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1573 · function

```
const FImplicitObjectUnionClusteredPtr & Chaos::TPBDRigidClusteredParticleHandleImp::GetChildrenSpatial() const
```

Возвращает результат PBDRigidClusteredParticles->GetChildrenSpatial с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1573–1573

```
1573 Возвращает PBDRigidClusteredParticles->GetChildrenSpatial(ParticleIdx)
```

<a id="sym-1410314"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::GetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1574 · function

```
FImplicitObjectUnionClusteredPtr & Chaos::TPBDRigidClusteredParticleHandleImp::GetChildrenSpatial()
```

Возвращает результат PBDRigidClusteredParticles->GetChildrenSpatial с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1574–1574

```
1574 Возвращает PBDRigidClusteredParticles->GetChildrenSpatial(ParticleIdx)
```

<a id="sym-1410315"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1575 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetChildrenSpatial(FImplicitObjectUnionClusteredPtr & Obj)
```

AST · строки 1575–1575

```
1575 Записывает в PBDRigidClusteredParticles->GetChildrenSpatial(ParticleIdx) значение Obj
```

<a id="sym-1410316"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1578 · function

```
const TUniquePtr<FImplicitObjectUnionClustered> & Chaos::TPBDRigidClusteredParticleHandleImp::ChildrenSpatial() const
```

Границы Ctags · строки 1578–1583

```
1580 Вызывает check(false)
1581 Объявляет — static TUniquePtr<FImplicitObjectUnionClustered> DummyPtr(nullptr);
1582 Возвращает DummyPtr
```

<a id="sym-1410317"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1586 · function

```
TUniquePtr<FImplicitObjectUnionClustered> & Chaos::TPBDRigidClusteredParticleHandleImp::ChildrenSpatial()
```

Границы Ctags · строки 1586–1591

```
1588 Вызывает check(false)
1589 Объявляет — static TUniquePtr<FImplicitObjectUnionClustered> DummyPtr(nullptr);
1590 Возвращает DummyPtr
```

<a id="sym-1410318"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1594 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetChildrenSpatial(TUniquePtr<FImplicitObjectUnion> & Obj)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1594–1594

```
1594 Вызывает check(false)
```

<a id="sym-1410319"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1596 · function

```
const FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulse() const
```

Возвращает результат PBDRigidClusteredParticles->CollisionImpulses с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1596–1596

```
1596 Возвращает PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx)
```

<a id="sym-1410320"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1597 · function

```
FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulse()
```

Возвращает результат PBDRigidClusteredParticles->CollisionImpulses с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1597–1597

```
1597 Возвращает PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx)
```

<a id="sym-1410321"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetCollisionImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1598 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetCollisionImpulse(const FRealSingle Value)
```

AST · строки 1598–1598

```
1598 Записывает в PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx) значение Value
```

<a id="sym-1410322"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1599 · function

```
const FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulses() const
```

Возвращает результат PBDRigidClusteredParticles->CollisionImpulses с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1599–1599

```
1599 Возвращает PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx)
```

<a id="sym-1410323"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1600 · function

```
FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::CollisionImpulses()
```

Возвращает результат PBDRigidClusteredParticles->CollisionImpulses с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1600–1600

```
1600 Возвращает PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx)
```

<a id="sym-1410324"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetCollisionImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1601 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetCollisionImpulses(const FRealSingle Value)
```

AST · строки 1601–1601

```
1601 Записывает в PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx) значение Value
```

<a id="sym-1410325"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClearCollisionImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1602 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::ClearCollisionImpulse()
```

AST · строки 1602–1602

```
1602 Записывает в PBDRigidClusteredParticles->CollisionImpulses(ParticleIdx) значение static_cast<FRealSingle>(0)
```

<a id="sym-1410326"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::GetExternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1604 · function

```
FRealSingle Chaos::TPBDRigidClusteredParticleHandleImp::GetExternalStrain() const
```

Возвращает результат PBDRigidClusteredParticles->ExternalStrains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1604–1604

```
1604 Возвращает PBDRigidClusteredParticles->ExternalStrains(ParticleIdx)
```

<a id="sym-1410327"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetExternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1606 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetExternalStrain(const FRealSingle Value)
```

AST · строки 1606–1606

```
1606 Записывает в PBDRigidClusteredParticles->ExternalStrains(ParticleIdx) значение Value
```

<a id="sym-1410328"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ClearExternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1608 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::ClearExternalStrain()
```

AST · строки 1608–1608

```
1608 Записывает в PBDRigidClusteredParticles->ExternalStrains(ParticleIdx) значение static_cast<FRealSingle>(0)
```

<a id="sym-1410329"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::GetInternalStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1610 · function

```
const FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::GetInternalStrains() const
```

Возвращает результат PBDRigidClusteredParticles->Strains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1610–1610

```
1610 Возвращает PBDRigidClusteredParticles->Strains(ParticleIdx)
```

<a id="sym-1410330"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Strain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1611 · function

```
const FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::Strain() const
```

Возвращает результат PBDRigidClusteredParticles->Strains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1611–1611

```
1611 Возвращает PBDRigidClusteredParticles->Strains(ParticleIdx)
```

<a id="sym-1410331"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Strain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1613 · function

```
FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::Strain()
```

Возвращает результат PBDRigidClusteredParticles->Strains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1613–1613

```
1613 Возвращает PBDRigidClusteredParticles->Strains(ParticleIdx)
```

<a id="sym-1410332"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1615 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetStrain(const FRealSingle Value)
```

AST · строки 1615–1615

```
1615 Записывает в PBDRigidClusteredParticles->Strains(ParticleIdx) значение Value
```

<a id="sym-1410333"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Strains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1616 · function

```
const FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::Strains() const
```

Возвращает результат PBDRigidClusteredParticles->Strains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1616–1616

```
1616 Возвращает PBDRigidClusteredParticles->Strains(ParticleIdx)
```

<a id="sym-1410334"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Strains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1618 · function

```
FRealSingle & Chaos::TPBDRigidClusteredParticleHandleImp::Strains()
```

Возвращает результат PBDRigidClusteredParticles->Strains с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1618–1618

```
1618 Возвращает PBDRigidClusteredParticles->Strains(ParticleIdx)
```

<a id="sym-1410335"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1620 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetStrains(const FRealSingle Value)
```

AST · строки 1620–1620

```
1620 Записывает в PBDRigidClusteredParticles->Strains(ParticleIdx) значение Value
```

<a id="sym-1410336"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetMaximumInternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1621 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetMaximumInternalStrain()
```

AST · строки 1621–1621

```
1621 Записывает в PBDRigidClusteredParticles->Strains(ParticleIdx) значение MaxStrain
```

<a id="sym-1410337"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1623 · function

```
const TArray<TConnectivityEdge<T>> & Chaos::TPBDRigidClusteredParticleHandleImp::ConnectivityEdges() const
```

Возвращает результат PBDRigidClusteredParticles->ConnectivityEdges с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1623–1623

```
1623 Возвращает PBDRigidClusteredParticles->ConnectivityEdges(ParticleIdx)
```

<a id="sym-1410338"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1624 · function

```
TArray<TConnectivityEdge<T>> & Chaos::TPBDRigidClusteredParticleHandleImp::ConnectivityEdges()
```

Возвращает результат PBDRigidClusteredParticles->ConnectivityEdges с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1624–1624

```
1624 Возвращает PBDRigidClusteredParticles->ConnectivityEdges(ParticleIdx)
```

<a id="sym-1410339"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1625 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetConnectivityEdges(const TArray<TConnectivityEdge<T>> & Edges)
```

AST · строки 1625–1625

```
1625 Записывает в PBDRigidClusteredParticles->ConnectivityEdges(ParticleIdx) значение Edges
```

<a id="sym-1410340"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1626 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetConnectivityEdges(TArray<TConnectivityEdge<T>> && Edges)
```

AST · строки 1626–1626

```
1626 Записывает в PBDRigidClusteredParticles->ConnectivityEdges(ParticleIdx) значение MoveTemp(Edges)
```

<a id="sym-1410341"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::IsAnchored

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1628 · function

```
bool Chaos::TPBDRigidClusteredParticleHandleImp::IsAnchored() const
```

AST · строки 1628–1628

```
1628 Возвращает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).GetAnchored()
```

<a id="sym-1410342"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetIsAnchored

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1629 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetIsAnchored(bool bValue)
```

AST · строки 1629–1629

```
1629 Вызывает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).SetAnchored(bValue)
```

<a id="sym-1410343"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Unbreakable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1631 · function

```
bool Chaos::TPBDRigidClusteredParticleHandleImp::Unbreakable() const
```

AST · строки 1631–1631

```
1631 Возвращает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).GetUnbreakable()
```

<a id="sym-1410344"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetUnbreakable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1632 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetUnbreakable(bool bValue)
```

AST · строки 1632–1632

```
1632 Вызывает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).SetUnbreakable(bValue)
```

<a id="sym-1410345"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::IsChildToParentLocked

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1634 · function

```
bool Chaos::TPBDRigidClusteredParticleHandleImp::IsChildToParentLocked() const
```

AST · строки 1634–1634

```
1634 Возвращает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).GetChildToParentLocked()
```

<a id="sym-1410346"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetChildToParentLocked

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1635 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetChildToParentLocked(bool bValue)
```

AST · строки 1635–1635

```
1635 Вызывает PBDRigidClusteredParticles->RigidClusteredFlags(ParticleIdx).SetChildToParentLocked(bValue)
```

<a id="sym-1410347"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1637 · function

```
const TPBDRigidClusteredParticleHandleImp<T,d,true> * Chaos::TPBDRigidClusteredParticleHandleImp::Handle() const
```

Возвращает результат PBDRigidClusteredParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1637

```
1637 Возвращает PBDRigidClusteredParticles->Handle(ParticleIdx)
```

<a id="sym-1410348"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1638 · function

```
TPBDRigidClusteredParticleHandleImp<T,d,true> * Chaos::TPBDRigidClusteredParticleHandleImp::Handle()
```

Возвращает результат PBDRigidClusteredParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1638–1638

```
1638 Возвращает PBDRigidClusteredParticles->Handle(ParticleIdx)
```

<a id="sym-1410349"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1640 · function

```
EParticleType Chaos::TPBDRigidClusteredParticleHandleImp::StaticType()
```

AST · строки 1640–1640

```
1640 Возвращает EParticleType::Clustered
```

<a id="sym-1410350"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::TransientParticleIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1642 · function

```
int32 Chaos::TPBDRigidClusteredParticleHandleImp::TransientParticleIndex() const
```

AST · строки 1642–1642

```
1642 Возвращает ParticleIdx
```

<a id="sym-1410351"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ConvexOptimizer

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1645 · function

```
const TPimplPtr<Private::FConvexOptimizer> & Chaos::TPBDRigidClusteredParticleHandleImp::ConvexOptimizer() const
```

Возвращает результат PBDRigidClusteredParticles->ConvexOptimizers с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1645–1645

```
1645 Возвращает PBDRigidClusteredParticles->ConvexOptimizers(ParticleIdx)
```

<a id="sym-1410352"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::ConvexOptimizer

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1646 · function

```
TPimplPtr<Private::FConvexOptimizer> & Chaos::TPBDRigidClusteredParticleHandleImp::ConvexOptimizer()
```

Возвращает результат PBDRigidClusteredParticles->ConvexOptimizers с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1646–1646

```
1646 Возвращает PBDRigidClusteredParticles->ConvexOptimizers(ParticleIdx)
```

<a id="sym-1410353"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetInternalStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1649 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetInternalStrains(const FRealSingle Value)
```

AST · строки 1649–1649

```
1649 Записывает в PBDRigidClusteredParticles->Strains(ParticleIdx) значение Value
```

<a id="sym-1410354"></a>

## Chaos::TPBDRigidClusteredParticleHandleImp::SetExternalStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1650 · function

```
void Chaos::TPBDRigidClusteredParticleHandleImp::SetExternalStrains(const FRealSingle Value)
```

AST · строки 1650–1650

```
1650 Записывает в PBDRigidClusteredParticles->ExternalStrains(ParticleIdx) значение Value
```

<a id="sym-1410355"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::TPBDGeometryCollectionParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1669 · function

```
Chaos::TPBDGeometryCollectionParticleHandleImp::TPBDGeometryCollectionParticleHandleImp()
```

AST · строки 1669–1671

```
1670 Инициализирует — : TPBDRigidClusteredParticleHandleImp<T, d, bPersistent>()
1671 Пустое тело функции.
```

<a id="sym-1410356"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::TPBDGeometryCollectionParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1673 · function

```
Chaos::TPBDGeometryCollectionParticleHandleImp::TPBDGeometryCollectionParticleHandleImp(TSerializablePtr<TPBDGeometryCollectionParticles<T,d>> Particles,int32 InIdx,int32 InGlobalIdx,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 1673–1680

```
1678 Инициализирует — : TPBDRigidClusteredParticleHandleImp<T, d, bPersistent>( TSerializablePtr<TPBDRigidClusteredParticles<T, d>>(Particles), InIdx, InGlobalIdx, Params)
1680 Пустое тело функции.
```

<a id="sym-1410357"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::CreateParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1683 · function

```
TUniquePtr<TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent>> Chaos::TPBDGeometryCollectionParticleHandleImp::CreateParticleHandle(TSerializablePtr<TPBDGeometryCollectionParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 1683–1691

```
1689 Возвращает TGeometryParticleHandleImp<T, d, bPersistent>::CreateParticleHandleHelper( InParticles, InParticleIdx, InHandleIdx, Params)
```

<a id="sym-1410358"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::ToSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1693 · function

```
TSerializablePtr<TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent>> Chaos::TPBDGeometryCollectionParticleHandleImp::ToSerializable() const
```

AST · строки 1693–1698

```
1695 Объявляет — TSerializablePtr<TPBDGeometryCollectionParticleHandleImp<T, d, bPersistent>> Serializable;
1696 Вызывает Serializable.SetFromRawLowLevel(this)
1697 Возвращает Serializable
```

<a id="sym-1410359"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1700 · function

```
const TPBDGeometryCollectionParticleHandleImp<T,d,true> * Chaos::TPBDGeometryCollectionParticleHandleImp::Handle() const
```

Возвращает результат PBDRigidParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1700–1700

```
1700 Возвращает PBDRigidParticles->Handle(ParticleIdx)
```

<a id="sym-1410360"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1701 · function

```
TPBDGeometryCollectionParticleHandleImp<T,d,true> * Chaos::TPBDGeometryCollectionParticleHandleImp::Handle()
```

Возвращает результат PBDRigidParticles->Handle с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1701

```
1701 Возвращает PBDRigidParticles->Handle(ParticleIdx)
```

<a id="sym-1410361"></a>

## Chaos::TPBDGeometryCollectionParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1703 · function

```
EParticleType Chaos::TPBDGeometryCollectionParticleHandleImp::StaticType()
```

AST · строки 1703–1703

```
1703 Возвращает EParticleType::GeometryCollection
```

<a id="sym-1410362"></a>

## Chaos::TGeometryParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1707 · function

```
TKinematicGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToKinematicParticle()
```

AST · строки 1707–1707

```
1707 Вызывает checkSlow(Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1707 Возвращает Type >= EParticleType::Kinematic ? static_cast<TKinematicGeometryParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410363"></a>

## Chaos::TGeometryParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1710 · function

```
const TKinematicGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToKinematicParticle() const
```

AST · строки 1710–1710

```
1710 Вызывает checkSlow(Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1710 Возвращает Type >= EParticleType::Kinematic ? static_cast<const TKinematicGeometryParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410364"></a>

## Chaos::TGeometryParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1713 · function

```
const TPBDRigidParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToRigidParticle() const
```

AST · строки 1713–1713

```
1713 Вызывает checkSlow(Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1713 Возвращает Type >= EParticleType::Rigid ? static_cast<const TPBDRigidParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410365"></a>

## Chaos::TGeometryParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1716 · function

```
TPBDRigidParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToRigidParticle()
```

AST · строки 1716–1716

```
1716 Вызывает checkSlow(Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1716 Возвращает Type >= EParticleType::Rigid ? static_cast<TPBDRigidParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410366"></a>

## Chaos::TGeometryParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1719 · function

```
const TPBDRigidClusteredParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToClustered() const
```

AST · строки 1719–1719

```
1719 Вызывает checkSlow(Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1719 Возвращает Type >= EParticleType::Clustered ? static_cast<const TPBDRigidClusteredParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410367"></a>

## Chaos::TGeometryParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1722 · function

```
TPBDRigidClusteredParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToClustered()
```

AST · строки 1722–1722

```
1722 Вызывает checkSlow( Type <= EParticleType::Clustered || Type == EParticleType::GeometryCollection)
1722 Возвращает Type >= EParticleType::Clustered ? static_cast<TPBDRigidClusteredParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410368"></a>

## Chaos::TGeometryParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1725 · function

```
const TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToGeometryCollection() const
```

AST · строки 1725–1725

```
1725 Вызывает checkSlow(Type <= EParticleType::GeometryCollection || Type == EParticleType::GeometryCollection)
1725 Возвращает Type >= EParticleType::GeometryCollection ? static_cast<const TPBDGeometryCollectionParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410369"></a>

## Chaos::TGeometryParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1728 · function

```
TPBDGeometryCollectionParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::CastToGeometryCollection()
```

AST · строки 1728–1728

```
1728 Вызывает checkSlow(Type <= EParticleType::GeometryCollection|| Type == EParticleType::GeometryCollection)
1728 Возвращает Type >= EParticleType::GeometryCollection ? static_cast<TPBDGeometryCollectionParticleHandleImp<T, d, bPersistent>*>(this) : nullptr
```

<a id="sym-1410370"></a>

## Chaos::TGeometryParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1732 · function

```
EObjectStateType Chaos::TGeometryParticleHandleImp::ObjectState() const
```

AST · строки 1732–1736

```
1734 Объявляет — const TKinematicGeometryParticleHandleImp<T, d, bPersistent>* Kin = CastToKinematicParticle();
1735 Возвращает Kin ? Kin->ObjectState() : EObjectStateType::Static
```

<a id="sym-1410371"></a>

## Chaos::TKinematicGeometryParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1739 · function

```
EObjectStateType Chaos::TKinematicGeometryParticleHandleImp::ObjectState() const
```

AST · строки 1739–1743

```
1741 Объявляет — const TPBDRigidParticleHandleImp<T, d, bPersistent>* Dyn = CastToRigidParticle();
1742 Возвращает Dyn ? Dyn->ObjectState() : EObjectStateType::Kinematic
```

<a id="sym-1410372"></a>

## Chaos::TGeometryParticleHandleImp::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1753 · function

```
FString Chaos::TGeometryParticleHandleImp::ToString() const
```

AST · строки 1753–1771

```
1755 Выбор ветви — switch (Type)
1757   Ветка EParticleType::Static
1758     Возвращает FString::Printf(TEXT("Static[%d]"), ParticleIdx)
1759   Ветка EParticleType::Kinematic
1760     Возвращает FString::Printf(TEXT("Kinemmatic[%d]"), ParticleIdx)
1761   Ветка EParticleType::Rigid
1762     Возвращает FString::Printf(TEXT("Dynamic[%d]"), ParticleIdx)
1763   Ветка EParticleType::GeometryCollection
1764     Возвращает FString::Printf(TEXT("GeometryCollection[%d]"), ParticleIdx)
1765   Ветка EParticleType::Clustered
1766     Возвращает FString::Printf(TEXT("Clustered[%d]"), ParticleIdx)
1767   Ветка default
1768     Выходит из ближайшего цикла или switch — break;
1770 Возвращает FString()
```

<a id="sym-1410373"></a>

## Chaos::TGeometryParticleHandleImp::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1774 · function

```
TGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::SerializationFactory(FChaosArchive & Ar,TGeometryParticleHandleImp<T,d,bPersistent> * Handle)
```

AST · строки 1774–1779

```
1776 Вызывает check(bPersistent)
1777 Операция — static_assert(sizeof(TGeometryParticleHandleImp<T, d, bPersistent>) == sizeof(TGeometryParticleHandleImp<T, d, bPersistent>), "No new members in derived classes");
1778 Возвращает Ar.IsLoading() ? new TGeometryParticleHandleImp<T, d, bPersistent>() : nullptr
```

<a id="sym-1410374"></a>

## Chaos::FGenericParticleHandleImp::FGenericParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1787 · function

```
Chaos::FGenericParticleHandleImp::FGenericParticleHandleImp(FGeometryParticleHandle * InHandle)
```

AST · строки 1787–1787

```
1787 Инициализирует — : MHandle(InHandle)
1787 Пустое тело функции.
```

<a id="sym-1410375"></a>

## Chaos::FGenericParticleHandleImp::IsStatic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1790 · function

```
bool Chaos::FGenericParticleHandleImp::IsStatic() const
```

AST · строки 1790–1790

```
1790 Возвращает (MHandle->ObjectState() == EObjectStateType::Static)
```

<a id="sym-1410376"></a>

## Chaos::FGenericParticleHandleImp::IsKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1791 · function

```
bool Chaos::FGenericParticleHandleImp::IsKinematic() const
```

AST · строки 1791–1791

```
1791 Возвращает (MHandle->ObjectState() == EObjectStateType::Kinematic)
```

<a id="sym-1410377"></a>

## Chaos::FGenericParticleHandleImp::IsDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1792 · function

```
bool Chaos::FGenericParticleHandleImp::IsDynamic() const
```

AST · строки 1792–1792

```
1792 Возвращает (MHandle->ObjectState() == EObjectStateType::Dynamic) || (MHandle->ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-1410378"></a>

## Chaos::FGenericParticleHandleImp::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1793 · function

```
bool Chaos::FGenericParticleHandleImp::IsSleeping() const
```

AST · строки 1793–1793

```
1793 Возвращает (MHandle->ObjectState() == EObjectStateType::Sleeping)
```

<a id="sym-1410379"></a>

## Chaos::FGenericParticleHandleImp::WasSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1795 · function

```
bool Chaos::FGenericParticleHandleImp::WasSleeping() const
```

AST · строки 1795–1802

```
1797 Если (FPBDRigidParticleHandle* Rigid = MHandle->CastToRigidParticle())
1799   Возвращает Rigid->WasSleeping()
1801 Возвращает IsSleeping()
```

<a id="sym-1410380"></a>

## Chaos::FGenericParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1804 · function

```
const FKinematicGeometryParticleHandle * Chaos::FGenericParticleHandleImp::CastToKinematicParticle() const
```

Возвращает результат MHandle->CastToKinematicParticle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1804

```
1804 Возвращает MHandle->CastToKinematicParticle()
```

<a id="sym-1410381"></a>

## Chaos::FGenericParticleHandleImp::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1805 · function

```
FKinematicGeometryParticleHandle * Chaos::FGenericParticleHandleImp::CastToKinematicParticle()
```

Возвращает результат MHandle->CastToKinematicParticle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1805–1805

```
1805 Возвращает MHandle->CastToKinematicParticle()
```

<a id="sym-1410382"></a>

## Chaos::FGenericParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1806 · function

```
const FPBDRigidParticleHandle * Chaos::FGenericParticleHandleImp::CastToRigidParticle() const
```

Возвращает результат MHandle->CastToRigidParticle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1806–1806

```
1806 Возвращает MHandle->CastToRigidParticle()
```

<a id="sym-1410383"></a>

## Chaos::FGenericParticleHandleImp::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1807 · function

```
FPBDRigidParticleHandle * Chaos::FGenericParticleHandleImp::CastToRigidParticle()
```

Возвращает результат MHandle->CastToRigidParticle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1807–1807

```
1807 Возвращает MHandle->CastToRigidParticle()
```

<a id="sym-1410384"></a>

## Chaos::FGenericParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1808 · function

```
const TPBDGeometryCollectionParticleHandleImp<FReal,3,true> * Chaos::FGenericParticleHandleImp::CastToGeometryCollection() const
```

Возвращает результат MHandle->CastToGeometryCollection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1808–1808

```
1808 Возвращает MHandle->CastToGeometryCollection()
```

<a id="sym-1410385"></a>

## Chaos::FGenericParticleHandleImp::CastToGeometryCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1809 · function

```
TPBDGeometryCollectionParticleHandleImp<FReal,3,true> * Chaos::FGenericParticleHandleImp::CastToGeometryCollection()
```

Возвращает результат MHandle->CastToGeometryCollection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1809–1809

```
1809 Возвращает MHandle->CastToGeometryCollection()
```

<a id="sym-1410386"></a>

## Chaos::FGenericParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1810 · function

```
const TPBDRigidClusteredParticleHandleImp<FReal,3,true> * Chaos::FGenericParticleHandleImp::CastToClustered() const
```

Возвращает результат MHandle->CastToClustered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1810–1810

```
1810 Возвращает MHandle->CastToClustered()
```

<a id="sym-1410387"></a>

## Chaos::FGenericParticleHandleImp::CastToClustered

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1811 · function

```
TPBDRigidClusteredParticleHandleImp<FReal,3,true> * Chaos::FGenericParticleHandleImp::CastToClustered()
```

Возвращает результат MHandle->CastToClustered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1811–1811

```
1811 Возвращает MHandle->CastToClustered()
```

<a id="sym-1410388"></a>

## Chaos::FGenericParticleHandleImp::GeometryParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1813 · function

```
const FGeometryParticleHandle * Chaos::FGenericParticleHandleImp::GeometryParticleHandle() const
```

AST · строки 1813–1813

```
1813 Возвращает MHandle
```

<a id="sym-1410389"></a>

## Chaos::FGenericParticleHandleImp::GeometryParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1814 · function

```
FGeometryParticleHandle * Chaos::FGenericParticleHandleImp::GeometryParticleHandle()
```

AST · строки 1814–1814

```
1814 Возвращает MHandle
```

<a id="sym-1410390"></a>

## Chaos::FGenericParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1816 · function

```
const FGeometryParticleHandle * Chaos::FGenericParticleHandleImp::Handle() const
```

AST · строки 1816–1816

```
1816 Возвращает MHandle
```

<a id="sym-1410391"></a>

## Chaos::FGenericParticleHandleImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1817 · function

```
FGeometryParticleHandle * Chaos::FGenericParticleHandleImp::Handle()
```

AST · строки 1817–1817

```
1817 Возвращает MHandle
```

<a id="sym-1410392"></a>

## Chaos::FGenericParticleHandleImp::GetHandleIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1818 · function

```
int32 Chaos::FGenericParticleHandleImp::GetHandleIdx() const
```

Возвращает результат MHandle->GetHandleIdx без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1818–1818

```
1818 Возвращает MHandle->GetHandleIdx()
```

<a id="sym-1410393"></a>

## Chaos::FGenericParticleHandleImp::SetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1820 · function

```
void Chaos::FGenericParticleHandleImp::SetTransform(const FVec3 & Pos,const FRotation3 & Rot)
```

AST · строки 1820–1829

```
1822 Вызывает MHandle->SetX(Pos)
1823 Вызывает MHandle->SetR(Rot)
1824 Если (FPBDRigidParticleHandle* Dynamic = CastToRigidParticle())
1826   Вызывает Dynamic->SetP(Pos)
1827   Вызывает Dynamic->SetQ(Rot)
```

<a id="sym-1410394"></a>

## Chaos::FGenericParticleHandleImp::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1833 · function

```
FVec3 & Chaos::FGenericParticleHandleImp::X()
```

Границы Ctags с фрагментами · строки 1833–1837

```
1834 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MHandle->X();
1836 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1410395"></a>

## Chaos::FGenericParticleHandleImp::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1839 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::X() const
```

Возвращает результат MHandle->GetX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1839–1839

```
1839 Возвращает MHandle->GetX()
```

<a id="sym-1410396"></a>

## Chaos::FGenericParticleHandleImp::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1840 · function

```
void Chaos::FGenericParticleHandleImp::SetX(const FVec3 & InX)
```

Передаёт управление MHandle->SetX с аргументами InX. Сам вызов записан как отдельная инструкция.

AST · строки 1840–1840

```
1840 Вызывает MHandle->SetX(InX)
```

<a id="sym-1410397"></a>

## Chaos::FGenericParticleHandleImp::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1841 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::GetX() const
```

Возвращает результат MHandle->GetX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1841–1841

```
1841 Возвращает MHandle->GetX()
```

<a id="sym-1410398"></a>

## Chaos::FGenericParticleHandleImp::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1843 · function

```
FRotation3 Chaos::FGenericParticleHandleImp::R()
```

Возвращает результат MHandle->GetR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1843–1843

```
1843 Возвращает MHandle->GetR()
```

<a id="sym-1410399"></a>

## Chaos::FGenericParticleHandleImp::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1845 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::R() const
```

Возвращает результат MHandle->GetR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1845–1845

```
1845 Возвращает MHandle->GetR()
```

<a id="sym-1410400"></a>

## Chaos::FGenericParticleHandleImp::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1846 · function

```
void Chaos::FGenericParticleHandleImp::SetR(const FRotation3 & InR)
```

Передаёт управление MHandle->SetR с аргументами InR. Сам вызов записан как отдельная инструкция.

AST · строки 1846–1846

```
1846 Вызывает MHandle->SetR(InR)
```

<a id="sym-1410401"></a>

## Chaos::FGenericParticleHandleImp::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1847 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::GetR() const
```

Возвращает результат MHandle->GetR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1847–1847

```
1847 Возвращает MHandle->GetR()
```

<a id="sym-1410402"></a>

## Chaos::FGenericParticleHandleImp::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1848 · function

```
const FImplicitObjectRef Chaos::FGenericParticleHandleImp::GetGeometry() const
```

Возвращает результат MHandle->GetGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1848

```
1848 Возвращает MHandle->GetGeometry()
```

<a id="sym-1410403"></a>

## Chaos::FGenericParticleHandleImp::Sleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1849 · function

```
bool Chaos::FGenericParticleHandleImp::Sleeping() const
```

Возвращает результат MHandle->Sleeping без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1849–1849

```
1849 Возвращает MHandle->Sleeping()
```

<a id="sym-1410404"></a>

## Chaos::FGenericParticleHandleImp::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1850 · function

```
FString Chaos::FGenericParticleHandleImp::ToString() const
```

Возвращает результат MHandle->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1850–1850

```
1850 Возвращает MHandle->ToString()
```

<a id="sym-1410405"></a>

## Chaos::FGenericParticleHandleImp::Geometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1853 · function

```
TSerializablePtr<FImplicitObject> Chaos::FGenericParticleHandleImp::Geometry() const
```

AST · строки 1853–1853

```
1853 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1410406"></a>

## Chaos::FGenericParticleHandleImp::DynamicGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1856 · function

```
const TUniquePtr<FImplicitObject> & Chaos::FGenericParticleHandleImp::DynamicGeometry() const
```

Границы Ctags · строки 1856–1856

```
1856 Объявляет — static TUniquePtr<FImplicitObject> DummyPtr(nullptr);
1856 Возвращает DummyPtr
```

<a id="sym-1410407"></a>

## Chaos::FGenericParticleHandleImp::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1858 · function

```
bool Chaos::FGenericParticleHandleImp::EnabledDuringResim() const
```

Возвращает результат MHandle->EnabledDuringResim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1858–1858

```
1858 Возвращает MHandle->EnabledDuringResim()
```

<a id="sym-1410408"></a>

## Chaos::FGenericParticleHandleImp::AuxilaryValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1861 · function

```
const auto & Chaos::FGenericParticleHandleImp::AuxilaryValue(const Container & AuxContainer) const
```

Возвращает результат MHandle->AuxilaryValue с аргументами AuxContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1861–1861

```
1861 Возвращает MHandle->AuxilaryValue(AuxContainer)
```

<a id="sym-1410409"></a>

## Chaos::FGenericParticleHandleImp::AuxilaryValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1863 · function

```
auto & Chaos::FGenericParticleHandleImp::AuxilaryValue(Container & AuxContainer)
```

Возвращает результат MHandle->AuxilaryValue с аргументами AuxContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1863–1863

```
1863 Возвращает MHandle->AuxilaryValue(AuxContainer)
```

<a id="sym-1410410"></a>

## Chaos::FGenericParticleHandleImp::V

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1866 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::V() const
```

Возвращает результат GetV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1866–1866

```
1866 Возвращает GetV()
```

<a id="sym-1410411"></a>

## Chaos::FGenericParticleHandleImp::W

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1867 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::W() const
```

Возвращает результат GetW без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1867–1867

```
1867 Возвращает GetW()
```

<a id="sym-1410412"></a>

## Chaos::FGenericParticleHandleImp::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1869 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::GetV() const
```

AST · строки 1869–1869

```
1869 Возвращает (MHandle->CastToKinematicParticle()) ? MHandle->CastToKinematicParticle()->GetV() : ZeroVector
```

<a id="sym-1410413"></a>

## Chaos::FGenericParticleHandleImp::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1870 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::GetW() const
```

AST · строки 1870–1870

```
1870 Возвращает (MHandle->CastToKinematicParticle()) ? MHandle->CastToKinematicParticle()->GetW() : ZeroVector
```

<a id="sym-1410414"></a>

## Chaos::FGenericParticleHandleImp::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1872 · function

```
void Chaos::FGenericParticleHandleImp::SetV(const FVec3 & InV)
```

AST · строки 1872–1872

```
1872 Если (MHandle->CastToKinematicParticle())
1872   Вызывает MHandle->CastToKinematicParticle()->SetV(InV)
```

<a id="sym-1410415"></a>

## Chaos::FGenericParticleHandleImp::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1873 · function

```
void Chaos::FGenericParticleHandleImp::SetW(const FVec3 & InW)
```

AST · строки 1873–1873

```
1873 Если (MHandle->CastToKinematicParticle())
1873   Вызывает MHandle->CastToKinematicParticle()->SetW(InW)
```

<a id="sym-1410416"></a>

## Chaos::FGenericParticleHandleImp::GetVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1875 · function

```
const FVec3f Chaos::FGenericParticleHandleImp::GetVf() const
```

AST · строки 1875–1875

```
1875 Возвращает (MHandle->CastToKinematicParticle()) ? MHandle->CastToKinematicParticle()->GetVf() : ZeroVectorf
```

<a id="sym-1410417"></a>

## Chaos::FGenericParticleHandleImp::GetWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1876 · function

```
const FVec3f Chaos::FGenericParticleHandleImp::GetWf() const
```

AST · строки 1876–1876

```
1876 Возвращает (MHandle->CastToKinematicParticle()) ? MHandle->CastToKinematicParticle()->GetWf() : ZeroVectorf
```

<a id="sym-1410418"></a>

## Chaos::FGenericParticleHandleImp::SetVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1878 · function

```
void Chaos::FGenericParticleHandleImp::SetVf(const FVec3f & InV)
```

AST · строки 1878–1878

```
1878 Если (MHandle->CastToKinematicParticle())
1878   Вызывает MHandle->CastToKinematicParticle()->SetVf(InV)
```

<a id="sym-1410419"></a>

## Chaos::FGenericParticleHandleImp::SetWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1879 · function

```
void Chaos::FGenericParticleHandleImp::SetWf(const FVec3f & InW)
```

AST · строки 1879–1879

```
1879 Если (MHandle->CastToKinematicParticle())
1879   Вызывает MHandle->CastToKinematicParticle()->SetWf(InW)
```

<a id="sym-1410420"></a>

## Chaos::FGenericParticleHandleImp::KinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1881 · function

```
const FKinematicTarget & Chaos::FGenericParticleHandleImp::KinematicTarget() const
```

Границы Ctags · строки 1881–1881

```
1881 Возвращает (MHandle->CastToKinematicParticle())? MHandle->CastToKinematicParticle()->KinematicTarget() : EmptyKinematicTarget
```

<a id="sym-1410421"></a>

## Chaos::FGenericParticleHandleImp::CollisionParticlesSize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1886 · function

```
int32 Chaos::FGenericParticleHandleImp::CollisionParticlesSize() const
```

AST · строки 1886–1894

```
1888 Если (MHandle->CastToRigidParticle())
1890   Возвращает MHandle->CastToRigidParticle()->CollisionParticlesSize()
1893 Возвращает 0
```

<a id="sym-1410422"></a>

## Chaos::FGenericParticleHandleImp::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1896 · function

```
const TUniquePtr<FBVHParticles> & Chaos::FGenericParticleHandleImp::CollisionParticles() const
```

Границы Ctags · строки 1896–1904

```
1898 Если (MHandle->CastToRigidParticle())
1900   Возвращает MHandle->CastToRigidParticle()->CollisionParticles()
1903 Возвращает NullBVHParticles
```

<a id="sym-1410423"></a>

## Chaos::FGenericParticleHandleImp::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1906 · function

```
int32 Chaos::FGenericParticleHandleImp::CollisionGroup() const
```

AST · строки 1906–1914

```
1908 Если (MHandle->CastToRigidParticle())
1910   Возвращает MHandle->CastToRigidParticle()->CollisionGroup()
1913 Возвращает 0
```

<a id="sym-1410424"></a>

## Chaos::FGenericParticleHandleImp::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1916 · function

```
bool Chaos::FGenericParticleHandleImp::CCDEnabled() const
```

AST · строки 1916–1924

```
1918 Если (MHandle->CastToRigidParticle())
1920   Возвращает MHandle->CastToRigidParticle()->CCDEnabled()
1923 Возвращает false
```

<a id="sym-1410425"></a>

## Chaos::FGenericParticleHandleImp::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1926 · function

```
bool Chaos::FGenericParticleHandleImp::MACDEnabled() const
```

AST · строки 1926–1934

```
1928 Если (MHandle->CastToRigidParticle())
1930   Возвращает MHandle->CastToRigidParticle()->MACDEnabled()
1933 Возвращает false
```

<a id="sym-1410426"></a>

## Chaos::FGenericParticleHandleImp::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1936 · function

```
bool Chaos::FGenericParticleHandleImp::PartialIslandSleepAllowed() const
```

AST · строки 1936–1944

```
1938 Если (MHandle->CastToRigidParticle())
1940   Возвращает MHandle->CastToRigidParticle()->PartialIslandSleepAllowed()
1943 Возвращает false
```

<a id="sym-1410427"></a>

## Chaos::FGenericParticleHandleImp::IterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1946 · function

```
Private::FIterationSettings Chaos::FGenericParticleHandleImp::IterationSettings() const
```

AST · строки 1946–1955

```
1948 Если (MHandle->CastToRigidParticle())
1950   Возвращает MHandle->CastToRigidParticle()->IterationSettings()
1953 Возвращает Private::FIterationSettings(0, 0, 0)
```

<a id="sym-1410428"></a>

## Chaos::FGenericParticleHandleImp::HasCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1957 · function

```
bool Chaos::FGenericParticleHandleImp::HasCollisionConstraintFlag(const ECollisionConstraintFlags Flag) const
```

AST · строки 1957–1965

```
1959 Если (MHandle->CastToRigidParticle())
1961   Возвращает MHandle->CastToRigidParticle()->HasCollisionConstraintFlag(Flag)
1964 Возвращает false
```

<a id="sym-1410429"></a>

## Chaos::FGenericParticleHandleImp::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1969 · function

```
bool Chaos::FGenericParticleHandleImp::Disabled() const
```

AST · строки 1969–1977

```
1971 Если (MHandle->CastToRigidParticle())
1973   Возвращает MHandle->CastToRigidParticle()->Disabled()
1976 Возвращает false
```

<a id="sym-1410430"></a>

## Chaos::FGenericParticleHandleImp::PreV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1979 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::PreV() const
```

AST · строки 1979–1987

```
1981 Если (MHandle->CastToRigidParticle())
1983   Возвращает MHandle->CastToRigidParticle()->GetPreV()
1986 Возвращает ZeroVector
```

<a id="sym-1410431"></a>

## Chaos::FGenericParticleHandleImp::PreW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1989 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::PreW() const
```

AST · строки 1989–1996

```
1991 Если (MHandle->CastToRigidParticle())
1993   Возвращает MHandle->CastToRigidParticle()->GetPreW()
1995 Возвращает ZeroVector
```

<a id="sym-1410432"></a>

## Chaos::FGenericParticleHandleImp::GetPreVf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 1998 · function

```
const FVec3f Chaos::FGenericParticleHandleImp::GetPreVf() const
```

AST · строки 1998–2006

```
2000 Если (MHandle->CastToRigidParticle())
2002   Возвращает MHandle->CastToRigidParticle()->GetPreVf()
2005 Возвращает ZeroVectorf
```

<a id="sym-1410433"></a>

## Chaos::FGenericParticleHandleImp::GetPreWf

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2008 · function

```
const FVec3f Chaos::FGenericParticleHandleImp::GetPreWf() const
```

AST · строки 2008–2015

```
2010 Если (MHandle->CastToRigidParticle())
2012   Возвращает MHandle->CastToRigidParticle()->GetPreWf()
2014 Возвращает ZeroVectorf
```

<a id="sym-1410434"></a>

## Chaos::FGenericParticleHandleImp::SolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2017 · function

```
int32 Chaos::FGenericParticleHandleImp::SolverBodyIndex() const
```

AST · строки 2017–2024

```
2019 Если (MHandle->CastToRigidParticle())
2021   Возвращает MHandle->CastToRigidParticle()->SolverBodyIndex()
2023 Возвращает INDEX_NONE
```

<a id="sym-1410435"></a>

## Chaos::FGenericParticleHandleImp::SetSolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2026 · function

```
void Chaos::FGenericParticleHandleImp::SetSolverBodyIndex(const int32 InSolverBodyIndex)
```

AST · строки 2026–2032

```
2028 Если (MHandle->CastToRigidParticle())
2030   Возвращает MHandle->CastToRigidParticle()->SetSolverBodyIndex(InSolverBodyIndex)
```

<a id="sym-1410436"></a>

## Chaos::FGenericParticleHandleImp::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2034 · function

```
void Chaos::FGenericParticleHandleImp::SetP(const FVec3 & InP)
```

AST · строки 2034–2042

```
2036 Если (IsDynamic())
2038   Возвращает MHandle->CastToRigidParticle()->SetP(InP)
2041 Возвращает SetX(InP)
```

<a id="sym-1410437"></a>

## Chaos::FGenericParticleHandleImp::P

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2044 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::P() const
```

Границы Ctags · строки 2044–2052

```
2046 Если (IsDynamic())
2048   Возвращает MHandle->CastToRigidParticle()->GetP()
2051 Возвращает GetX()
```

<a id="sym-1410438"></a>

## Chaos::FGenericParticleHandleImp::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2054 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::GetP() const
```

Возвращает результат P без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2054–2057

```
2056 Возвращает P()
```

<a id="sym-1410439"></a>

## Chaos::FGenericParticleHandleImp::SetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2059 · function

```
void Chaos::FGenericParticleHandleImp::SetQ(const FRotation3 & InQ)
```

AST · строки 2059–2067

```
2061 Если (IsDynamic())
2063   Возвращает MHandle->CastToRigidParticle()->SetQ(InQ)
2066 Вызывает SetR(InQ)
```

<a id="sym-1410440"></a>

## Chaos::FGenericParticleHandleImp::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2069 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::Q() const
```

AST · строки 2069–2077

```
2071 Если (IsDynamic())
2073   Возвращает MHandle->CastToRigidParticle()->GetQ()
2076 Возвращает GetR()
```

<a id="sym-1410441"></a>

## Chaos::FGenericParticleHandleImp::GetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2079 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::GetQ() const
```

Возвращает результат Q без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2079–2082

```
2081 Возвращает Q()
```

<a id="sym-1410442"></a>

## Chaos::FGenericParticleHandleImp::XCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2085 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::XCom() const
```

AST · строки 2085–2092

```
2087 Если (IsDynamic())
2089   Возвращает MHandle->CastToRigidParticle()->XCom()
2091 Возвращает GetX()
```

<a id="sym-1410443"></a>

## Chaos::FGenericParticleHandleImp::PCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2093 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::PCom() const
```

AST · строки 2093–2100

```
2095 Если (IsDynamic())
2097   Возвращает MHandle->CastToRigidParticle()->PCom()
2099 Возвращает GetX()
```

<a id="sym-1410444"></a>

## Chaos::FGenericParticleHandleImp::RCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2103 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::RCom() const
```

AST · строки 2103–2110

```
2105 Если (IsDynamic())
2107   Возвращает MHandle->CastToRigidParticle()->RCom()
2109 Возвращает GetR()
```

<a id="sym-1410445"></a>

## Chaos::FGenericParticleHandleImp::QCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2111 · function

```
const FRotation3 Chaos::FGenericParticleHandleImp::QCom() const
```

AST · строки 2111–2118

```
2113 Если (IsDynamic())
2115   Возвращает MHandle->CastToRigidParticle()->QCom()
2117 Возвращает GetR()
```

<a id="sym-1410446"></a>

## Chaos::FGenericParticleHandleImp::InitTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2120 · function

```
void Chaos::FGenericParticleHandleImp::InitTransform(const FVec3 & InP,const FRotation3 & InQ)
```

AST · строки 2120–2127

```
2122 Если (MHandle->CastToRigidParticle())
2124   Вызывает MHandle->CastToRigidParticle()->InitTransform(InP, InQ)
2126 Вызывает MHandle->InitTransform(InP, InQ)
```

<a id="sym-1410447"></a>

## Chaos::FGenericParticleHandleImp::SetTransformPQCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2129 · function

```
void Chaos::FGenericParticleHandleImp::SetTransformPQCom(const FVec3 & InPCom,const FRotation3 & InQCom)
```

AST · строки 2129–2139

```
2131 Если (IsDynamic())
2133   Вызывает MHandle->CastToRigidParticle()->SetTransformPQCom(InPCom, InQCom)
2135 Иначе
2137   Вызывает SetTransform(InPCom, InQCom)
```

<a id="sym-1410448"></a>

## Chaos::FGenericParticleHandleImp::GetTransformXR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2141 · function

```
FRigidTransform3 Chaos::FGenericParticleHandleImp::GetTransformXR() const
```

Возвращает результат MHandle->GetTransformXR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2141–2144

```
2143 Возвращает MHandle->GetTransformXR()
```

<a id="sym-1410449"></a>

## Chaos::FGenericParticleHandleImp::GetTransformPQ

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2146 · function

```
FRigidTransform3 Chaos::FGenericParticleHandleImp::GetTransformPQ() const
```

AST · строки 2146–2153

```
2148 Если (IsDynamic())
2150   Возвращает MHandle->CastToRigidParticle()->GetTransformPQ()
2152 Возвращает MHandle->GetTransformXR()
```

<a id="sym-1410450"></a>

## Chaos::FGenericParticleHandleImp::GetTransformXRCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2155 · function

```
FRigidTransform3 Chaos::FGenericParticleHandleImp::GetTransformXRCom() const
```

AST · строки 2155–2162

```
2157 Если (IsDynamic())
2159   Возвращает MHandle->CastToRigidParticle()->GetTransformXRCom()
2161 Возвращает GetTransformXR()
```

<a id="sym-1410451"></a>

## Chaos::FGenericParticleHandleImp::GetTransformPQCom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2164 · function

```
FRigidTransform3 Chaos::FGenericParticleHandleImp::GetTransformPQCom() const
```

AST · строки 2164–2171

```
2166 Если (IsDynamic())
2168   Возвращает MHandle->CastToRigidParticle()->GetTransformPQCom()
2170 Возвращает GetTransformXR()
```

<a id="sym-1410452"></a>

## Chaos::FGenericParticleHandleImp::GetComRelativePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2176 · function

```
FVec3 Chaos::FGenericParticleHandleImp::GetComRelativePosition(const FVec3 & P)
```

AST · строки 2176–2184

```
2178 Если (IsDynamic())
2180   Объявляет — FPBDRigidParticleHandle* Rigid = MHandle->CastToRigidParticle();
2181   Возвращает Rigid->RotationOfMass().UnrotateVector(P - Rigid->CenterOfMass())
2183 Возвращает P
```

<a id="sym-1410453"></a>

## Chaos::FGenericParticleHandleImp::GetComRelativeRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2189 · function

```
FRotation3 Chaos::FGenericParticleHandleImp::GetComRelativeRotation(const FRotation3 & Q)
```

AST · строки 2189–2197

```
2191 Если (IsDynamic())
2193   Объявляет — FPBDRigidParticleHandle* Rigid = MHandle->CastToRigidParticle();
2194   Возвращает Rigid->RotationOfMass().Inverse() * Q
2196 Возвращает Q
```

<a id="sym-1410454"></a>

## Chaos::FGenericParticleHandleImp::GetComRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2202 · function

```
FRigidTransform3 Chaos::FGenericParticleHandleImp::GetComRelativeTransform(const FRigidTransform3 & T)
```

AST · строки 2202–2209

```
2204 Если (IsDynamic())
2206   Возвращает FRigidTransform3(GetComRelativePosition(T.GetLocation()), GetComRelativeRotation(T.GetRotation()))
2208 Возвращает T
```

<a id="sym-1410455"></a>

## Chaos::FGenericParticleHandleImp::VSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2211 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::VSmooth() const
```

AST · строки 2211–2219

```
2213 Если (MHandle->CastToRigidParticle())
2215   Возвращает MHandle->CastToRigidParticle()->VSmooth()
2218 Возвращает V()
```

<a id="sym-1410456"></a>

## Chaos::FGenericParticleHandleImp::WSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2221 · function

```
const FVec3 Chaos::FGenericParticleHandleImp::WSmooth() const
```

AST · строки 2221–2229

```
2223 Если (MHandle->CastToRigidParticle())
2225   Возвращает MHandle->CastToRigidParticle()->WSmooth()
2228 Возвращает W()
```

<a id="sym-1410457"></a>

## Chaos::FGenericParticleHandleImp::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2231 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::Acceleration() const
```

Границы Ctags · строки 2231–2239

```
2233 Если (MHandle->CastToRigidParticle())
2235   Возвращает MHandle->CastToRigidParticle()->Acceleration()
2238 Возвращает ZeroVector
```

<a id="sym-1410458"></a>

## Chaos::FGenericParticleHandleImp::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2240 · function

```
const FVec3 & Chaos::FGenericParticleHandleImp::AngularAcceleration() const
```

Границы Ctags · строки 2240–2248

```
2242 Если (MHandle->CastToRigidParticle())
2244   Возвращает MHandle->CastToRigidParticle()->AngularAcceleration()
2247 Возвращает ZeroVector
```

<a id="sym-1410459"></a>

## Chaos::FGenericParticleHandleImp::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2250 · function

```
const EObjectStateType Chaos::FGenericParticleHandleImp::ObjectState() const
```

Возвращает результат MHandle->ObjectState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2250–2253

```
2252 Возвращает MHandle->ObjectState()
```

<a id="sym-1410460"></a>

## Chaos::FGenericParticleHandleImp::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2255 · function

```
FParticleID Chaos::FGenericParticleHandleImp::ParticleID() const
```

Возвращает результат MHandle->ParticleID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2255–2258

```
2257 Возвращает MHandle->ParticleID()
```

<a id="sym-1410461"></a>

## Chaos::FGenericParticleHandleImp::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2260 · function

```
FUniqueIdx Chaos::FGenericParticleHandleImp::UniqueIdx() const
```

Возвращает результат MHandle->UniqueIdx без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2260–2263

```
2262 Возвращает MHandle->UniqueIdx()
```

<a id="sym-1410462"></a>

## Chaos::FGenericParticleHandleImp::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2265 · function

```
bool Chaos::FGenericParticleHandleImp::HasBounds() const
```

Возвращает результат MHandle->HasBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2265–2268

```
2267 Возвращает MHandle->HasBounds()
```

<a id="sym-1410463"></a>

## Chaos::FGenericParticleHandleImp::LocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2270 · function

```
const FAABB3 & Chaos::FGenericParticleHandleImp::LocalBounds() const
```

Возвращает результат MHandle->LocalBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2270–2273

```
2272 Возвращает MHandle->LocalBounds()
```

<a id="sym-1410464"></a>

## Chaos::FGenericParticleHandleImp::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2276 · function

```
bool Chaos::FGenericParticleHandleImp::HasBoundingBox() const
```

Возвращает результат MHandle->HasBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2276–2279

```
2278 Возвращает MHandle->HasBounds()
```

<a id="sym-1410465"></a>

## Chaos::FGenericParticleHandleImp::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2282 · function

```
const FAABB3 & Chaos::FGenericParticleHandleImp::BoundingBox() const
```

Возвращает результат MHandle->WorldSpaceInflatedBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2282–2285

```
2284 Возвращает MHandle->WorldSpaceInflatedBounds()
```

<a id="sym-1410466"></a>

## Chaos::FGenericParticleHandleImp::WorldSpaceInflatedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2287 · function

```
const FAABB3 & Chaos::FGenericParticleHandleImp::WorldSpaceInflatedBounds() const
```

Возвращает результат MHandle->WorldSpaceInflatedBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2287–2290

```
2289 Возвращает MHandle->WorldSpaceInflatedBounds()
```

<a id="sym-1410467"></a>

## Chaos::FGenericParticleHandleImp::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2292 · function

```
void Chaos::FGenericParticleHandleImp::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion)
```

Передаёт управление MHandle->UpdateWorldSpaceState с аргументами WorldTransform, BoundsExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 2292–2295

```
2294 Вызывает MHandle->UpdateWorldSpaceState(WorldTransform, BoundsExpansion)
```

<a id="sym-1410468"></a>

## Chaos::FGenericParticleHandleImp::I

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2297 · function

```
const TVec3<FRealSingle> Chaos::FGenericParticleHandleImp::I() const
```

AST · строки 2297–2305

```
2299 Если (IsDynamic())
2301   Возвращает MHandle->CastToRigidParticle()->I()
2304 Возвращает TVec3<FRealSingle>(0)
```

<a id="sym-1410469"></a>

## Chaos::FGenericParticleHandleImp::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2307 · function

```
const TVec3<FRealSingle> Chaos::FGenericParticleHandleImp::InvI() const
```

AST · строки 2307–2315

```
2309 Если (IsDynamic())
2311   Возвращает MHandle->CastToRigidParticle()->InvI()
2314 Возвращает TVec3<FRealSingle>(0)
```

<a id="sym-1410470"></a>

## Chaos::FGenericParticleHandleImp::M

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2317 · function

```
FReal Chaos::FGenericParticleHandleImp::M() const
```

AST · строки 2317–2325

```
2319 Если (IsDynamic())
2321   Возвращает MHandle->CastToRigidParticle()->M()
2324 Возвращает (FReal)0
```

<a id="sym-1410471"></a>

## Chaos::FGenericParticleHandleImp::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2327 · function

```
FReal Chaos::FGenericParticleHandleImp::InvM() const
```

AST · строки 2327–2335

```
2329 Если (IsDynamic())
2331   Возвращает MHandle->CastToRigidParticle()->InvM()
2334 Возвращает (FReal)0
```

<a id="sym-1410472"></a>

## Chaos::FGenericParticleHandleImp::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2337 · function

```
FVec3 Chaos::FGenericParticleHandleImp::CenterOfMass() const
```

AST · строки 2337–2345

```
2339 Если (IsDynamic())
2341   Возвращает MHandle->CastToRigidParticle()->CenterOfMass()
2344 Возвращает FVec3(0)
```

<a id="sym-1410473"></a>

## Chaos::FGenericParticleHandleImp::SetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2347 · function

```
void Chaos::FGenericParticleHandleImp::SetCenterOfMass(const FVec3 & InCom)
```

AST · строки 2347–2353

```
2349 Если (IsDynamic())
2351   Вызывает MHandle->CastToRigidParticle()->SetCenterOfMass(InCom)
```

<a id="sym-1410474"></a>

## Chaos::FGenericParticleHandleImp::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2355 · function

```
FRotation3 Chaos::FGenericParticleHandleImp::RotationOfMass() const
```

AST · строки 2355–2363

```
2357 Если (IsDynamic())
2359   Возвращает MHandle->CastToRigidParticle()->RotationOfMass()
2362 Возвращает FRotation3::FromIdentity()
```

<a id="sym-1410475"></a>

## Chaos::FGenericParticleHandleImp::SetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2365 · function

```
void Chaos::FGenericParticleHandleImp::SetRotationOfMass(const FRotation3 & InRom)
```

AST · строки 2365–2371

```
2367 Если (IsDynamic())
2369   Вызывает MHandle->CastToRigidParticle()->SetRotationOfMass(InRom)
```

<a id="sym-1410476"></a>

## Chaos::FGenericParticleHandleImp::InvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2373 · function

```
TVec3<FRealSingle> Chaos::FGenericParticleHandleImp::InvIConditioning() const
```

AST · строки 2373–2381

```
2375 Если (IsDynamic())
2377   Возвращает MHandle->CastToRigidParticle()->InvIConditioning()
2380 Возвращает TVec3<FRealSingle>(1)
```

<a id="sym-1410477"></a>

## Chaos::FGenericParticleHandleImp::SetInvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2383 · function

```
void Chaos::FGenericParticleHandleImp::SetInvIConditioning(const TVec3<FRealSingle> & InInvIConditioning)
```

AST · строки 2383–2389

```
2385 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2387   Вызывает RigidHandle->SetInvIConditioning(InInvIConditioning)
```

<a id="sym-1410478"></a>

## Chaos::FGenericParticleHandleImp::ConditionedInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2391 · function

```
TVec3<FRealSingle> Chaos::FGenericParticleHandleImp::ConditionedInvI() const
```

AST · строки 2391–2399

```
2393 Если (IsDynamic())
2395   Возвращает MHandle->CastToRigidParticle()->ConditionedInvI()
2398 Возвращает TVec3<FRealSingle>(0)
```

<a id="sym-1410479"></a>

## Chaos::FGenericParticleHandleImp::ConditionedI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2401 · function

```
TVec3<FRealSingle> Chaos::FGenericParticleHandleImp::ConditionedI() const
```

AST · строки 2401–2409

```
2403 Если (IsDynamic())
2405   Возвращает MHandle->CastToRigidParticle()->ConditionedI()
2408 Возвращает TVec3<FRealSingle>(0)
```

<a id="sym-1410480"></a>

## Chaos::FGenericParticleHandleImp::InertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2411 · function

```
bool Chaos::FGenericParticleHandleImp::InertiaConditioningEnabled() const
```

AST · строки 2411–2418

```
2413 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2415   Возвращает RigidHandle->InertiaConditioningEnabled()
2417 Возвращает false
```

<a id="sym-1410481"></a>

## Chaos::FGenericParticleHandleImp::InertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2420 · function

```
bool Chaos::FGenericParticleHandleImp::InertiaConditioningDirty() const
```

AST · строки 2420–2427

```
2422 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2424   Возвращает RigidHandle->InertiaConditioningDirty()
2426 Возвращает false
```

<a id="sym-1410482"></a>

## Chaos::FGenericParticleHandleImp::SetInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2429 · function

```
void Chaos::FGenericParticleHandleImp::SetInertiaConditioningDirty()
```

AST · строки 2429–2435

```
2431 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2433   Вызывает RigidHandle->SetInertiaConditioningDirty()
```

<a id="sym-1410483"></a>

## Chaos::FGenericParticleHandleImp::ClearInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2437 · function

```
void Chaos::FGenericParticleHandleImp::ClearInertiaConditioningDirty()
```

AST · строки 2437–2443

```
2439 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2441   Вызывает RigidHandle->ClearInertiaConditioningDirty()
```

<a id="sym-1410484"></a>

## Chaos::FGenericParticleHandleImp::UseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2445 · function

```
bool Chaos::FGenericParticleHandleImp::UseIgnoreCollisionManager() const
```

AST · строки 2445–2452

```
2447 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2449   Возвращает RigidHandle->UseIgnoreCollisionManager()
2451 Возвращает false
```

<a id="sym-1410485"></a>

## Chaos::FGenericParticleHandleImp::SetUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2454 · function

```
void Chaos::FGenericParticleHandleImp::SetUseIgnoreCollisionManager()
```

AST · строки 2454–2460

```
2456 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2458   Вызывает RigidHandle->SetUseIgnoreCollisionManager()
```

<a id="sym-1410486"></a>

## Chaos::FGenericParticleHandleImp::ClearUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2462 · function

```
void Chaos::FGenericParticleHandleImp::ClearUseIgnoreCollisionManager()
```

AST · строки 2462–2468

```
2464 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2466   Вызывает RigidHandle->ClearUseIgnoreCollisionManager()
```

<a id="sym-1410487"></a>

## Chaos::FGenericParticleHandleImp::IsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2470 · function

```
bool Chaos::FGenericParticleHandleImp::IsMovingKinematic() const
```

AST · строки 2470–2477

```
2472 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2474   Возвращает RigidHandle->IsMovingKinematic()
2476 Возвращает false
```

<a id="sym-1410488"></a>

## Chaos::FGenericParticleHandleImp::SetIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2479 · function

```
void Chaos::FGenericParticleHandleImp::SetIsMovingKinematic()
```

AST · строки 2479–2485

```
2481 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2483   Вызывает RigidHandle->SetIsMovingKinematic()
```

<a id="sym-1410489"></a>

## Chaos::FGenericParticleHandleImp::ClearIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2487 · function

```
void Chaos::FGenericParticleHandleImp::ClearIsMovingKinematic()
```

AST · строки 2487–2493

```
2489 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2491   Вызывает RigidHandle->ClearIsMovingKinematic()
```

<a id="sym-1410490"></a>

## Chaos::FGenericParticleHandleImp::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2495 · function

```
FReal Chaos::FGenericParticleHandleImp::LinearEtherDrag() const
```

AST · строки 2495–2502

```
2497 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2499   Возвращает RigidHandle->LinearEtherDrag()
2501 Возвращает FReal(0)
```

<a id="sym-1410491"></a>

## Chaos::FGenericParticleHandleImp::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2504 · function

```
FReal Chaos::FGenericParticleHandleImp::AngularEtherDrag() const
```

AST · строки 2504–2511

```
2506 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2508   Возвращает RigidHandle->AngularEtherDrag()
2510 Возвращает FReal(0)
```

<a id="sym-1410492"></a>

## Chaos::FGenericParticleHandleImp::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2513 · function

```
FRealSingle Chaos::FGenericParticleHandleImp::InitialOverlapDepenetrationVelocity() const
```

AST · строки 2513–2520

```
2515 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2517   Возвращает RigidHandle->InitialOverlapDepenetrationVelocity()
2519 Возвращает -1.0f
```

<a id="sym-1410493"></a>

## Chaos::FGenericParticleHandleImp::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2522 · function

```
FRealSingle Chaos::FGenericParticleHandleImp::SleepThresholdMultiplier() const
```

AST · строки 2522–2529

```
2524 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2526   Возвращает RigidHandle->SleepThresholdMultiplier()
2528 Возвращает 1.0f
```

<a id="sym-1410494"></a>

## Chaos::FGenericParticleHandleImp::OneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2531 · function

```
bool Chaos::FGenericParticleHandleImp::OneWayInteraction() const
```

AST · строки 2531–2538

```
2533 Если (auto RigidHandle = MHandle->CastToRigidParticle())
2535   Возвращает RigidHandle->OneWayInteraction()
2537 Возвращает false
```

<a id="sym-1410495"></a>

## Chaos::FGenericParticleHandleImp::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2541 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::FGenericParticleHandleImp::DebugName() const
```

Возвращает результат MHandle->DebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2541–2544

```
2543 Возвращает MHandle->DebugName()
```

<a id="sym-1410496"></a>

## Chaos::FGenericParticleHandleImp::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2547 · function

```
const FString & Chaos::FGenericParticleHandleImp::GetDebugName() const
```

Возвращает результат MHandle->GetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2547–2550

```
2549 Возвращает MHandle->GetDebugName()
```

<a id="sym-1410497"></a>

## Chaos::FGenericParticleHandleImp::IsInConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2553 · function

```
bool Chaos::FGenericParticleHandleImp::IsInConstraintGraph() const
```

Возвращает результат MHandle->IsInConstraintGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2553–2556

```
2555 Возвращает MHandle->IsInConstraintGraph()
```

<a id="sym-1410498"></a>

## Chaos::FGenericParticleHandleImp::GetConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2558 · function

```
Private::FPBDIslandParticle * Chaos::FGenericParticleHandleImp::GetConstraintGraphNode() const
```

Возвращает результат MHandle->GetConstraintGraphNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2558–2561

```
2560 Возвращает MHandle->GetConstraintGraphNode()
```

<a id="sym-1410499"></a>

## Chaos::FGenericParticleHandleImp::SetConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2563 · function

```
void Chaos::FGenericParticleHandleImp::SetConstraintGraphNode(Private::FPBDIslandParticle * InNode)
```

Передаёт управление MHandle->SetConstraintGraphNode с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 2563–2566

```
2565 Вызывает MHandle->SetConstraintGraphNode(InNode)
```

<a id="sym-1410500"></a>

## Chaos::FGenericParticleHandleImp::ShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2568 · function

```
const FShapesArray & Chaos::FGenericParticleHandleImp::ShapesArray() const
```

Возвращает результат MHandle->ShapesArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2568–2568

```
2568 Возвращает MHandle->ShapesArray()
```

<a id="sym-1410501"></a>

## Chaos::FGenericParticleHandleImp::ShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2569 · function

```
const FShapeInstanceArray & Chaos::FGenericParticleHandleImp::ShapeInstances() const
```

Возвращает результат MHandle->ShapeInstances без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2569–2569

```
2569 Возвращает MHandle->ShapeInstances()
```

<a id="sym-1410502"></a>

## Chaos::FGenericParticleHandleImp::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2571 · function

```
EParticleType Chaos::FGenericParticleHandleImp::StaticType()
```

AST · строки 2571–2574

```
2573 Возвращает EParticleType::Unknown
```

<a id="sym-1410503"></a>

## Chaos::FGenericParticleHandleImp::IslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2577 · function

```
int32 Chaos::FGenericParticleHandleImp::IslandIndex() const
```

AST · строки 2577–2577

```
2577 Возвращает INDEX_NONE
```

<a id="sym-1410504"></a>

## Chaos::FGenericParticleHandleImp::SetIslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2578 · function

```
void Chaos::FGenericParticleHandleImp::SetIslandIndex(const int32 IslandIndex)
```

AST · строки 2578–2578

```
2578 Пустое тело функции.
```

<a id="sym-1410505"></a>

## Chaos::FGenericParticleHandleImp::ConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2579 · function

```
int32 Chaos::FGenericParticleHandleImp::ConstraintGraphIndex() const
```

AST · строки 2579–2579

```
2579 Возвращает INDEX_NONE
```

<a id="sym-1410506"></a>

## Chaos::FGenericParticleHandleImp::SetConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2580 · function

```
void Chaos::FGenericParticleHandleImp::SetConstraintGraphIndex(const int32 InGraphIndex)
```

AST · строки 2580–2580

```
2580 Пустое тело функции.
```

<a id="sym-1410507"></a>

## Chaos::FGenericParticleHandle::FGenericParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2608 · function

```
Chaos::FGenericParticleHandle::FGenericParticleHandle()
```

AST · строки 2608–2608

```
2608 Инициализирует — : Imp(nullptr)
2608 Пустое тело функции.
```

<a id="sym-1410508"></a>

## Chaos::FGenericParticleHandle::FGenericParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2609 · function

```
Chaos::FGenericParticleHandle::FGenericParticleHandle(FGeometryParticleHandle * InHandle)
```

AST · строки 2609–2609

```
2609 Инициализирует — : Imp(InHandle)
2609 Пустое тело функции.
```

<a id="sym-1410509"></a>

## Chaos::FGenericParticleHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2611 · function

```
FGenericParticleHandleImp * Chaos::FGenericParticleHandle::operator ->() const
```

AST · строки 2611–2611

```
2611 Возвращает const_cast<FGenericParticleHandleImp*>(&Imp)
```

<a id="sym-1410510"></a>

## Chaos::FGenericParticleHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2612 · function

```
FGenericParticleHandleImp * Chaos::FGenericParticleHandle::Get() const
```

AST · строки 2612–2612

```
2612 Возвращает const_cast<FGenericParticleHandleImp*>(&Imp)
```

<a id="sym-1410511"></a>

## Chaos::FGenericParticleHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2614 · function

```
bool Chaos::FGenericParticleHandle::IsValid() const
```

AST · строки 2614–2614

```
2614 Возвращает Imp.Handle() != nullptr
```

<a id="sym-1410512"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2616 · function

```
uint32 Chaos::GetTypeHash(const FGenericParticleHandle & H)
```

AST · строки 2616–2619

```
2618 Возвращает GetTypeHash(H->ParticleID())
```

<a id="sym-1410513"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2621 · function

```
bool Chaos::operator ==(const FGenericParticleHandle & L,const FGenericParticleHandle & R)
```

AST · строки 2621–2624

```
2623 Возвращает L->ParticleID() == R->ParticleID()
```

<a id="sym-1410514"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2626 · function

```
bool Chaos::operator !=(const FGenericParticleHandle & L,const FGenericParticleHandle & R)
```

AST · строки 2626–2629

```
2628 Возвращает !(L->ParticleID() == R->ParticleID())
```

<a id="sym-1410515"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2631 · function

```
bool Chaos::operator <(const FGenericParticleHandle & L,const FGenericParticleHandle & R)
```

AST · строки 2631–2634

```
2633 Возвращает L->ParticleID() < R->ParticleID()
```

<a id="sym-1410516"></a>

## Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2646 · function

```
Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle()
```

AST · строки 2646–2646

```
2646 Инициализирует — : Imp(nullptr)
2646 Пустое тело функции.
```

<a id="sym-1410517"></a>

## Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2647 · function

```
Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle(const FGeometryParticleHandle * InHandle)
```

AST · строки 2647–2647

```
2647 Инициализирует — : Imp(const_cast<FGeometryParticleHandle*>(InHandle))
2647 Пустое тело функции.
```

<a id="sym-1410518"></a>

## Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2648 · function

```
Chaos::FConstGenericParticleHandle::FConstGenericParticleHandle(const FGenericParticleHandle InHandle)
```

AST · строки 2648–2648

```
2648 Инициализирует — : Imp(InHandle->Handle())
2648 Пустое тело функции.
```

<a id="sym-1410519"></a>

## Chaos::FConstGenericParticleHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2650 · function

```
const FGenericParticleHandleImp * Chaos::FConstGenericParticleHandle::operator ->() const
```

Применяет унарный оператор & к Imp и возвращает результат.

AST · строки 2650–2650

```
2650 Возвращает &Imp
```

<a id="sym-1410520"></a>

## Chaos::FConstGenericParticleHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2651 · function

```
const FGenericParticleHandleImp * Chaos::FConstGenericParticleHandle::Get() const
```

Применяет унарный оператор & к Imp и возвращает результат.

AST · строки 2651–2651

```
2651 Возвращает &Imp
```

<a id="sym-1410521"></a>

## Chaos::FConstGenericParticleHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2653 · function

```
bool Chaos::FConstGenericParticleHandle::IsValid() const
```

AST · строки 2653–2653

```
2653 Возвращает Imp.Handle() != nullptr
```

<a id="sym-1410522"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2655 · function

```
uint32 Chaos::GetTypeHash(const FConstGenericParticleHandle & H)
```

AST · строки 2655–2658

```
2657 Возвращает GetTypeHash(H->ParticleID())
```

<a id="sym-1410523"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2660 · function

```
bool Chaos::operator ==(const FConstGenericParticleHandle & L,const FConstGenericParticleHandle & R)
```

AST · строки 2660–2663

```
2662 Возвращает L->ParticleID() == R->ParticleID()
```

<a id="sym-1410524"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2665 · function

```
bool Chaos::operator <(const FConstGenericParticleHandle & L,const FConstGenericParticleHandle & R)
```

AST · строки 2665–2668

```
2667 Возвращает L->ParticleID() < R->ParticleID()
```

<a id="sym-1410525"></a>

## Chaos::TGeometryParticleHandles::TGeometryParticleHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2681 · function

```
Chaos::TGeometryParticleHandles::TGeometryParticleHandles()
```

Передаёт управление AddArray с аргументами &Handles. Сам вызов записан как отдельная инструкция.

AST · строки 2681–2684

```
2683 Вызывает AddArray(&Handles)
```

<a id="sym-1410526"></a>

## Chaos::TGeometryParticleHandles::AddHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2686 · function

```
void Chaos::TGeometryParticleHandles::AddHandles(int32 NumHandles)
```

Передаёт управление AddElementsHelper с аргументами NumHandles. Сам вызов записан как отдельная инструкция.

AST · строки 2686–2689

```
2688 Вызывает AddElementsHelper(NumHandles)
```

<a id="sym-1410527"></a>

## Chaos::TGeometryParticleHandles::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2691 · function

```
void Chaos::TGeometryParticleHandles::Reset()
```

Передаёт управление ResizeHelper с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 2691–2694

```
2693 Вызывает ResizeHelper(0)
```

<a id="sym-1410528"></a>

## Chaos::TGeometryParticleHandles::DestroyHandleSwap

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2696 · function

```
void Chaos::TGeometryParticleHandles::DestroyHandleSwap(TGeometryParticleHandle<T,d> * Handle)
```

AST · строки 2696–2712

```
2698 Объявляет — const int32 UnstableIdx = Handle->HandleIdx;
2700 Ветка препроцессора — #if UE_DEBUG_DANGLING_HANDLES
2703   Вызывает Handles[UnstableIdx]->~TGeometryParticleHandleImp()
2704   Операция — (void)Handles[UnstableIdx].Release()
2707 Вызывает RemoveAtSwapHelper(UnstableIdx)
2708 Если (static_cast<uint32>(UnstableIdx) < Size())
2710   Записывает в Handles[UnstableIdx]->HandleIdx значение UnstableIdx
```

<a id="sym-1410529"></a>

## Chaos::TGeometryParticleHandles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2714 · function

```
void Chaos::TGeometryParticleHandles::Serialize(FChaosArchive & Ar)
```

AST · строки 2714–2718

```
2716 Операция — Ar << Handles
2717 Вызывает ResizeHelper(Handles.Num())
```

<a id="sym-1410530"></a>

## Chaos::TGeometryParticleHandles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2720 · function

```
const TUniquePtr<TGeometryParticleHandle<T,d>> & Chaos::TGeometryParticleHandles::Handle(int32 Idx) const
```

Возвращает результат индексирования Handles значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

Границы Ctags · строки 2720–2720

```
2720 Возвращает Handles[Idx]
```

<a id="sym-1410531"></a>

## Chaos::TGeometryParticleHandles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2721 · function

```
TUniquePtr<TGeometryParticleHandle<T,d>> & Chaos::TGeometryParticleHandles::Handle(int32 Idx)
```

Возвращает результат индексирования Handles значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

Границы Ctags · строки 2721–2721

```
2721 Возвращает Handles[Idx]
```

<a id="sym-1410532"></a>

## Chaos::FParticleData::FParticleData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2742 · function

```
Chaos::FParticleData::FParticleData(EParticleType InType=EParticleType::Static)
```

AST · строки 2742–2744

```
2743 Инициализирует — : Type(InType)
2744 Пустое тело функции.
```

<a id="sym-1410533"></a>

## Chaos::FParticleData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2746 · function

```
void Chaos::FParticleData::Reset()
```

Выполняет присваивание Type из EParticleType::Static. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2746–2746

```
2746 Записывает в Type значение EParticleType::Static
```

<a id="sym-1410534"></a>

## Chaos::FParticleData::~FParticleData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2748 · prototype

```
Chaos::FParticleData::~FParticleData()
```

Явное объявление · строки 2748–2748

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410535"></a>

## Chaos::TGeometryParticle::TGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2763 · function

```
Chaos::TGeometryParticle::TGeometryParticle(const FGeometryParticleParameters & StaticParams=FGeometryParticleParameters ())
```

AST · строки 2763–2769

```
2765 Записывает в Type значение EParticleType::Static
2766 Записывает в Proxy значение nullptr
2767 Записывает в MUserData значение nullptr
2768 Вызывает GeometryParticleDefaultConstruct<T, d>(*this, StaticParams)
```

<a id="sym-1410536"></a>

## Chaos::TGeometryParticle::CreateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2772 · function

```
TUniquePtr<TGeometryParticle<T,d>> Chaos::TGeometryParticle::CreateParticle(const FGeometryParticleParameters & Params=FGeometryParticleParameters ())
```

AST · строки 2772–2775

```
2774 Возвращает TUniquePtr< TGeometryParticle<T, d>>(new TGeometryParticle<T, d>(Params))
```

<a id="sym-1410537"></a>

## Chaos::TGeometryParticle::~TGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2777 · function

```
Chaos::TGeometryParticle::~TGeometryParticle()
```

Передаёт управление SetUniqueIdx с аргументами FUniqueIdx{}, false. Сам вызов записан как отдельная инструкция.

AST · строки 2777–2780

```
2779 Вызывает SetUniqueIdx(FUniqueIdx{}, false)
```

<a id="sym-1410538"></a>

## Chaos::TGeometryParticle::TGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2782 · prototype

```
Chaos::TGeometryParticle::TGeometryParticle(const TGeometryParticle &)
```

Явное объявление · строки 2782–2782

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1410539"></a>

## Chaos::TGeometryParticle::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2784 · prototype

```
TGeometryParticle & Chaos::TGeometryParticle::operator =(const TGeometryParticle &)
```

Явное объявление · строки 2784–2784

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1410540"></a>

## Chaos::TGeometryParticle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2786 · function

```
void Chaos::TGeometryParticle::Serialize(FChaosArchive & Ar)
```

AST · строки 2786–2799

```
2788 Операция — Ar << MXR
2789 Операция — Ar << MNonFrequentData
2790 Операция — Ar << MShapesArray
2791 Операция — Ar << Type
2794 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
2795 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::SerializeShapeWorldSpaceBounds)
2797   Вызывает UpdateShapeBounds()
```

<a id="sym-1410541"></a>

## Chaos::TGeometryParticle::IsParticleValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2801 · function

```
bool Chaos::TGeometryParticle::IsParticleValid() const
```

AST · строки 2801–2805

```
2803 Объявляет — auto Geometry = MNonFrequentData.Read().GetGeometry();
2804 Возвращает Geometry && Geometry->IsValidGeometry()
```

<a id="sym-1410542"></a>

## Chaos::TGeometryParticle::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2807 · prototype

```
TGeometryParticle<T,d> * Chaos::TGeometryParticle::SerializationFactory(FChaosArchive & Ar,TGeometryParticle<T,d> * Serializable)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410795)

<a id="sym-1410543"></a>

## Chaos::TGeometryParticle::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2809 · function

```
const TVector<T,d> & Chaos::TGeometryParticle::X() const
```

Границы Ctags · строки 2809–2809

```
2809 Возвращает MXR.Read().X()
```

<a id="sym-1410544"></a>

## Chaos::TGeometryParticle::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2810 · function

```
const TVector<T,d> & Chaos::TGeometryParticle::GetX() const
```

Границы Ctags · строки 2810–2810

```
2810 Возвращает MXR.Read().X()
```

<a id="sym-1410545"></a>

## Chaos::TGeometryParticle::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2811 · prototype

```
void Chaos::TGeometryParticle::SetX(const TVector<T,d> & InX,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410785)

<a id="sym-1410546"></a>

## Chaos::TGeometryParticle::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2813 · function

```
FUniqueIdx Chaos::TGeometryParticle::UniqueIdx() const
```

AST · строки 2813–2813

```
2813 Возвращает MNonFrequentData.Read().UniqueIdx()
```

<a id="sym-1410547"></a>

## Chaos::TGeometryParticle::SetUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2814 · function

```
void Chaos::TGeometryParticle::SetUniqueIdx(const FUniqueIdx UniqueIdx,bool bInvalidate=true)
```

AST · строки 2814–2817

```
2816 Вызывает MNonFrequentData.Modify(bInvalidate,MDirtyFlags,Proxy,[UniqueIdx](auto& Data){ Data.SetUniqueIdx(UniqueIdx);})
```

<a id="sym-1410548"></a>

## Chaos::TGeometryParticle::SetUniqueIdx::__anon69aa09130202

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2816 · function

```
Chaos::TGeometryParticle::SetUniqueIdx::__anon69aa09130202(auto& Data)
```

Лямбда AST · строки 2816–2816

```
2816 Захват лямбды — [UniqueIdx]
2816 Вызывает Data.SetUniqueIdx(UniqueIdx)
```

<a id="sym-1410549"></a>

## Chaos::TGeometryParticle::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2819 · function

```
const FParticleID & Chaos::TGeometryParticle::ParticleID() const
```

Границы Ctags · строки 2819–2819

```
2819 Возвращает MNonFrequentData.Read().ParticleID()
```

<a id="sym-1410550"></a>

## Chaos::TGeometryParticle::SetParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2820 · function

```
void Chaos::TGeometryParticle::SetParticleID(const FParticleID & ParticleID,bool bInvalidate=true)
```

AST · строки 2820–2828

```
2822 Если (this->ParticleID() == ParticleID)
2824   Завершает вызов без значения
2827 Вызывает MNonFrequentData.Modify(bInvalidate, MDirtyFlags, Proxy, [ParticleID](auto& Data) { Data.SetParticleID(ParticleID); })
```

<a id="sym-1410551"></a>

## Chaos::TGeometryParticle::SetParticleID::__anon69aa09130302

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2827 · function

```
Chaos::TGeometryParticle::SetParticleID::__anon69aa09130302(auto& Data)
```

Лямбда AST · строки 2827–2827

```
2827 Захват лямбды — [ParticleID]
2827 Вызывает Data.SetParticleID(ParticleID)
```

<a id="sym-1410552"></a>

## Chaos::TGeometryParticle::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2830 · function

```
const TRotation<T,d> Chaos::TGeometryParticle::R() const
```

AST · строки 2830–2830

```
2830 Возвращает MXR.Read().R()
```

<a id="sym-1410553"></a>

## Chaos::TGeometryParticle::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2831 · function

```
const TRotation<T,d> Chaos::TGeometryParticle::GetR() const
```

AST · строки 2831–2831

```
2831 Возвращает MXR.Read().R()
```

<a id="sym-1410554"></a>

## Chaos::TGeometryParticle::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2832 · prototype

```
void Chaos::TGeometryParticle::SetR(const TRotation<T,d> & InR,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410787)

<a id="sym-1410555"></a>

## Chaos::TGeometryParticle::XR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2834 · function

```
const FParticlePositionRotation & Chaos::TGeometryParticle::XR() const
```

Возвращает результат MXR.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2834–2834

```
2834 Возвращает MXR.Read()
```

<a id="sym-1410556"></a>

## Chaos::TGeometryParticle::SetXR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2835 · function

```
void Chaos::TGeometryParticle::SetXR(const FParticlePositionRotation & InXR,bool bInvalidate=true)
```

Передаёт управление MXR.Write с аргументами InXR,bInvalidate,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 2835–2838

```
2837 Вызывает MXR.Write(InXR,bInvalidate,MDirtyFlags,Proxy)
```

<a id="sym-1410557"></a>

## Chaos::TGeometryParticle::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2841 · function

```
void Chaos::TGeometryParticle::SetGeometry(Chaos::FImplicitObjectPtr ImplicitObjectPtr)
```

AST · строки 2841–2845

```
2843 Вызывает MNonFrequentData.Modify(true,MDirtyFlags,Proxy,[&ImplicitObjectPtr](auto& Data){ Data.SetGeometry(Chaos::FImplicitObjectPtr(ImplicitObjectPtr));})
2844 Вызывает UpdateShapesArray()
```

<a id="sym-1410558"></a>

## Chaos::TGeometryParticle::SetGeometry::__anon69aa09130402

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2843 · function

```
Chaos::TGeometryParticle::SetGeometry::__anon69aa09130402(auto& Data)
```

Лямбда AST · строки 2843–2843

```
2843 Захват лямбды — [&ImplicitObjectPtr]
2843 Вызывает Data.SetGeometry(Chaos::FImplicitObjectPtr(ImplicitObjectPtr))
```

<a id="sym-1410559"></a>

## Chaos::TGeometryParticle::MergeGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2847 · prototype

```
void Chaos::TGeometryParticle::MergeGeometry(TArray<Chaos::FImplicitObjectPtr> && Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410560"></a>

## Chaos::TGeometryParticle::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2849 · function

```
const FImplicitObjectRef Chaos::TGeometryParticle::GetGeometry() const
```

AST · строки 2849–2849

```
2849 Возвращает MNonFrequentData.Read().GetGeometry()
```

<a id="sym-1410561"></a>

## Chaos::TGeometryParticle::LockGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2853 · prototype

```
void Chaos::TGeometryParticle::LockGeometry()
```

Комментарий исходника

```
Set a flag on all Unions to indicate that any add/remove operations are errors.
This is called when the shapes are shared between GT/PT
```

<a id="sym-1410562"></a>

## Chaos::TGeometryParticle::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2856 · function

```
void Chaos::TGeometryParticle::SetGeometry(TUniquePtr<FImplicitObject> && UniqueGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2856–2856

```
2856 Вызывает check(false)
```

<a id="sym-1410563"></a>

## Chaos::TGeometryParticle::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2859 · function

```
void Chaos::TGeometryParticle::SetGeometry(TSharedPtr<FImplicitObject,ESPMode::ThreadSafe> SharedGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2859–2859

```
2859 Вызывает check(false)
```

<a id="sym-1410564"></a>

## Chaos::TGeometryParticle::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2862 · function

```
void Chaos::TGeometryParticle::SetGeometry(TSerializablePtr<FImplicitObject> RawGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2862–2862

```
2862 Вызывает check(false)
```

<a id="sym-1410565"></a>

## Chaos::TGeometryParticle::MergeGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2865 · function

```
void Chaos::TGeometryParticle::MergeGeometry(TArray<TUniquePtr<FImplicitObject>> && Objects)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2865–2865

```
2865 Вызывает check(false)
```

<a id="sym-1410566"></a>

## Chaos::TGeometryParticle::SharedGeometryLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2868 · function

```
TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> Chaos::TGeometryParticle::SharedGeometryLowLevel() const
```

AST · строки 2868–2868

```
2868 Вызывает check(false)
2868 Возвращает nullptr
```

<a id="sym-1410567"></a>

## Chaos::TGeometryParticle::Geometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2871 · function

```
TSerializablePtr<FImplicitObject> Chaos::TGeometryParticle::Geometry() const
```

AST · строки 2871–2871

```
2871 Вызывает check(false)
2871 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1410568"></a>

## Chaos::TGeometryParticle::RemoveShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2873 · prototype

```
void Chaos::TGeometryParticle::RemoveShape(FPerShapeData * InShape,bool bWakeTouching)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410569"></a>

## Chaos::TGeometryParticle::RemoveShapesAtSortedIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2874 · prototype

```
void Chaos::TGeometryParticle::RemoveShapesAtSortedIndices(const TArrayView<const int32> & InIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410570"></a>

## Chaos::TGeometryParticle::UserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2876 · function

```
void * Chaos::TGeometryParticle::UserData() const
```

AST · строки 2876–2876

```
2876 Возвращает MUserData
```

<a id="sym-1410571"></a>

## Chaos::TGeometryParticle::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2877 · function

```
void Chaos::TGeometryParticle::SetUserData(void * InUserData)
```

Выполняет присваивание MUserData из InUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2877–2880

```
2879 Записывает в MUserData значение InUserData
```

<a id="sym-1410572"></a>

## Chaos::TGeometryParticle::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2882 · function

```
void Chaos::TGeometryParticle::UpdateShapeBounds()
```

AST · строки 2882–2885

```
2884 Вызывает UpdateShapeBounds(FRigidTransform3(X(), R()))
```

<a id="sym-1410573"></a>

## Chaos::TGeometryParticle::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2887 · function

```
void Chaos::TGeometryParticle::UpdateShapeBounds(const FRigidTransform3 & Transform)
```

AST · строки 2887–2897

```
2889 Объявляет — auto GeomShared = MNonFrequentData.Read().GetGeometry();
2890 Если (GeomShared && GeomShared->HasBoundingBox())
2892   Перебор — for (auto& Shape : MShapesArray)
2894     Вызывает Shape->UpdateShapeBounds(Transform)
```

<a id="sym-1410574"></a>

## Chaos::TGeometryParticle::SetShapeSimCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2899 · function

```
void Chaos::TGeometryParticle::SetShapeSimCollisionEnabled(int32 InShapeIndex,bool bInEnabled)
```

AST · строки 2899–2906

```
2901 Объявляет — const bool bCurrent = MShapesArray[InShapeIndex]->GetSimEnabled();
2902 Если (bCurrent != bInEnabled)
2904   Вызывает MShapesArray[InShapeIndex]->SetSimEnabled(bInEnabled)
```

<a id="sym-1410575"></a>

## Chaos::TGeometryParticle::SetShapeQueryCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2908 · function

```
void Chaos::TGeometryParticle::SetShapeQueryCollisionEnabled(int32 InShapeIndex,bool bInEnabled)
```

AST · строки 2908–2915

```
2910 Объявляет — const bool bCurrent = MShapesArray[InShapeIndex]->GetQueryEnabled();
2911 Если (bCurrent != bInEnabled)
2913   Вызывает MShapesArray[InShapeIndex]->SetQueryEnabled(bInEnabled)
```

<a id="sym-1410576"></a>

## Chaos::TGeometryParticle::SetShapeCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2917 · function

```
void Chaos::TGeometryParticle::SetShapeCollisionTraceType(int32 InShapeIndex,EChaosCollisionTraceFlag TraceType)
```

AST · строки 2917–2924

```
2919 Объявляет — const EChaosCollisionTraceFlag Current = MShapesArray[InShapeIndex]->GetCollisionTraceType();
2920 Если (Current != TraceType)
2922   Вызывает MShapesArray[InShapeIndex]->SetCollisionTraceType(TraceType)
```

<a id="sym-1410577"></a>

## Chaos::TGeometryParticle::SetShapeSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2927 · function

```
void Chaos::TGeometryParticle::SetShapeSimData(int32 InShapeIndex,const FCollisionFilterData & SimData)
```

AST с фрагментами · строки 2927–2936

```
2929 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FCollisionFilterData
2930 Записывает в & Current значение MShapesArray[InShapeIndex]->GetSimData()
2931 Если (Current != SimData)
2933   Вызывает MShapesArray[InShapeIndex]->SetSimData(SimData)
2935 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1410578"></a>

## Chaos::TGeometryParticle::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2938 · function

```
void Chaos::TGeometryParticle::SetShapeFilterData(int32 InShapeIndex,const Chaos::Filter::FShapeFilterData & FilterData)
```

AST · строки 2938–2945

```
2940 Объявляет — const Chaos::Filter::FShapeFilterData& Current = MShapesArray[InShapeIndex]->GetShapeFilterData();
2941 Если (Current != FilterData)
2943   Вызывает MShapesArray[InShapeIndex]->SetShapeFilterData(FilterData)
```

<a id="sym-1410579"></a>

## Chaos::TGeometryParticle::SetShapeFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2947 · function

```
void Chaos::TGeometryParticle::SetShapeFilterInstanceData(int32 InShapeIndex,const Chaos::Filter::FInstanceData & InstanceData)
```

AST · строки 2947–2954

```
2949 Объявляет — const Chaos::Filter::FInstanceData& Current = MShapesArray[InShapeIndex]->GetFilterInstanceData();
2950 Если (Current != InstanceData)
2952   Вызывает MShapesArray[InShapeIndex]->SetFilterInstanceData(InstanceData)
```

<a id="sym-1410580"></a>

## Chaos::TGeometryParticle::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2957 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::TGeometryParticle::DebugName() const
```

Границы Ctags · строки 2957–2957

```
2957 Возвращает MNonFrequentData.Read().DebugName()
```

<a id="sym-1410581"></a>

## Chaos::TGeometryParticle::SetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2958 · function

```
void Chaos::TGeometryParticle::SetDebugName(const TSharedPtr<FString,ESPMode::ThreadSafe> & InDebugName)
```

AST · строки 2958–2961

```
2960 Вызывает MNonFrequentData.Modify(true,MDirtyFlags,Proxy,[&InDebugName](auto& Data){ Data.SetDebugName(InDebugName);})
```

<a id="sym-1410582"></a>

## Chaos::TGeometryParticle::SetDebugName::__anon69aa09130502

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2960 · function

```
Chaos::TGeometryParticle::SetDebugName::__anon69aa09130502(auto& Data)
```

Лямбда AST · строки 2960–2960

```
2960 Захват лямбды — [&InDebugName]
2960 Вызывает Data.SetDebugName(InDebugName)
```

<a id="sym-1410583"></a>

## Chaos::TGeometryParticle::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2964 · function

```
const FString & Chaos::TGeometryParticle::GetDebugName() const
```

Границы Ctags · строки 2964–2974

```
2966 Ветка препроцессора — #if CHAOS_DEBUG_NAME
2967   Объявляет — const TSharedPtr<FString, ESPMode::ThreadSafe>& DebugNamePtr = DebugName();
2968   Если (DebugNamePtr.IsValid())
2970     Возвращает *(DebugNamePtr.Get())
2973 Возвращает Private::EmptyParticleName
```

<a id="sym-1410584"></a>

## Chaos::TGeometryParticle::MergeShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2976 · function

```
void Chaos::TGeometryParticle::MergeShapesArray(FShapesArray && InShapesArray)
```

AST · строки 2976–2979

```
2978 Вызывает MergeShapeInstances(reinterpret_cast<FShapeInstanceProxyArray&&>(InShapesArray))
```

<a id="sym-1410585"></a>

## Chaos::TGeometryParticle::ShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2981 · function

```
const FShapesArray & Chaos::TGeometryParticle::ShapesArray() const
```

Границы Ctags · строки 2981–2981

```
2981 Возвращает reinterpret_cast<const FShapesArray&>(MShapesArray)
```

<a id="sym-1410586"></a>

## Chaos::TGeometryParticle::ShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2983 · function

```
const FShapeInstanceProxyArray & Chaos::TGeometryParticle::ShapeInstances() const
```

Границы Ctags · строки 2983–2986

```
2985 Возвращает MShapesArray
```

<a id="sym-1410587"></a>

## Chaos::TGeometryParticle::SetShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2989 · function

```
void Chaos::TGeometryParticle::SetShapeInstances(FShapeInstanceProxyArray && InShapes)
```

AST · строки 2989–2995

```
2993 Вызывает check(InShapes.Num() == MShapesArray.Num())
2994 Записывает в MShapesArray значение MoveTemp(InShapes)
```

<a id="sym-1410588"></a>

## Chaos::TGeometryParticle::MergeShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 2999 · function

```
void Chaos::TGeometryParticle::MergeShapeInstances(FShapeInstanceProxyArray && InShapes)
```

AST · строки 2999–3009

```
3001 Вызывает check(InShapes.Num() <= (MShapesArray.Num()))
3002 Объявляет — int Idx = MShapesArray.Num() - InShapes.Num();
3003 Перебор — for (FShapeInstanceProxyPtr& Shape : InShapes)
3005   Вызывает ensure(Idx < MShapesArray.Num())
3006   Вызывает Shape->ModifyShapeIndex(Idx)
3007   Записывает в MShapesArray[Idx++] значение MoveTemp(Shape)
```

<a id="sym-1410589"></a>

## Chaos::TGeometryParticle::SetIgnoreAnalyticCollisionsImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3012 · prototype

```
void Chaos::TGeometryParticle::SetIgnoreAnalyticCollisionsImp(FImplicitObject * Implicit,bool bIgnoreAnalyticCollisions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410590"></a>

## Chaos::TGeometryParticle::SetIgnoreAnalyticCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3014 · prototype

```
void Chaos::TGeometryParticle::SetIgnoreAnalyticCollisions(bool bIgnoreAnalyticCollisions)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398213)

<a id="sym-1410591"></a>

## Chaos::TGeometryParticle::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3016 · prototype

```
EObjectStateType Chaos::TGeometryParticle::ObjectState() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410789)

<a id="sym-1410592"></a>

## Chaos::TGeometryParticle::ObjectType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3018 · function

```
EParticleType Chaos::TGeometryParticle::ObjectType() const
```

AST · строки 3018–3021

```
3020 Возвращает Type
```

<a id="sym-1410593"></a>

## Chaos::TGeometryParticle::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3025 · prototype

```
const TKinematicGeometryParticle<T,d> * Chaos::TGeometryParticle::CastToKinematicParticle() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410781)

<a id="sym-1410594"></a>

## Chaos::TGeometryParticle::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3026 · prototype

```
TKinematicGeometryParticle<T,d> * Chaos::TGeometryParticle::CastToKinematicParticle()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410782)

<a id="sym-1410595"></a>

## Chaos::TGeometryParticle::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3028 · prototype

```
const TPBDRigidParticle<T,d> * Chaos::TGeometryParticle::CastToRigidParticle() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410784)

<a id="sym-1410596"></a>

## Chaos::TGeometryParticle::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3029 · prototype

```
TPBDRigidParticle<T,d> * Chaos::TGeometryParticle::CastToRigidParticle()
```

[Разбор связанной реализации](symbols-1411.md#sym-1410783)

<a id="sym-1410597"></a>

## Chaos::TGeometryParticle::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3031 · function

```
FSpatialAccelerationIdx Chaos::TGeometryParticle::SpatialIdx() const
```

AST · строки 3031–3031

```
3031 Возвращает MNonFrequentData.Read().SpatialIdx()
```

<a id="sym-1410598"></a>

## Chaos::TGeometryParticle::SetSpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3032 · function

```
void Chaos::TGeometryParticle::SetSpatialIdx(FSpatialAccelerationIdx Idx)
```

AST · строки 3032–3035

```
3034 Вызывает MNonFrequentData.Modify(true,MDirtyFlags,Proxy,[Idx](auto& Data){ Data.SetSpatialIdx(Idx);})
```

<a id="sym-1410599"></a>

## Chaos::TGeometryParticle::SetSpatialIdx::__anon69aa09130602

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3034 · function

```
Chaos::TGeometryParticle::SetSpatialIdx::__anon69aa09130602(auto& Data)
```

Лямбда AST · строки 3034–3034

```
3034 Захват лямбды — [Idx]
3034 Вызывает Data.SetSpatialIdx(Idx)
```

<a id="sym-1410600"></a>

## Chaos::TGeometryParticle::SetResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3037 · function

```
void Chaos::TGeometryParticle::SetResimType(EResimType ResimType)
```

AST · строки 3037–3040

```
3039 Вызывает MNonFrequentData.Modify(true, MDirtyFlags, Proxy, [ResimType](auto& Data) { Data.SetResimType(ResimType); })
```

<a id="sym-1410601"></a>

## Chaos::TGeometryParticle::SetResimType::__anon69aa09130702

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3039 · function

```
Chaos::TGeometryParticle::SetResimType::__anon69aa09130702(auto& Data)
```

Лямбда AST · строки 3039–3039

```
3039 Захват лямбды — [ResimType]
3039 Вызывает Data.SetResimType(ResimType)
```

<a id="sym-1410602"></a>

## Chaos::TGeometryParticle::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3042 · function

```
EResimType Chaos::TGeometryParticle::ResimType() const
```

AST · строки 3042–3045

```
3044 Возвращает MNonFrequentData.Read().ResimType()
```

<a id="sym-1410603"></a>

## Chaos::TGeometryParticle::SetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3047 · function

```
void Chaos::TGeometryParticle::SetEnabledDuringResim(bool bEnabledDuringResim)
```

AST · строки 3047–3050

```
3049 Вызывает MNonFrequentData.Modify(true, MDirtyFlags, Proxy, [bEnabledDuringResim](auto& Data) { Data.SetEnabledDuringResim(bEnabledDuringResim); })
```

<a id="sym-1410604"></a>

## Chaos::TGeometryParticle::SetEnabledDuringResim::__anon69aa09130802

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3049 · function

```
Chaos::TGeometryParticle::SetEnabledDuringResim::__anon69aa09130802(auto& Data)
```

Лямбда AST · строки 3049–3049

```
3049 Захват лямбды — [bEnabledDuringResim]
3049 Вызывает Data.SetEnabledDuringResim(bEnabledDuringResim)
```

<a id="sym-1410605"></a>

## Chaos::TGeometryParticle::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3052 · function

```
bool Chaos::TGeometryParticle::EnabledDuringResim() const
```

AST · строки 3052–3055

```
3054 Возвращает MNonFrequentData.Read().EnabledDuringResim()
```

<a id="sym-1410606"></a>

## Chaos::TGeometryParticle::SetNonFrequentData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3058 · function

```
void Chaos::TGeometryParticle::SetNonFrequentData(const FParticleNonFrequentData & InData)
```

Передаёт управление MNonFrequentData.Write с аргументами InData,true,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3058–3061

```
3060 Вызывает MNonFrequentData.Write(InData,true,MDirtyFlags,Proxy)
```

<a id="sym-1410607"></a>

## Chaos::TGeometryParticle::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3063 · function

```
bool Chaos::TGeometryParticle::IsDirty() const
```

Возвращает результат MDirtyFlags.IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3063–3066

```
3065 Возвращает MDirtyFlags.IsDirty()
```

<a id="sym-1410608"></a>

## Chaos::TGeometryParticle::IsClean

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3068 · function

```
bool Chaos::TGeometryParticle::IsClean() const
```

Возвращает результат MDirtyFlags.IsClean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3068–3071

```
3070 Возвращает MDirtyFlags.IsClean()
```

<a id="sym-1410609"></a>

## Chaos::TGeometryParticle::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3073 · function

```
bool Chaos::TGeometryParticle::IsDirty(const EChaosPropertyFlags CheckBits) const
```

Возвращает результат MDirtyFlags.IsDirty с аргументами CheckBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3073–3076

```
3075 Возвращает MDirtyFlags.IsDirty(CheckBits)
```

<a id="sym-1410610"></a>

## Chaos::TGeometryParticle::ForceDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3078 · function

```
void Chaos::TGeometryParticle::ForceDirty(EChaosPropertyFlags CheckBits)
```

Передаёт управление MDirtyFlags.MarkDirty с аргументами CheckBits. Сам вызов записан как отдельная инструкция.

AST · строки 3078–3081

```
3080 Вызывает MDirtyFlags.MarkDirty(CheckBits)
```

<a id="sym-1410611"></a>

## Chaos::TGeometryParticle::DirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3083 · function

```
const FDirtyChaosPropertyFlags & Chaos::TGeometryParticle::DirtyFlags() const
```

Границы Ctags · строки 3083–3086

```
3085 Возвращает MDirtyFlags
```

<a id="sym-1410612"></a>

## Chaos::TGeometryParticle::DirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3088 · function

```
FDirtyChaosPropertyFlags & Chaos::TGeometryParticle::DirtyFlags()
```

Границы Ctags · строки 3088–3091

```
3090 Возвращает MDirtyFlags
```

<a id="sym-1410613"></a>

## Chaos::TGeometryParticle::ClearDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3093 · function

```
void Chaos::TGeometryParticle::ClearDirtyFlags()
```

Передаёт управление MDirtyFlags.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3093–3096

```
3095 Вызывает MDirtyFlags.Clear()
```

<a id="sym-1410614"></a>

## Chaos::TGeometryParticle::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3098 · function

```
TGeometryParticleHandle<T,d> * Chaos::TGeometryParticle::Handle() const
```

AST · строки 3098–3106

```
3100 Если (Proxy)
3102   Возвращает static_cast<TGeometryParticleHandle<T, d>*>(Proxy->GetHandleUnsafe())
3105 Возвращает nullptr
```

<a id="sym-1410615"></a>

## Chaos::TGeometryParticle::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3109 · function

```
void Chaos::TGeometryParticle::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData,const TArray<int32> & ShapeDataIndices,FShapeDirtyData * ShapesRemoteData) const
```

AST · строки 3109–3121

```
3111 Вызывает RemoteData.SetParticleBufferType(Type)
3112 Вызывает RemoteData.SetFlags(MDirtyFlags)
3113 Вызывает SyncRemoteDataImp(Manager, DataIdx, RemoteData)
3115 Перебор — for(const int32 ShapeDataIdx : ShapeDataIndices)
3117   Объявляет — FShapeDirtyData& ShapeRemoteData = ShapesRemoteData[ShapeDataIdx];
3118   Объявляет — const int32 ShapeIdx = ShapeRemoteData.GetShapeIdx();
3119   Вызывает MShapesArray[ShapeIdx]->SyncRemoteData(Manager, ShapeDataIdx, ShapeRemoteData)
```

<a id="sym-1410616"></a>

## Chaos::TGeometryParticle::PrepareBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3126 · function

```
void Chaos::TGeometryParticle::PrepareBVH()
```

AST · строки 3126–3132

```
3128 Если (MNonFrequentData.IsDirty(MDirtyFlags))
3130   Вызывает PrepareBVHImpl()
```

<a id="sym-1410617"></a>

## Chaos::TGeometryParticle::GetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3134 · function

```
class:IPhysicsProxyBase * Chaos::TGeometryParticle::GetProxy() const
```

AST · строки 3134–3137

```
3136 Возвращает Proxy
```

<a id="sym-1410618"></a>

## Chaos::TGeometryParticle::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3139 · function

```
void Chaos::TGeometryParticle::SetProxy(IPhysicsProxyBase * InProxy)
```

AST · строки 3139–3157

```
3141 Записывает в Proxy значение InProxy
3142 Если (Proxy)
3144   Если (MDirtyFlags.IsDirty())
3146     Если (FPhysicsSolverBase* PhysicsSolverBase = Proxy->GetSolver<FPhysicsSolverBase>())
3148       Вызывает PhysicsSolverBase->AddDirtyProxy(Proxy)
3153 Перебор — for(auto& Shape : MShapesArray)
3155   Вызывает Shape->SetProxy(Proxy)
```

<a id="sym-1410619"></a>

## Chaos::TGeometryParticle::ModifyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3188 · function

```
void Chaos::TGeometryParticle::ModifyGeometry(const Lambda & Func,const bool bDirectAccess=false)
```

Возвращает результат ModifyGeometry с аргументами bDirectAccess ? EGeometryAccess::Direct : EGeometryAccess::DeepCopy, Func. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3188–3191

```
3190 Возвращает ModifyGeometry(bDirectAccess ? EGeometryAccess::Direct : EGeometryAccess::DeepCopy, Func)
```

<a id="sym-1410620"></a>

## Chaos::TGeometryParticle::ModifyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3194 · function

```
void Chaos::TGeometryParticle::ModifyGeometry(EGeometryAccess AccessType,const Lambda & Func)
```

AST · строки 3194–3249

```
3196 Вызывает ensure(Chaos::CVars::bEnableAsyncInitBody || IsInGameThread())
3197 Объявляет — FPhysicsSolverBase* Solver = Proxy ? Proxy->GetSolverBase() : nullptr;
3199 Если (Solver == nullptr)
3202   Записывает в AccessType значение EGeometryAccess::Direct
3204 Иначе
3204   Если (AccessType == EGeometryAccess::ShallowCopy && CVars::ForceDeepCopyOnModifyGeometry())
3206     Записывает в AccessType значение EGeometryAccess::DeepCopy
3209 Вызывает MNonFrequentData.Modify(true, MDirtyFlags, Proxy, [this, Solver, &Func, AccessType](auto& Data) { FImplicitObjectPtr GeomToModify = nullptr; bool bNewGeom = false; if(Data.GetGeometry()) { switch(AccessType) { case EGeometryAccess::Direct: GeomToModify = Data.AccessGeometryDangerous(); break; case EGeometryAccess::ShallowCopy: GeomToModify = Data.GetGeometry()->CopyGeometry(); bNewGeom = true; break; case EGeometryAccess::DeepCopy: GeomToModify = Data.GetGeometry()->DeepCopyGeometry(); bNewGeom = true; break; default: check(false); break; } Func(*GeomToModify); if(bNewGeom) { //must set geometry after because shapes are rebuilt and we want them to know about anything Func did Data.SetGeometry(GeomToModify); } else { // Only invalidate the geometry if we modified the existing one. // New geometry will be always evaluated the first time it is seen CVD_TRACE_INVALIDATE_CACHED_GEOMETRY(GeomToModify); } UpdateShapesArray(); } })
```

<a id="sym-1410621"></a>

## Chaos::TGeometryParticle::ModifyGeometry::__anon69aa09130902

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3210 · function

```
Chaos::TGeometryParticle::ModifyGeometry::__anon69aa09130902(auto& Data)
```

Лямбда AST · строки 3210–3248

```
3209 Захват лямбды — [this, Solver, &Func, AccessType]
3211 Объявляет — FImplicitObjectPtr GeomToModify = nullptr;
3212 Объявляет — bool bNewGeom = false;
3213 Если (Data.GetGeometry())
3215   Выбор ветви — switch(AccessType)
3217     Ветка EGeometryAccess::Direct
3218       Записывает в GeomToModify значение Data.AccessGeometryDangerous()
3219       Выходит из ближайшего цикла или switch — break;
3220     Ветка EGeometryAccess::ShallowCopy
3221       Записывает в GeomToModify значение Data.GetGeometry()->CopyGeometry()
3222       Записывает в bNewGeom значение true
3223       Выходит из ближайшего цикла или switch — break;
3224     Ветка EGeometryAccess::DeepCopy
3225       Записывает в GeomToModify значение Data.GetGeometry()->DeepCopyGeometry()
3226       Записывает в bNewGeom значение true
3227       Выходит из ближайшего цикла или switch — break;
3228     Ветка default
3229       Вызывает check(false)
3230       Выходит из ближайшего цикла или switch — break;
3233   Вызывает Func(*GeomToModify)
3235   Если (bNewGeom)
3238     Вызывает Data.SetGeometry(GeomToModify)
3240   Иначе
3244     Вызывает CVD_TRACE_INVALIDATE_CACHED_GEOMETRY(GeomToModify)
3246   Вызывает UpdateShapesArray()
```

<a id="sym-1410622"></a>

## Chaos::TGeometryParticle::GeometrySharedLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3260 · function

```
const TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> & Chaos::TGeometryParticle::GeometrySharedLowLevel() const
```

Границы Ctags · строки 3260–3264

```
3262 Объявляет — static TSharedPtr<const FImplicitObject, ESPMode::ThreadSafe> DummyPtr(nullptr);
3263 Возвращает DummyPtr
```

<a id="sym-1410623"></a>

## Chaos::TGeometryParticle::MarkDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3273 · prototype

```
void Chaos::TGeometryParticle::MarkDirty(const EChaosPropertyFlags DirtyBits,bool bInvalidate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1410624"></a>

## Chaos::TGeometryParticle::UpdateShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3275 · prototype

```
void Chaos::TGeometryParticle::UpdateShapesArray()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2844](symbols-1411.md#sym-1410557)

<a id="sym-1410625"></a>

## Chaos::TGeometryParticle::PrepareBVHImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3277 · prototype

```
void Chaos::TGeometryParticle::PrepareBVHImpl()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3130](symbols-1411.md#sym-1410616)

<a id="sym-1410626"></a>

## Chaos::TGeometryParticle::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3279 · function

```
void Chaos::TGeometryParticle::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData) const
```

AST · строки 3279–3283

```
3281 Вызывает MXR.SyncRemote(Manager, DataIdx, RemoteData)
3282 Вызывает MNonFrequentData.SyncRemote(Manager, DataIdx, RemoteData)
```

<a id="sym-1410627"></a>

## Chaos::UpdateParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3288 · function

```
void Chaos::UpdateParticleShapes(const TArray<ParticleType * > & ShapesParticles,const FImplicitObject * ImplicitObject,const FShapesArray & ShapesArray,const int32 ActorId,const int32 ComponentID)
```

AST · строки 3288–3317

```
3291 Если (!ShapesParticles.IsEmpty() && (ShapesParticles.Num() <= (ShapesArray.Num())))
3293   Цикл — for (int32 ParticleIndex = 0; ParticleIndex < ShapesParticles.Num(); ++ParticleIndex)
3295     Объявляет — const TUniquePtr<Chaos::FPerShapeData>& ShapeData = ShapesArray[ParticleIndex];
3296     Объявляет — const TUniquePtr<Chaos::FPerShapeData>& TemplateShape = ShapesParticles[ParticleIndex]->ShapesArray()[0];
3298     Если (ShapeData && TemplateShape)
3301       Объявляет — FCollisionData Data = TemplateShape->GetCollisionData();
3302       Записывает в Data.UserData значение nullptr
3303       Вызывает ShapeData->SetCollisionData(Data)
3307       Объявляет — const Chaos::Filter::FInstanceData InstanceData(ActorId, ComponentID);
3308       Вызывает ShapeData->SetFilterInstanceData(InstanceData)
3309       Вызывает ShapeData->SetShapeFilterData(TemplateShape->GetShapeFilterData())
3312       Вызывает ShapeData->SetSimEnabled(TemplateShape->GetSimEnabled())
3313       Вызывает ShapeData->SetQueryEnabled(TemplateShape->GetQueryEnabled())
```

<a id="sym-1410628"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3320 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TGeometryParticle<T,d> & Particle)
```

Границы Ctags · строки 3320–3324

```
3322 Вызывает Particle.Serialize(Ar)
3323 Возвращает Ar
```

<a id="sym-1410629"></a>

## Chaos::TKinematicGeometryParticle::TKinematicGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3341 · function

```
Chaos::TKinematicGeometryParticle::TKinematicGeometryParticle(const FKinematicGeometryParticleParameters & KinematicParams=FKinematicGeometryParticleParameters ())
```

AST · строки 3341–3346

```
3342 Инициализирует — : TGeometryParticle<T, d>(KinematicParams)
3344 Записывает в Type значение EParticleType::Kinematic
3345 Вызывает KinematicGeometryParticleDefaultConstruct<T, d>(*this, KinematicParams)
```

<a id="sym-1410630"></a>

## Chaos::TKinematicGeometryParticle::CreateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3348 · function

```
TUniquePtr<TKinematicGeometryParticle<T,d>> Chaos::TKinematicGeometryParticle::CreateParticle(const FKinematicGeometryParticleParameters & Params=FKinematicGeometryParticleParameters ())
```

AST · строки 3348–3351

```
3350 Возвращает TUniquePtr< TKinematicGeometryParticle<T, d>>(new TKinematicGeometryParticle<T, d>(Params))
```

<a id="sym-1410631"></a>

## Chaos::TKinematicGeometryParticle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3353 · function

```
void Chaos::TKinematicGeometryParticle::Serialize(FChaosArchive & Ar)
```

AST · строки 3353–3358

```
3355 Вызывает TGeometryParticle<T, d>::Serialize(Ar)
3356 Операция — Ar << MVelocities
```

<a id="sym-1410632"></a>

## Chaos::TKinematicGeometryParticle::V

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3360 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticle::V() const
```

AST · строки 3360–3360

```
3360 Возвращает MVelocities.Read().V()
```

<a id="sym-1410633"></a>

## Chaos::TKinematicGeometryParticle::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3361 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticle::GetV() const
```

AST · строки 3361–3361

```
3361 Возвращает MVelocities.Read().V()
```

<a id="sym-1410634"></a>

## Chaos::TKinematicGeometryParticle::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3362 · prototype

```
void Chaos::TKinematicGeometryParticle::SetV(const TVector<T,d> & InV,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410791)

<a id="sym-1410635"></a>

## Chaos::TKinematicGeometryParticle::W

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3364 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticle::W() const
```

AST · строки 3364–3364

```
3364 Возвращает MVelocities.Read().W()
```

<a id="sym-1410636"></a>

## Chaos::TKinematicGeometryParticle::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3365 · function

```
const TVector<T,d> Chaos::TKinematicGeometryParticle::GetW() const
```

AST · строки 3365–3365

```
3365 Возвращает MVelocities.Read().W()
```

<a id="sym-1410637"></a>

## Chaos::TKinematicGeometryParticle::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3366 · prototype

```
void Chaos::TKinematicGeometryParticle::SetW(const TVector<T,d> & InW,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410793)

<a id="sym-1410638"></a>

## Chaos::TKinematicGeometryParticle::KinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3368 · function

```
const FKinematicTarget Chaos::TKinematicGeometryParticle::KinematicTarget() const
```

Возвращает результат MKinematicTarget.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3368–3370

```
3369 Возвращает MKinematicTarget.Read()
```

<a id="sym-1410639"></a>

## Chaos::TKinematicGeometryParticle::SetKinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3372 · function

```
void Chaos::TKinematicGeometryParticle::SetKinematicTarget(const FKinematicTarget & KinematicTarget,bool bInvalidate=true)
```

Передаёт управление MKinematicTarget.Write с аргументами KinematicTarget, bInvalidate, MDirtyFlags, Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3372–3375

```
3374 Вызывает MKinematicTarget.Write(KinematicTarget, bInvalidate, MDirtyFlags, Proxy)
```

<a id="sym-1410640"></a>

## Chaos::TKinematicGeometryParticle::IsKinematicTargetDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3377 · function

```
bool Chaos::TKinematicGeometryParticle::IsKinematicTargetDirty() const
```

Возвращает результат MKinematicTarget.IsDirty с аргументами MDirtyFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3377–3380

```
3379 Возвращает MKinematicTarget.IsDirty(MDirtyFlags)
```

<a id="sym-1410641"></a>

## Chaos::TKinematicGeometryParticle::ClearKinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3382 · function

```
void Chaos::TKinematicGeometryParticle::ClearKinematicTarget()
```

Передаёт управление MKinematicTarget.Clear с аргументами MDirtyFlags, Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3382–3385

```
3384 Вызывает MKinematicTarget.Clear(MDirtyFlags, Proxy)
```

<a id="sym-1410642"></a>

## Chaos::TKinematicGeometryParticle::Velocities

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3387 · function

```
const FParticleVelocities & Chaos::TKinematicGeometryParticle::Velocities() const
```

Возвращает результат MVelocities.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3387–3387

```
3387 Возвращает MVelocities.Read()
```

<a id="sym-1410643"></a>

## Chaos::TKinematicGeometryParticle::SetVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3388 · function

```
void Chaos::TKinematicGeometryParticle::SetVelocities(const FParticleVelocities & InVelocities,bool bInvalidate=true)
```

Передаёт управление MVelocities.Write с аргументами InVelocities,bInvalidate,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3388–3391

```
3390 Вызывает MVelocities.Write(InVelocities,bInvalidate,MDirtyFlags,Proxy)
```

<a id="sym-1410644"></a>

## Chaos::TKinematicGeometryParticle::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3393 · prototype

```
EObjectStateType Chaos::TKinematicGeometryParticle::ObjectState() const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410790)

<a id="sym-1410645"></a>

## Chaos::TKinematicGeometryParticle::Cast

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3395 · function

```
TKinematicGeometryParticle<T,d> * Chaos::TKinematicGeometryParticle::Cast(TGeometryParticle<T,d> * Particle)
```

AST · строки 3395–3398

```
3397 Возвращает Particle ? Particle->CastToKinematicParticle() : nullptr
```

<a id="sym-1410646"></a>

## Chaos::TKinematicGeometryParticle::Cast

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3400 · function

```
const TKinematicGeometryParticle<T,d> * Chaos::TKinematicGeometryParticle::Cast(const TGeometryParticle<T,d> * Particle)
```

AST · строки 3400–3403

```
3402 Возвращает Particle ? Particle->CastToKinematicParticle() : nullptr
```

<a id="sym-1410647"></a>

## Chaos::TKinematicGeometryParticle::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3411 · function

```
void Chaos::TKinematicGeometryParticle::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData) const
```

AST · строки 3411–3416

```
3413 Вызывает Base::SyncRemoteDataImp(Manager, DataIdx, RemoteData)
3414 Вызывает MVelocities.SyncRemote(Manager, DataIdx, RemoteData)
3415 Вызывает MKinematicTarget.SyncRemote(Manager, DataIdx, RemoteData)
```

<a id="sym-1410648"></a>

## Chaos::TPBDRigidParticle::TPBDRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3433 · function

```
Chaos::TPBDRigidParticle::TPBDRigidParticle(const FPBDRigidParticleParameters & DynamicParams=FPBDRigidParticleParameters ())
```

AST · строки 3433–3444

```
3434 Инициализирует — : TKinematicGeometryParticle<T, d>(DynamicParams), MWakeEvent(EWakeEventEntry::None)
3436 Записывает в Type значение EParticleType::Rigid
3437 Записывает в MIsland значение INDEX_NONE
3438 Вызывает PBDRigidParticleDefaultConstruct<T, d>(*this, DynamicParams)
3439 Вызывает ClearForces()
3440 Вызывает ClearTorques()
3441 Вызывает SetObjectState(DynamicParams.bStartSleeping ? EObjectStateType::Sleeping : EObjectStateType::Dynamic)
3442 Вызывает ClearEvents()
3443 Вызывает SetInitialized(false)
```

<a id="sym-1410649"></a>

## Chaos::TPBDRigidParticle::CreateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3447 · function

```
TUniquePtr<TPBDRigidParticle<T,d>> Chaos::TPBDRigidParticle::CreateParticle(const FPBDRigidParticleParameters & DynamicParams=FPBDRigidParticleParameters ())
```

AST · строки 3447–3450

```
3449 Возвращает TUniquePtr< TPBDRigidParticle<T, d>>(new TPBDRigidParticle<T, d>(DynamicParams))
```

<a id="sym-1410650"></a>

## Chaos::TPBDRigidParticle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3452 · function

```
void Chaos::TPBDRigidParticle::Serialize(FChaosArchive & Ar)
```

AST · строки 3452–3462

```
3454 Вызывает TKinematicGeometryParticle<T, d>::Serialize(Ar)
3455 Операция — Ar << MDynamics
3457 Операция — Ar << MIsland
3460 Объявляет — bool MToBeRemovedOnFracture_deprecated = false;
3461 Операция — Ar << MToBeRemovedOnFracture_deprecated
```

<a id="sym-1410651"></a>

## Chaos::TPBDRigidParticle::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3466 · function

```
int32 Chaos::TPBDRigidParticle::CollisionGroup() const
```

AST · строки 3466–3466

```
3466 Возвращает MMiscData.Read().CollisionGroup()
```

<a id="sym-1410652"></a>

## Chaos::TPBDRigidParticle::SetCollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3467 · function

```
void Chaos::TPBDRigidParticle::SetCollisionGroup(const int32 InCollisionGroup)
```

AST · строки 3467–3470

```
3469 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[InCollisionGroup](auto& Data){ Data.SetCollisionGroup(InCollisionGroup);})
```

<a id="sym-1410653"></a>

## Chaos::TPBDRigidParticle::SetCollisionGroup::__anon69aa09130a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3469 · function

```
Chaos::TPBDRigidParticle::SetCollisionGroup::__anon69aa09130a02(auto& Data)
```

Лямбда AST · строки 3469–3469

```
3469 Захват лямбды — [InCollisionGroup]
3469 Вызывает Data.SetCollisionGroup(InCollisionGroup)
```

<a id="sym-1410654"></a>

## Chaos::TPBDRigidParticle::GravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3479 · function

```
bool Chaos::TPBDRigidParticle::GravityEnabled() const
```

AST · строки 3479–3479

```
3479 Возвращает MMiscData.Read().GravityEnabled()
```

<a id="sym-1410655"></a>

## Chaos::TPBDRigidParticle::SetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3480 · function

```
void Chaos::TPBDRigidParticle::SetGravityEnabled(const bool bInEnabled)
```

AST · строки 3480–3483

```
3482 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetGravityEnabled(bInEnabled); })
```

<a id="sym-1410656"></a>

## Chaos::TPBDRigidParticle::SetGravityEnabled::__anon69aa09130b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3482 · function

```
Chaos::TPBDRigidParticle::SetGravityEnabled::__anon69aa09130b02(auto& Data)
```

Лямбда AST · строки 3482–3482

```
3482 Захват лямбды — [bInEnabled]
3482 Вызывает Data.SetGravityEnabled(bInEnabled)
```

<a id="sym-1410657"></a>

## Chaos::TPBDRigidParticle::GravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3485 · function

```
int32 Chaos::TPBDRigidParticle::GravityGroupIndex() const
```

AST · строки 3485–3485

```
3485 Возвращает MMiscData.Read().GravityGroupIndex()
```

<a id="sym-1410658"></a>

## Chaos::TPBDRigidParticle::SetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3486 · function

```
void Chaos::TPBDRigidParticle::SetGravityGroupIndex(int32 NewIndex)
```

AST · строки 3486–3489

```
3488 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [NewIndex](auto& Data) { Data.SetGravityGroupIndex(NewIndex); })
```

<a id="sym-1410659"></a>

## Chaos::TPBDRigidParticle::SetGravityGroupIndex::__anon69aa09130c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3488 · function

```
Chaos::TPBDRigidParticle::SetGravityGroupIndex::__anon69aa09130c02(auto& Data)
```

Лямбда AST · строки 3488–3488

```
3488 Захват лямбды — [NewIndex]
3488 Вызывает Data.SetGravityGroupIndex(NewIndex)
```

<a id="sym-1410660"></a>

## Chaos::TPBDRigidParticle::UpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3491 · function

```
bool Chaos::TPBDRigidParticle::UpdateKinematicFromSimulation() const
```

AST · строки 3491–3491

```
3491 Возвращает MMiscData.Read().UpdateKinematicFromSimulation()
```

<a id="sym-1410661"></a>

## Chaos::TPBDRigidParticle::SetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3492 · function

```
void Chaos::TPBDRigidParticle::SetUpdateKinematicFromSimulation(const bool bUpdateKinematicFromSimulation)
```

AST · строки 3492–3495

```
3494 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bUpdateKinematicFromSimulation](auto& Data) { Data.SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation); })
```

<a id="sym-1410662"></a>

## Chaos::TPBDRigidParticle::SetUpdateKinematicFromSimulation::__anon69aa09130d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3494 · function

```
Chaos::TPBDRigidParticle::SetUpdateKinematicFromSimulation::__anon69aa09130d02(auto& Data)
```

Лямбда AST · строки 3494–3494

```
3494 Захват лямбды — [bUpdateKinematicFromSimulation]
3494 Вызывает Data.SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1410663"></a>

## Chaos::TPBDRigidParticle::GyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3497 · function

```
bool Chaos::TPBDRigidParticle::GyroscopicTorqueEnabled() const
```

AST · строки 3497–3497

```
3497 Возвращает MMiscData.Read().GyroscopicTorqueEnabled()
```

<a id="sym-1410664"></a>

## Chaos::TPBDRigidParticle::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3498 · function

```
void Chaos::TPBDRigidParticle::SetGyroscopicTorqueEnabled(const bool bGyroscopicTorqueEnabled)
```

AST · строки 3498–3501

```
3500 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bGyroscopicTorqueEnabled](auto& Data) { Data.SetGyroscopicTorqueEnabled(bGyroscopicTorqueEnabled); })
```

<a id="sym-1410665"></a>

## Chaos::TPBDRigidParticle::SetGyroscopicTorqueEnabled::__anon69aa09130e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3500 · function

```
Chaos::TPBDRigidParticle::SetGyroscopicTorqueEnabled::__anon69aa09130e02(auto& Data)
```

Лямбда AST · строки 3500–3500

```
3500 Захват лямбды — [bGyroscopicTorqueEnabled]
3500 Вызывает Data.SetGyroscopicTorqueEnabled(bGyroscopicTorqueEnabled)
```

<a id="sym-1410666"></a>

## Chaos::TPBDRigidParticle::OneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3503 · function

```
bool Chaos::TPBDRigidParticle::OneWayInteraction() const
```

AST · строки 3503–3503

```
3503 Возвращает MMiscData.Read().OneWayInteraction()
```

<a id="sym-1410667"></a>

## Chaos::TPBDRigidParticle::SetOneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3504 · function

```
void Chaos::TPBDRigidParticle::SetOneWayInteraction(const bool bInEnabled)
```

AST · строки 3504–3507

```
3506 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetOneWayInteraction(bInEnabled); })
```

<a id="sym-1410668"></a>

## Chaos::TPBDRigidParticle::SetOneWayInteraction::__anon69aa09130f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3506 · function

```
Chaos::TPBDRigidParticle::SetOneWayInteraction::__anon69aa09130f02(auto& Data)
```

Лямбда AST · строки 3506–3506

```
3506 Захват лямбды — [bInEnabled]
3506 Вызывает Data.SetOneWayInteraction(bInEnabled)
```

<a id="sym-1410669"></a>

## Chaos::TPBDRigidParticle::AddCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3510 · function

```
void Chaos::TPBDRigidParticle::AddCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

AST · строки 3510–3513

```
3512 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [Flag](auto& Data) { Data.AddCollisionConstraintFlag(Flag); })
```

<a id="sym-1410670"></a>

## Chaos::TPBDRigidParticle::AddCollisionConstraintFlag::__anon69aa09131002

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3512 · function

```
Chaos::TPBDRigidParticle::AddCollisionConstraintFlag::__anon69aa09131002(auto& Data)
```

Лямбда AST · строки 3512–3512

```
3512 Захват лямбды — [Flag]
3512 Вызывает Data.AddCollisionConstraintFlag(Flag)
```

<a id="sym-1410671"></a>

## Chaos::TPBDRigidParticle::RemoveCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3515 · function

```
void Chaos::TPBDRigidParticle::RemoveCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

AST · строки 3515–3518

```
3517 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [Flag](auto& Data) { Data.RemoveCollisionConstraintFlag(Flag); })
```

<a id="sym-1410672"></a>

## Chaos::TPBDRigidParticle::RemoveCollisionConstraintFlag::__anon69aa09131102

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3517 · function

```
Chaos::TPBDRigidParticle::RemoveCollisionConstraintFlag::__anon69aa09131102(auto& Data)
```

Лямбда AST · строки 3517–3517

```
3517 Захват лямбды — [Flag]
3517 Вызывает Data.RemoveCollisionConstraintFlag(Flag)
```

<a id="sym-1410673"></a>

## Chaos::TPBDRigidParticle::CollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3520 · function

```
uint32 Chaos::TPBDRigidParticle::CollisionConstraintFlags() const
```

AST · строки 3520–3520

```
3520 Возвращает MMiscData.Read().CollisionConstraintFlags()
```

<a id="sym-1410674"></a>

## Chaos::TPBDRigidParticle::SetCollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3522 · function

```
void Chaos::TPBDRigidParticle::SetCollisionConstraintFlags(const uint32 Flags)
```

AST · строки 3522–3525

```
3524 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [Flags](auto& Data) { Data.SetCollisionConstraintFlags(Flags); })
```

<a id="sym-1410675"></a>

## Chaos::TPBDRigidParticle::SetCollisionConstraintFlags::__anon69aa09131202

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3524 · function

```
Chaos::TPBDRigidParticle::SetCollisionConstraintFlags::__anon69aa09131202(auto& Data)
```

Лямбда AST · строки 3524–3524

```
3524 Захват лямбды — [Flags]
3524 Вызывает Data.SetCollisionConstraintFlags(Flags)
```

<a id="sym-1410676"></a>

## Chaos::TPBDRigidParticle::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3527 · function

```
bool Chaos::TPBDRigidParticle::CCDEnabled() const
```

AST · строки 3527–3527

```
3527 Возвращает MMiscData.Read().CCDEnabled()
```

<a id="sym-1410677"></a>

## Chaos::TPBDRigidParticle::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3528 · function

```
void Chaos::TPBDRigidParticle::SetCCDEnabled(bool bInEnabled)
```

AST · строки 3528–3531

```
3530 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetCCDEnabled(bInEnabled); })
```

<a id="sym-1410678"></a>

## Chaos::TPBDRigidParticle::SetCCDEnabled::__anon69aa09131302

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3530 · function

```
Chaos::TPBDRigidParticle::SetCCDEnabled::__anon69aa09131302(auto& Data)
```

Лямбда AST · строки 3530–3530

```
3530 Захват лямбды — [bInEnabled]
3530 Вызывает Data.SetCCDEnabled(bInEnabled)
```

<a id="sym-1410679"></a>

## Chaos::TPBDRigidParticle::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3533 · function

```
bool Chaos::TPBDRigidParticle::MACDEnabled() const
```

AST · строки 3533–3533

```
3533 Возвращает MMiscData.Read().MACDEnabled()
```

<a id="sym-1410680"></a>

## Chaos::TPBDRigidParticle::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3534 · function

```
void Chaos::TPBDRigidParticle::SetMACDEnabled(bool bInEnabled)
```

AST · строки 3534–3537

```
3536 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetMACDEnabled(bInEnabled); })
```

<a id="sym-1410681"></a>

## Chaos::TPBDRigidParticle::SetMACDEnabled::__anon69aa09131402

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3536 · function

```
Chaos::TPBDRigidParticle::SetMACDEnabled::__anon69aa09131402(auto& Data)
```

Лямбда AST · строки 3536–3536

```
3536 Захват лямбды — [bInEnabled]
3536 Вызывает Data.SetMACDEnabled(bInEnabled)
```

<a id="sym-1410682"></a>

## Chaos::TPBDRigidParticle::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3539 · function

```
bool Chaos::TPBDRigidParticle::PartialIslandSleepAllowed() const
```

AST · строки 3539–3539

```
3539 Возвращает MMiscData.Read().PartialIslandSleepAllowed()
```

<a id="sym-1410683"></a>

## Chaos::TPBDRigidParticle::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3540 · function

```
void Chaos::TPBDRigidParticle::SetPartialIslandSleepAllowed(bool bInEnabled)
```

AST · строки 3540–3543

```
3542 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetPartialIslandSleepAllowed(bInEnabled); })
```

<a id="sym-1410684"></a>

## Chaos::TPBDRigidParticle::SetPartialIslandSleepAllowed::__anon69aa09131502

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3542 · function

```
Chaos::TPBDRigidParticle::SetPartialIslandSleepAllowed::__anon69aa09131502(auto& Data)
```

Лямбда AST · строки 3542–3542

```
3542 Захват лямбды — [bInEnabled]
3542 Вызывает Data.SetPartialIslandSleepAllowed(bInEnabled)
```

<a id="sym-1410685"></a>

## Chaos::TPBDRigidParticle::IterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3545 · function

```
Private::FIterationSettings Chaos::TPBDRigidParticle::IterationSettings() const
```

AST · строки 3545–3545

```
3545 Возвращает MMiscData.Read().IterationSettings()
```

<a id="sym-1410686"></a>

## Chaos::TPBDRigidParticle::SetIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3547 · function

```
void Chaos::TPBDRigidParticle::SetIterationSettings(const Private::FIterationSettings & SolverIterationSettingsIn)
```

AST · строки 3547–3550

```
3549 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [SolverIterationSettingsIn](auto& Data) { Data.SetIterationSettings(SolverIterationSettingsIn); })
```

<a id="sym-1410687"></a>

## Chaos::TPBDRigidParticle::SetIterationSettings::__anon69aa09131602

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3549 · function

```
Chaos::TPBDRigidParticle::SetIterationSettings::__anon69aa09131602(auto& Data)
```

Лямбда AST · строки 3549–3549

```
3549 Захват лямбды — [SolverIterationSettingsIn]
3549 Вызывает Data.SetIterationSettings(SolverIterationSettingsIn)
```

<a id="sym-1410688"></a>

## Chaos::TPBDRigidParticle::SetPositionSolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3552 · function

```
void Chaos::TPBDRigidParticle::SetPositionSolverIterations(const int32 PositionSolverIterationCount)
```

AST · строки 3552–3555

```
3554 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [PositionSolverIterationCount](auto& Data) { Data.SetPositionSolverIterationCount(PositionSolverIterationCount); })
```

<a id="sym-1410689"></a>

## Chaos::TPBDRigidParticle::SetPositionSolverIterations::__anon69aa09131702

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3554 · function

```
Chaos::TPBDRigidParticle::SetPositionSolverIterations::__anon69aa09131702(auto& Data)
```

Лямбда AST · строки 3554–3554

```
3554 Захват лямбды — [PositionSolverIterationCount]
3554 Вызывает Data.SetPositionSolverIterationCount(PositionSolverIterationCount)
```

<a id="sym-1410690"></a>

## Chaos::TPBDRigidParticle::SetVelocitySolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3557 · function

```
void Chaos::TPBDRigidParticle::SetVelocitySolverIterations(const int32 VelocitySolverIterationCount)
```

AST · строки 3557–3560

```
3559 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [VelocitySolverIterationCount](auto& Data) { Data.SetVelocitySolverIterationCount(VelocitySolverIterationCount); })
```

<a id="sym-1410691"></a>

## Chaos::TPBDRigidParticle::SetVelocitySolverIterations::__anon69aa09131802

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3559 · function

```
Chaos::TPBDRigidParticle::SetVelocitySolverIterations::__anon69aa09131802(auto& Data)
```

Лямбда AST · строки 3559–3559

```
3559 Захват лямбды — [VelocitySolverIterationCount]
3559 Вызывает Data.SetVelocitySolverIterationCount(VelocitySolverIterationCount)
```

<a id="sym-1410692"></a>

## Chaos::TPBDRigidParticle::SetProjectionSolverIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3562 · function

```
void Chaos::TPBDRigidParticle::SetProjectionSolverIterations(const int32 ProjectionSolverIterationCount)
```

AST · строки 3562–3565

```
3564 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [ProjectionSolverIterationCount](auto& Data) { Data.SetProjectionSolverIterationCount(ProjectionSolverIterationCount); })
```

<a id="sym-1410693"></a>

## Chaos::TPBDRigidParticle::SetProjectionSolverIterations::__anon69aa09131902

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3564 · function

```
Chaos::TPBDRigidParticle::SetProjectionSolverIterations::__anon69aa09131902(auto& Data)
```

Лямбда AST · строки 3564–3564

```
3564 Захват лямбды — [ProjectionSolverIterationCount]
3564 Вызывает Data.SetProjectionSolverIterationCount(ProjectionSolverIterationCount)
```

<a id="sym-1410694"></a>

## Chaos::TPBDRigidParticle::InertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3567 · function

```
bool Chaos::TPBDRigidParticle::InertiaConditioningEnabled() const
```

AST · строки 3567–3567

```
3567 Возвращает MMiscData.Read().InertiaConditioningEnabled()
```

<a id="sym-1410695"></a>

## Chaos::TPBDRigidParticle::SetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3568 · function

```
void Chaos::TPBDRigidParticle::SetInertiaConditioningEnabled(bool bInEnabled)
```

AST · строки 3568–3571

```
3570 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInEnabled](auto& Data) { Data.SetInertiaConditioningEnabled(bInEnabled); })
```

<a id="sym-1410696"></a>

## Chaos::TPBDRigidParticle::SetInertiaConditioningEnabled::__anon69aa09131a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3570 · function

```
Chaos::TPBDRigidParticle::SetInertiaConditioningEnabled::__anon69aa09131a02(auto& Data)
```

Лямбда AST · строки 3570–3570

```
3570 Захват лямбды — [bInEnabled]
3570 Вызывает Data.SetInertiaConditioningEnabled(bInEnabled)
```

<a id="sym-1410697"></a>

## Chaos::TPBDRigidParticle::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3573 · function

```
bool Chaos::TPBDRigidParticle::Disabled() const
```

AST · строки 3573–3573

```
3573 Возвращает MMiscData.Read().Disabled()
```

<a id="sym-1410698"></a>

## Chaos::TPBDRigidParticle::SetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3575 · function

```
void Chaos::TPBDRigidParticle::SetDisabled(bool bInDisabled)
```

AST · строки 3575–3578

```
3577 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [bInDisabled](auto& Data) {Data.SetDisabled(bInDisabled); })
```

<a id="sym-1410699"></a>

## Chaos::TPBDRigidParticle::SetDisabled::__anon69aa09131b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3577 · function

```
Chaos::TPBDRigidParticle::SetDisabled::__anon69aa09131b02(auto& Data)
```

Лямбда AST · строки 3577–3577

```
3577 Захват лямбды — [bInDisabled]
3577 Вызывает Data.SetDisabled(bInDisabled)
```

<a id="sym-1410700"></a>

## Chaos::TPBDRigidParticle::IsInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3581 · function

```
bool Chaos::TPBDRigidParticle::IsInitialized() const
```

AST · строки 3581–3581

```
3581 Возвращает MInitialized
```

<a id="sym-1410701"></a>

## Chaos::TPBDRigidParticle::SetInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3582 · function

```
void Chaos::TPBDRigidParticle::SetInitialized(const bool InInitialized)
```

Выполняет присваивание this->MInitialized из InInitialized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3582–3585

```
3584 Записывает в this->MInitialized значение InInitialized
```

<a id="sym-1410702"></a>

## Chaos::TPBDRigidParticle::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3587 · function

```
const TVector<T,d> Chaos::TPBDRigidParticle::Acceleration() const
```

AST · строки 3587–3587

```
3587 Возвращает MDynamics.Read().Acceleration()
```

<a id="sym-1410703"></a>

## Chaos::TPBDRigidParticle::SetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3588 · function

```
void Chaos::TPBDRigidParticle::SetAcceleration(const FVec3 & Acceleration,bool bInvalidate=true)
```

AST · строки 3588–3591

```
3590 Вызывает MDynamics.Modify(bInvalidate, MDirtyFlags, Proxy, [&Acceleration](auto& Data) { Data.SetAcceleration(Acceleration); })
```

<a id="sym-1410704"></a>

## Chaos::TPBDRigidParticle::SetAcceleration::__anon69aa09131c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3590 · function

```
Chaos::TPBDRigidParticle::SetAcceleration::__anon69aa09131c02(auto& Data)
```

Лямбда AST · строки 3590–3590

```
3590 Захват лямбды — [&Acceleration]
3590 Вызывает Data.SetAcceleration(Acceleration)
```

<a id="sym-1410705"></a>

## Chaos::TPBDRigidParticle::AddForce

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3593 · function

```
void Chaos::TPBDRigidParticle::AddForce(const TVector<T,d> & InF,bool bInvalidate=true)
```

AST · строки 3593–3597

```
3595 Объявляет — FReal InvMass = InvM();
3596 Вызывает MDynamics.Modify(bInvalidate,MDirtyFlags,Proxy,[&InF, InvMass](auto& Data){ Data.SetAcceleration(InF * InvMass + Data.Acceleration());})
```

<a id="sym-1410706"></a>

## Chaos::TPBDRigidParticle::AddForce::__anon69aa09131d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3596 · function

```
Chaos::TPBDRigidParticle::AddForce::__anon69aa09131d02(auto& Data)
```

Лямбда AST · строки 3596–3596

```
3596 Захват лямбды — [&InF, InvMass]
3596 Вызывает Data.SetAcceleration(InF * InvMass + Data.Acceleration())
```

<a id="sym-1410707"></a>

## Chaos::TPBDRigidParticle::ClearForces

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3599 · function

```
void Chaos::TPBDRigidParticle::ClearForces(bool bInvalidate=true)
```

AST · строки 3599–3602

```
3601 Вызывает MDynamics.Modify(bInvalidate, MDirtyFlags, Proxy, [](auto& Data) { Data.SetAcceleration(FVec3(0)); })
```

<a id="sym-1410708"></a>

## Chaos::TPBDRigidParticle::ClearForces::__anon69aa09131e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3601 · function

```
Chaos::TPBDRigidParticle::ClearForces::__anon69aa09131e02(auto& Data)
```

Лямбда AST · строки 3601–3601

```
3601 Захват лямбды — []
3601 Вызывает Data.SetAcceleration(FVec3(0))
```

<a id="sym-1410709"></a>

## Chaos::TPBDRigidParticle::ApplyDynamicsWeight

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3604 · function

```
void Chaos::TPBDRigidParticle::ApplyDynamicsWeight(const FReal DynamicsWeight)
```

AST · строки 3604–3614

```
3606 Если (MDynamics.IsDirty(MDirtyFlags))
3608   Вызывает MDynamics.Modify(false, MDirtyFlags, Proxy, [DynamicsWeight](auto& Data) { Data.SetAcceleration(Data.Acceleration() * DynamicsWeight); Data.SetAngularAcceleration(Data.AngularAcceleration() * DynamicsWeight); })
```

<a id="sym-1410710"></a>

## Chaos::TPBDRigidParticle::ApplyDynamicsWeight::__anon69aa09131f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3609 · function

```
Chaos::TPBDRigidParticle::ApplyDynamicsWeight::__anon69aa09131f02(auto& Data)
```

Лямбда AST · строки 3609–3612

```
3608 Захват лямбды — [DynamicsWeight]
3610 Вызывает Data.SetAcceleration(Data.Acceleration() * DynamicsWeight)
3611 Вызывает Data.SetAngularAcceleration(Data.AngularAcceleration() * DynamicsWeight)
```

<a id="sym-1410711"></a>

## Chaos::TPBDRigidParticle::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3616 · function

```
const TVector<T,d> Chaos::TPBDRigidParticle::AngularAcceleration() const
```

AST · строки 3616–3616

```
3616 Возвращает MDynamics.Read().AngularAcceleration()
```

<a id="sym-1410712"></a>

## Chaos::TPBDRigidParticle::SetAngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3617 · function

```
void Chaos::TPBDRigidParticle::SetAngularAcceleration(const TVector<T,d> & InTorque,bool bInvalidate=true)
```

AST · строки 3617–3620

```
3619 Вызывает MDynamics.Modify(bInvalidate, MDirtyFlags, Proxy, [&InTorque](auto& Data) { Data.SetAngularAcceleration(InTorque);})
```

<a id="sym-1410713"></a>

## Chaos::TPBDRigidParticle::SetAngularAcceleration::__anon69aa09132002

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3619 · function

```
Chaos::TPBDRigidParticle::SetAngularAcceleration::__anon69aa09132002(auto& Data)
```

Лямбда AST · строки 3619–3619

```
3619 Захват лямбды — [&InTorque]
3619 Вызывает Data.SetAngularAcceleration(InTorque)
```

<a id="sym-1410714"></a>

## Chaos::TPBDRigidParticle::AddTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3621 · prototype

```
void Chaos::TPBDRigidParticle::AddTorque(const TVector<T,d> & InTorque,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398217)

<a id="sym-1410715"></a>

## Chaos::TPBDRigidParticle::ClearTorques

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3623 · function

```
void Chaos::TPBDRigidParticle::ClearTorques(bool bInvalidate=true)
```

AST · строки 3623–3626

```
3625 Вызывает MDynamics.Modify(bInvalidate, MDirtyFlags, Proxy, [](auto& Data) { Data.SetAngularAcceleration(FVec3(0)); })
```

<a id="sym-1410716"></a>

## Chaos::TPBDRigidParticle::ClearTorques::__anon69aa09132102

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3625 · function

```
Chaos::TPBDRigidParticle::ClearTorques::__anon69aa09132102(auto& Data)
```

Лямбда AST · строки 3625–3625

```
3625 Захват лямбды — []
3625 Вызывает Data.SetAngularAcceleration(FVec3(0))
```

<a id="sym-1410717"></a>

## Chaos::TPBDRigidParticle::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3628 · function

```
const TVector<T,d> Chaos::TPBDRigidParticle::LinearImpulseVelocity() const
```

AST · строки 3628–3628

```
3628 Возвращает MDynamics.Read().LinearImpulseVelocity()
```

<a id="sym-1410718"></a>

## Chaos::TPBDRigidParticle::SetLinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3629 · function

```
void Chaos::TPBDRigidParticle::SetLinearImpulseVelocity(const TVector<T,d> & InLinearImpulseVelocity,bool bInvalidate=true)
```

AST · строки 3629–3632

```
3631 Вызывает MDynamics.Modify(bInvalidate,MDirtyFlags,Proxy,[&InLinearImpulseVelocity](auto& Data){ Data.SetLinearImpulseVelocity(InLinearImpulseVelocity);})
```

<a id="sym-1410719"></a>

## Chaos::TPBDRigidParticle::SetLinearImpulseVelocity::__anon69aa09132202

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3631 · function

```
Chaos::TPBDRigidParticle::SetLinearImpulseVelocity::__anon69aa09132202(auto& Data)
```

Лямбда AST · строки 3631–3631

```
3631 Захват лямбды — [&InLinearImpulseVelocity]
3631 Вызывает Data.SetLinearImpulseVelocity(InLinearImpulseVelocity)
```

<a id="sym-1410720"></a>

## Chaos::TPBDRigidParticle::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3634 · function

```
const TVector<T,d> Chaos::TPBDRigidParticle::AngularImpulseVelocity() const
```

AST · строки 3634–3634

```
3634 Возвращает MDynamics.Read().AngularImpulseVelocity()
```

<a id="sym-1410721"></a>

## Chaos::TPBDRigidParticle::SetAngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3635 · function

```
void Chaos::TPBDRigidParticle::SetAngularImpulseVelocity(const TVector<T,d> & InAngularImpulseVelocity,bool bInvalidate=true)
```

AST · строки 3635–3638

```
3637 Вызывает MDynamics.Modify(bInvalidate,MDirtyFlags,Proxy,[&InAngularImpulseVelocity](auto& Data){ Data.SetAngularImpulseVelocity(InAngularImpulseVelocity);})
```

<a id="sym-1410722"></a>

## Chaos::TPBDRigidParticle::SetAngularImpulseVelocity::__anon69aa09132302

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3637 · function

```
Chaos::TPBDRigidParticle::SetAngularImpulseVelocity::__anon69aa09132302(auto& Data)
```

Лямбда AST · строки 3637–3637

```
3637 Захват лямбды — [&InAngularImpulseVelocity]
3637 Вызывает Data.SetAngularImpulseVelocity(InAngularImpulseVelocity)
```

<a id="sym-1410723"></a>

## Chaos::TPBDRigidParticle::SetDynamics

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3640 · function

```
void Chaos::TPBDRigidParticle::SetDynamics(const FParticleDynamics & InDynamics,bool bInvalidate=true)
```

Передаёт управление MDynamics.Write с аргументами InDynamics,bInvalidate,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3640–3643

```
3642 Вызывает MDynamics.Write(InDynamics,bInvalidate,MDirtyFlags,Proxy)
```

<a id="sym-1410724"></a>

## Chaos::TPBDRigidParticle::ResetSmoothedVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3645 · function

```
void Chaos::TPBDRigidParticle::ResetSmoothedVelocities()
```

AST · строки 3645–3648

```
3646 Пустое тело функции.
```

<a id="sym-1410725"></a>

## Chaos::TPBDRigidParticle::I

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3650 · function

```
const TVec3<FRealSingle> & Chaos::TPBDRigidParticle::I() const
```

Границы Ctags · строки 3650–3650

```
3650 Возвращает MMassProps.Read().I()
```

<a id="sym-1410726"></a>

## Chaos::TPBDRigidParticle::SetI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3651 · function

```
void Chaos::TPBDRigidParticle::SetI(const TVec3<FRealSingle> & InI,bool bInvalidate=true)
```

AST · строки 3651–3654

```
3653 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[&InI](auto& Data){ Data.SetI(InI);})
```

<a id="sym-1410727"></a>

## Chaos::TPBDRigidParticle::SetI::__anon69aa09132402

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3653 · function

```
Chaos::TPBDRigidParticle::SetI::__anon69aa09132402(auto& Data)
```

Лямбда AST · строки 3653–3653

```
3653 Захват лямбды — [&InI]
3653 Вызывает Data.SetI(InI)
```

<a id="sym-1410728"></a>

## Chaos::TPBDRigidParticle::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3656 · function

```
const TVec3<FRealSingle> & Chaos::TPBDRigidParticle::InvI() const
```

Границы Ctags · строки 3656–3656

```
3656 Возвращает MMassProps.Read().InvI()
```

<a id="sym-1410729"></a>

## Chaos::TPBDRigidParticle::SetInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3657 · function

```
void Chaos::TPBDRigidParticle::SetInvI(const TVec3<FRealSingle> & InInvI,bool bInvalidate=true)
```

AST · строки 3657–3660

```
3659 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[&InInvI](auto& Data){ Data.SetInvI(InInvI);})
```

<a id="sym-1410730"></a>

## Chaos::TPBDRigidParticle::SetInvI::__anon69aa09132502

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3659 · function

```
Chaos::TPBDRigidParticle::SetInvI::__anon69aa09132502(auto& Data)
```

Лямбда AST · строки 3659–3659

```
3659 Захват лямбды — [&InInvI]
3659 Вызывает Data.SetInvI(InInvI)
```

<a id="sym-1410731"></a>

## Chaos::TPBDRigidParticle::M

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3662 · function

```
T Chaos::TPBDRigidParticle::M() const
```

AST · строки 3662–3662

```
3662 Возвращает MMassProps.Read().M()
```

<a id="sym-1410732"></a>

## Chaos::TPBDRigidParticle::SetM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3663 · function

```
void Chaos::TPBDRigidParticle::SetM(const T & InM,bool bInvalidate=true)
```

AST · строки 3663–3666

```
3665 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[InM](auto& Data){ Data.SetM(InM);})
```

<a id="sym-1410733"></a>

## Chaos::TPBDRigidParticle::SetM::__anon69aa09132602

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3665 · function

```
Chaos::TPBDRigidParticle::SetM::__anon69aa09132602(auto& Data)
```

Лямбда AST · строки 3665–3665

```
3665 Захват лямбды — [InM]
3665 Вызывает Data.SetM(InM)
```

<a id="sym-1410734"></a>

## Chaos::TPBDRigidParticle::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3668 · function

```
T Chaos::TPBDRigidParticle::InvM() const
```

AST · строки 3668–3668

```
3668 Возвращает MMassProps.Read().InvM()
```

<a id="sym-1410735"></a>

## Chaos::TPBDRigidParticle::SetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3669 · function

```
void Chaos::TPBDRigidParticle::SetInvM(const T & InInvM,bool bInvalidate=true)
```

AST · строки 3669–3672

```
3671 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[InInvM](auto& Data){ Data.SetInvM(InInvM);})
```

<a id="sym-1410736"></a>

## Chaos::TPBDRigidParticle::SetInvM::__anon69aa09132702

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3671 · function

```
Chaos::TPBDRigidParticle::SetInvM::__anon69aa09132702(auto& Data)
```

Лямбда AST · строки 3671–3671

```
3671 Захват лямбды — [InInvM]
3671 Вызывает Data.SetInvM(InInvM)
```

<a id="sym-1410737"></a>

## Chaos::TPBDRigidParticle::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3674 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticle::CenterOfMass() const
```

Границы Ctags · строки 3674–3674

```
3674 Возвращает MMassProps.Read().CenterOfMass()
```

<a id="sym-1410738"></a>

## Chaos::TPBDRigidParticle::SetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3675 · function

```
void Chaos::TPBDRigidParticle::SetCenterOfMass(const TVector<T,d> & InCenterOfMass,bool bInvalidate=true)
```

AST · строки 3675–3678

```
3677 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[&InCenterOfMass](auto& Data){ Data.SetCenterOfMass(InCenterOfMass);})
```

<a id="sym-1410739"></a>

## Chaos::TPBDRigidParticle::SetCenterOfMass::__anon69aa09132802

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3677 · function

```
Chaos::TPBDRigidParticle::SetCenterOfMass::__anon69aa09132802(auto& Data)
```

Лямбда AST · строки 3677–3677

```
3677 Захват лямбды — [&InCenterOfMass]
3677 Вызывает Data.SetCenterOfMass(InCenterOfMass)
```

<a id="sym-1410740"></a>

## Chaos::TPBDRigidParticle::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3680 · function

```
const TRotation<T,d> & Chaos::TPBDRigidParticle::RotationOfMass() const
```

Границы Ctags · строки 3680–3680

```
3680 Возвращает MMassProps.Read().RotationOfMass()
```

<a id="sym-1410741"></a>

## Chaos::TPBDRigidParticle::SetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3681 · function

```
void Chaos::TPBDRigidParticle::SetRotationOfMass(const TRotation<T,d> & InRotationOfMass,bool bInvalidate=true)
```

AST · строки 3681–3684

```
3683 Вызывает MMassProps.Modify(bInvalidate,MDirtyFlags,Proxy,[&InRotationOfMass](auto& Data){ Data.SetRotationOfMass(InRotationOfMass);})
```

<a id="sym-1410742"></a>

## Chaos::TPBDRigidParticle::SetRotationOfMass::__anon69aa09132902

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3683 · function

```
Chaos::TPBDRigidParticle::SetRotationOfMass::__anon69aa09132902(auto& Data)
```

Лямбда AST · строки 3683–3683

```
3683 Захват лямбды — [&InRotationOfMass]
3683 Вызывает Data.SetRotationOfMass(InRotationOfMass)
```

<a id="sym-1410743"></a>

## Chaos::TPBDRigidParticle::SetMassProps

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3686 · function

```
void Chaos::TPBDRigidParticle::SetMassProps(const FParticleMassProps & InProps)
```

Передаёт управление MMassProps.Write с аргументами InProps,true,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3686–3689

```
3688 Вызывает MMassProps.Write(InProps,true,MDirtyFlags,Proxy)
```

<a id="sym-1410744"></a>

## Chaos::TPBDRigidParticle::SetDynamicMisc

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3691 · function

```
void Chaos::TPBDRigidParticle::SetDynamicMisc(const FParticleDynamicMisc & DynamicMisc)
```

Передаёт управление MMiscData.Write с аргументами DynamicMisc,true,MDirtyFlags,Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 3691–3694

```
3693 Вызывает MMiscData.Write(DynamicMisc,true,MDirtyFlags,Proxy)
```

<a id="sym-1410745"></a>

## Chaos::TPBDRigidParticle::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3696 · function

```
T Chaos::TPBDRigidParticle::LinearEtherDrag() const
```

AST · строки 3696–3696

```
3696 Возвращает MMiscData.Read().LinearEtherDrag()
```

<a id="sym-1410746"></a>

## Chaos::TPBDRigidParticle::SetLinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3697 · function

```
void Chaos::TPBDRigidParticle::SetLinearEtherDrag(const T & InLinearEtherDrag)
```

AST · строки 3697–3700

```
3699 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[&InLinearEtherDrag](auto& Data){ Data.SetLinearEtherDrag(InLinearEtherDrag);})
```

<a id="sym-1410747"></a>

## Chaos::TPBDRigidParticle::SetLinearEtherDrag::__anon69aa09132a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3699 · function

```
Chaos::TPBDRigidParticle::SetLinearEtherDrag::__anon69aa09132a02(auto& Data)
```

Лямбда AST · строки 3699–3699

```
3699 Захват лямбды — [&InLinearEtherDrag]
3699 Вызывает Data.SetLinearEtherDrag(InLinearEtherDrag)
```

<a id="sym-1410748"></a>

## Chaos::TPBDRigidParticle::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3702 · function

```
T Chaos::TPBDRigidParticle::AngularEtherDrag() const
```

AST · строки 3702–3702

```
3702 Возвращает MMiscData.Read().AngularEtherDrag()
```

<a id="sym-1410749"></a>

## Chaos::TPBDRigidParticle::SetAngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3703 · function

```
void Chaos::TPBDRigidParticle::SetAngularEtherDrag(const T & InAngularEtherDrag)
```

AST · строки 3703–3706

```
3705 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[&InAngularEtherDrag](auto& Data){ Data.SetAngularEtherDrag(InAngularEtherDrag);})
```

<a id="sym-1410750"></a>

## Chaos::TPBDRigidParticle::SetAngularEtherDrag::__anon69aa09132b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3705 · function

```
Chaos::TPBDRigidParticle::SetAngularEtherDrag::__anon69aa09132b02(auto& Data)
```

Лямбда AST · строки 3705–3705

```
3705 Захват лямбды — [&InAngularEtherDrag]
3705 Вызывает Data.SetAngularEtherDrag(InAngularEtherDrag)
```

<a id="sym-1410751"></a>

## Chaos::TPBDRigidParticle::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3708 · function

```
T Chaos::TPBDRigidParticle::MaxLinearSpeedSq() const
```

AST · строки 3708–3708

```
3708 Возвращает MMiscData.Read().MaxLinearSpeedSq()
```

<a id="sym-1410752"></a>

## Chaos::TPBDRigidParticle::SetMaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3709 · function

```
void Chaos::TPBDRigidParticle::SetMaxLinearSpeedSq(const T & InLinearSpeed)
```

AST · строки 3709–3712

```
3711 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[&InLinearSpeed](auto& Data){ Data.SetMaxLinearSpeedSq(InLinearSpeed);})
```

<a id="sym-1410753"></a>

## Chaos::TPBDRigidParticle::SetMaxLinearSpeedSq::__anon69aa09132c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3711 · function

```
Chaos::TPBDRigidParticle::SetMaxLinearSpeedSq::__anon69aa09132c02(auto& Data)
```

Лямбда AST · строки 3711–3711

```
3711 Захват лямбды — [&InLinearSpeed]
3711 Вызывает Data.SetMaxLinearSpeedSq(InLinearSpeed)
```

<a id="sym-1410754"></a>

## Chaos::TPBDRigidParticle::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3714 · function

```
T Chaos::TPBDRigidParticle::MaxAngularSpeedSq() const
```

AST · строки 3714–3714

```
3714 Возвращает MMiscData.Read().MaxAngularSpeedSq()
```

<a id="sym-1410755"></a>

## Chaos::TPBDRigidParticle::SetMaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3715 · function

```
void Chaos::TPBDRigidParticle::SetMaxAngularSpeedSq(const T & InAngularSpeed)
```

AST · строки 3715–3718

```
3717 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[&InAngularSpeed](auto& Data){ Data.SetMaxAngularSpeedSq(InAngularSpeed);})
```

<a id="sym-1410756"></a>

## Chaos::TPBDRigidParticle::SetMaxAngularSpeedSq::__anon69aa09132d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3717 · function

```
Chaos::TPBDRigidParticle::SetMaxAngularSpeedSq::__anon69aa09132d02(auto& Data)
```

Лямбда AST · строки 3717–3717

```
3717 Захват лямбды — [&InAngularSpeed]
3717 Вызывает Data.SetMaxAngularSpeedSq(InAngularSpeed)
```

<a id="sym-1410757"></a>

## Chaos::TPBDRigidParticle::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3720 · function

```
FRealSingle Chaos::TPBDRigidParticle::InitialOverlapDepenetrationVelocity() const
```

AST · строки 3720–3720

```
3720 Возвращает MMiscData.Read().InitialOverlapDepenetrationVelocity()
```

<a id="sym-1410758"></a>

## Chaos::TPBDRigidParticle::SetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3721 · function

```
void Chaos::TPBDRigidParticle::SetInitialOverlapDepenetrationVelocity(FRealSingle InVel)
```

AST · строки 3721–3724

```
3723 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [InVel](auto& Data) { Data.SetInitialOverlapDepenetrationVelocity(InVel); })
```

<a id="sym-1410759"></a>

## Chaos::TPBDRigidParticle::SetInitialOverlapDepenetrationVelocity::__anon69aa09132e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3723 · function

```
Chaos::TPBDRigidParticle::SetInitialOverlapDepenetrationVelocity::__anon69aa09132e02(auto& Data)
```

Лямбда AST · строки 3723–3723

```
3723 Захват лямбды — [InVel]
3723 Вызывает Data.SetInitialOverlapDepenetrationVelocity(InVel)
```

<a id="sym-1410760"></a>

## Chaos::TPBDRigidParticle::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3726 · function

```
FRealSingle Chaos::TPBDRigidParticle::SleepThresholdMultiplier() const
```

AST · строки 3726–3726

```
3726 Возвращает MMiscData.Read().SleepThresholdMultiplier()
```

<a id="sym-1410761"></a>

## Chaos::TPBDRigidParticle::SetSleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3727 · function

```
void Chaos::TPBDRigidParticle::SetSleepThresholdMultiplier(FRealSingle Multiplier)
```

AST · строки 3727–3730

```
3729 Вызывает MMiscData.Modify(true, MDirtyFlags, Proxy, [Multiplier](auto& Data) { Data.SetSleepThresholdMultiplier(Multiplier); })
```

<a id="sym-1410762"></a>

## Chaos::TPBDRigidParticle::SetSleepThresholdMultiplier::__anon69aa09132f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3729 · function

```
Chaos::TPBDRigidParticle::SetSleepThresholdMultiplier::__anon69aa09132f02(auto& Data)
```

Лямбда AST · строки 3729–3729

```
3729 Захват лямбды — [Multiplier]
3729 Вызывает Data.SetSleepThresholdMultiplier(Multiplier)
```

<a id="sym-1410763"></a>

## Chaos::TPBDRigidParticle::Island

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3732 · function

```
int32 Chaos::TPBDRigidParticle::Island() const
```

AST · строки 3732–3732

```
3732 Возвращает MIsland
```

<a id="sym-1410764"></a>

## Chaos::TPBDRigidParticle::SetIsland

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3734 · function

```
void Chaos::TPBDRigidParticle::SetIsland(const int32 InIsland)
```

Выполняет присваивание this->MIsland из InIsland. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3734–3737

```
3736 Записывает в this->MIsland значение InIsland
```

<a id="sym-1410765"></a>

## Chaos::TPBDRigidParticle::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3739 · function

```
EObjectStateType Chaos::TPBDRigidParticle::ObjectState() const
```

AST · строки 3739–3739

```
3739 Возвращает MMiscData.Read().ObjectState()
```

<a id="sym-1410766"></a>

## Chaos::TPBDRigidParticle::SetObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3740 · function

```
void Chaos::TPBDRigidParticle::SetObjectState(const EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

AST · строки 3740–3771

```
3742 Если (bAllowEvents)
3744   Объявляет — const auto PreState = ObjectState();
3745   Если (PreState == EObjectStateType::Dynamic && InState == EObjectStateType::Sleeping)
3747     Записывает в MWakeEvent значение EWakeEventEntry::Sleep
3749   Иначе
3749     Если (PreState == EObjectStateType::Sleeping && InState == EObjectStateType::Dynamic)
3751       Записывает в MWakeEvent значение EWakeEventEntry::Awake
3755 Если (InState == EObjectStateType::Sleeping)
3759   Вызывает this->SetV(FVec3(0.f), bInvalidate)
3760   Вызывает this->SetW(FVec3(0.f), bInvalidate)
3766   Вызывает MDirtyFlags.MarkClean(ChaosPropertyToFlag(EChaosProperty::Dynamics))
3769 Вызывает MMiscData.Modify(bInvalidate,MDirtyFlags,Proxy,[&InState](auto& Data){ Data.SetObjectState(InState);})
```

<a id="sym-1410767"></a>

## Chaos::TPBDRigidParticle::SetObjectState::__anon69aa09133002

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3769 · function

```
Chaos::TPBDRigidParticle::SetObjectState::__anon69aa09133002(auto& Data)
```

Лямбда AST · строки 3769–3769

```
3769 Захват лямбды — [&InState]
3769 Вызывает Data.SetObjectState(InState)
```

<a id="sym-1410768"></a>

## Chaos::TPBDRigidParticle::SetSleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3773 · function

```
void Chaos::TPBDRigidParticle::SetSleepType(ESleepType SleepType,bool bAllowEvents=false,bool bInvalidate=true)
```

AST · строки 3773–3781

```
3775 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[SleepType](auto& Data){ Data.SetSleepType(SleepType);})
3777 Если (SleepType == ESleepType::NeverSleep && ObjectState() == EObjectStateType::Sleeping)
3779   Вызывает SetObjectState(EObjectStateType::Dynamic, bAllowEvents, bInvalidate)
```

<a id="sym-1410769"></a>

## Chaos::TPBDRigidParticle::SetSleepType::__anon69aa09133102

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3775 · function

```
Chaos::TPBDRigidParticle::SetSleepType::__anon69aa09133102(auto& Data)
```

Лямбда AST · строки 3775–3775

```
3775 Захват лямбды — [SleepType]
3775 Вызывает Data.SetSleepType(SleepType)
```

<a id="sym-1410770"></a>

## Chaos::TPBDRigidParticle::SleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3783 · function

```
ESleepType Chaos::TPBDRigidParticle::SleepType() const
```

AST · строки 3783–3786

```
3785 Возвращает MMiscData.Read().SleepType()
```

<a id="sym-1410771"></a>

## Chaos::TPBDRigidParticle::ClearEvents

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3788 · function

```
void Chaos::TPBDRigidParticle::ClearEvents()
```

Выполняет присваивание MWakeEvent из EWakeEventEntry::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3788–3788

```
3788 Записывает в MWakeEvent значение EWakeEventEntry::None
```

<a id="sym-1410772"></a>

## Chaos::TPBDRigidParticle::GetWakeEvent

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3789 · function

```
EWakeEventEntry Chaos::TPBDRigidParticle::GetWakeEvent()
```

AST · строки 3789–3789

```
3789 Возвращает MWakeEvent
```

<a id="sym-1410773"></a>

## Chaos::TPBDRigidParticle::Cast

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3791 · function

```
TPBDRigidParticle<T,d> * Chaos::TPBDRigidParticle::Cast(TGeometryParticle<T,d> * Particle)
```

AST · строки 3791–3794

```
3793 Возвращает Particle ? Particle->CastToRigidParticle() : nullptr
```

<a id="sym-1410774"></a>

## Chaos::TPBDRigidParticle::Cast

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3796 · function

```
const TPBDRigidParticle<T,d> * Chaos::TPBDRigidParticle::Cast(const TGeometryParticle<T,d> * Particle)
```

AST · строки 3796–3799

```
3798 Возвращает Particle ? Particle->CastToRigidParticle() : nullptr
```

<a id="sym-1410775"></a>

## Chaos::TPBDRigidParticle::ControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3801 · function

```
FRigidParticleControlFlags Chaos::TPBDRigidParticle::ControlFlags() const
```

AST · строки 3801–3804

```
3803 Возвращает MMiscData.Read().ControlFlags()
```

<a id="sym-1410776"></a>

## Chaos::TPBDRigidParticle::SetControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3806 · function

```
void Chaos::TPBDRigidParticle::SetControlFlags(const FRigidParticleControlFlags & Flags)
```

AST · строки 3806–3809

```
3808 Вызывает MMiscData.Modify(true,MDirtyFlags,Proxy,[Flags](auto& Data){ Data.SetControlFlags(Flags);})
```

<a id="sym-1410777"></a>

## Chaos::TPBDRigidParticle::SetControlFlags::__anon69aa09133202

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3808 · function

```
Chaos::TPBDRigidParticle::SetControlFlags::__anon69aa09133202(auto& Data)
```

Лямбда AST · строки 3808–3808

```
3808 Захват лямбды — [Flags]
3808 Вызывает Data.SetControlFlags(Flags)
```

<a id="sym-1410778"></a>

## Chaos::TPBDRigidParticle::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3821 · function

```
void Chaos::TPBDRigidParticle::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData) const
```

AST · строки 3821–3827

```
3823 Вызывает Base::SyncRemoteDataImp(Manager,DataIdx,RemoteData)
3824 Вызывает MMassProps.SyncRemote(Manager,DataIdx,RemoteData)
3825 Вызывает MDynamics.SyncRemote(Manager,DataIdx,RemoteData)
3826 Вызывает MMiscData.SyncRemote(Manager,DataIdx,RemoteData)
```

<a id="sym-1410779"></a>

## Chaos::FPBDGeometryCollectionParticle::FPBDGeometryCollectionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3837 · function

```
Chaos::FPBDGeometryCollectionParticle::FPBDGeometryCollectionParticle(const FPBDRigidParticleParameters & DynamicParams=FPBDRigidParticleParameters ())
```

AST · строки 3837–3841

```
3838 Инициализирует — : FPBDRigidParticle(DynamicParams)
3840 Записывает в Type значение EParticleType::GeometryCollection
```

<a id="sym-1410780"></a>

## Chaos::FPBDGeometryCollectionParticle::CreateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3843 · function

```
TUniquePtr<FPBDGeometryCollectionParticle> Chaos::FPBDGeometryCollectionParticle::CreateParticle(const FPBDRigidParticleParameters & DynamicParams=FPBDRigidParticleParameters ())
```

AST · строки 3843–3846

```
3845 Возвращает TUniquePtr<FPBDGeometryCollectionParticle>(new FPBDGeometryCollectionParticle(DynamicParams))
```

<a id="sym-1410781"></a>

## Chaos::TGeometryParticle::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3854 · function

```
const TKinematicGeometryParticle<T,d> * Chaos::TGeometryParticle::CastToKinematicParticle() const
```

AST · строки 3854–3862

```
3856 Если (Type >= EParticleType::Kinematic)
3858   Возвращает static_cast<const TKinematicGeometryParticle<T, d>*>(this)
3861 Возвращает nullptr
```

<a id="sym-1410782"></a>

## Chaos::TGeometryParticle::CastToKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3865 · function

```
TKinematicGeometryParticle<T,d> * Chaos::TGeometryParticle::CastToKinematicParticle()
```

AST · строки 3865–3873

```
3867 Если (Type >= EParticleType::Kinematic)
3869   Возвращает static_cast<TKinematicGeometryParticle<T, d>*>(this)
3872 Возвращает nullptr
```

<a id="sym-1410783"></a>

## Chaos::TGeometryParticle::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3876 · function

```
TPBDRigidParticle<T,d> * Chaos::TGeometryParticle::CastToRigidParticle()
```

AST · строки 3876–3884

```
3878 Если (Type >= EParticleType::Rigid)
3880   Возвращает static_cast<TPBDRigidParticle<T, d>*>(this)
3883 Возвращает nullptr
```

<a id="sym-1410784"></a>

## Chaos::TGeometryParticle::CastToRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3888 · function

```
const TPBDRigidParticle<T,d> * Chaos::TGeometryParticle::CastToRigidParticle() const
```

AST · строки 3888–3896

```
3890 Если (Type >= EParticleType::Rigid)
3892   Возвращает static_cast<const TPBDRigidParticle<T, d>*>(this)
3895 Возвращает nullptr
```

<a id="sym-1410785"></a>

## Chaos::TGeometryParticle::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3899 · function

```
void Chaos::TGeometryParticle::SetX(const TVector<T,d> & InX,bool bInvalidate)
```

AST · строки 3899–3902

```
3901 Вызывает MXR.Modify(bInvalidate, MDirtyFlags, Proxy, [&InX](auto& Data) { Data.SetX(InX); })
```

<a id="sym-1410786"></a>

## Chaos::TGeometryParticle::SetX::__anon69aa09133302

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3901 · function

```
Chaos::TGeometryParticle::SetX::__anon69aa09133302(auto& Data)
```

Лямбда AST · строки 3901–3901

```
3901 Захват лямбды — [&InX]
3901 Вызывает Data.SetX(InX)
```

<a id="sym-1410787"></a>

## Chaos::TGeometryParticle::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3905 · function

```
void Chaos::TGeometryParticle::SetR(const TRotation<T,d> & InR,bool bInvalidate)
```

AST · строки 3905–3908

```
3907 Вызывает MXR.Modify(bInvalidate, MDirtyFlags, Proxy, [&InR](auto& Data) { Data.SetR(InR); })
```

<a id="sym-1410788"></a>

## Chaos::TGeometryParticle::SetR::__anon69aa09133402

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3907 · function

```
Chaos::TGeometryParticle::SetR::__anon69aa09133402(auto& Data)
```

Лямбда AST · строки 3907–3907

```
3907 Захват лямбды — [&InR]
3907 Вызывает Data.SetR(InR)
```

<a id="sym-1410789"></a>

## Chaos::TGeometryParticle::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3911 · function

```
EObjectStateType Chaos::TGeometryParticle::ObjectState() const
```

AST · строки 3911–3915

```
3913 Объявляет — const TKinematicGeometryParticle<T, d>* Kin = CastToKinematicParticle();
3914 Возвращает Kin ? Kin->ObjectState() : EObjectStateType::Static
```

<a id="sym-1410790"></a>

## Chaos::TKinematicGeometryParticle::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3918 · function

```
EObjectStateType Chaos::TKinematicGeometryParticle::ObjectState() const
```

AST · строки 3918–3922

```
3920 Объявляет — const TPBDRigidParticle<T, d>* Dyn = CastToRigidParticle();
3921 Возвращает Dyn ? Dyn->ObjectState() : EObjectStateType::Kinematic
```

<a id="sym-1410791"></a>

## Chaos::TKinematicGeometryParticle::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3925 · function

```
void Chaos::TKinematicGeometryParticle::SetV(const TVector<T,d> & InV,bool bInvalidate)
```

AST · строки 3925–3928

```
3927 Вызывает MVelocities.Modify(bInvalidate, MDirtyFlags, Proxy, [&InV](auto& Data) { Data.SetV(InV); })
```

<a id="sym-1410792"></a>

## Chaos::TKinematicGeometryParticle::SetV::__anon69aa09133502

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3927 · function

```
Chaos::TKinematicGeometryParticle::SetV::__anon69aa09133502(auto& Data)
```

Лямбда AST · строки 3927–3927

```
3927 Захват лямбды — [&InV]
3927 Вызывает Data.SetV(InV)
```

<a id="sym-1410793"></a>

## Chaos::TKinematicGeometryParticle::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3931 · function

```
void Chaos::TKinematicGeometryParticle::SetW(const TVector<T,d> & InW,bool bInvalidate)
```

AST · строки 3931–3934

```
3933 Вызывает MVelocities.Modify(bInvalidate, MDirtyFlags, Proxy, [&InW](auto& Data) { Data.SetW(InW); })
```

<a id="sym-1410794"></a>

## Chaos::TKinematicGeometryParticle::SetW::__anon69aa09133602

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3933 · function

```
Chaos::TKinematicGeometryParticle::SetW::__anon69aa09133602(auto& Data)
```

Лямбда AST · строки 3933–3933

```
3933 Захват лямбды — [&InW]
3933 Вызывает Data.SetW(InW)
```

<a id="sym-1410795"></a>

## Chaos::TGeometryParticle::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3937 · function

```
TGeometryParticle<T,d> * Chaos::TGeometryParticle::SerializationFactory(FChaosArchive & Ar,TGeometryParticle<T,d> * Serializable)
```

AST · строки 3937–3951

```
3939 Объявляет — int8 ObjectType = Ar.IsLoading() ? 0 : (int8)Serializable->Type;
3940 Операция — Ar << ObjectType
3941 Выбор ветви — switch ((EParticleType)ObjectType)
3943   Ветка EParticleType::Static
3943     Если (Ar.IsLoading())
3943       Возвращает new TGeometryParticle<T, d>()
3943     Выходит из ближайшего цикла или switch — break;
3944   Ветка EParticleType::Kinematic
3944     Если (Ar.IsLoading())
3944       Возвращает new TKinematicGeometryParticle<T, d>()
3944     Выходит из ближайшего цикла или switch — break;
3945   Ветка EParticleType::Rigid
3945     Если (Ar.IsLoading())
3945       Возвращает new TPBDRigidParticle<T, d>()
3945     Выходит из ближайшего цикла или switch — break;
3946   Ветка EParticleType::GeometryCollection
3946     Если (Ar.IsLoading())
3946       Возвращает new TPBDGeometryCollectionParticle<T, d>()
3946     Выходит из ближайшего цикла или switch — break;
3947   Ветка default
3948     Вызывает check(false)
3950 Возвращает nullptr
```

<a id="sym-1410796"></a>

## Chaos::Chaos::TGeometryParticle::MarkDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3954 · prototype

```
void Chaos::Chaos::TGeometryParticle::MarkDirty(const EChaosPropertyFlags DirtyBits,bool bInvalidate)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398218)

<a id="sym-1410797"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3956 · function

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(FGeometryParticleHandle * InHandle)
```

Границы Ctags · строки 3956–3967

```
3962 Вызывает ensure(CachedUniqueIdx.IsValid())
3963 Если (InHandle)
3965   Вызывает UpdatePrePreFilter(*InHandle)
```

<a id="sym-1410798"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3969 · function

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(FGeometryParticle * InGeometryParticle,bool bUsePrefiltering)
```

Границы Ctags · строки 3969–3984

```
3975 Если (InGeometryParticle)
3977   Вызывает ensure(CachedUniqueIdx.IsValid())
3978   Вызывает ensure(Chaos::CVars::bEnableAsyncInitBody || IsInGameThread())
3979   Если (bUsePrefiltering)
3981     Вызывает UpdatePrePreFilter(*InGeometryParticle)
```

<a id="sym-1410799"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3987 · function

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(TGeometryParticleHandleImp<FReal,3,bPersistent> & InHandle)
```

Границы Ctags · строки 3987–3995

```
3993 Вызывает ensure(CachedUniqueIdx.IsValid())
3994 Вызывает UpdatePrePreFilter(InHandle)
```

<a id="sym-1410800"></a>

## Chaos::FAccelerationStructureHandle::ComputeParticleQueryFilterDataFromShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 3998 · function

```
void Chaos::FAccelerationStructureHandle::ComputeParticleQueryFilterDataFromShapes(const TParticle & Particle,FCollisionFilterData & OutQueryFilterData)
```

AST с фрагментами · строки 3998–4015

```
4000 Объявляет — const auto& Shapes = Particle.ShapesArray();
4001 Перебор — for (const auto& Shape : Shapes)
4004   Если (Shape->GetQueryEnabled())
4006     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FCollisionFilterData
4007     Записывает в & ShapeQueryData значение Shape->GetQueryData()
4008     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutQueryFilterData.Word0 |= ShapeQueryData.Word0;
4010     Обновляет OutQueryFilterData.Word1 операцией |= с ShapeQueryData.Word1
4011     Обновляет OutQueryFilterData.Word2 операцией |= с ShapeQueryData.Word2
4012     Обновляет OutQueryFilterData.Word3 операцией |= с ShapeQueryData.Word3
```

<a id="sym-1410801"></a>

## Chaos::FAccelerationStructureHandle::ComputeFilterDataFromShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4018 · function

```
void Chaos::FAccelerationStructureHandle::ComputeFilterDataFromShapes(const TParticle & Particle,Chaos::Filter::FShapeUnionFilterData & OutFilter)
```

AST · строки 4018–4028

```
4020 Объявляет — const FShapesArray& Shapes = Particle.ShapesArray();
4021 Записывает в OutFilter значение Chaos::Filter::FShapeUnionFilterData()
4022 Перебор — for (const auto& Shape : Shapes)
4024   Объявляет — const bool bSimEnabled = Shape->GetSimEnabled() || Shape->GetIsProbe();
4025   Объявляет — const bool bQueryEnabled = Shape->GetQueryEnabled();
4026   Вызывает OutFilter.Combine(Shape->GetShapeFilterData(), bQueryEnabled, bSimEnabled)
```

<a id="sym-1410802"></a>

## Chaos::FAccelerationStructureHandle::UpdatePrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4031 · function

```
void Chaos::FAccelerationStructureHandle::UpdatePrePreFilter(const TParticle & Particle)
```

AST · строки 4031–4035

```
4033 Вызывает ComputeFilterDataFromShapes(Particle, UnionFilter)
4034 Записывает в bCanPrePreFilter значение true
```

<a id="sym-1410803"></a>

## Chaos::FAccelerationStructureHandle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4038 · function

```
void Chaos::FAccelerationStructureHandle::Serialize(FChaosArchive & Ar)
```

AST · строки 4038–4066

```
4040 Операция — Ar << AsAlwaysSerializable(ExternalGeometryParticle)
4041 Операция — Ar << AsAlwaysSerializable(GeometryParticleHandle)
4043 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
4044 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::SerializeHashResult && Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::UniquePayloadIdx)
4046   Объявляет — uint32 DummyHash;
4047   Операция — Ar << DummyHash
4050 Если (GeometryParticleHandle)
4052   Записывает в CachedUniqueIdx значение GeometryParticleHandle->UniqueIdx()
4054 Иначе
4054   Если (ExternalGeometryParticle)
4056     Записывает в CachedUniqueIdx значение ExternalGeometryParticle->UniqueIdx()
4059 Если (GeometryParticleHandle && ExternalGeometryParticle)
4061   Вызывает ensure(GeometryParticleHandle->UniqueIdx() == ExternalGeometryParticle->UniqueIdx())
4064 Вызывает ensure(!GeometryParticleHandle || CachedUniqueIdx.IsValid())
4065 Вызывает ensure(!ExternalGeometryParticle || CachedUniqueIdx.IsValid())
```

<a id="sym-1410804"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4068 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FAccelerationStructureHandle & AccelerationHandle)
```

Границы Ctags · строки 4068–4072

```
4070 Вызывает AccelerationHandle.Serialize(Ar)
4071 Возвращает Ar
```

<a id="sym-1410805"></a>

## Chaos::FAccelerationStructureHandle::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4075 · function

```
void Chaos::FAccelerationStructureHandle::DebugDraw(const bool bExternal,const bool bHit) const
```

AST · строки 4075–4086

```
4077 Если (ExternalGeometryParticle && bExternal)
4079   Вызывает DebugDraw::DrawParticleShapes(FRigidTransform3(), ExternalGeometryParticle, bHit ? FColor::Red : FColor::Green)
4082 Если (GeometryParticleHandle && !bExternal)
4084   Вызывает DebugDraw::DrawParticleShapes(FRigidTransform3(), GeometryParticleHandle, bHit ? FColor(200, 100, 100) : FColor(100, 200, 100))
```

<a id="sym-1410806"></a>

## Chaos::SetObjectStateHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4089 · function

```
void Chaos::SetObjectStateHelper(IPhysicsProxyBase & Proxy,FPBDRigidParticle & Rigid,EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

Передаёт управление Rigid.SetObjectState с аргументами InState, bAllowEvents, bInvalidate. Сам вызов записан как отдельная инструкция.

AST · строки 4089–4092

```
4091 Вызывает Rigid.SetObjectState(InState, bAllowEvents, bInvalidate)
```

<a id="sym-1410807"></a>

## Chaos::SetObjectStateHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 4094 · prototype

```
void Chaos::SetObjectStateHelper(IPhysicsProxyBase & Proxy,FPBDRigidParticleHandle & Rigid,EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398198)

<a id="sym-1410808"></a>

## Chaos::ParticleViewParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 43 · prototype

```
void Chaos::ParticleViewParallelForImp(const TParticleView & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410905)

<a id="sym-1410809"></a>

## Chaos::HandleViewParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 46 · prototype

```
void Chaos::HandleViewParallelForImp(const THandleView & HandleView,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410909)

<a id="sym-1410810"></a>

## Chaos::ParticlesParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 49 · function

```
void Chaos::ParticlesParallelForImp(const TConstHandleView<TSOA> & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

Передаёт управление Chaos::HandleViewParallelForImp с аргументами Particles, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Chaos::HandleViewParallelForImp(Particles, ContextCreator, Func)
```

<a id="sym-1410811"></a>

## Chaos::ParticlesParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 55 · function

```
void Chaos::ParticlesParallelForImp(const THandleView<TSOA> & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

Передаёт управление Chaos::HandleViewParallelForImp с аргументами Particles, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Chaos::HandleViewParallelForImp(Particles, ContextCreator, Func)
```

<a id="sym-1410812"></a>

## Chaos::ParticlesParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 61 · function

```
void Chaos::ParticlesParallelForImp(const TConstParticleView<TSOA> & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

Передаёт управление Chaos::ParticleViewParallelForImp с аргументами Particles, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Chaos::ParticleViewParallelForImp(Particles, ContextCreator, Func)
```

<a id="sym-1410813"></a>

## Chaos::ParticlesParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 67 · function

```
void Chaos::ParticlesParallelForImp(const TParticleView<TSOA> & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

Передаёт управление Chaos::ParticleViewParallelForImp с аргументами Particles, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Chaos::ParticleViewParallelForImp(Particles, ContextCreator, Func)
```

<a id="sym-1410814"></a>

## Chaos::ParticlesParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 73 · function

```
void Chaos::ParticlesParallelForImp(const TArray<TParticle> & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

AST · строки 73–82

```
77 Объявляет — const int32 Num = Particles.Num();
78 Вызывает PhysicsParallelFor(Num, [&Func, &Particles](const int32 Index) { Func(Particles[Index], Index); })
```

<a id="sym-1410815"></a>

## Chaos::ParticlesParallelForImp::__anonf480ead10102

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 79 · function

```
Chaos::ParticlesParallelForImp::__anonf480ead10102(const int32 Index)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&Func, &Particles]
80 Вызывает Func(Particles[Index], Index)
```

<a id="sym-1410816"></a>

## Chaos::ParticlesSequentialFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 86 · function

```
void Chaos::ParticlesSequentialFor(const TView & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

AST · строки 86–96

```
88 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesSequentialFor)
90 Объявляет — const int32 ContextIndex = ContextCreator(0, 1);
91 Объявляет — int32 Index = 0;
92 Перебор — for (auto& Particle : Particles)
94   Вызывает Func(Particle, Index++, ContextIndex)
```

<a id="sym-1410817"></a>

## Chaos::ParticlesParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 99 · function

```
void Chaos::ParticlesParallelFor(const TView & Particles,const ContextCreatorType & ContextCreator,const Lambda & Func,bool bForceSingleThreaded=false)
```

AST · строки 99–111

```
101 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesParallelFor)
103 Если (!bForceSingleThreaded && !bDisableParticleParallelFor)
105   Вызывает Chaos::ParticlesParallelForImp(Particles, ContextCreator, Func)
107 Иначе
109   Вызывает Chaos::ParticlesSequentialFor(Particles, ContextCreator, Func)
```

<a id="sym-1410818"></a>

## Chaos::TConstHandleIterator::TConstHandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 119 · function

```
Chaos::TConstHandleIterator::TConstHandleIterator()
```

AST · строки 119–123

```
120 Инициализирует — : Handles(nullptr) , CurIdx(0)
122 Пустое тело функции.
```

<a id="sym-1410819"></a>

## Chaos::TConstHandleIterator::TConstHandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 125 · function

```
Chaos::TConstHandleIterator::TConstHandleIterator(const TArray<THandle * > & InHandles)
```

AST с фрагментами · строки 125–133

```
126 Инициализирует — : Handles(&InHandles) , CurIdx(0)
129 Цикл с условием — while(CurrentIsLightWeightDisabled())
131   Фрагмент с неоднозначным синтаксисом — operator++()
131   Операция — ;
```

<a id="sym-1410820"></a>

## Chaos::TConstHandleIterator::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 135 · function

```
Chaos::TConstHandleIterator::operator bool() const
```

Границы Ctags · строки 135–135

```
135 Возвращает Handles && CurIdx < Handles->Num()
```

<a id="sym-1410821"></a>

## Chaos::TConstHandleIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 136 · function

```
TConstHandleIterator<TSOA> & Chaos::TConstHandleIterator::operator ++()
```

Границы Ctags · строки 136–145

```
138 Объявляет — bool bFindNextHandle = true;
139 Цикл с условием — while(bFindNextHandle)
141   Операция — ++CurIdx
142   Записывает в bFindNextHandle значение CurrentIsLightWeightDisabled()
144 Возвращает *this
```

<a id="sym-1410822"></a>

## Chaos::TConstHandleIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 147 · function

```
const THandle & Chaos::TConstHandleIterator::operator *() const
```

Границы Ctags · строки 147–150

```
149 Возвращает static_cast<const THandle&>(*(*Handles)[CurIdx])
```

<a id="sym-1410823"></a>

## Chaos::TConstHandleIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 152 · function

```
const THandle * Chaos::TConstHandleIterator::operator ->() const
```

AST · строки 152–155

```
154 Возвращает static_cast<const THandle*>((*Handles)[CurIdx])
```

<a id="sym-1410824"></a>

## Chaos::TConstHandleIterator::ComputeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 157 · function

```
int32 Chaos::TConstHandleIterator::ComputeSize() const
```

Возвращает результат Handles->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Handles->Num()
```

<a id="sym-1410825"></a>

## Chaos::TConstHandleIterator::CurrentIsLightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 169 · function

```
bool Chaos::TConstHandleIterator::CurrentIsLightWeightDisabled() const
```

AST с фрагментами · строки 169–172

```
171 Возвращает operator bool() && operator*().LightWeightDisabled()
```

<a id="sym-1410826"></a>

## Chaos::THandleIterator::THandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 184 · function

```
Chaos::THandleIterator::THandleIterator()
```

AST · строки 184–187

```
185 Инициализирует — : Base()
186 Пустое тело функции.
```

<a id="sym-1410827"></a>

## Chaos::THandleIterator::THandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 189 · function

```
Chaos::THandleIterator::THandleIterator(const TArray<THandle * > & InHandles)
```

AST · строки 189–192

```
190 Инициализирует — : Base(InHandles)
191 Пустое тело функции.
```

<a id="sym-1410828"></a>

## Chaos::THandleIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 194 · function

```
THandle & Chaos::THandleIterator::operator *() const
```

Границы Ctags · строки 194–197

```
196 Возвращает static_cast<THandle&>(*(*Handles)[CurIdx])
```

<a id="sym-1410829"></a>

## Chaos::THandleIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 199 · function

```
THandle * Chaos::THandleIterator::operator ->() const
```

AST · строки 199–202

```
201 Возвращает static_cast<THandle*>((*Handles)[CurIdx])
```

<a id="sym-1410830"></a>

## Chaos::MakeConstHandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 209 · function

```
TConstHandleIterator<typename THandle::TSOAType> Chaos::MakeConstHandleIterator(const TArray<THandle * > & Handles)
```

AST · строки 209–212

```
211 Возвращает TConstHandleIterator<typename THandle::TSOAType>(Handles)
```

<a id="sym-1410831"></a>

## Chaos::MakeHandleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 215 · function

```
THandleIterator<typename THandle::TSOAType> Chaos::MakeHandleIterator(const TArray<THandle * > & Handles)
```

AST · строки 215–218

```
217 Возвращает THandleIterator<typename THandle::TSOAType>(Handles)
```

<a id="sym-1410832"></a>

## Chaos::TConstHandleView::TConstHandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 225 · function

```
Chaos::TConstHandleView::TConstHandleView()
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-1410833"></a>

## Chaos::TConstHandleView::TConstHandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 229 · function

```
Chaos::TConstHandleView::TConstHandleView(const TArray<THandle * > & InHandles)
```

AST · строки 229–232

```
230 Инициализирует — : Handles(InHandles)
231 Пустое тело функции.
```

<a id="sym-1410834"></a>

## Chaos::TConstHandleView::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 234 · function

```
int32 Chaos::TConstHandleView::Num() const
```

Возвращает результат Handles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Handles.Num()
```

<a id="sym-1410835"></a>

## Chaos::TConstHandleView::Begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 239 · function

```
TConstHandleIterator<TSOA> Chaos::TConstHandleView::Begin() const
```

Возвращает результат MakeConstHandleIterator с аргументами Handles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает MakeConstHandleIterator(Handles)
```

<a id="sym-1410836"></a>

## Chaos::TConstHandleView::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 240 · function

```
TConstHandleIterator<TSOA> Chaos::TConstHandleView::begin() const
```

Возвращает результат Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Begin()
```

<a id="sym-1410837"></a>

## Chaos::TConstHandleView::End

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 242 · function

```
TConstHandleIterator<TSOA> Chaos::TConstHandleView::End() const
```

AST · строки 242–242

```
242 Возвращает TConstHandleIterator<TSOA>()
```

<a id="sym-1410838"></a>

## Chaos::TConstHandleView::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 243 · function

```
TConstHandleIterator<TSOA> Chaos::TConstHandleView::end() const
```

Возвращает результат End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает End()
```

<a id="sym-1410839"></a>

## Chaos::TConstHandleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 249 · function

```
void Chaos::TConstHandleView::ParallelFor(const ContextCreatorType & ContextCreator,const Lambda & Func) const
```

Передаёт управление ParticlesParallelFor с аргументами *this, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает ParticlesParallelFor(*this, ContextCreator, Func)
```

<a id="sym-1410840"></a>

## Chaos::TConstHandleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 255 · function

```
void Chaos::TConstHandleView::ParallelFor(const Lambda & Func) const
```

AST · строки 255–261

```
258 Объявляет — auto EmptyContextCreator = [](int32 WorkerIndex, int32 NumWorkers) -> int32 { return WorkerIndex; };
259 Объявляет — auto ContextFunc = [&Func](auto& Particle, int32 Index, int32 WorkerIndex) { return Func(Particle, Index); };
260 Вызывает ParticlesParallelFor(*this, EmptyContextCreator, ContextFunc)
```

<a id="sym-1410841"></a>

## Chaos::TConstHandleView::ParallelFor::__anonf480ead10202

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 258 · function

```
int32 Chaos::TConstHandleView::ParallelFor::__anonf480ead10202(int32 WorkerIndex, int32 NumWorkers)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Возвращает WorkerIndex
```

<a id="sym-1410842"></a>

## Chaos::TConstHandleView::ParallelFor::__anonf480ead10302

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 259 · function

```
Chaos::TConstHandleView::ParallelFor::__anonf480ead10302(auto& Particle, int32 Index, int32 WorkerIndex)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [&Func]
259 Возвращает Func(Particle, Index)
```

<a id="sym-1410843"></a>

## Chaos::THandleView::THandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 277 · function

```
Chaos::THandleView::THandleView()
```

AST · строки 277–280

```
278 Инициализирует — : Base()
279 Пустое тело функции.
```

<a id="sym-1410844"></a>

## Chaos::THandleView::THandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 282 · function

```
Chaos::THandleView::THandleView(const TArray<THandle * > & InHandles)
```

AST · строки 282–285

```
283 Инициализирует — : Base(InHandles)
284 Пустое тело функции.
```

<a id="sym-1410845"></a>

## Chaos::THandleView::Begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 287 · function

```
THandleIterator<TSOA> Chaos::THandleView::Begin() const
```

Возвращает результат MakeHandleIterator с аргументами Handles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает MakeHandleIterator(Handles)
```

<a id="sym-1410846"></a>

## Chaos::THandleView::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 288 · function

```
THandleIterator<TSOA> Chaos::THandleView::begin() const
```

Возвращает результат Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает Begin()
```

<a id="sym-1410847"></a>

## Chaos::THandleView::End

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 290 · function

```
THandleIterator<TSOA> Chaos::THandleView::End() const
```

AST · строки 290–290

```
290 Возвращает THandleIterator<TSOA>()
```

<a id="sym-1410848"></a>

## Chaos::THandleView::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 291 · function

```
THandleIterator<TSOA> Chaos::THandleView::end() const
```

Возвращает результат End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает End()
```

<a id="sym-1410849"></a>

## Chaos::THandleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 294 · function

```
void Chaos::THandleView::ParallelFor(const ContextCreatorType & ContextCreator,const Lambda & Func) const
```

Передаёт управление ParticlesParallelFor с аргументами *this, ContextCreator, Func. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает ParticlesParallelFor(*this, ContextCreator, Func)
```

<a id="sym-1410850"></a>

## Chaos::THandleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 300 · function

```
void Chaos::THandleView::ParallelFor(const Lambda & Func) const
```

AST · строки 300–306

```
303 Объявляет — auto EmptyContextCreator = [](int32 WorkerIndex, int32 NumWorkers) -> int32 { return WorkerIndex; };
304 Объявляет — auto ContextFunc = [&Func](auto& Particle, int32 Index, int32 WorkerIndex) { return Func(Particle, Index); };
305 Вызывает ParticlesParallelFor(*this, EmptyContextCreator, ContextFunc)
```

<a id="sym-1410851"></a>

## Chaos::THandleView::ParallelFor::__anonf480ead10402

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 303 · function

```
int32 Chaos::THandleView::ParallelFor::__anonf480ead10402(int32 WorkerIndex, int32 NumWorkers)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — []
303 Возвращает WorkerIndex
```

<a id="sym-1410852"></a>

## Chaos::THandleView::ParallelFor::__anonf480ead10502

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 304 · function

```
Chaos::THandleView::ParallelFor::__anonf480ead10502(auto& Particle, int32 Index, int32 WorkerIndex)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [&Func]
304 Возвращает Func(Particle, Index)
```

<a id="sym-1410853"></a>

## Chaos::MakeConstHandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 310 · function

```
TConstHandleView<typename THandle::TSOAType> Chaos::MakeConstHandleView(const TArray<THandle * > & Handles)
```

AST · строки 310–313

```
312 Возвращает TConstHandleView<typename THandle::TSOAType>(Handles)
```

<a id="sym-1410854"></a>

## Chaos::MakeHandleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 316 · function

```
THandleView<typename THandle::TSOAType> Chaos::MakeHandleView(const TArray<THandle * > & Handles)
```

AST · строки 316–319

```
318 Возвращает THandleView<typename THandle::TSOAType>(Handles)
```

<a id="sym-1410855"></a>

## Chaos::TSOAView::TSOAView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 326 · function

```
Chaos::TSOAView::TSOAView()
```

AST · строки 326–329

```
327 Инициализирует — : SOA(nullptr) , HandlesArray(nullptr)
329 Пустое тело функции.
```

<a id="sym-1410856"></a>

## Chaos::TSOAView::TSOAView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 331 · function

```
Chaos::TSOAView::TSOAView(TSOA * InSOA)
```

AST · строки 331–334

```
332 Инициализирует — : SOA(InSOA) , HandlesArray(nullptr)
334 Пустое тело функции.
```

<a id="sym-1410857"></a>

## Chaos::TSOAView::TSOAView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 337 · function

```
Chaos::TSOAView::TSOAView(TArray<TDerivedHandle * > * Handles)
```

AST · строки 337–346

```
338 Инициализирует — : SOA(nullptr)
340 Операция — static_assert(TIsDerivedFrom< TDerivedHandle, THandle >::IsDerived, "Trying to create a derived view on a base type");
345 Записывает в HandlesArray значение reinterpret_cast<TArray<THandle*>*>(Handles)
```

<a id="sym-1410858"></a>

## Chaos::TSOAView::Size

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 351 · function

```
int32 Chaos::TSOAView::Size() const
```

AST · строки 351–354

```
353 Возвращает HandlesArray ? HandlesArray->Num() : SOA->Size()
```

<a id="sym-1410859"></a>

## Chaos::TConstParticleIterator::TConstParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 365 · function

```
Chaos::TConstParticleIterator::TConstParticleIterator()
```

Передаёт управление MoveToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает MoveToEnd()
```

<a id="sym-1410860"></a>

## Chaos::TConstParticleIterator::TConstParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 370 · function

```
Chaos::TConstParticleIterator::TConstParticleIterator(const TArray<TSOAView<TSOA>> & InSOAViews)
```

AST с фрагментами · строки 370–383

```
371 Инициализирует — : SOAViews(&InSOAViews) , CurHandlesArray(nullptr) , SOAIdx(0) #if PARTICLE_ITERATOR_RANGED_FOR_CHECK , DirtyValidationCount(INDEX_NONE)
378 Вызывает SeekNonEmptySOA()
379 Цикл с условием — while(CurrentIsLightWeightDisabled())
381   Фрагмент с неоднозначным синтаксисом — operator++()
381   Операция — ;
```

<a id="sym-1410861"></a>

## Chaos::TConstParticleIterator::TConstParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 385 · prototype

```
Chaos::TConstParticleIterator::TConstParticleIterator(const TConstParticleIterator & Rhs)
```

Явное объявление · строки 385–385

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410862"></a>

## Chaos::TConstParticleIterator::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 387 · function

```
Chaos::TConstParticleIterator::operator bool() const
```

Результат определяет оператор != для левого операнда TransientHandle.GeometryParticles и правого операнда nullptr.

Границы Ctags · строки 387–387

```
387 Возвращает TransientHandle.GeometryParticles != nullptr
```

<a id="sym-1410863"></a>

## Chaos::TConstParticleIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 392 · function

```
TConstParticleIterator<TSOA> & Chaos::TConstParticleIterator::operator ++()
```

Границы Ctags · строки 392–429

```
394 Вызывает RangedForValidation()
395 Объявляет — bool bFindNextEnabledParticle = true;
396 Цикл с условием — while (bFindNextEnabledParticle)
398   Если (CurHandlesArray == nullptr)
401     Операция — ++TransientHandle.ParticleIdx
402     Если (TransientHandle.ParticleIdx >= static_cast<int32>(CurSOASize))
404       Вызывает IncSOAIdx()
407   Иначе
409     Операция — ++CurHandleIdx
410     Если (CurHandleIdx < CurHandlesArray->Num())
415       Объявляет — THandle* HandlePtr = (*CurHandlesArray)[CurHandleIdx];
416       Объявляет — THandleBase Handle(HandlePtr->GeometryParticles, HandlePtr->ParticleIdx);
417       Записывает в TransientHandle значение static_cast<TTransientHandle&>(Handle)
419     Иначе
421       Вызывает IncSOAIdx()
425   Записывает в bFindNextEnabledParticle значение CurrentIsLightWeightDisabled()
428 Возвращает *this
```

<a id="sym-1410864"></a>

## Chaos::TConstParticleIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 431 · function

```
const TTransientHandle & Chaos::TConstParticleIterator::operator *() const
```

Границы Ctags · строки 431–435

```
433 Вызывает RangedForValidation()
434 Возвращает static_cast<const TTransientHandle&>(TransientHandle)
```

<a id="sym-1410865"></a>

## Chaos::TConstParticleIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 437 · function

```
const TTransientHandle * Chaos::TConstParticleIterator::operator ->() const
```

AST · строки 437–441

```
439 Вызывает RangedForValidation()
440 Возвращает static_cast<const TTransientHandle*>(&TransientHandle)
```

<a id="sym-1410866"></a>

## Chaos::TConstParticleIterator::CurrentIsLightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 445 · function

```
bool Chaos::TConstParticleIterator::CurrentIsLightWeightDisabled() const
```

AST с фрагментами · строки 445–448

```
447 Возвращает operator bool() && (operator*()).LightWeightDisabled()
```

<a id="sym-1410867"></a>

## Chaos::TConstParticleIterator::MoveToEnd

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 450 · function

```
void Chaos::TConstParticleIterator::MoveToEnd()
```

AST · строки 450–457

```
452 Записывает в SOAIdx значение 0
453 Записывает в CurSOASize значение 0
454 Записывает в CurHandleIdx значение 0
455 Записывает в TransientHandle значение THandleBase()
456 Записывает в CurHandlesArray значение nullptr
```

<a id="sym-1410868"></a>

## Chaos::TConstParticleIterator::SeekNonEmptySOA

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 459 · function

```
void Chaos::TConstParticleIterator::SeekNonEmptySOA()
```

AST · строки 459–478

```
461 Цикл с условием — while (SOAIdx < SOAViews->Num() && ((*SOAViews)[SOAIdx].Size() == 0))
463   Операция — ++SOAIdx
465 Записывает в CurHandleIdx значение 0
466 Если (SOAIdx < SOAViews->Num())
468   Записывает в CurHandlesArray значение (*SOAViews)[SOAIdx].HandlesArray
469   Записывает в TransientHandle значение CurHandlesArray ? THandleBase((*CurHandlesArray)[0]->GeometryParticles, (*CurHandlesArray)[0]->ParticleIdx) : THandleBase((*SOAViews)[SOAIdx].SOA, 0)
470   Записывает в CurSOASize значение TransientHandle.GeometryParticles->Size()
472 Иначе
474   Вызывает MoveToEnd()
476 Вызывает SyncDirtyValidationCount()
477 Вызывает RangedForValidation()
```

<a id="sym-1410869"></a>

## Chaos::TConstParticleIterator::RangedForValidation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 487 · function

```
void Chaos::TConstParticleIterator::RangedForValidation() const
```

AST · строки 487–500

```
489 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
490   Если (CurHandlesArray)
492     Вызывает check(DirtyValidationCount == CurHandlesArray->Num())
494   Иначе
494     Если (TransientHandle.GeometryParticles)
496       Вызывает check(DirtyValidationCount != INDEX_NONE)
497       Вызывает check(TransientHandle.GeometryParticles->DirtyValidationCount() == DirtyValidationCount && TEXT("Iterating over particles while modifying the underlying SOA. Consider delaying any operations that require a Handle*"))
```

<a id="sym-1410870"></a>

## Chaos::TConstParticleIterator::IncSOAIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 502 · function

```
void Chaos::TConstParticleIterator::IncSOAIdx()
```

AST · строки 502–506

```
504 Операция — ++SOAIdx
505 Вызывает SeekNonEmptySOA()
```

<a id="sym-1410871"></a>

## Chaos::TConstParticleIterator::SyncDirtyValidationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 508 · function

```
void Chaos::TConstParticleIterator::SyncDirtyValidationCount()
```

AST · строки 508–521

```
511 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
512   Если (CurHandlesArray)
514     Записывает в DirtyValidationCount значение CurHandlesArray->Num()
516   Иначе
518     Записывает в DirtyValidationCount значение TransientHandle.GeometryParticles ? TransientHandle.GeometryParticles->DirtyValidationCount() : INDEX_NONE
```

<a id="sym-1410872"></a>

## Chaos::TParticleIterator::TParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 537 · function

```
Chaos::TParticleIterator::TParticleIterator()
```

AST · строки 537–540

```
538 Инициализирует — : Base()
539 Пустое тело функции.
```

<a id="sym-1410873"></a>

## Chaos::TParticleIterator::TParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 542 · function

```
Chaos::TParticleIterator::TParticleIterator(const TArray<TSOAView<TSOA>> & InSOAs)
```

AST · строки 542–545

```
543 Инициализирует — : Base(InSOAs)
544 Пустое тело функции.
```

<a id="sym-1410874"></a>

## Chaos::TParticleIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 547 · function

```
TTransientHandle & Chaos::TParticleIterator::operator *() const
```

Границы Ctags · строки 547–552

```
549 Вызывает RangedForValidation()
551 Возвращает const_cast<TTransientHandle&>(static_cast<const TTransientHandle&>(TransientHandle))
```

<a id="sym-1410875"></a>

## Chaos::TParticleIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 554 · function

```
TTransientHandle * Chaos::TParticleIterator::operator ->() const
```

AST · строки 554–559

```
556 Вызывает RangedForValidation()
558 Возвращает const_cast<TTransientHandle*>(static_cast<const TTransientHandle*>(&TransientHandle))
```

<a id="sym-1410876"></a>

## Chaos::MakeConstParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 563 · function

```
TConstParticleIterator<TSOA> Chaos::MakeConstParticleIterator(const TArray<TSOAView<TSOA>> & SOAs)
```

AST · строки 563–566

```
565 Возвращает TConstParticleIterator<TSOA>(SOAs)
```

<a id="sym-1410877"></a>

## Chaos::MakeParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 569 · function

```
TParticleIterator<TSOA> Chaos::MakeParticleIterator(const TArray<TSOAView<TSOA>> & SOAs)
```

AST · строки 569–572

```
571 Возвращает TParticleIterator<TSOA>(SOAs)
```

<a id="sym-1410878"></a>

## Chaos::TConstParticleView::TConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 580 · function

```
Chaos::TConstParticleView::TConstParticleView()
```

AST · строки 580–583

```
581 Инициализирует — : Size(0)
582 Пустое тело функции.
```

<a id="sym-1410879"></a>

## Chaos::TConstParticleView::TConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 585 · function

```
Chaos::TConstParticleView::TConstParticleView(TArray<TSOAView<TSOA>> && InSOAViews)
```

AST · строки 585–593

```
586 Инициализирует — : SOAViews(MoveTemp(InSOAViews)) , Size(0)
589 Перебор — for (const auto& SOAView : SOAViews)
591   Обновляет Size операцией += с SOAView.Size()
```

<a id="sym-1410880"></a>

## Chaos::TConstParticleView::TConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 595 · function

```
Chaos::TConstParticleView::TConstParticleView(TSOAView<TSOA> && InSOAView)
```

AST · строки 595–599

```
596 Инициализирует — : Size(InSOAView.Size())
598 Вызывает SOAViews.Add(MoveTemp(InSOAView))
```

<a id="sym-1410881"></a>

## Chaos::TConstParticleView::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 601 · function

```
int32 Chaos::TConstParticleView::Num() const
```

AST · строки 601–604

```
603 Возвращает Size
```

<a id="sym-1410882"></a>

## Chaos::TConstParticleView::Begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 606 · function

```
TConstParticleIterator<TSOA> Chaos::TConstParticleView::Begin() const
```

Возвращает результат MakeConstParticleIterator с аргументами SOAViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает MakeConstParticleIterator(SOAViews)
```

<a id="sym-1410883"></a>

## Chaos::TConstParticleView::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 607 · function

```
TConstParticleIterator<TSOA> Chaos::TConstParticleView::begin() const
```

Возвращает результат Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает Begin()
```

<a id="sym-1410884"></a>

## Chaos::TConstParticleView::End

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 609 · function

```
TConstParticleIterator<TSOA> Chaos::TConstParticleView::End() const
```

AST · строки 609–609

```
609 Возвращает TConstParticleIterator<TSOA>()
```

<a id="sym-1410885"></a>

## Chaos::TConstParticleView::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 610 · function

```
TConstParticleIterator<TSOA> Chaos::TConstParticleView::end() const
```

Возвращает результат End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–610

```
610 Возвращает End()
```

<a id="sym-1410886"></a>

## Chaos::TConstParticleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 613 · function

```
void Chaos::TConstParticleView::ParallelFor(const ContextCreatorType & ContextCreator,const Lambda & Func,bool bForceSingleThreaded=false) const
```

Передаёт управление ParticlesParallelFor с аргументами *this, ContextCreator, Func, bForceSingleThreaded. Сам вызов записан как отдельная инструкция.

AST · строки 613–616

```
615 Вызывает ParticlesParallelFor(*this, ContextCreator, Func, bForceSingleThreaded)
```

<a id="sym-1410887"></a>

## Chaos::TConstParticleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 619 · function

```
void Chaos::TConstParticleView::ParallelFor(const Lambda & Func,bool bForceSingleThreaded=false) const
```

AST · строки 619–626

```
622 Объявляет — auto EmptyContextCreator = [](int32 WorkerIndex, int32 NumWorkers) -> int32 { return WorkerIndex; };
623 Объявляет — auto ContextFunc = [&Func](auto& Particle, int32 Index, int32 WorkerIndex) { return Func(Particle, Index); };
625 Вызывает ParticlesParallelFor(*this, EmptyContextCreator, ContextFunc, bForceSingleThreaded)
```

<a id="sym-1410888"></a>

## Chaos::TConstParticleView::ParallelFor::__anonf480ead10602

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 622 · function

```
int32 Chaos::TConstParticleView::ParallelFor::__anonf480ead10602(int32 WorkerIndex, int32 NumWorkers)
```

Лямбда AST · строки 622–622

```
622 Захват лямбды — []
622 Возвращает WorkerIndex
```

<a id="sym-1410889"></a>

## Chaos::TConstParticleView::ParallelFor::__anonf480ead10702

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 623 · function

```
Chaos::TConstParticleView::ParallelFor::__anonf480ead10702(auto& Particle, int32 Index, int32 WorkerIndex)
```

Лямбда AST · строки 623–623

```
623 Захват лямбды — [&Func]
623 Возвращает Func(Particle, Index)
```

<a id="sym-1410890"></a>

## Chaos::TParticleView::TParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 647 · function

```
Chaos::TParticleView::TParticleView()
```

AST · строки 647–650

```
648 Инициализирует — : Base()
649 Пустое тело функции.
```

<a id="sym-1410891"></a>

## Chaos::TParticleView::TParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 652 · function

```
Chaos::TParticleView::TParticleView(TArray<TSOAView<TSOA>> && InSOAViews)
```

AST · строки 652–655

```
653 Инициализирует — : Base(MoveTemp(InSOAViews))
654 Пустое тело функции.
```

<a id="sym-1410892"></a>

## Chaos::TParticleView::Begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 657 · function

```
TParticleIterator<TSOA> Chaos::TParticleView::Begin() const
```

Возвращает результат MakeParticleIterator с аргументами SOAViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–657

```
657 Возвращает MakeParticleIterator(SOAViews)
```

<a id="sym-1410893"></a>

## Chaos::TParticleView::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 658 · function

```
TParticleIterator<TSOA> Chaos::TParticleView::begin() const
```

Возвращает результат Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–658

```
658 Возвращает Begin()
```

<a id="sym-1410894"></a>

## Chaos::TParticleView::End

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 660 · function

```
TParticleIterator<TSOA> Chaos::TParticleView::End() const
```

AST · строки 660–660

```
660 Возвращает TParticleIterator<TSOA>()
```

<a id="sym-1410895"></a>

## Chaos::TParticleView::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 661 · function

```
TParticleIterator<TSOA> Chaos::TParticleView::end() const
```

Возвращает результат End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает End()
```

<a id="sym-1410896"></a>

## Chaos::TParticleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 664 · function

```
void Chaos::TParticleView::ParallelFor(const ContextCreatorType & ContextCreator,const Lambda & Func,bool bForceSingleThreaded=false) const
```

Передаёт управление ParticlesParallelFor с аргументами *this, ContextCreator, Func, bForceSingleThreaded. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает ParticlesParallelFor(*this, ContextCreator, Func, bForceSingleThreaded)
```

<a id="sym-1410897"></a>

## Chaos::TParticleView::ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 670 · function

```
void Chaos::TParticleView::ParallelFor(const Lambda & Func,bool bForceSingleThreaded=false) const
```

AST · строки 670–677

```
673 Объявляет — auto EmptyContextCreator = [](int32 WorkerIndex, int32 NumWorkers) -> int32 { return WorkerIndex; };
674 Объявляет — auto ContextFunc = [&Func](auto& Particle, int32 Index, int32 WorkerIndex) { return Func(Particle, Index); };
676 Вызывает ParticlesParallelFor(*this, EmptyContextCreator, ContextFunc, bForceSingleThreaded)
```

<a id="sym-1410898"></a>

## Chaos::TParticleView::ParallelFor::__anonf480ead10802

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 673 · function

```
int32 Chaos::TParticleView::ParallelFor::__anonf480ead10802(int32 WorkerIndex, int32 NumWorkers)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — []
673 Возвращает WorkerIndex
```

<a id="sym-1410899"></a>

## Chaos::TParticleView::ParallelFor::__anonf480ead10902

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 674 · function

```
Chaos::TParticleView::ParallelFor::__anonf480ead10902(auto& Particle, int32 Index, int32 WorkerIndex)
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — [&Func]
674 Возвращает Func(Particle, Index)
```

<a id="sym-1410900"></a>

## Chaos::MakeConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 681 · function

```
TConstParticleView<TSOA> Chaos::MakeConstParticleView(TArray<TSOAView<TSOA>> && SOAViews)
```

AST · строки 681–684

```
683 Возвращает TConstParticleView<TSOA>(MoveTemp(SOAViews))
```

<a id="sym-1410901"></a>

## Chaos::MakeConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 687 · function

```
TConstParticleView<TSOA> Chaos::MakeConstParticleView(TSOAView<TSOA> && SOAView)
```

AST · строки 687–690

```
689 Возвращает TConstParticleView<TSOA>(MoveTemp(SOAView))
```

<a id="sym-1410902"></a>

## Chaos::MakeParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 693 · function

```
TParticleView<TSOA> Chaos::MakeParticleView(TArray<TSOAView<TSOA>> && SOAViews)
```

AST · строки 693–696

```
695 Возвращает TParticleView<TSOA>(MoveTemp(SOAViews))
```

<a id="sym-1410903"></a>

## Chaos::MakeConstParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 699 · function

```
TConstParticleView<TSOA> Chaos::MakeConstParticleView(TSOA * SOA)
```

AST · строки 699–704

```
701 Объявляет — TArray<TSOAView<TSOA>> SOAs;
702 Вызывает SOAs.Add({ SOA })
703 Возвращает TConstParticleView<TSOA>(MoveTemp(SOAs))
```

<a id="sym-1410904"></a>

## Chaos::MakeParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 707 · function

```
TParticleView<TSOA> Chaos::MakeParticleView(TSOA * SOA)
```

AST · строки 707–712

```
709 Объявляет — TArray<TSOAView<TSOA>> SOAs;
710 Вызывает SOAs.Add({ SOA })
711 Возвращает TParticleView<TSOA>(MoveTemp(SOAs))
```

<a id="sym-1410905"></a>

## Chaos::ParticleViewParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 717 · function

```
void Chaos::ParticleViewParallelForImp(const TParticleView & Particles,const ContextCreatorType & ContextCreator,const Lambda & UserFunc)
```

AST · строки 717–775

```
719 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleViewParallelForImp)
721 Операция — using TSOA = typename TParticleView::TSOA;
722 Операция — using THandle = typename TSOA::THandleType;
723 Операция — using THandleBase = typename THandle::THandleBase;
724 Операция — using TTransientHandle = typename THandle::TTransientHandle;
726 Объявляет — auto Func = [&UserFunc](auto& Handle, const int32 Idx, const int32 ContextIndex) { if (!Handle.LightWeightDisabled()) { UserFunc(Handle, Idx, ContextIndex); } };
735 Объявляет — int32 ParticleIdxOff = 0;
736 Цикл — for (int32 ViewIndex = 0; ViewIndex < Particles.SOAViews.Num(); ++ViewIndex)
738   Объявляет — const TSOAView<TSOA>& SOAView = Particles.SOAViews[ViewIndex];
739   Объявляет — const int32 ParticleCount = SOAView.Size();
740   Если (ParticleCount == 0)
742     Переходит к следующей итерации — continue;
746   Если (const TArray<THandle*>* CurHandlesArray = SOAView.HandlesArray)
749     Объявляет — const int32 HandleCount = CurHandlesArray->Num();
750     Вызывает PhysicsParallelForWithContext(HandleCount, ContextCreator, [&Func, CurHandlesArray, ParticleIdxOff](const int32 HandleIdx, const int32 ContextIndex) { // Reconstruct the TransientHandle so that it has a chance to update // other data members, like the particle type in the case of geometry // particles. THandle* HandlePtr = (*CurHandlesArray)[HandleIdx]; THandleBase Handle(HandlePtr->GeometryParticles, HandlePtr->ParticleIdx); Func(static_cast<TTransientHandle&>(Handle), ParticleIdxOff + HandleIdx, ContextIndex); })
759     Обновляет ParticleIdxOff операцией += с HandleCount
761   Иначе
764     Вызывает PhysicsParallelForWithContext(ParticleCount, ContextCreator, [&Func, &SOAView, ParticleIdxOff](const int32 ParticleIdx, const int32 ContextIndex) { // Reconstruct the TransientHandle so that it has a chance to update // other data members, like the particle type in the case of geometry // particles. THandleBase Handle(SOAView.SOA, ParticleIdx); Func(static_cast<TTransientHandle&>(Handle), ParticleIdxOff + ParticleIdx, ContextIndex); })
772     Обновляет ParticleIdxOff операцией += с ParticleCount
```

<a id="sym-1410906"></a>

## Chaos::ParticleViewParallelForImp::__anonf480ead10a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 727 · function

```
Chaos::ParticleViewParallelForImp::__anonf480ead10a02(auto& Handle, const int32 Idx, const int32 ContextIndex)
```

Лямбда AST · строки 727–732

```
726 Захват лямбды — [&UserFunc]
728 Если (!Handle.LightWeightDisabled())
730   Вызывает UserFunc(Handle, Idx, ContextIndex)
```

<a id="sym-1410907"></a>

## Chaos::ParticleViewParallelForImp::__anonf480ead10b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 751 · function

```
Chaos::ParticleViewParallelForImp::__anonf480ead10b02(const int32 HandleIdx, const int32 ContextIndex)
```

Лямбда AST · строки 751–758

```
750 Захват лямбды — [&Func, CurHandlesArray, ParticleIdxOff]
755 Объявляет — THandle* HandlePtr = (*CurHandlesArray)[HandleIdx];
756 Объявляет — THandleBase Handle(HandlePtr->GeometryParticles, HandlePtr->ParticleIdx);
757 Вызывает Func(static_cast<TTransientHandle&>(Handle), ParticleIdxOff + HandleIdx, ContextIndex)
```

<a id="sym-1410908"></a>

## Chaos::ParticleViewParallelForImp::__anonf480ead10c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 765 · function

```
Chaos::ParticleViewParallelForImp::__anonf480ead10c02(const int32 ParticleIdx, const int32 ContextIndex)
```

Лямбда AST · строки 765–771

```
764 Захват лямбды — [&Func, &SOAView, ParticleIdxOff]
769 Объявляет — THandleBase Handle(SOAView.SOA, ParticleIdx);
770 Вызывает Func(static_cast<TTransientHandle&>(Handle), ParticleIdxOff + ParticleIdx, ContextIndex)
```

<a id="sym-1410909"></a>

## Chaos::HandleViewParallelForImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 778 · function

```
void Chaos::HandleViewParallelForImp(const THandleView & HandleView,const ContextCreatorType & ContextCreator,const Lambda & Func)
```

AST · строки 778–791

```
780 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleViewParallelForImp)
782 Операция — using THandle = typename THandleView::THandle;
783 Объявляет — const int32 HandleCount = HandleView.Handles.Num();
784 Вызывает PhysicsParallelForWithContext(HandleCount, ContextCreator, [&HandleView, &Func](const int32 Index, const int32 ContextIndex) { if (!HandleView.Handles[Index]->LightWeightDisabled()) { Func(static_cast<THandle&>(*HandleView.Handles[Index]), Index, ContextIndex); } })
```

<a id="sym-1410910"></a>

## Chaos::HandleViewParallelForImp::__anonf480ead10d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleIterator.h, строка 785 · function

```
Chaos::HandleViewParallelForImp::__anonf480ead10d02(const int32 Index, const int32 ContextIndex)
```

Лямбда AST · строки 785–790

```
784 Захват лямбды — [&HandleView, &Func]
786 Если (!HandleView.Handles[Index]->LightWeightDisabled())
788   Вызывает Func(static_cast<THandle&>(*HandleView.Handles[Index]), Index, ContextIndex)
```

<a id="sym-1410911"></a>

## Chaos::FParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleRule.h, строка 35 · function

```
void Chaos::FParticleRule::Apply(FParticles & InParticles,const FReal Dt) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает check(0)
```

<a id="sym-1410912"></a>

## Chaos::FParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleRule.h, строка 36 · function

```
void Chaos::FParticleRule::Apply(FDynamicParticles & InParticles,const FReal Dt) const
```

AST · строки 36–36

```
36 Вызывает Apply(static_cast<FParticles&>(InParticles), Dt)
```

<a id="sym-1410913"></a>

## Chaos::FParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleRule.h, строка 37 · function

```
void Chaos::FParticleRule::Apply(FPBDParticles & InParticles,const FReal Dt) const
```

AST · строки 37–37

```
37 Вызывает Apply(static_cast<FDynamicParticles&>(InParticles), Dt)
```

<a id="sym-1410914"></a>

## Chaos::TParticles::TParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 34 · function

```
Chaos::TParticles::TParticles()
```

AST · строки 34–41

```
35 Инициализирует — : MRemoveParticleBehavior(ERemoveParticleBehavior::RemoveAtSwap)
37 Вызывает AddArray(&MX)
38 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
39   Записывает в MDirtyValidationCount значение 0
```

<a id="sym-1410915"></a>

## Chaos::TParticles::TParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 42 · prototype

```
Chaos::TParticles::TParticles(const TParticles<T,d> & Other)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1410916"></a>

## Chaos::TParticles::TParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 43 · function

```
Chaos::TParticles::TParticles(TParticles<T,d> && Other)
```

AST · строки 43–53

```
44 Инициализирует — : TArrayCollection(), MX(MoveTemp(Other.MX)) , MRemoveParticleBehavior(Other.MRemoveParticleBehavior)
47 Вызывает AddParticles(Other.Size())
48 Вызывает AddArray(&MX)
49 Записывает в Other.MSize значение 0
50 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
51   Записывает в MDirtyValidationCount значение 0
```

<a id="sym-1410917"></a>

## Chaos::TParticles::TParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 55 · function

```
Chaos::TParticles::TParticles(TArray<TVector<T,d>> && Positions)
```

AST · строки 55–65

```
56 Инициализирует — : TArrayCollection(), MX(MoveTemp(Positions)) , MRemoveParticleBehavior(ERemoveParticleBehavior::RemoveAtSwap)
59 Вызывает AddParticles(MX.Num())
60 Вызывает AddArray(&MX)
62 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
63   Записывает в MDirtyValidationCount значение 0
```

<a id="sym-1410918"></a>

## Chaos::TParticles::~TParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 67 · prototype

```
Chaos::TParticles::~TParticles()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410919"></a>

## Chaos::TParticles::AddParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 69 · function

```
void Chaos::TParticles::AddParticles(const int32 Num)
```

AST · строки 69–73

```
71 Вызывает AddElementsHelper(Num)
72 Вызывает IncrementDirtyValidation()
```

<a id="sym-1410920"></a>

## Chaos::TParticles::DestroyParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 75 · function

```
void Chaos::TParticles::DestroyParticle(const int32 Idx)
```

AST · строки 75–86

```
77 Если (MRemoveParticleBehavior == ERemoveParticleBehavior::RemoveAtSwap)
79   Вызывает RemoveAtSwapHelper(Idx)
81 Иначе
83   Вызывает RemoveAtHelper(Idx, 1)
85 Вызывает IncrementDirtyValidation()
```

<a id="sym-1410921"></a>

## Chaos::TParticles::RemoveParticleBehavior

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 88 · function

```
ERemoveParticleBehavior Chaos::TParticles::RemoveParticleBehavior() const
```

AST · строки 88–88

```
88 Возвращает MRemoveParticleBehavior
```

<a id="sym-1410922"></a>

## Chaos::TParticles::RemoveParticleBehavior

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 89 · function

```
ERemoveParticleBehavior & Chaos::TParticles::RemoveParticleBehavior()
```

Границы Ctags · строки 89–89

```
89 Возвращает MRemoveParticleBehavior
```

<a id="sym-1410923"></a>

## Chaos::TParticles::MoveToOtherParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 91 · function

```
void Chaos::TParticles::MoveToOtherParticles(const int32 Idx,TParticles<T,d> & Other)
```

AST · строки 91–95

```
93 Вызывает MoveToOtherArrayCollection(Idx, Other)
94 Вызывает IncrementDirtyValidation()
```

<a id="sym-1410924"></a>

## Chaos::TParticles::MoveToOtherParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 98 · function

```
void Chaos::TParticles::MoveToOtherParticles(const TArrayView<int32> & Indices,TParticles<T,d> & Other)
```

AST · строки 98–102

```
100 Вызывает MoveToOtherArrayCollection(Indices, Other)
101 Вызывает AddDirtyValidation(Indices.Num())
```

<a id="sym-1410925"></a>

## Chaos::TParticles::Resize

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 104 · function

```
void Chaos::TParticles::Resize(const int32 Num)
```

AST · строки 104–108

```
106 Вызывает ResizeHelper(Num)
107 Вызывает IncrementDirtyValidation()
```

<a id="sym-1410926"></a>

## Chaos::TParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 110 · function

```
TParticles & Chaos::TParticles::operator =(TParticles<T,d> && Other)
```

Границы Ctags · строки 110–121

```
112 Записывает в MX значение MoveTemp(Other.MX)
113 Вызывает ResizeHelper(Other.Size())
114 Записывает в Other.MSize значение 0
116 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
117   Записывает в MDirtyValidationCount значение 0
118   Операция — ++Other.MDirtyValidationCount
120 Возвращает *this
```

<a id="sym-1410927"></a>

## Chaos::TParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 123 · function

```
const TArrayCollectionArray<TVector<T,d>> & Chaos::TParticles::X() const
```

Границы Ctags · строки 123–126

```
125 Возвращает MX
```

<a id="sym-1410928"></a>

## Chaos::TParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 128 · function

```
void Chaos::TParticles::Serialize(FArchive & Ar)
```

AST · строки 128–138

```
130 Объявляет — bool bSerialize = true;
131 Операция — Ar << bSerialize
132 Если (ensureMsgf(bSerialize, TEXT("Cannot serialize shared views. Refactor needed to reduce memory")))
134   Операция — Ar << MX
135   Вызывает ResizeHelper(MX.Num())
137 Вызывает IncrementDirtyValidation()
```

<a id="sym-1410929"></a>

## Chaos::TParticles::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 140 · function

```
const TArrayCollectionArray<TVector<T,d>> & Chaos::TParticles::XArray() const
```

Границы Ctags · строки 140–143

```
142 Возвращает MX
```

<a id="sym-1410930"></a>

## Chaos::TParticles::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 145 · function

```
TArrayCollectionArray<TVector<T,d>> & Chaos::TParticles::XArray()
```

Границы Ctags · строки 145–148

```
147 Возвращает MX
```

<a id="sym-1410931"></a>

## Chaos::TParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 151 · function

```
const TVector<T,d> & Chaos::TParticles::X(const int32 Index) const
```

Возвращает результат индексирования MX значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MX.

Границы Ctags · строки 151–154

```
153 Возвращает MX[Index]
```

<a id="sym-1410932"></a>

## Chaos::TParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 157 · function

```
TVector<T,d> & Chaos::TParticles::X(const int32 Index)
```

Возвращает результат индексирования MX значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MX.

Границы Ctags · строки 157–160

```
159 Возвращает MX[Index]
```

<a id="sym-1410933"></a>

## Chaos::TParticles::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 162 · function

```
const TVector<T,d> & Chaos::TParticles::GetX(const int32 Index) const
```

Возвращает результат индексирования MX значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MX.

Границы Ctags · строки 162–165

```
164 Возвращает MX[Index]
```

<a id="sym-1410934"></a>

## Chaos::TParticles::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 167 · function

```
void Chaos::TParticles::SetX(const int32 Index,const TVector<T,d> & InX)
```

AST · строки 167–170

```
169 Записывает в MX[Index] значение InX
```

<a id="sym-1410935"></a>

## Chaos::TParticles::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 172 · function

```
FString Chaos::TParticles::ToString(int32 index) const
```

AST · строки 172–175

```
174 Возвращает FString::Printf(TEXT("MX:%s"), *GetX(index).ToString())
```

<a id="sym-1410936"></a>

## Chaos::TParticles::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 177 · function

```
uint32 Chaos::TParticles::GetTypeHash() const
```

AST · строки 177–193

```
179 Объявляет — uint32 OutHash = 0;
180 Объявляет — const int32 NumXEntries = MX.Num();
182 Если (NumXEntries > 0)
184   Записывает в OutHash значение UE::Math::GetTypeHash(MX[0])
186   Цикл — for(int32 XIndex = 1; XIndex < NumXEntries; ++XIndex)
188     Записывает в OutHash значение HashCombine(OutHash, UE::Math::GetTypeHash(MX[XIndex]))
192 Возвращает OutHash
```

<a id="sym-1410937"></a>

## Chaos::TParticles::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 195 · function

```
SIZE_T Chaos::TParticles::GetAllocatedSize() const
```

Возвращает результат MX.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает MX.GetAllocatedSize()
```

<a id="sym-1410938"></a>

## Chaos::TParticles::DirtyValidationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 201 · function

```
int32 Chaos::TParticles::DirtyValidationCount() const
```

AST · строки 201–201

```
201 Возвращает MDirtyValidationCount
```

<a id="sym-1410939"></a>

## Chaos::TParticles::AllX

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 204 · function

```
TArray<TVector<T,d>> & Chaos::TParticles::AllX()
```

Границы Ctags · строки 204–204

```
204 Возвращает MX
```

<a id="sym-1410940"></a>

## Chaos::TParticles::AllX

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 205 · function

```
const TArray<TVector<T,d>> & Chaos::TParticles::AllX() const
```

Границы Ctags · строки 205–205

```
205 Возвращает MX
```

<a id="sym-1410941"></a>

## Chaos::TParticles::IncrementDirtyValidation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 216 · function

```
void Chaos::TParticles::IncrementDirtyValidation()
```

AST · строки 216–221

```
218 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
219   Операция — ++MDirtyValidationCount
```

<a id="sym-1410942"></a>

## Chaos::TParticles::AddDirtyValidation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 224 · function

```
void Chaos::TParticles::AddDirtyValidation(const int32 NumDirty)
```

AST · строки 224–229

```
226 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
227   Обновляет MDirtyValidationCount операцией += с NumDirty
```

<a id="sym-1410943"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 231 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TParticles<T,d> & InParticles)
```

Границы Ctags · строки 231–235

```
233 Вызывает InParticles.Serialize(Ar)
234 Возвращает Ar
```

<a id="sym-1410944"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Particles.h, строка 239 · function

```
uint32 Chaos::GetTypeHash(const TParticles<T,d> & InParticles)
```

Возвращает результат InParticles.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает InParticles.GetTypeHash()
```

<a id="sym-1410945"></a>

## Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 16 · prototype

```
Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410946"></a>

## Chaos::Softs::FParticleRangeIndex::~FParticleRangeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 17 · prototype

```
Chaos::Softs::FParticleRangeIndex::~FParticleRangeIndex()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410947"></a>

## Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 18 · prototype

```
Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex(const FParticleRangeIndex &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410948"></a>

## Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 19 · prototype

```
Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex(FParticleRangeIndex &&)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410949"></a>

## Chaos::Softs::FParticleRangeIndex::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 20 · prototype

```
FParticleRangeIndex & Chaos::Softs::FParticleRangeIndex::operator =(const FParticleRangeIndex &)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1410950"></a>

## Chaos::Softs::FParticleRangeIndex::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 21 · prototype

```
FParticleRangeIndex & Chaos::Softs::FParticleRangeIndex::operator =(FParticleRangeIndex &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1410951"></a>

## Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 23 · function

```
Chaos::Softs::FParticleRangeIndex::FParticleRangeIndex(const int32 InRangeId,const int32 InParticleIndex)
```

AST · строки 23–26

```
24 Инициализирует — : RangeId(InRangeId) , ParticleIndex(InParticleIndex)
26 Пустое тело функции.
```

<a id="sym-1410952"></a>

## Chaos::Softs::FParticleRangeIndex::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 28 · function

```
bool Chaos::Softs::FParticleRangeIndex::operator <(const FParticleRangeIndex & Other) const
```

AST · строки 28–35

```
30 Если (RangeId != Other.RangeId)
32   Возвращает RangeId < Other.RangeId
34 Возвращает ParticleIndex < Other.ParticleIndex
```

<a id="sym-1410953"></a>

## Chaos::Softs::FParticleRangeIndex::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 36 · prototype

```
bool Chaos::Softs::FParticleRangeIndex::operator ==(const FParticleRangeIndex &) const
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1410954"></a>

## Chaos::Softs::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 39 · function

```
uint32 Chaos::Softs::GetTypeHash(const FParticleRangeIndex & Index)
```

Возвращает результат HashCombine с аргументами Index.RangeId, Index.ParticleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает HashCombine(Index.RangeId, Index.ParticleIndex)
```

<a id="sym-1410955"></a>

## Chaos::Softs::TParticlesRange::TParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 49 · prototype

```
Chaos::Softs::TParticlesRange::TParticlesRange()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410956"></a>

## Chaos::Softs::TParticlesRange::~TParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 50 · prototype

```
Chaos::Softs::TParticlesRange::~TParticlesRange()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410957"></a>

## Chaos::Softs::TParticlesRange::TParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 52 · function

```
Chaos::Softs::TParticlesRange::TParticlesRange(ParticlesType * InParticles,int32 InOffset,int32 InRangeSize,int32 InRangeId=INDEX_NONE)
```

AST · строки 52–58

```
53 Инициализирует — : Particles(InParticles) , Offset(InOffset) , RangeSize(InRangeSize) , RangeId(InRangeId)
57 Пустое тело функции.
```

<a id="sym-1410958"></a>

## Chaos::Softs::TParticlesRange::AddParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 60 · function

```
TParticlesRange Chaos::Softs::TParticlesRange::AddParticleRange(ParticlesType & InParticles,const int32 InRangeSize,const int32 InRangeId=INDEX_NONE)
```

AST · строки 60–65

```
62 Объявляет — const int32 Offset = (int32)InParticles.Size();
63 Вызывает InParticles.AddParticles(InRangeSize)
64 Возвращает TParticlesRange(&InParticles, Offset, InRangeSize, InRangeId)
```

<a id="sym-1410959"></a>

## Chaos::Softs::TParticlesRange::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 67 · function

```
bool Chaos::Softs::TParticlesRange::IsValid() const
```

AST · строки 67–70

```
69 Возвращает Particles && Offset >= 0 && ((uint32)(Offset + RangeSize) <= Particles->Size())
```

<a id="sym-1410960"></a>

## Chaos::Softs::TParticlesRange::GetConstArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 73 · function

```
TConstArrayView<T> Chaos::Softs::TParticlesRange::GetConstArrayView(const TArray<T> & Array) const
```

AST · строки 73–77

```
75 Вызывает check(Offset >= 0 && Offset + RangeSize <= Array.Num())
76 Возвращает TConstArrayView<T>(Array.GetData() + Offset, RangeSize)
```

<a id="sym-1410961"></a>

## Chaos::Softs::TParticlesRange::GetArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 80 · function

```
TArrayView<T> Chaos::Softs::TParticlesRange::GetArrayView(TArray<T> & Array) const
```

AST · строки 80–84

```
82 Вызывает check(Offset >= 0 && Offset + RangeSize <= Array.Num())
83 Возвращает TArrayView<T>(Array.GetData() + Offset, RangeSize)
```

<a id="sym-1410962"></a>

## Chaos::Softs::TParticlesRange::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 86 · function

```
const ParticlesType & Chaos::Softs::TParticlesRange::GetParticles() const
```

Границы Ctags · строки 86–86

```
86 Вызывает check(Particles)
86 Возвращает *Particles
```

<a id="sym-1410963"></a>

## Chaos::Softs::TParticlesRange::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 87 · function

```
ParticlesType & Chaos::Softs::TParticlesRange::GetParticles()
```

Границы Ctags · строки 87–87

```
87 Вызывает check(Particles)
87 Возвращает *Particles
```

<a id="sym-1410964"></a>

## Chaos::Softs::TParticlesRange::GetOffset

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 88 · function

```
int32 Chaos::Softs::TParticlesRange::GetOffset() const
```

AST · строки 88–88

```
88 Возвращает Offset
```

<a id="sym-1410965"></a>

## Chaos::Softs::TParticlesRange::GetRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 89 · function

```
int32 Chaos::Softs::TParticlesRange::GetRangeSize() const
```

AST · строки 89–89

```
89 Возвращает RangeSize
```

<a id="sym-1410966"></a>

## Chaos::Softs::TParticlesRange::Size

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 90 · function

```
int32 Chaos::Softs::TParticlesRange::Size() const
```

AST · строки 90–90

```
90 Возвращает RangeSize
```

<a id="sym-1410967"></a>

## Chaos::Softs::TParticlesRange::IsValidIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 91 · function

```
bool Chaos::Softs::TParticlesRange::IsValidIndex(int32 Index) const
```

AST · строки 91–94

```
93 Возвращает (Index >= 0) && (Index < RangeSize)
```

<a id="sym-1410968"></a>

## Chaos::Softs::TParticlesRange::GetRangeId

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticlesRange.h, строка 95 · function

```
int32 Chaos::Softs::TParticlesRange::GetRangeId() const
```

AST · строки 95–95

```
95 Возвращает RangeId
```

<a id="sym-1410969"></a>

## Chaos::FPendingSpatialData::FPendingSpatialData

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 31 · function

```
Chaos::FPendingSpatialData::FPendingSpatialData()
```

AST · строки 31–34

```
32 Инициализирует — : SyncTimestamp(0) , Operation(Add)
34 Пустое тело функции.
```

<a id="sym-1410970"></a>

## Chaos::FPendingSpatialData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 36 · function

```
void Chaos::FPendingSpatialData::Serialize(FChaosArchive & Ar)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 36–56

```
55 Вызывает ensure(false)
```

<a id="sym-1410971"></a>

## Chaos::FPendingSpatialData::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 58 · function

```
FUniqueIdx Chaos::FPendingSpatialData::UniqueIdx() const
```

Возвращает результат AccelerationHandle.UniqueIdx без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает AccelerationHandle.UniqueIdx()
```

<a id="sym-1410972"></a>

## Chaos::FPendingSpatialInternalDataQueue::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 77 · function

```
void Chaos::FPendingSpatialInternalDataQueue::Reset()
```

AST · строки 77–87

```
79 Записывает в KinematicBatchStartIndex значение 0
80 Перебор — for (TArray<FPendingSpatialData>& PendingData : PendingDataArrays)
82   Вызывает PendingData.Reset()
84 Вызывает PendingDataArrays.Reset()
85 Вызывает ParticleToPendingData.Reset()
86 Вызывает Duplicated.Reset()
```

<a id="sym-1410973"></a>

## Chaos::FPendingSpatialInternalDataQueue::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 89 · function

```
int32 Chaos::FPendingSpatialInternalDataQueue::Num() const
```

AST · строки 89–97

```
91 Объявляет — int32 NumPendingData = 0;
92 Перебор — for (const TArray<FPendingSpatialData>& PendingData : PendingDataArrays)
94   Обновляет NumPendingData операцией += с PendingData.Num()
96 Возвращает NumPendingData
```

<a id="sym-1410974"></a>

## Chaos::FPendingSpatialInternalDataQueue::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 99 · function

```
FPendingSpatialData & Chaos::FPendingSpatialInternalDataQueue::Add(int32 BatchIndex,const FUniqueIdx UniqueIdx,EPendingSpatialDataOperation Operation=EPendingSpatialDataOperation::Add)
```

Границы Ctags · строки 99–134

```
101 Если (PendingDataArrays.IsEmpty())
103   Вызывает check(BatchIndex == 0)
104   Вызывает PendingDataArrays.SetNum(1)
107 Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
109 Если (BatchIndex != 0)
111   Если (int32* Existing = ParticleToPendingData.Find(UniqueIdx))
113     Записывает в Duplicated[*Existing] значение true
115   Объявляет — const int32 NewIdx = PendingDataArrays[BatchIndex].AddDefaulted(1);
116   Записывает в PendingDataArrays[BatchIndex][NewIdx].Operation значение Operation
117   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
118   Возвращает PendingDataArrays[BatchIndex][NewIdx]
120 Иначе
122   Если (int32* Existing = ParticleToPendingData.Find(UniqueIdx))
124     Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
125     Возвращает PendingDataArrays[0][*Existing]
127   Объявляет — const int32 NewIdx = PendingDataArrays[0].AddDefaulted(1);
128   Вызывает ParticleToPendingData.Add(UniqueIdx, NewIdx)
129   Записывает в PendingDataArrays[0][NewIdx].Operation значение Operation
130   Вызывает Duplicated.Add(false)
131   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
132   Возвращает PendingDataArrays[0][NewIdx]
```

<a id="sym-1410975"></a>

## Chaos::FPendingSpatialInternalDataQueue::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 136 · function

```
void Chaos::FPendingSpatialInternalDataQueue::Remove(const FUniqueIdx UniqueIdx)
```

AST · строки 136–157

```
138 Если (!PendingDataArrays.IsEmpty())
140   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
141   Объявляет — TArray<FPendingSpatialData>& PendingData = PendingDataArrays[0];
142   Если (int32* Existing = ParticleToPendingData.Find(UniqueIdx))
144     Объявляет — const int32 SlotIdx = *Existing;
145     Если (SlotIdx + 1 < PendingData.Num())
147       Объявляет — const FUniqueIdx LastElemUniqueIdx = PendingData.Last().UniqueIdx();
148       Записывает в ParticleToPendingData.FindChecked(LastElemUniqueIdx) значение SlotIdx
151     Вызывает Duplicated.RemoveAtSwap(SlotIdx)
152     Вызывает PendingData.RemoveAtSwap(SlotIdx)
153     Вызывает ParticleToPendingData.RemoveChecked(UniqueIdx)
155   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
```

<a id="sym-1410976"></a>

## Chaos::FPendingSpatialInternalDataQueue::CleanUpDuplicated

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 159 · function

```
void Chaos::FPendingSpatialInternalDataQueue::CleanUpDuplicated()
```

AST · строки 159–179

```
161 Если (!PendingDataArrays.IsEmpty())
163   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
164   Вызывает ParticleToPendingData.Reset()
165   Объявляет — TArray<FPendingSpatialData> NoDuplicatedData;
166   Цикл — for (int32 Index = 0; Index < Duplicated.Num(); Index++)
168     Объявляет — const bool bIsDuplicated = Duplicated[Index];
169     Если (!bIsDuplicated)
171       Вызывает NoDuplicatedData.Add(PendingDataArrays[0][Index])
172       Вызывает ParticleToPendingData.Add(PendingDataArrays[0][Index].UniqueIdx(), Index)
175   Вызывает Duplicated.Init(false, NoDuplicatedData.Num())
176   Записывает в PendingDataArrays[0] значение MoveTemp(NoDuplicatedData)
177   Вызывает check(PendingDataArrays[0].Num() == Duplicated.Num())
```

<a id="sym-1410977"></a>

## Chaos::FPendingSpatialDataQueue::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 188 · function

```
void Chaos::FPendingSpatialDataQueue::Reset()
```

AST · строки 188–192

```
190 Вызывает PendingData.Reset()
191 Вызывает ParticleToPendingData.Reset()
```

<a id="sym-1410978"></a>

## Chaos::FPendingSpatialDataQueue::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 194 · function

```
int32 Chaos::FPendingSpatialDataQueue::Num() const
```

Возвращает результат PendingData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает PendingData.Num()
```

<a id="sym-1410979"></a>

## Chaos::FPendingSpatialDataQueue::FindOrAdd

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 199 · function

```
FPendingSpatialData & Chaos::FPendingSpatialDataQueue::FindOrAdd(const FUniqueIdx UniqueIdx,EPendingSpatialDataOperation Operation=EPendingSpatialDataOperation::Add)
```

Границы Ctags · строки 199–211

```
201 Если (int32* Existing = ParticleToPendingData.Find(UniqueIdx))
203   Возвращает PendingData[*Existing]
204 Иначе
206   Объявляет — const int32 NewIdx = PendingData.AddDefaulted(1);
207   Вызывает ParticleToPendingData.Add(UniqueIdx,NewIdx)
208   Записывает в PendingData[NewIdx].Operation значение Operation
209   Возвращает PendingData[NewIdx]
```

<a id="sym-1410980"></a>

## Chaos::FPendingSpatialDataQueue::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/PendingSpatialData.h, строка 213 · function

```
void Chaos::FPendingSpatialDataQueue::Remove(const FUniqueIdx UniqueIdx)
```

AST · строки 213–227

```
215 Если (int32* Existing = ParticleToPendingData.Find(UniqueIdx))
217   Объявляет — const int32 SlotIdx = *Existing;
218   Если (SlotIdx + 1 < PendingData.Num())
220     Объявляет — const FUniqueIdx LastElemUniqueIdx = PendingData.Last().UniqueIdx();
221     Записывает в ParticleToPendingData.FindChecked(LastElemUniqueIdx) значение SlotIdx
224   Вызывает PendingData.RemoveAtSwap(SlotIdx)
225   Вызывает ParticleToPendingData.RemoveChecked(UniqueIdx)
```

<a id="sym-1410981"></a>

## Chaos::TPerCellBoundaryConditions::TPerCellBoundaryConditions

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBoundaryConditions.h, строка 15 · function

```
Chaos::TPerCellBoundaryConditions::TPerCellBoundaryConditions(const TKinematicGeometryParticles<T,d> & CollisionParticles,const TKinematicGeometryParticles<T,d> & SourceParticles)
```

AST · строки 15–16

```
16 Инициализирует — : MParticles(CollisionParticles), MSources(SourceParticles)
16 Пустое тело функции.
```

<a id="sym-1410982"></a>

## Chaos::TPerCellBoundaryConditions::~TPerCellBoundaryConditions

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBoundaryConditions.h, строка 17 · prototype

```
Chaos::TPerCellBoundaryConditions::~TPerCellBoundaryConditions()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410983"></a>

## Chaos::TPerCellBoundaryConditions::ApplyNeumann

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBoundaryConditions.h, строка 19 · function

```
void Chaos::TPerCellBoundaryConditions::ApplyNeumann(const TUniformGrid<T,d> & Grid,TArrayFaceND<bool,d> & BoundaryConditions,TArrayFaceND<T,d> & Velocity,const T Dt,const Pair<int32,TVector<int32,d>> & Index)
```

AST · строки 19–44

```
21 Записывает в BoundaryConditions(Index) значение false
22 Цикл — for (uint32 i = 0; i < MParticles.Size(); ++i)
24   Объявляет — const TVector<T, d>& X = Grid.Location(Index);
25   Объявляет — TRigidTransform<T, d> Frame(MParticles.GetX(i), MParticles.GetR(i));
26   Если (MParticles.GetGeometry(i)->SignedDistance(Frame.InverseTransformPosition(X)) < 0)
28     Записывает в BoundaryConditions(Index) значение true
29     Записывает в Velocity(Index) значение MParticles.GetV(i)[Index.First]
30     Выходит из ближайшего цикла или switch — break;
33 Цикл — for (uint32 i = 0; i < MSources.Size(); ++i)
35   Объявляет — const TVector<T, d>& X = Grid.Location(Index);
36   Объявляет — TRigidTransform<T, d> Frame(MSources.GetX(i), MSources.GetR(i));
37   Если (MSources.GetGeometry(i)->SignedDistance(Frame.InverseTransformPosition(X)) < 0)
39     Записывает в BoundaryConditions(Index) значение true
40     Записывает в Velocity(Index) значение MSources.GetV(i)[Index.First]
41     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1410984"></a>

## Chaos::TPerCellBoundaryConditions::ApplyDirichlet

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBoundaryConditions.h, строка 46 · function

```
void Chaos::TPerCellBoundaryConditions::ApplyDirichlet(const TUniformGrid<T,d> & Grid,TArrayND<bool,d> & BoundaryConditions,TArrayND<T,d> & Density,const T Dt,const TVector<int32,d> & Index)
```

AST · строки 46–60

```
48 Записывает в BoundaryConditions(Index) значение false
50 Цикл — for (uint32 i = 0; i < MSources.Size(); ++i)
52   Объявляет — const TVector<T, d>& X = Grid.Location(Index);
53   Объявляет — TRigidTransform<T, d> Frame(MSources.GetX(i), MSources.GetR(i));
54   Если (MSources.GetGeometry(i)->SignedDistance(Frame.InverseTransformPosition(X)) < 0)
56     Записывает в Density(Index) значение 1.f
57     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1410985"></a>

## Chaos::TPerCellBuoyancy::~TPerCellBuoyancy

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBuoyancy.h, строка 16 · prototype

```
Chaos::TPerCellBuoyancy::~TPerCellBuoyancy()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410986"></a>

## Chaos::TPerCellBuoyancy::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellBuoyancy.h, строка 18 · function

```
void Chaos::TPerCellBuoyancy::Apply(const TUniformGrid<T,d> & Grid,TArrayFaceND<T,d> & Velocity,const T Dt,const Pair<int32,TVector<int32,d>> Index) const
```

AST · строки 18–22

```
20 Объявляет — T DensitySum = MDensity(Grid.ClampIndex(Index.Second + TVector<int32, d>::AxisVector(Index.First))) + MDensity(Index.Second);
21 Обновляет Velocity(Index) операцией += с (T)0.5 * DensitySum * MAcceleration[Index.First] * Dt
```

<a id="sym-1410987"></a>

## Chaos::TPerCellGravity::~TPerCellGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellGravity.h, строка 16 · prototype

```
Chaos::TPerCellGravity::~TPerCellGravity()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410988"></a>

## Chaos::TPerCellGravity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellGravity.h, строка 18 · function

```
void Chaos::TPerCellGravity::Apply(const TUniformGrid<T,d> & Grid,TArrayFaceND<T,d> & Velocity,const T Dt,const Pair<int32,TVector<int32,d>> Index) const
```

AST · строки 18–21

```
20 Обновляет Velocity(Index) операцией += с MAcceleration[Index.First] * Dt
```

<a id="sym-1410989"></a>

## Chaos::TPerCellSemiLagrangianAdvection::TPerCellSemiLagrangianAdvection

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellSemiLagrangianAdvection.h, строка 13 · function

```
Chaos::TPerCellSemiLagrangianAdvection::TPerCellSemiLagrangianAdvection()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1410990"></a>

## Chaos::TPerCellSemiLagrangianAdvection::~TPerCellSemiLagrangianAdvection

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellSemiLagrangianAdvection.h, строка 14 · prototype

```
Chaos::TPerCellSemiLagrangianAdvection::~TPerCellSemiLagrangianAdvection()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410991"></a>

## Chaos::TPerCellSemiLagrangianAdvection::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerCellSemiLagrangianAdvection.h, строка 17 · function

```
void Chaos::TPerCellSemiLagrangianAdvection::Apply(const TUniformGrid<T,d> & Grid,TArrayND<T_SCALAR,d> & Scalar,const TArrayND<T_SCALAR,d> & ScalarN,const TArrayFaceND<T,d> & VelocityN,const T Dt,const TVector<int32,d> & Index)
```

AST · строки 17–22

```
19 Объявляет — TVector<T, d> Location = Grid.Location(Index);
20 Объявляет — TVector<T, d> X = Grid.ClampMinusHalf(Location - Dt * Grid.LinearlyInterpolate(VelocityN, Location));
21 Записывает в Scalar(Index) значение Grid.LinearlyInterpolate(ScalarN, X)
```

<a id="sym-1410992"></a>

## Chaos::FPerParticleAddImpulses::FPerParticleAddImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 13 · function

```
Chaos::FPerParticleAddImpulses::FPerParticleAddImpulses()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1410993"></a>

## Chaos::FPerParticleAddImpulses::~FPerParticleAddImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 14 · prototype

```
Chaos::FPerParticleAddImpulses::~FPerParticleAddImpulses()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1410994"></a>

## Chaos::FPerParticleAddImpulses::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 17 · function

```
void Chaos::FPerParticleAddImpulses::ApplyHelper(T_PARTICLES & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 17–20

```
19 Вызывает InParticles.SetV(Index, InParticles.GetV(Index) + InParticles.LinearImpulseVelocity(Index))
```

<a id="sym-1410995"></a>

## Chaos::FPerParticleAddImpulses::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 22 · function

```
void Chaos::FPerParticleAddImpulses::Apply(FDynamicParticles & InParticles,const FReal Dt,const int32 Index) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает ensure(false)
```

<a id="sym-1410996"></a>

## Chaos::FPerParticleAddImpulses::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 28 · function

```
void Chaos::FPerParticleAddImpulses::Apply(TRigidParticles<FReal,3> & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 28–45

```
30 Если (InParticles.InvM(Index) == 0 || InParticles.Disabled(Index) || InParticles.Sleeping(Index))
31   Завершает вызов без значения
32 Вызывает ApplyHelper(InParticles, Dt, Index)
42 Вызывает InParticles.SetW(Index, InParticles.GetW(Index) + InParticles.AngularImpulseVelocity(Index))
43 Записывает в InParticles.LinearImpulseVelocity(Index) значение FVec3(0)
44 Записывает в InParticles.AngularImpulseVelocity(Index) значение FVec3(0)
```

<a id="sym-1410997"></a>

## Chaos::FPerParticleAddImpulses::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleAddImpulses.h, строка 47 · function

```
void Chaos::FPerParticleAddImpulses::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 47–53

```
49 Вызывает Particle.SetV(Particle.GetV() + Particle.LinearImpulseVelocity())
50 Вызывает Particle.SetW(Particle.GetW() + Particle.AngularImpulseVelocity())
51 Записывает в Particle.LinearImpulseVelocity() значение FVec3(0)
52 Записывает в Particle.AngularImpulseVelocity() значение FVec3(0)
```

<a id="sym-1410998"></a>

## Chaos::Softs::FPerParticleDampVelocity::FPerParticleDampVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 17 · function

```
Chaos::Softs::FPerParticleDampVelocity::FPerParticleDampVelocity(const FSolverReal InCoefficient=(FSolverReal)0.01)
```

AST · строки 17–25

```
18 Инициализирует — : LinearCoefficient(InCoefficient) , AngularCoefficient(InCoefficient) , LocalDampingCoefficientIndex(ForceInit) , LocalDampingLinearCoefficientIndex(ForceInit) , LocalDampingAngularCoefficientIndex(ForceInit) , LocalDampingSpaceIndex(ForceInit)
24 Пустое тело функции.
```

<a id="sym-1410999"></a>

## Chaos::Softs::FPerParticleDampVelocity::~FPerParticleDampVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 27 · prototype

```
Chaos::Softs::FPerParticleDampVelocity::~FPerParticleDampVelocity()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411000"></a>

## Chaos::Softs::FPerParticleDampVelocity::UpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 29 · prototype

```
void Chaos::Softs::FPerParticleDampVelocity::UpdatePositionBasedState(const FSolverParticles & Particles,const int32 Offset,const int32 Range)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398222)

